# Releasing RustyRecords

Releases are built on GitHub Actions. The workflow is manual so an ordinary commit does not
publish or replace a release.

## Before a release

1. Review the changes and update `CHANGELOG.md`.
2. Confirm the version in `Cargo.toml` and choose the matching tag.
3. Open a pull request for the release changes, or review the target commit on `master`.
4. Check the Windows CI workflow and run the release build on a Windows machine when possible.
5. Record any hardware combinations that were not tested.

## Build and publish

1. Open **Actions → Windows build and release**.
2. Select **Run workflow** on `master`.
3. Enter the release tag, for example `v0.1.0`.
4. The workflow formats and checks the project, runs tests and Clippy, builds Windows x64,
   creates a portable ZIP, calculates a SHA-256 checksum, and creates or updates a prerelease.
5. Review the release page and download the ZIP to verify its contents before sharing it.

The portable package includes the executable, project license, third-party notices, design notes,
and the original useAnimations MIT license.

## Release contents

- `RustyRecords-windows-x64.zip`: portable Windows x64 build.
- `SHA256SUMS.txt`: SHA-256 checksum for the ZIP.

The build is not code-signed. Windows SmartScreen or endpoint protection may display warnings for
unsigned executables. Do not describe a release as code-signed or independently security-scanned
unless those checks have actually been completed.
