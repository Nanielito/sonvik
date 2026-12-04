# Sonvik MVP HTTP verification

This requirement turns the approved MVP baseline (DOC-01 through DOC-06 and ADR-001) into independently trackable delivery items. The MVP verifies one declarative HTTP request; API exploration, flows, captures, body assertions, importers, GUI, and MCP remain out of scope.

## Implement the versioned HTTP request engine

Source: product_requirements
Priority: high
Milestone: v0.1.0
Labels: feature

Implement the reusable library path that loads a strict versioned request, resolves configuration, sends one HTTP request, and evaluates its expected status without cloud dependencies.

- [id: cargo-package] Create one Cargo package with a reusable library independent from CLI presentation
- [id: strict-yaml] Load request and environment YAML documents with `version: 1`, reject unknown fields, and enforce the 1 MiB file limit
- [id: http-methods] Support GET, POST, PUT, PATCH, DELETE, HEAD, and OPTIONS with headers and optional `body.json`
- [id: interpolate-request] Resolve placeholders in URL, header values, and JSON string values using `--var` overrides, process environment, then environment file precedence
- [id: validate-before-send] Reject invalid methods, URLs, statuses, timeouts, variable names, and unresolved placeholders before sending traffic
- [id: timeout-limits] Apply a 30 second default timeout with a 5 minute maximum
- [id: redirect-policy] Follow at most five redirects and reject HTTPS-to-HTTP downgrade redirects
- [id: typed-outcomes] Return typed passed, assertion-failed, configuration, variable, and transport outcomes without exposing resolved sensitive values

## Expose the MVP through the Sonvik CLI

Source: product_requirements
Priority: high
Milestone: v0.1.0
Labels: feature, docs

Provide the minimal human and CI interface for executing one request with deterministic output and exit codes.

- [id: run-command] Implement `sonvik run <request.yaml> [--env <environment.yaml>] [--var <name=value>]...`
- [id: exit-codes] Return exit code 0 when the status assertion passes, 1 when it fails, and 2 for usage, configuration, or execution errors
- [id: concise-output] Print concise PASS or FAIL output without response headers, bodies, or resolved variable values
- [id: request-examples] Add versionable request and environment examples using `body.json`
- [id: readme-usage] Document usage, exit codes, secret handling, Rust version, and the dual MIT or Apache-2.0 license in the root README

## Verify the MVP locally and across supported platforms

Source: product_requirements
Priority: high
Milestone: v0.1.0
Labels: ci, feature

Leave executable evidence that the request path and CLI contract work offline on every supported operating system.

- [id: interpolation-tests] Add unit tests for successful interpolation, missing variables, and invalid variable names
- [id: local-http-test] Add an offline end-to-end test with an ephemeral local HTTP server and a JSON request body
- [id: cli-exit-tests] Verify CLI exit codes 0, 1, and 2 through executable tests
- [id: local-checks] Pass `cargo fmt --check`, Clippy with warnings denied, and all local targets
- [id: ci-matrix] Add GitHub Actions jobs for formatting, Clippy, and tests on Linux, macOS, and Windows
- [id: verify-ci] Verify the GitHub Actions matrix succeeds on Linux, macOS, and Windows

