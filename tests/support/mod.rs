mod socket;
pub(super) use socket::accept;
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

pub(super) fn read_request(stream: &mut TcpStream) -> String {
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

pub(super) fn run_request(expected_status: u16, redirects: usize) -> Output {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let mut stream = accept(&listener, Duration::from_secs(5)).unwrap();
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

pub(super) fn run_documents(request_document: &str, environment_document: &str) -> Output {
    run_cli(request_document, Some(environment_document), &[])
}

pub(super) fn run_cli(
    request_document: &str,
    environment_document: Option<&str>,
    args: &[&str],
) -> Output {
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

pub(super) fn serve_once(
    listener: TcpListener,
    response: &'static [u8],
) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut stream = accept(&listener, Duration::from_secs(5)).unwrap();
        let request = read_request(&mut stream);
        stream.write_all(response).unwrap();
        request
    })
}

pub(super) const OK: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
