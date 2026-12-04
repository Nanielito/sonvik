# Sonvik local POST demo

## Add a JSON POST walkthrough to the local demo

Build on the GET walkthrough from #28. Add an optional second walkthrough that sends a JSON body to a local server and configures the base URL with a Sonvik environment file.

- [id: demo-post-server] Add a loopback-only example server using the Python standard library. Have POST /users return 201 for a JSON object with a non-empty string name and 400 for invalid input.
- [id: demo-post-requests] Reuse the existing POST request and environment examples for the 201 case. Provide a versioned invalid-input request expecting 400.
- [id: demo-post-guide] Add the optional POST walkthrough to the Spanish and English guides. Explain why the expected 400 produces PASS.
- [id: demo-post-verification] Run both POST requests locally and confirm PASS 201 and PASS 400 with exit code 0. Verify the GET walkthrough still works and build the documentation in strict mode.
