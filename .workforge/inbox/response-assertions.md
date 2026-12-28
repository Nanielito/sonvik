# M4 - Response Assertions (pending approval)

## Approve the response assertion contract

Milestone: M4
Technical reference: docs/en/06-roadmap-and-governance.md#m4-response-assertions
Technical reference: docs/adr/ADR-001-mvp-architecture-en.md

- [id: scope] Document a case where the response has the expected status but contains incorrect data. Approve the scope, evaluation order and error classification.
- [id: compatibility] Record decisions on the YAML schema version, RunOutcome compatibility, the response body read limit and how to report errors without exposing sensitive values in an ADR.
- [id: traceability] Before implementation, synchronize the Spanish and English editions of DOC-01 through DOC-05, including requirement IDs, use cases, valid and invalid examples and test criteria.

## Verify response headers

Milestone: M4
Technical reference: docs/en/06-roadmap-and-governance.md#m4-response-assertions

Requires an approved response assertion contract.

- [id: validate-headers] Reject invalid header names with exit code 2 before sending the request.
- [id: match-headers] Test case-insensitive header names offline. Verify that repeated headers with at least one exact value match pass (0) and that missing headers or mismatched values fail (1).
- [id: preserve-status] Verify that the client checks the status first and can check headers alone without reading the response body.

## Check existence, type and equality in JSON responses

Milestone: M4
Technical reference: docs/en/06-roadmap-and-governance.md#m4-response-assertions

Requires an approved response assertion contract. JSON and header checks can be developed in parallel using the same public result type.

- [id: validate-pointer] Reject malformed JSON Pointers and unknown operators before sending the request (2).
- [id: match-json] Test the root value, escaped keys, arrays, explicit null values, missing paths, type mismatches and equality without converting numbers to strings. Verify exit code 0 for matches and 1 for mismatches.
- [id: bound-body] Test responses without Content-Length offline at the exact size limit and one byte over it. Verify exit code 2 for an interrupted read and 1 for invalid JSON within the limit.

## Verify combined assertion results and secret protection in the CLI

Milestone: M4
Technical reference: docs/en/06-roadmap-and-governance.md#m4-response-assertions

Requires both header and JSON checks.

- [id: regression] Run the existing v1 examples and confirm their results remain unchanged. Verify that passing all assertions together returns exit code 0.
- [id: first-failure] Trigger multiple mismatches and verify that the CLI reports only the first one (1), checking status first, then headers, then JSON.
- [id: redact] Insert test markers into expected and received values. Verify that neither stdout nor stderr contains the markers for exit codes 0, 1 and 2.
