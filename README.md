# Sonvik

A local-first, Git-native tool for executing and verifying APIs from versionable files.

## MVP

Try Sonvik against a local server with the demo in
[English](docs/en/README.md#local-demo) or [Spanish](docs/es/README.md#demo-local).

The guides also show how to start the local server for the POST example:

```bash
cargo run -- run examples/request.yaml --env examples/environment.yaml
```

```yaml
version: 1
request:
  method: GET
  url: "{{baseUrl}}/health"
expect:
  status: 200
```

Sonvik exits with `0` when the assertion passes, `1` when it fails, and `2` for invalid configuration or execution errors. Secrets belong in process environment variables, never `--var` or versioned files.

Request and environment files must be UTF-8 and at most 1 MiB each. File paths use the native OS format. Text arguments and variable values selected for substitution must be valid Unicode. Invalid values stop the request before it is sent, without falling back to a lower-priority source.

Requires Rust 1.89 or newer.

## Installation

Install from crates.io when Rust is available:

```bash
cargo install sonvik --locked
```

Ready-to-run archives and their SHA-256 checksums are also available on the
[latest GitHub Release](https://github.com/Nanielito/sonvik/releases/latest) for
Linux x86_64, macOS Apple Silicon, and Windows x86_64.

## Project documentation

- [Documentation](https://nanielito.github.io/sonvik/)
- Project brief: [English](docs/en/project-brief.md) · [Español](docs/es/project-brief.md)
- ADR-001: [English](docs/adr/ADR-001-mvp-architecture-en.md) · [Español](docs/adr/ADR-001-mvp-architecture.md)

## License

Copyright 2026 Daniel Ramirez.

Licensed under either [Apache License 2.0](LICENSE-APACHE) or the [MIT License](LICENSE-MIT), at your option.
