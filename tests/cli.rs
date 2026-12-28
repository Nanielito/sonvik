mod support;
use std::{
    fs,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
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

fn read_request(stream: &mut TcpStream) -> String {
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    let mut request = Vec::new();
    let mut chunk = [0; 1024];
    loop {
        let size = stream.read(&mut chunk).unwrap();
        assert_ne!(size, 0, "client closed before sending the complete request");
        request.extend_from_slice(&chunk[..size]);
        let Some(headers_end) = request.windows(4).position(|bytes| bytes == b"\r\n\r\n") else {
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
    String::from_utf8(request).unwrap()
}

fn run_request(expected_status: u16, redirects: usize) -> Output {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let mut stream = support::accept(&listener, Duration::from_secs(5)).unwrap();
        for hop in 0..=redirects {
            let request = read_request(&mut stream);
            let path = if hop == 0 {
                "/users".to_owned()
            } else {
                format!("/users/{hop}")
            };
            assert!(request.starts_with(&format!("POST {path} HTTP/1.1")));
            if hop < redirects {
                write!(stream, "HTTP/1.1 307 Temporary Redirect\r\nLocation: /users/{}\r\nContent-Length: 0\r\n\r\n", hop + 1).unwrap();
                if hop == 5 {
                    assert_eq!(stream.read(&mut [0]).unwrap(), 0);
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
    run_cli(request_document, Some(environment_document), &[])
}

fn run_cli(request_document: &str, environment_document: Option<&str>, args: &[&str]) -> Output {
    let unique = NEXT_TEMP_DIRECTORY.fetch_add(1, Ordering::Relaxed);
    let directory = std::env::temp_dir().join(format!("sonvik-{}-{unique}", std::process::id()));
    fs::create_dir(&directory).unwrap();
    let request = directory.join("request.yaml");
    let environment = directory.join("environment.yaml");
    fs::write(&request, request_document).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_sonvik"));
    command
        .arg("run")
        .arg(request)
        .env("SONVIK_TEST_TOKEN", "env-canary")
        .env("SONVIK_TEST_USER", "overridden")
        .env_remove("SONVIK_TEST_MISSING")
        .env_remove("SONVIK_TEST_FILE")
        .env_remove("baseUrl")
        .env_remove("name");
    if let Some(document) = environment_document {
        fs::write(&environment, document).unwrap();
        command.arg("--env").arg(environment);
    }
    let output = command.args(args).output().unwrap();
    for bytes in [&output.stdout, &output.stderr] {
        let text = String::from_utf8_lossy(bytes);
        for secret in ["env-canary", "header-canary", "body-canary"] {
            assert!(!text.contains(secret), "sensitive value in CLI output");
        }
    }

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

fn serve_once(listener: TcpListener, response: &'static [u8]) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut stream = support::accept(&listener, Duration::from_secs(5)).unwrap();
        let request = read_request(&mut stream);
        stream.write_all(response).unwrap();
        request
    })
}

const OK: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";

#[test]
fn sends_methods_and_headers_without_environment_file() {
    for method in ["GET", "PUT", "PATCH", "DELETE", "HEAD", "OPTIONS"] {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = serve_once(listener, OK);
        let output = run_cli(
            &format!(
                "version: 1\nrequest:\n  method: {method}\n  url: http://{address}/check\n  headers: {{X-Test: header-canary}}\nexpect: {{status: 200}}"
            ),
            None,
            &[],
        );
        assert!(output.status.success(), "{method}");
        let request = server.join().unwrap();
        assert!(request.starts_with(&format!("{method} /check HTTP/1.1\r\n")));
        assert!(
            request
                .lines()
                .any(|line| line.eq_ignore_ascii_case("x-test: header-canary"))
        );
    }
}

fn sensitive_request(listener: &TcpListener) -> String {
    r#"version: 1
request:
  method: POST
  url: http://ADDRESS/users
  headers:
    Authorization: "Bearer {{SONVIK_TEST_TOKEN}}"
    X-Test: header-canary
  body:
    json:
      users:
        - name: body-canary
expect: {status: 200}
"#
    .replace("ADDRESS", &listener.local_addr().unwrap().to_string())
}

#[test]
fn resolves_variables_in_priority_order_and_redacts_both_outcomes() {
    let environment = "version: 1\nvariables: {SONVIK_TEST_TOKEN: ignored, SONVIK_TEST_USER: ignored, SONVIK_TEST_FILE: file}";
    for (status, code) in [(200, 0), (201, 1)] {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let document = sensitive_request(&listener)
            .replace(
                "body-canary",
                "'{{SONVIK_TEST_FILE}}/{{SONVIK_TEST_USER}}/body-canary'",
            )
            .replace("status: 200", &format!("status: {status}"));
        let server = serve_once(listener, OK);
        let output = run_cli(
            &document,
            Some(environment),
            &["--var", "SONVIK_TEST_USER=cli"],
        );
        assert_eq!(output.status.code(), Some(code));
        let request = server.join().unwrap();
        assert!(
            request
                .lines()
                .any(|line| line.eq_ignore_ascii_case("authorization: Bearer env-canary"))
        );
        let (_, body) = request.split_once("\r\n\r\n").unwrap();
        let json: serde_json::Value = serde_json::from_str(body).unwrap();
        assert_eq!(json["users"][0]["name"], "file/cli/body-canary");
    }
}

#[test]
fn invalid_placeholders_stop_before_connecting() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    for (placeholder, message) in [
        ("{{SONVIK_TEST_MISSING}}", "missing variable"),
        ("{{bad-name}}", "invalid variable name"),
        ("{{open", "unclosed placeholder"),
        ("close}}", "unmatched closing placeholder"),
    ] {
        let document = sensitive_request(&listener)
            .replace("body-canary", &format!("'body-canary {placeholder}'"));
        let output = run_cli(&document, None, &[]);
        assert_eq!(output.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&output.stderr).contains(message));
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
    }
}

#[test]
fn reports_timeout_and_transport_failure_without_sensitive_values() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let document =
        sensitive_request(&listener).replace("method: POST", "method: POST\n  timeout_ms: 200");
    let server = thread::spawn(move || {
        let mut stream = support::accept(&listener, Duration::from_secs(5)).unwrap();
        read_request(&mut stream);
        // Wait for the client to disconnect, bounded by the two-second read timeout.
        let _ = stream.read(&mut [0]);
    });
    let output = run_cli(&document, None, &[]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("request timed out"));
    server.join().unwrap();

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let document = sensitive_request(&listener);
    let server = serve_once(listener, b"invalid HTTP response\r\n\r\n");
    let output = run_cli(&document, None, &[]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("request failed"));
    server.join().unwrap();
}

#[test]
fn server_times_out_when_client_exits_before_connecting() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let document = sensitive_request(&listener).replace("POST", "invalid");
    let output = run_cli(&document, None, &[]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        support::accept(&listener, Duration::from_millis(25))
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::TimedOut
    );
}

#[test]
fn rejects_invalid_inputs_without_printing_them_or_connecting() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let request = sensitive_request(&listener);
    for (document, args, expected) in [
        (
            request.clone(),
            &["--unknown=env-canary"][..],
            "unknown argument",
        ),
        (
            request.replace("POST", "env-canary"),
            &[][..],
            "unsupported HTTP method",
        ),
        (
            request.replace("X-Test", "bad header-canary"),
            &[][..],
            "invalid header name",
        ),
        (
            request.replace("body-canary", "'{{body-canary}}'"),
            &[][..],
            "invalid variable name",
        ),
        (
            request.replace("body-canary", "'{{SONVIK_TEST_MISSING}}'"),
            &[][..],
            "missing variable",
        ),
    ] {
        let output = run_cli(&document, None, args);
        assert_eq!(output.status.code(), Some(2));
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains(expected));
        assert!(!stderr.contains("SONVIK_TEST_MISSING"));
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
    }
}

