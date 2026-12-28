use crate::{
    Error,
    document::{self, RequestDefinition},
};
use serde_json::Value;
use std::{collections::BTreeMap, env, ffi::OsString, path::Path};

pub(super) fn collect(
    environment: Option<&Path>,
    overrides: BTreeMap<String, String>,
) -> Result<BTreeMap<String, OsString>, Error> {
    let mut variables = BTreeMap::new();
    if let Some(path) = environment {
        for (name, value) in document::load_environment(path)? {
            validate_variable_name(&name)?;
            variables.insert(name, OsString::from(value));
        }
    }

    for (name, value) in env::vars_os() {
        let Ok(name) = name.into_string() else {
            continue;
        };
        if is_valid_variable_name(&name) {
            variables.insert(name, value);
        }
    }
    for (name, value) in overrides {
        validate_variable_name(&name)?;
        variables.insert(name, value.into());
    }

    Ok(variables)
}

pub(super) fn resolve_request(
    request: &mut RequestDefinition,
    variables: &BTreeMap<String, OsString>,
) -> Result<(), Error> {
    request.url = interpolate(&request.url, variables)?;
    for value in request.headers.values_mut() {
        *value = interpolate(value, variables)?;
    }
    if let Some(body) = &mut request.body {
        resolve_json(&mut body.json, variables)?;
    }
    Ok(())
}

fn resolve_json(value: &mut Value, variables: &BTreeMap<String, OsString>) -> Result<(), Error> {
    match value {
        Value::String(text) => *text = interpolate(text, variables)?,
        Value::Array(values) => {
            for value in values {
                resolve_json(value, variables)?;
            }
        }
        Value::Object(values) => {
            for value in values.values_mut() {
                resolve_json(value, variables)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn interpolate(input: &str, variables: &BTreeMap<String, OsString>) -> Result<String, Error> {
    let mut output = String::with_capacity(input.len());
    let mut remaining = input;

    while let Some(start) = remaining.find("{{") {
        if remaining[..start].contains("}}") {
            return Err(Error::Variables("unmatched closing placeholder".into()));
        }
        output.push_str(&remaining[..start]);
        let after_start = &remaining[start + 2..];
        let end = after_start
            .find("}}")
            .ok_or_else(|| Error::Variables("unclosed placeholder".into()))?;
        let name = &after_start[..end];
        validate_variable_name(name)?;
        let value = variables
            .get(name)
            .ok_or_else(|| Error::Variables("missing variable".into()))?;
        output.push_str(
            value
                .to_str()
                .ok_or_else(|| Error::Variables("invalid variable encoding".into()))?,
        );
        remaining = &after_start[end + 2..];
    }

    if remaining.contains("}}") {
        return Err(Error::Variables("unmatched closing placeholder".into()));
    }
    output.push_str(remaining);
    Ok(output)
}

fn validate_variable_name(name: &str) -> Result<(), Error> {
    if is_valid_variable_name(name) {
        Ok(())
    } else {
        Err(Error::Variables("invalid variable name".into()))
    }
}

fn is_valid_variable_name(name: &str) -> bool {
    let mut characters = name.chars();
    matches!(characters.next(), Some('_' | 'a'..='z' | 'A'..='Z'))
        && characters.all(|character| character == '_' || character.is_ascii_alphanumeric())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interpolates_known_variables() {
        let variables = BTreeMap::from([
            ("host".into(), "example.test".into()),
            ("id".into(), "42".into()),
        ]);
        assert_eq!(
            interpolate("https://{{host}}/users/{{id}}", &variables).unwrap(),
            "https://example.test/users/42"
        );
    }

    #[test]
    fn rejects_missing_variables() {
        let error = interpolate("{{secret}}", &BTreeMap::new()).unwrap_err();
        assert_eq!(error.to_string(), "variable error: missing variable");
    }

    #[test]
    fn rejects_invalid_variable_names() {
        assert!(!is_valid_variable_name("bad-name"));
        assert!(!is_valid_variable_name("1name"));
        assert!(is_valid_variable_name("baseUrl_2"));
    }
}
