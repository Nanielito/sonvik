use sonvik::RunOptions;
use std::{
    collections::BTreeMap,
    ffi::{OsStr, OsString},
    path::PathBuf,
};

const USAGE: &str =
    "Usage: sonvik run <request.yaml> [--env <environment.yaml>] [--var <name=value>]...";

pub(super) fn parse(mut arguments: impl Iterator<Item = OsString>) -> Result<RunOptions, String> {
    if arguments.next().as_deref() != Some(OsStr::new("run")) {
        return Err(USAGE.into());
    }

    let request = arguments.next().ok_or(USAGE)?;
    let mut environment = None;
    let mut variables = BTreeMap::new();

    while let Some(argument) = arguments.next() {
        match argument.to_str().ok_or("invalid argument encoding")? {
            "--env" => {
                if environment.is_some() {
                    return Err("--env may only be provided once".into());
                }
                environment = Some(PathBuf::from(
                    arguments.next().ok_or("--env requires a path")?,
                ));
            }
            "--var" => {
                let assignment = arguments.next().ok_or("--var requires name=value")?;
                let (name, value) = assignment
                    .to_str()
                    .ok_or("invalid --var encoding")?
                    .split_once('=')
                    .ok_or("--var requires name=value")?;
                variables.insert(name.to_owned(), value.to_owned());
            }
            _ => return Err(format!("unknown argument\n{USAGE}")),
        }
    }

    Ok(RunOptions {
        request: PathBuf::from(request),
        environment,
        variables,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_override_wins_and_preserves_equals_in_values() {
        let args = [
            "run",
            "request.yaml",
            "--var",
            "key=old",
            "--var",
            "key=a=b",
        ];
        let options = parse(args.into_iter().map(OsString::from)).unwrap();
        assert_eq!(options.variables["key"], "a=b");
    }

    #[test]
    fn rejects_duplicate_environment_files() {
        let args = ["run", "request.yaml", "--env", "one", "--env", "two"];
        assert_eq!(
            parse(args.into_iter().map(OsString::from)).unwrap_err(),
            "--env may only be provided once"
        );
    }
}
