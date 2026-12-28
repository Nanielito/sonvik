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

pub struct RunOptions {
    pub request: PathBuf,
    pub environment: Option<PathBuf>,
    pub variables: BTreeMap<String, String>,
}

impl fmt::Debug for RunOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RunOptions")
            .field("request", &self.request)
            .field("environment", &self.environment)
            .finish_non_exhaustive()
    }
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
/// A status mismatch returns [`Ok`] with [`RunOutcome::AssertionFailed`].
///
/// # Errors
///
/// Returns [`Error::Configuration`] for unreadable or invalid documents and
/// invalid HTTP settings, [`Error::Variables`] for invalid or unresolved
/// substitutions, and [`Error::Transport`] for client or network failures,
/// including timeouts and rejected redirects.
pub fn run(options: RunOptions) -> Result<RunOutcome, Error> {
    let mut document = document::load_request(&options.request)?;
    let variables = variables::collect(options.environment.as_deref(), options.variables)?;
    variables::resolve_request(&mut document.request, &variables)?;
    http::execute(document)
}
