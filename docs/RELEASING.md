# Releasing RustyRecords

Releases are built on GitHub Actions. The workflow is manual so an ordinary commit does not
publish or replace a release.

## Before a release

1. Review the changes and update CHANGELOG.md.
2. Confirm the version in Cargo.toml and choose the matching tag.
3. Open a pull request for the release changes, or review the target commit on master.
4. Check the Windows CI workflow and run the release build on a Windows machine when possible.
5. Record any hardware combinations that were not tested.

## Build and publish

1. Open Actions → Windows build and release.
2. Select Run workflow on master.
3. Enter the release tag, for example v0.1.1.
4. The workflow checks formatting, runs tests and Clippy, and builds Windows x64.
5. It publishes exactly two assets: RustyRecords.exe and RustyRecords-windows-x64.zip.
6. Download both assets and verify the executable launches before sharing it.

The portable ZIP includes the executable, project license, third-party notices, design notes,
and the original useAnimations MIT license. The standalone executable is not code-signed.

## In-app updates

The app checks GitHub Releases when it starts. A newer version appears in the main window.
Select Update and restart to download and install it. update-rs performs the executable handover
in separate processes and verifies the GitHub SHA-256 asset digest when GitHub provides one.

Versions published before v0.1.1 do not contain the updater and must be replaced manually once.
After that first update, later stable releases can be installed from inside the app.

Keep portable installations in a folder writable by the current Windows account. Do not place
the executable under a protected system directory unless it is run with appropriate permissions.

## Release notes

Windows SmartScreen or endpoint protection may display warnings for unsigned executables.
Do not describe a release as code-signed or independently security-scanned unless those checks
have actually been completed.
