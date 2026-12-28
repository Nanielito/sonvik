use std::{
    fs,
    io::{Read, Write},
    net::TcpListener,
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
    thread,
    time::Duration,
};

static NEXT_TEMP_DIRECTORY: AtomicUsize = AtomicUsize::new(0);

#[test]
fn exits_zero_when_assertion_passes() {
    let output = run_request(201, 0);
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).starts_with("PASS 201"));
    assert!(output.stderr.is_empty());
}

#[test]
fn exits_one_when_assertion_fails() {
    let output = run_request(200, 0);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stdout).starts_with("FAIL expected 200, received 201"));
    assert!(output.stderr.is_empty());
}

#[test]
fn exits_two_for_invalid_request_before_loading_environment() {
    let output = Command::new(env!("CARGO_BIN_EXE_sonvik"))
        .args(["run", "missing-request.yaml", "--env", "missing-env.yaml"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .starts_with("error: configuration error: cannot read missing-request.yaml")
    );
}

#[test]
fn follows_five_redirects_and_rejects_the_sixth() {
    assert!(run_request(201, 5).status.success());
    let output = run_request(201, 6);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("redirect rejected"));
}

fn run_request(expected_status: u16, redirects: usize) -> Output {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        for hop in 0..=redirects {
            let mut request = Vec::new();
            let mut chunk = [0; 1024];
            loop {
                let size = stream.read(&mut chunk).unwrap();
                assert_ne!(size, 0, "client closed before sending the complete request");
                request.extend_from_slice(&chunk[..size]);
                let Some(headers_end) = request.windows(4).position(|bytes| bytes == b"\r\n\r\n")
                else {
                    continue;
                };
                let headers = String::from_utf8_lossy(&request[..headers_end]);
                let content_length = headers
                    .lines()
                    .find_map(|line| {
                        line.to_ascii_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|value| value.trim().parse::<usize>().ok())
                    })
                    .unwrap_or(0);
                if request.len() >= headers_end + 4 + content_length {
                    break;
                }
            }
            let request = String::from_utf8_lossy(&request);
            let path = if hop == 0 {
                "/users".to_owned()
            } else {
                format!("/users/{hop}")
            };
            assert!(request.starts_with(&format!("POST {path} HTTP/1.1")));
            if hop < redirects {
                write!(stream, "HTTP/1.1 307 Temporary Redirect\r\nLocation: /users/{}\r\nContent-Length: 0\r\n\r\n", hop + 1).unwrap();
                if hop == 5 {
                    assert_eq!(stream.read(&mut chunk).unwrap(), 0);
                    return;
                }
                continue;
            }
            assert!(request.contains("\"name\":\"Daniel\""));
            stream
                .write_all(
                    b"HTTP/1.1 201 Created\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                )
                .unwrap();
        }
    });

    let request_document = r#"version: 1
request:
  method: POST
  url: "{{baseUrl}}/users"
  body:
    json:
      name: "{{name}}"
expect:
  status: {expected_status}
"#
    .replace("{expected_status}", &expected_status.to_string());
    let output = run_documents(
        &request_document,
        &format!("version: 1\nvariables:\n  baseUrl: http://{address}\n  name: Daniel\n"),
    );
    server.join().unwrap();
    output
}

fn run_documents(request_document: &str, environment_document: &str) -> Output {
    let unique = NEXT_TEMP_DIRECTORY.fetch_add(1, Ordering::Relaxed);
    let directory = std::env::temp_dir().join(format!("sonvik-{}-{unique}", std::process::id()));
    fs::create_dir(&directory).unwrap();
    let request = directory.join("request.yaml");
    let environment = directory.join("environment.yaml");
    fs::write(&request, request_document).unwrap();
    fs::write(&environment, environment_document).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_sonvik"))
        .args([
            "run",
            request.to_str().unwrap(),
            "--env",
            environment.to_str().unwrap(),
        ])
        .output()
        .unwrap();

    fs::remove_dir_all(directory).unwrap();
    output
}

#[test]
fn rejects_invalid_yaml_before_connecting() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let address = listener.local_addr().unwrap();
    let request = format!(
        "version: 1\nrequest: {{method: GET, url: 'http://{address}', timeout_ms: 100}}\nexpect: {{status: 200}}\n"
    );
    let environment = "version: 1\nvariables: {}\n";
    let check = |req: &str, env: &str, expected: &str| {
        let output = run_documents(req, env);
        let error = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(2), "{error}");
        assert!(
            error.starts_with("error: configuration error:") && error.contains(expected),
            "{error}"
        );
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
    };
    for (from, to) in [
        ("version: 1", "version: 2"),
        ("version: 1", ""),
        ("version: 1", "version: 1\nunknown: true"),
    ] {
        check(&request.replace(from, to), environment, "request.yaml");
        check(&request, &environment.replace(from, to), "environment.yaml");
    }
    check(&request, "version: 1\nvariables: []", "environment.yaml");
    check(
        &request,
        "version: 1\nvariables: {key: []}",
        "environment.yaml",
    );
    for name in ["''", "null", "[]", "42", "false"] {
        check(
            &format!("{request}name: {name}"),
            environment,
            "request.yaml",
        );
    }
    for status in ["99", "600", "invalid"] {
        check(
            &request.replace("status: 200", &format!("status: {status}")),
            environment,
            "configuration error",
        );
    }
    for timeout in ["0", "300001", "invalid"] {
        check(
            &request.replace("timeout_ms: 100", &format!("timeout_ms: {timeout}")),
            environment,
            "configuration error",
        );
    }
    // A bad URL stops execution immediately after document validation.
    let valid = request.replace(&format!("http://{address}"), "invalid");
    for (status, timeout) in [(100, 1), (599, 300000)] {
        check(
            &valid
                .replace("status: 200", &format!("status: {status}"))
                .replace("timeout_ms: 100", &format!("timeout_ms: {timeout}")),
            environment,
            "request.url",
        );
    }
    let pad = |text: &str| format!("{text}#{}", "x".repeat(1024 * 1024 - text.len() - 1));
    check(
        &pad(&format!("{valid}name: Health check\n")),
        &pad(environment),
        "request.url",
    );
    check(&(pad(&request) + "x"), environment, "1 MiB");
    check(&request, &(pad(environment) + "x"), "1 MiB");
}
