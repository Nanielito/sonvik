#[cfg(test)]
#[path = "../tests/support/mod.rs"]
mod support;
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
            .map_err(|_| Error::Configuration("invalid header name".into()))?;
        let header_value = HeaderValue::from_str(&value)
            .map_err(|_| Error::Configuration("invalid header value".into()))?;
        headers.insert(header_name, header_value);
    }

    let client = client_builder()
        .timeout(Duration::from_millis(document.request.timeout_ms))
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

fn client_builder() -> reqwest::blocking::ClientBuilder {
    Client::builder()
        .retry(reqwest::retry::never())
        .redirect(redirect::Policy::custom(|attempt| {
            if is_downgrade(attempt.previous(), attempt.url()) {
                attempt.error("HTTPS to HTTP redirect rejected")
            } else {
                redirect::Policy::limited(5).redirect(attempt)
            }
        }))
}

fn is_downgrade(previous: &[Url], next: &Url) -> bool {
    previous.last().is_some_and(|url| url.scheme() == "https") && next.scheme() == "http"
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Read, Write},
        net::TcpListener,
        thread,
    };

    #[test]
    fn rejects_downgrade_after_upgrade() {
        let http = Url::parse("http://localhost/").unwrap();
        let https = Url::parse("https://localhost/").unwrap();
        assert!(!is_downgrade(std::slice::from_ref(&http), &https));
        assert!(!is_downgrade(std::slice::from_ref(&https), &https));
        assert!(is_downgrade(&[http.clone(), https], &http));
    }

    #[test]
    fn refused_stream_is_not_retried() {
        assert_eq!(count_requests(client_builder()), 1);
        assert!(count_requests(Client::builder()) > 1);
    }

    fn count_requests(builder: reqwest::blocking::ClientBuilder) -> usize {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let mut stream = super::support::accept(&listener, Duration::from_secs(5)).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            stream.read_exact(&mut [0; 24]).unwrap(); // HTTP/2 connection preface
            stream.write_all(&[0, 0, 0, 4, 0, 0, 0, 0, 0]).unwrap(); // SETTINGS
            let mut count = 0;
            let mut frame = [0; 9];
            while stream.read(&mut frame[..1]).unwrap() != 0 {
                stream.read_exact(&mut frame[1..]).unwrap();
                let len = u32::from_be_bytes([0, frame[0], frame[1], frame[2]]);
                stream.read_exact(&mut vec![0; len as usize]).unwrap();
                if frame[3] == 1 {
                    // HEADERS
                    count += 1;
                    // Reply with RST_STREAM (REFUSED_STREAM) on the same stream.
                    frame[..5].copy_from_slice(&[0, 0, 4, 3, 0]);
                    stream.write_all(&frame).unwrap();
                    stream.write_all(&7u32.to_be_bytes()).unwrap();
                }
            }
            count
        });
        let client = builder
            .no_proxy()
            .http2_prior_knowledge()
            .timeout(Duration::from_secs(2))
            .build()
            .unwrap();
        let error = client.get(format!("http://{address}/")).send().unwrap_err();
        assert!(!error.is_timeout());
        drop(client);
        server.join().unwrap()
    }
}
