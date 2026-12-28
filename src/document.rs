use crate::Error;
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::Value;
use std::{collections::BTreeMap, fs::File, io::Read, path::Path};

const MAX_FILE_SIZE: u64 = 1024 * 1024;
const DEFAULT_TIMEOUT_MS: u64 = 30_000;
const MAX_TIMEOUT_MS: u64 = 300_000;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RequestDocument {
    version: u8,
    #[serde(rename = "name", default, deserialize_with = "validate_name")]
    _name: (),
    pub(super) request: RequestDefinition,
    pub(super) expect: Expectation,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RequestDefinition {
    pub(super) method: String,
    pub(super) url: String,
    #[serde(default)]
    pub(super) headers: BTreeMap<String, String>,
    pub(super) body: Option<Body>,
    #[serde(default = "default_timeout_ms")]
    pub(super) timeout_ms: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Body {
    pub(super) json: Value,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Expectation {
    pub(super) status: u16,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EnvironmentDocument {
    version: u8,
    variables: BTreeMap<String, String>,
}

fn default_timeout_ms() -> u64 {
    DEFAULT_TIMEOUT_MS
}

pub(super) fn load_request(path: &Path) -> Result<RequestDocument, Error> {
    let document: RequestDocument = load_yaml(path)?;
    validate_version(document.version, path)?;
    validate_request(&document)?;
    Ok(document)
}

pub(super) fn load_environment(path: &Path) -> Result<BTreeMap<String, String>, Error> {
    let document: EnvironmentDocument = load_yaml(path)?;
    validate_version(document.version, path)?;
    Ok(document.variables)
}

fn load_yaml<T: DeserializeOwned>(path: &Path) -> Result<T, Error> {
    let file = File::open(path)
        .map_err(|_| Error::Configuration(format!("cannot read {}", path.display())))?;
    let contents = read_document(file, path)?;
    serde_saphyr::from_str(&contents)
        .map_err(|_| Error::Configuration(format!("invalid YAML or schema in {}", path.display())))
}

fn read_document(reader: impl Read, path: &Path) -> Result<String, Error> {
    let mut bytes = Vec::new();
    reader
        .take(MAX_FILE_SIZE + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| Error::Configuration(format!("cannot read {}", path.display())))?;
    if bytes.len() as u64 > MAX_FILE_SIZE {
        return Err(Error::Configuration(format!(
            "{} exceeds the 1 MiB limit",
            path.display()
        )));
    }
    String::from_utf8(bytes)
        .map_err(|_| Error::Configuration(format!("{} is not valid UTF-8", path.display())))
}

fn validate_version(version: u8, path: &Path) -> Result<(), Error> {
    if version == 1 {
        Ok(())
    } else {
        Err(Error::Configuration(format!(
            "{} uses unsupported version {version}",
            path.display()
        )))
    }
}

fn validate_name<'de, D: serde::Deserializer<'de>>(input: D) -> Result<(), D::Error> {
    match Value::deserialize(input)? {
        Value::String(name) if !name.is_empty() => Ok(()),
        _ => Err(serde::de::Error::custom("name must be a non-empty string")),
    }
}

fn validate_request(document: &RequestDocument) -> Result<(), Error> {
    const METHODS: [&str; 7] = ["GET", "POST", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"];
    if !METHODS.contains(&document.request.method.as_str()) {
        return Err(Error::Configuration("unsupported HTTP method".into()));
    }
    if !(100..=599).contains(&document.expect.status) {
        return Err(Error::Configuration(
            "expect.status must be between 100 and 599".into(),
        ));
    }
    if !(1..=MAX_TIMEOUT_MS).contains(&document.request.timeout_ms) {
        return Err(Error::Configuration(format!(
            "timeout_ms must be between 1 and {MAX_TIMEOUT_MS}"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    #[test]
    fn bounds_reads_even_without_metadata() {
        let path = Path::new("input.yaml");
        let exact = io::repeat(b'x').take(MAX_FILE_SIZE);
        assert_eq!(
            read_document(exact, path).unwrap().len() as u64,
            MAX_FILE_SIZE
        );
        let mut oversized = io::repeat(b'x').take(MAX_FILE_SIZE + 10);
        let error = read_document(&mut oversized, path).unwrap_err();
        assert!(error.to_string().contains("1 MiB"));
        assert_eq!(oversized.limit(), 9);
    }

    #[test]
    fn distinguishes_read_and_encoding_errors() {
        struct Broken;
        impl Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::other("synthetic failure"))
            }
        }
        let path = Path::new("input.yaml");
        assert!(
            read_document(Broken, path)
                .unwrap_err()
                .to_string()
                .contains("cannot read")
        );
        assert!(
            read_document(&[0xff][..], path)
                .unwrap_err()
                .to_string()
                .contains("UTF-8")
        );
    }
}
