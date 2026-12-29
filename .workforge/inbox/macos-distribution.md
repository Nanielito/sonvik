# Sonvik v0.1.1 distribution recovery

## Restore macOS ARM64 builds and recover v0.1.1 release assets

Priority: high
Milestone: M3
Labels: bug, ci, maintenance

Technical reference: .github/workflows/release.yml
Technical reference: dist-workspace.toml
Technical reference: docs/es/releasing.md
Technical reference: docs/en/releasing.md

Run 52423584989 cancelled the Apple Silicon job because cargo-dist 0.32.0 selected macos-14. Linux and Windows succeeded. The crate and tag already exist. Keep release-plz, the existing tag, permissions and publishing gates unchanged.

- [id: runner] Select a supported Apple Silicon runner for aarch64-apple-darwin for future releases and recovery from the original tag. Preserve the Linux and Windows matrix entries.
- [id: plan-check] Validate the three targets and macOS runner in the non-publishing plan. Exercise the fix locally with the v0.1.1 matrix and a negative case.
- [id: recovery-docs] Document the runner override and safe recovery procedure in Spanish and English.
- [id: dispatch] After merge, dispatch Release from main for v0.1.1 and verify the three native jobs and publication succeed without moving the tag or republishing the crate.
- [id: assets] Verify the published GitHub Release points to the original tag at 14970ff, is neither draft nor prerelease, and contains all three portable archives. Download and verify each SHA-256 checksum.