#[test]
fn debug_omits_variable_overrides() {
    let options = sonvik::RunOptions {
        request: "request.yaml".into(),
        environment: None,
        variables: [("TOKEN".into(), "env-canary".into())].into(),
    };
    assert!(!format!("{options:?}").contains("env-canary"));
}

#[cfg(unix)]
#[test]
fn non_unicode_inputs_respect_precedence_and_native_paths() {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let directory = std::env::temp_dir().join(format!("sonvik-native-{}", std::process::id()));
    fs::create_dir(&directory).unwrap();
    // macOS filesystems reject non-UTF-8 names even when argv preserves the bytes.
    let native_path = directory.join(OsStr::from_bytes(b"missing-\xff.yaml"));
    let missing = Command::new(env!("CARGO_BIN_EXE_sonvik"))
        .arg("run")
        .arg(&native_path)
        .output()
        .unwrap();
    assert_eq!(missing.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&missing.stderr).contains("cannot read"));

    let request = directory.join("request.yaml");
    let environment = directory.join("environment.yaml");
    fs::write(&request, sensitive_request(&listener)).unwrap();
    fs::write(
        &environment,
        "version: 1\nvariables: {SONVIK_TEST_TOKEN: fallback}",
    )
    .unwrap();
    let invalid = OsStr::from_bytes(b"env-canary\xff");
    let run = |value: &OsStr, args: &[&OsStr]| {
        let output = Command::new(env!("CARGO_BIN_EXE_sonvik"))
            .arg("run")
            .arg(&request)
            .arg("--env")
            .arg(&environment)
            .args(args)
            .env("SONVIK_TEST_TOKEN", value)
            .env("UNRELATED", invalid)
            .output()
            .unwrap();
        for bytes in [&output.stdout, &output.stderr] {
            assert!(!String::from_utf8_lossy(bytes).contains("env-canary"));
        }
        output
    };
    listener.set_nonblocking(true).unwrap();
    for output in [
        run(invalid, &[]),
        run(
            OsStr::new("valid"),
            &[OsStr::new("--var"), OsStr::from_bytes(b"X=env-canary\xff")],
        ),
        run(OsStr::new("valid"), &[invalid]),
    ] {
        assert_eq!(output.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&output.stderr).contains("encoding"));
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
    }
    let server = serve_once(listener, OK);
    assert!(
        run(
            invalid,
            &[
                OsStr::new("--var"),
                OsStr::new("SONVIK_TEST_TOKEN=override")
            ]
        )
        .status
        .success()
    );
    assert!(server.join().unwrap().contains("Bearer override"));
    fs::remove_dir_all(directory).unwrap();
}
