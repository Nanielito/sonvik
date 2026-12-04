# Sonvik release binaries

This requirement completes the binary-distribution portion of the MVP release gate. GitHub Releases in the existing repository are the artifact store; versioning, changelog generation, tags, and crates.io publication are tracked separately and remain out of scope for this item.

## Publish portable binaries in the GitHub Release

Source: product_requirements
Priority: high
Milestone: v0.1.0
Labels: ci, maintenance, docs

Use cargo-dist to build and attach ready-to-run Sonvik binaries to the GitHub Release created for the release-plz tag. Do not create a separate repository or use GitHub Packages.

- [id: cargo-dist-config] Add the minimal cargo-dist configuration and generated release workflow
- [id: release-ownership] Configure cargo-dist to own GitHub Release creation so it does not conflict with release-plz
- [id: target-archives] Build archives for Linux x86_64, macOS Apple Silicon, and Windows x86_64
- [id: sha256-checksums] Generate and publish SHA-256 checksums beside every binary archive
- [id: validate-tag-version] Validate that the tagged Cargo version matches the release version before publishing artifacts
- [id: release-gate] Keep the release unpublished when any required build or checksum step fails
- [id: install-docs] Document installation through `cargo install sonvik --locked` and direct GitHub Release downloads
- [id: close-oq-006] Close OQ-006 in DOC-06 and record the supported release target matrix in synchronized Spanish and English documentation
- [id: traceability] Add the release checks to the MVP traceability and release gate without expanding product behavior
- [id: verify-release-plan] Verify the release plan locally without creating a tag, GitHub Release, or crates.io version
- [id: deferred-distribution] Defer Homebrew, Scoop, WinGet, containers, graphical installers, code signing, notarization, and additional architectures until demand justifies them

