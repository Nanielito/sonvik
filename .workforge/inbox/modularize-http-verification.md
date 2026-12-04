# Sonvik HTTP verification modules

## Split the HTTP verification library into internal modules

Source: product_requirements
Priority: medium
Milestone: post-v0.1.0
Labels: maintenance

Keep `run` readable as the entry point for the existing HTTP verification flow. Extract the three responsibilities that already have clear boundaries: YAML loading and validation, variable resolution, and HTTP execution with status evaluation. Follow ADR-001 and preserve the public API and observable behavior.

- [id: document-module] Keep `run`, `RunOptions`, `RunOutcome`, and `Error` in `src/lib.rs`. Move YAML types, loading, and document validation into an internal `document` module.
- [id: variables-module] Move variable precedence and interpolation into an internal `variables` module and move the existing interpolation unit tests with it. Preserve interpolation locations, error precedence, and secret redaction.
- [id: http-module] Move request construction, redirect and timeout handling, HTTP execution, and exact status evaluation into an internal `http` module. Preserve validation before sending traffic and CLI output and exit codes. Keep one Cargo package and the existing dependencies.
- [id: architecture-docs] Update source layout references in the bilingual architecture documentation and `AGENTS.md` where applicable.
- [id: local-checks] Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all-targets`, `git diff --check`, and `python -m mkdocs build --strict`.
