# Contributing

Thanks for helping improve RustyRecords.

## Development rules

- Keep the capture path native. Do not add Electron, a browser runtime, or a WebView.
- Keep Windows API code in Windows-specific modules.
- Keep capture coordinates in physical pixels. Convert to UI coordinates only at the display boundary.
- Do not add telemetry, network requests, automatic uploads, or background services without a public design discussion.
- Keep the hotkey and capture paths responsive. Do not run frame capture or image processing on the UI thread.
- Prefer small, testable functions over UI-specific capture logic.
- Add tests for geometry, image processing, and state transitions where practical.

## Before submitting

~~~powershell
cargo fmt --all -- --check
cargo test --target x86_64-pc-windows-msvc
cargo clippy --target x86_64-pc-windows-msvc --all-targets -- -D warnings
cargo build --release --target x86_64-pc-windows-msvc
~~~

## Pull requests

Keep pull requests focused. Describe user-visible behavior, Windows build tested, display count, scaling percentages, and GPU. State explicitly when code or algorithms were adapted from another project and include the license and copyright notices required by that project.

Do not commit generated executables, personal recordings, screenshots, local settings, or test captures.

## Bug reports

Include:

- Windows edition and build number
- Rust version
- GPU and driver version
- Number of displays and scaling percentage for each
- HDR state
- Shortcut or action used
- Expected behavior and what happened instead

Use a blank test desktop for screenshots whenever possible.
