# M3 retrospective follow-ups

## Verify portable archives before release publication

Technical reference: docs/es/06-roadmap-y-gobernanza.md#4-estrategia-de-pruebas
Technical reference: .github/workflows/release.yml

Follow-up to #53. The three v0.1.1 archives were verified after publication. Establish whether the pinned distribution tooling rejects incomplete or corrupt artifacts before upload.

- [id: preflight] Exercise the pre-publication path offline with the Linux x86_64, macOS ARM64 and Windows x86_64 archives and their SHA-256 files. Reuse existing checks where sufficient.
- [id: negative-cases] Demonstrate that missing archives, missing checksums and mismatched bytes each stop publication before any upload to a release. Add a guard if needed for both tags and recovery dispatch.
- [id: evidence] Record positive and negative results without publishing a release. Synchronize both release guides.

## Verify HTTPS downgrade rejection through the HTTP client

Technical reference: docs/es/02-especificacion-de-requisitos.md#2-requisitos-funcionales
Technical reference: src/http.rs

Follow-up to #40 and RF-032. The current downgrade test exercises the scheme predicate alone.

- [id: redirect] Use an offline loopback TLS fixture and the production redirect policy to verify an HTTPS to HTTP redirect returns a redacted transport error and the destination receives no connection.
- [id: control] Verify an allowed HTTPS redirect succeeds with the same fixture. Keep certificate trust local to tests and preserve production validation.

## Align variable precedence evidence with RF-012

Technical reference: docs/es/02-especificacion-de-requisitos.md#2-requisitos-funcionales
Technical reference: tests/cli.rs

Follow-up to #42 and #47. CLI tests cover precedence and invalid selected values. DOC-02 specifies unit verification.

- [id: precedence] Cover override, process and file precedence at unit level without mutating shared process state. Retain subprocess regressions for native inputs.
- [id: encoding] Check that an invalid selected value cannot fall back and that a valid override wins over an invalid lower-priority value.
