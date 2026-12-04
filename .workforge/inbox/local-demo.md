# Sonvik local demo

## Provide a runnable local demo for new users

Give users a first successful Sonvik run from a repository checkout using the Python standard-library HTTP server on loopback and a versioned request. Keep the demo independent of external APIs and document how to see both a matching and a mismatched status.

- [id: demo-request] Provide a version 1 GET example with a default expected status of 200.
- [id: demo-guide] Document setup, both outcomes, and shutdown in Spanish and English. Link the guide from the root README.
- [id: demo-verification] Run the documented demo locally, verify both outcomes and exit codes, and build the documentation in strict mode.
