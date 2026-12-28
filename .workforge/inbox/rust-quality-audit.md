# Sonvik Rust quality audit

## Harden Rust input handling, diagnostics and offline tests

Milestone: M3
Priority: high
Labels: bug, maintenance

Technical reference: docs/es/02-especificacion-de-requisitos.md
Technical reference: docs/en/02-software-requirements-specification.md
Technical reference: docs/adr/ADR-001-mvp-architecture-en.md

Audit baseline `21ba898` on macOS. The 14 offline tests passed. Additional CLI checks with synthetic inputs reproduced exit 101 and value disclosure on non-Unicode input, echoed invalid input in diagnostics and a document exceeding 1 MiB reaching URL validation through a pipe. Code review also found blocking accepts before socket read deadlines. No test hang was observed.

Preserve RF-004, RF-010–013, RF-040–042 and RNF-001, RNF-002, RNF-004 and RNF-005. Keep the single crate, library/CLI split, YAML v1 and exit codes. No release changes or dependency on #20. Use synthetic data only.

- [id: os-inputs] Handle OS arguments and environment fallibly in src/main.rs and src/variables.rs. Preserve native paths and variable precedence. Ignore unrelated non-Unicode values. Invalid text arguments or selected non-Unicode values must fail before traffic with exit 2 and no panic, disclosure or silent fallback. Cover overrides and invalid bytes in Unix subprocess tests.
- [id: diagnostics] Keep error categories useful without echoing raw unknown arguments, invalid placeholders, methods or header names. Test synthetic markers on stdout and stderr and ensure local failures send no traffic. Review RunOptions debug output for exposed overrides.
- [id: bounded-yaml] Bound actual reads for both document types in src/document.rs to 1 MiB plus one detection byte. Verify exact-limit acceptance and oversized rejection independently of metadata, including an unknown-length reader. Distinguish I/O errors from invalid UTF-8.
- [id: test-deadlines] Bound server waits in tests/cli.rs and src/http.rs, including accept before join. Demonstrate that a client exiting before connecting fails the fixture promptly. Preserve offline loopback tests and avoid sleep-based synchronization.
- [id: api-contract] Document errors from sonvik::run in Rustdoc, distinguishing assertion failures from configuration, variable and transport errors. Keep presentation in the CLI and synchronize affected Spanish and English contract docs.
- [id: verification] Add focused regression tests for the findings and run cargo fmt --check, cargo clippy --all-targets -- -D warnings, cargo test --all-targets, git diff --check and the strict MkDocs build. Record local results separately from CI.
