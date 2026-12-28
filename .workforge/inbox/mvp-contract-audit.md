# HTTP verification contract gaps

## Enforce the MVP redirect and retry policy

Milestone: M3

Technical reference: docs/en/02-software-requirements-specification.md#2-functional-requirements

RF-031 and RF-032 prohibit automatic retries, allow up to five redirects and require rejection of HTTPS-to-HTTP downgrades. The current policy counts the initial URL toward the limit, and the client retains reqwest's default retry policy.

- [id: redirect-boundary] Verify offline that the client follows five redirects and rejects the sixth with exit code 2.
- [id: reject-downgrade] Verify offline that the client rejects an HTTPS-to-HTTP redirect.
- [id: disable-retries] Disable automatic retries and verify that a retryable protocol error ends the operation without resending the request.

## Complete YAML v1 schema validation

Milestone: M3

Technical reference: docs/en/05-data-dictionary.md#2-dat-001--requestdocument
Technical reference: docs/adr/ADR-001-mvp-architecture-en.md

DAT-001 requires a nonempty name when provided. The loader deserializes the optional field without validating it. The test suite also lacks coverage for schema limits and invalid inputs.

- [id: nonempty-name] Reject an empty name before sending the request. Accept a valid name or an omitted name.
- [id: yaml-boundaries] Test versions, unknown fields, the 1 MiB limit and field types offline for both document types. Cover status and timeout boundaries. Verify that local errors return exit code 2 without sending traffic.

## Complete offline test coverage for the HTTP and CLI contract

Milestone: M3

Technical reference: docs/en/02-software-requirements-specification.md
Technical reference: docs/en/03-use-cases.md

The current suite covers POST with JSON, basic scenarios for all three exit codes and unit tests for interpolation. The following contract cases still need executable tests.

- [id: request-variants] Test the remaining six HTTP methods, headers and CLI execution without an environment file.
- [id: variable-sources] Verify precedence across all three variable sources and substitution in headers and nested JSON. Confirm that missing variables and malformed placeholders prevent any traffic.
- [id: transport-errors] Verify that a configured timeout and a transport error each produce exit code 2.
- [id: redact-output] Verify that sensitive test values supplied through environment variables, headers and bodies stay out of stdout and stderr on success, assertion failure and relevant errors.
