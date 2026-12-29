# Releasing Sonvik

`release-plz` prepares versions from Conventional Commits. It owns version changes, `CHANGELOG.md`, the `v<semver>` tag, and crates.io publication. `cargo-dist` uses that tag to create the GitHub Release and attach portable archives and SHA-256 checksums.

## One-time setup

Daniel Ramirez must maintain this configuration in GitHub and crates.io:

1. Sign in to crates.io with GitHub and verify the email address.
2. In the `sonvik` crate settings, register a GitHub Actions Trusted Publisher with owner `Nanielito`, repository `sonvik`, workflow `release-plz.yml`, and no environment.
3. Create a fine-grained personal access token limited to the `Nanielito/sonvik` repository, with read and write access to Contents and Pull requests, and save it as `RELEASE_PLZ_TOKEN`. Pull requests created with this token trigger the repository CI.
4. In **Settings → Actions → General**, allow GitHub Actions to create pull requests.

The `release` job has `id-token: write`; release-plz exchanges the GitHub OIDC identity for a short-lived crates.io credential. The workflow does not use `CARGO_REGISTRY_TOKEN`. After verifying the first OIDC authentication, revoke the temporary token used for `v0.1.0` on crates.io and delete the `CARGO_REGISTRY_TOKEN` Actions secret.

## Release flow

1. When ready to propose a version, open **Actions → Release preparation → Run workflow** and select `main`.
2. release-plz checks the changes and opens or updates a `release-plz-*` pull request with the proposed version, `Cargo.lock`, and changelog when a version is due.
3. Review the diff and wait for CI to pass.
4. Merging that pull request makes release-plz publish the crate and create the corresponding tag.
5. The tag starts the distribution workflow. The GitHub Release is published only after every required native build and checksum job succeeds.

The publication job uses `RELEASE_PLZ_TOKEN` to create the tag because events generated with the default `GITHUB_TOKEN` cannot start the distribution workflow. To recover an existing tag without moving it or republishing crates.io, manually run the **Release** workflow with the `v<semver>` tag; the workflow validates that the tag, commit, and Cargo version match, and reuses any existing GitHub Release.

To recover `v0.1.1`, run **Release** from `main` after merging the fix and enter `v0.1.1` as the `tag` input. Retrying the previous run reuses the old workflow. The `plan` job replaces `macos-14` with `macos-15` for Apple Silicon because the tag retains the original cargo-dist configuration. When upgrading cargo-dist, review the three-target and macOS runner check as well.

Confirm the tag still points to `14970ff`, the release is public and stable, and all three builds succeeded. Download each portable archive and its `.sha256` file into the same directory and run `shasum -a 256 -c sonvik-*.sha256` there.

For tag releases and manual recovery, the `host` job checks all three portable archives before running `dist host` and checks the separate download used by `gh release` again. A missing or empty archive or `.sha256` file, a filename mismatch or an incorrect hash stops the corresponding upload.

`release_always = false` limits publication and tag creation to commits from the release pull request. An open pull request or an ordinary push does not publish.

Release archives are built for Linux x86_64, macOS Apple Silicon, and Windows x86_64. Installers, package-manager formulas, signing, and additional architectures are not part of the MVP.

## Local validation

With the dependencies from `requirements-docs.txt` installed, run `python tests/release_archives.py` from the repository root. The test runs both workflow checks on temporary files and verifies rejection of missing, empty or modified files and incorrect filenames in checksum records. It does not publish artifacts.

Before enabling publication:

```bash
cargo package --list
cargo publish --dry-run
dist plan --tag v0.1.0
```

Publication is permanent: an existing version cannot be overwritten or deleted from crates.io; it can only be yanked.
