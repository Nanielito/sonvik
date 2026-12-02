use crate::{Error, RunOutcome, document::RequestDocument};
use reqwest::{
    Method, Url,
    blocking::Client,
    header::{HeaderMap, HeaderName, HeaderValue},
    redirect,
};
use std::{
    str::FromStr,
    time::{Duration, Instant},
};

pub(super) fn execute(document: RequestDocument) -> Result<RunOutcome, Error> {
    let url = Url::parse(&document.request.url)
        .map_err(|_| Error::Configuration("request.url is not a valid URL".into()))?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(Error::Configuration(
            "request.url must use HTTP or HTTPS".into(),
        ));
    }

    let method = Method::from_str(&document.request.method)
        .map_err(|_| Error::Configuration("invalid HTTP method".into()))?;
    let mut headers = HeaderMap::new();
    for (name, value) in document.request.headers {
        let header_name = HeaderName::from_bytes(name.as_bytes())
            .map_err(|_| Error::Configuration(format!("invalid header name {name}")))?;
        let header_value = HeaderValue::from_str(&value)
            .map_err(|_| Error::Configuration(format!("invalid value for header {name}")))?;
        headers.insert(header_name, header_value);
    }

    let policy = redirect::Policy::custom(|attempt| {
        if attempt.previous().len() >= 5 {
            attempt.error("too many redirects")
        } else if attempt.previous().last().is_some_and(|previous| {
            previous.scheme() == "https" && attempt.url().scheme() == "http"
        }) {
            attempt.error("HTTPS to HTTP redirect rejected")
        } else {
            attempt.follow()
        }
    });
    let client = Client::builder()
        .timeout(Duration::from_millis(document.request.timeout_ms))
        .redirect(policy)
        .build()
        .map_err(|_| Error::Transport("could not initialize HTTP client".into()))?;

    let mut request = client.request(method, url).headers(headers);
    if let Some(body) = document.request.body {
        request = request.json(&body.json);
    }

    let started = Instant::now();
    let response = request.send().map_err(|error| {
        let message = if error.is_timeout() {
            "request timed out"
        } else if error.is_redirect() {
            "redirect rejected"
        } else {
            "request failed"
        };
        Error::Transport(message.into())
    })?;
    let duration = started.elapsed();
    let actual = response.status().as_u16();
    let expected = document.expect.status;

    if actual == expected {
        Ok(RunOutcome::Passed {
            status: actual,
            duration,
        })
    } else {
        Ok(RunOutcome::AssertionFailed {
            expected,
            actual,
            duration,
        })
    }
}
