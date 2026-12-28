# DOC-06 — Roadmap, quality, and governance

| Field | Value |
| --- | --- |
| Status | Approved |
| Version | 0.1.0 |
| Product target | MVP 0.1.0 |
| Last updated | 2026-12-28 |

## 1. Strategy

Deliver executable verticals. The roadmap expresses order and gates, not dates or promises for future versions.

## 2. Milestones

### M0 — Documentation baseline

- Approve or revise DOC-01 through DOC-06 and ADR-001.
- Close pending decisions for the minimal schema.

**Gate:** no open contradictions about scope, CLI, format, or exit codes.

### M1 — First vertical

- Rust package with library + binary.
- Load/validation, variables, HTTP, status assertion, and exit codes.
- E2E test with a local server.

**Gate:** CU-001, CU-002, and CU-004 pass offline.

### M2 — Portability and release 0.1.0

- CI on macOS, Linux, and Windows.
- CU-003/CU-005, usage documentation, and examples.
- Portable archives and SHA-256 checksums for Linux x86_64, macOS Apple Silicon, and Windows x86_64.

**Gate:** every MVP Must has evidence, native release jobs produce the three required archives and checksums, and fixtures/output contain no secrets.

### M3 - Stabilization

Close MVP gaps. Require offline tests for redirects and zero retries (#40), YAML validation before sending (#41), and CLI behavior, transport and secret protection (#42). To close #20, verify OIDC and record token revocation and secret deletion.

The Rust audit (#47) adds regression coverage for non-Unicode inputs, diagnostics that expose data and the 1 MiB read limit. It also requires bounded waits in test servers and documentation of library errors.

### M4 - Response Assertions

Pending approval. A response with the expected status can contain incorrect data. Before implementation, approve an ADR extending ADR-001 and synchronize DOC-01 through DOC-05 and examples in both languages.

- **Functionality.** Keep status mandatory. After checking it, evaluate headers in order, then JSON. Match header names case-insensitively and require at least one exact value match. Use JSON Pointer for objects and arrays with existence, type and equality checks without coercion. A null value exists.
- **Results.** Return 0 when all checks pass, 1 on the first mismatch (including invalid JSON) and 2 on invalid configuration, read errors or size overflow. Validate before sending. Report only the failed check category and index.
- **Quality.** Preserve existing v1 files and results. Read the body only for pending JSON checks, enforcing a proposed 1 MiB limit while reading. Test boundaries and secret protection on both output streams offline.
- **Architecture.** Extend validation in `document.rs` and evaluate in the library with `serde_json`. The public result currently represents only status mismatches. Review `RunOutcome` and schema compatibility before finalizing syntax. Keep presentation and exit codes in the CLI.

### Later candidates

Validate each need through real usage before approval. No dates or versions are assigned.

- **M5 - Collections** would run existing requests sequentially with an aggregate result.
- **M6 - Reporting** would export collection results for CI as JSON or JUnit.
- **M7 - Flows** would reuse captured data across collection steps after defining scope and protection.
- **M8 - Developer Experience** would prioritize initialization, local validation and cURL import based on adoption difficulties.

## 3. Definition of done

A capability is done when it:

- implements its primary flow and relevant errors;
- has the minimum test proportional to risk;
- does not leak secrets;
- works offline when no external API is required;
- updates affected requirements, cases, data, and ADRs;
- documents visible limits.

## 4. Test strategy

- Unit tests for validation, precedence, and placeholders.
- Integration tests for methods, bodies, status, redirects, and timeout.
- One CLI E2E test against an ephemeral local server.
- Security cases for redaction and no sending after local errors.
- Smoke builds per operating system.
- A distribution plan that validates the release tag, target matrix, archives, and checksums before publication.

No percentage coverage target is set; evidence is required for branches with distinct behavior.

### Rust quality checks (#50)

Before opening a PR, run the CI checks from the repository root. The Rustdoc command uses POSIX shell syntax. CI runs it on Linux.

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo clippy --lib --bins -- -D clippy::unwrap_used -D clippy::expect_used -D clippy::panic
cargo test --all-targets
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
```

Check that HTTP transport leaves assertion decisions to the library’s evaluation step and that the library stays independent of the terminal. Cover each new behavior branch with an offline test. Propagate production errors without exposing sensitive data. Tests may use `unwrap` to fail on setup errors.

For a readability review, also run `cargo clippy --all-targets -- -W clippy::pedantic`. Assess each suggestion and avoid printing captured output when a test fails.

## 5. Risks

| ID | Risk | Impact | Treatment |
| --- | --- | ---: | --- |
| RSK-001 | Rust slows the first vertical | Medium | Review after M1; change only with evidence |
| RSK-002 | YAML is ambiguous or hard to evolve | High | Strict schema, version, and invalid examples |
| RSK-003 | Secret leakage | High | Environment, minimal output, and redaction tests |
| RSK-004 | Scope grows into a Postman clone | High | DOC-01 and gates as filters |
| RSK-005 | HTTP behavior differs across platforms | Medium | Integration tests and native CI |
| RSK-006 | Abstractions for future consumers | Medium | Extract only after a second implementation |

## 6. Resolved decisions

| ID | Decision | Resolution |
| --- | --- | --- |
| OQ-006 | Minimum OS/architecture matrix | Linux x86_64, macOS Apple Silicon, and Windows x86_64 for MVP releases |

## 7. Versioning

- Product and documentation use independent SemVer.
- `0.x` permits documented breaking changes.
- Every canonical file declares a schema version.
- `CHANGELOG.md` is created with the first product change, not before.

## 8. ADRs

Path: `docs/adr/ADR-NNN-title.md`. States: Proposed, Accepted, Rejected, Superseded, Retired.

An ADR includes context, options, decision, consequences, validation, and review conditions. An accepted decision is not substantially rewritten; a new record supersedes it.

## 9. Documentation governance

1. Spanish is canonical; English is synchronized in the same change.
2. Every modification updates the affected document's date, version, and history.
3. Retired IDs are never reused.
4. A normative change reviews traceability and impact.
5. An approved baseline is tagged with its corresponding product.
6. IDs and normative meaning must match between languages.

## 10. Document history

| Version | Date | Change |
| --- | --- | --- |
| 0.1.0 | 2026-10-16 | Initial roadmap and governance |
