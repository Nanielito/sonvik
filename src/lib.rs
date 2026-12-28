mod document;
mod http;
mod variables;

use std::{collections::BTreeMap, fmt, path::PathBuf, time::Duration};

#[derive(Debug)]
pub enum Error {
    Configuration(String),
    Variables(String),
    Transport(String),
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Configuration(message) => write!(formatter, "configuration error: {message}"),
            Self::Variables(message) => write!(formatter, "variable error: {message}"),
            Self::Transport(message) => write!(formatter, "transport error: {message}"),
        }
    }
}

impl std::error::Error for Error {}

#[derive(Debug)]
pub struct RunOptions {
    pub request: PathBuf,
    pub environment: Option<PathBuf>,
    pub variables: BTreeMap<String, String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum RunOutcome {
    Passed {
        status: u16,
        duration: Duration,
    },
    AssertionFailed {
        expected: u16,
        actual: u16,
        duration: Duration,
    },
}

/// Validates both YAML documents before sending a request. The optional
/// top-level request name must be a non-empty string.
pub fn run(options: RunOptions) -> Result<RunOutcome, Error> {
    let mut document = document::load_request(&options.request)?;
    let variables = variables::collect(options.environment.as_deref(), options.variables)?;
    variables::resolve_request(&mut document.request, &variables)?;
    http::execute(document)
}
