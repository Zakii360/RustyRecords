# Contributing

## Development setup

RustyRecords is a native Rust application for Windows. The desktop interface uses egui/eframe.
Windows-specific capture, window, and recording code stays in the platform modules.

Requirements:

- Stable Rust 1.95 or newer.
- Visual Studio Build Tools with the Desktop development with C++ workload.
- The `x86_64-pc-windows-msvc` target.

~~~powershell
rustup target add x86_64-pc-windows-msvc
cargo run
~~~

## Project rules

- Keep the capture path native. Do not add Electron, a WebView, or a browser runtime.
- Do not add telemetry, network requests, automatic uploads, or background services.
- Keep capture coordinates in physical pixels. Convert to UI coordinates only at display boundaries.
- Keep frame capture and image processing off the UI thread.
- Bundle icon and UI assets locally. Preserve their licenses and attribution.
- Keep animations short, optional, and disabled by the reduced-motion setting.
- Add tests for geometry, image processing, file operations, and state changes where practical.
- Update the README and third-party notices when behavior, dependencies, or assets change.

## Checks

Run these commands from the repository root:

~~~powershell
cargo fmt --all -- --check
cargo test --target x86_64-pc-windows-msvc --all-targets
cargo clippy --target x86_64-pc-windows-msvc --all-targets -- -D warnings
cargo build --release --target x86_64-pc-windows-msvc
~~~

The CI workflow runs formatting, tests, Clippy, and a release build on Windows for pull requests. It can also be started manually.

## Pull requests

Keep each pull request focused on one change. A useful pull request explains:

- What behavior changed and why.
- How the change was tested.
- Windows version, display count, scaling percentages, GPU, and HDR state for capture-related changes.
- Any hardware combinations that could not be tested.
- Screenshots or a short recording for visible UI changes, using a blank desktop.
- Third-party code or assets added, with source revisions and license details.

Do not claim hardware verification that was not performed. Do not include personal captures, generated binaries, settings files, credentials, or private paths.

## Issues

Use the bug report form for reproducible defects and the feature request form for proposed behavior. Questions and design discussions belong in Discussions. Security issues must be reported privately through GitHub's security advisory feature.

## License

RustyRecords is GPL-3.0-only. Contributions are submitted under the same license. Third-party assets and dependencies retain their own license terms and notices.
