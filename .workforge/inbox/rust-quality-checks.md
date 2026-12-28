# Rust maintainability checks

## Refactor Rust verification boundaries and enforce quality checks in CI

Milestone: M3
Labels: ci, maintenance

Technical reference: docs/es/04-arquitectura-de-software.md
Technical reference: docs/en/04-software-architecture.md
Technical reference: .github/workflows/ci.yml
Technical reference: docs/es/06-roadmap-y-gobernanza.md
Technical reference: docs/en/06-roadmap-and-governance.md

Follow up #47 on main at a26f3db. The existing checks pass, but a pedantic Clippy review reported four test warnings. Prevent regressions with focused checks while preserving the CLI contract, offline tests, supported platforms and release workflow.

- [id: modular-core] Separate HTTP request preparation and transport from pure status evaluation. Keep the public API, validation order, redaction and HTTP policies intact. Cover both status outcomes without networking.
- [id: cli-boundary] Isolate native argument parsing from process I/O and presentation. Exercise the parser directly and preserve native paths, overrides and exit codes.
- [id: test-support] Move reusable CLI and server fixtures out of the scenario file. Preserve bounded waits and all offline regressions. Update both DOC-04 module maps and follow ADR-001 with one crate and direct functions.
- [id: test-readability] Resolve the four pedantic warnings in tests/cli.rs without printing captured output on failure. Check all targets with Clippy pedantic.
- [id: production-errors] Check the library and binary in CI for Clippy unwrap_used, expect_used and panic violations. Keep test assertions usable and preserve the all-target warnings gate.
- [id: rustdoc] Build the public API documentation in CI with warnings denied and dependencies excluded.
- [id: contributor-guidance] Document reproducible local checks and review expectations in both DOC-06 editions. Keep checks proportionate and avoid new runtime dependencies.
- [id: local-verification] Verify formatting, lint checks, offline tests, Rustdoc, workflow syntax, strict MkDocs and whitespace locally. Report hosted CI separately.
