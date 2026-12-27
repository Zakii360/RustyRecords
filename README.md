# RustyRecords

<p align="center">
  <img src="assets/brand/rustyrecords.svg" width="88" height="88" alt="RustyRecords logo">
</p>

<p align="center">
  <strong>A native Rust alternative to Windows Snipping Tool.</strong><br>
  <span>Capture screenshots, edit regions, and record selected areas.</span>
</p>

<p align="center">
  <a href="https://github.com/Zakii360/RustyRecords/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/Zakii360/RustyRecords/actions/workflows/ci.yml/badge.svg"></a>
  <a href="https://github.com/Zakii360/RustyRecords/releases"><img alt="Releases" src="https://img.shields.io/github/v/release/Zakii360/RustyRecords?include_prereleases&label=release"></a>
  <a href="LICENSE"><img alt="License: GPL-3.0-only" src="https://img.shields.io/badge/license-GPL--3.0--only-informational"></a>
  <img alt="Platform: Windows x64" src="https://img.shields.io/badge/platform-Windows%20x64-647A8B">
</p>

RustyRecords is a native desktop utility for selecting, capturing, editing, and recording areas of the Windows desktop. It uses Windows capture APIs and a Rust-rendered interface. It does not embed a browser runtime.

## Features

- Print Screen starts screenshot selection from the capture workspace or editor.
- Ctrl + Shift + R starts a recording selection or stops the active recording.
- Still captures span the virtual desktop, including negative display coordinates.
- Selection magnifier, pixel dimensions, and snapping to visible top-level windows.
- PNG export and clipboard copying.
- Editor tools for pen, blur, pixelation, crop, save, copy, and undo.
- H.264 MP4 recording of a selected region on one display.
- Recording controls with capture exclusion and pointer pass-through outside the controls.
- Locally bundled icons with static SVG fallbacks and a reduced-motion option.
- Light and dark appearances.
- Local crash and runtime diagnostics.

## Interface

The main workspace puts screenshot capture first and keeps recording one action away. Keyboard shortcuts, appearance, and update controls live in a compact side panel. The editor opens in the same workspace size, and the selection overlay uses a bounded preview while retaining the original pixels for saving.

## Download

Open [Releases](https://github.com/Zakii360/RustyRecords/releases). Each release has exactly two files:

- **RustyRecords.exe**: the standalone Windows x64 application.
- **RustyRecords-windows-x64.zip**: the portable package with the executable, project license, third-party notices, design notes, and bundled asset license.

RustyRecords checks GitHub Releases at startup. When a newer stable version is available, the app offers **Update and restart**. The new executable is downloaded and installed after selecting that action. Updates are not installed silently. Builds published before version 0.1.1 do not contain the updater, so they must be replaced manually once with the 0.1.1 executable. Later versions can update in the app. Keep the executable in a folder writable by the current Windows account. The build is not code-signed.

## Build from source

Requirements:

- Windows 10 version 2004 or newer, or Windows 11.
- Rust 1.95 or newer.
- The x86_64-pc-windows-msvc target.
- Visual Studio Build Tools with the Desktop development with C++ workload.

~~~powershell
rustup toolchain install stable
rustup target add x86_64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
~~~

The executable is written to target/x86_64-pc-windows-msvc/release/rustyrecords.exe. Update checks are disabled in debug builds.

## Shortcuts

| Shortcut | Action |
|---|---|
| Print Screen | Start screenshot selection from the capture workspace or editor |
| Ctrl + Shift + R | Select a recording region or stop the active recording |
| Enter | Confirm selection |
| Escape | Cancel selection or leave the editor |
| Ctrl + S | Save the edited image |
| Ctrl + C | Copy the edited image |
| Ctrl + Z | Undo the last editor action |

The low-level keyboard hook intercepts Print Screen only while screenshot capture is available. It handles Ctrl + Shift + R for recording and passes unrelated keys through to Windows. The hook does not record typed text.

## Current limitations

- Virtual-desktop screenshots are limited to 32 million pixels to keep memory use bounded.
- Recording regions are limited to 8.3 million pixels and must fit on one display.
- System audio and microphone capture are not included.
- Multi-monitor recording and mixed-DPI layouts need physical-device testing.
- The recording toolbar uses Windows capture exclusion. Recording is refused if Windows rejects the exclusion request.
- Window snapping uses visible top-level window rectangles. Secondary and auto-hidden taskbars still need explicit testing.
- Scrolling overlap stitching exists as an image-processing primitive. Interactive scrolling capture is not connected to the UI.
- Text, arrows, numbering stamps, aspect-ratio locks, and non-destructive editor layers are not implemented yet.

## Diagnostics and privacy

Application panics and runtime errors are written to:

`%LOCALAPPDATA%\RustyRecords\logs\rustyrecords.log`

Use **Open diagnostic logs** in the app to open that folder. A previous log is retained as `rustyrecords.previous.log` when the current log grows beyond 5 MB.

Captures are stored locally in Pictures/RustyRecords. The application has no telemetry and never uploads captures. It makes a network request to GitHub Releases at startup to check for a newer version. Blur and pixelation modify exported pixels.

## Development

- [Contributing](CONTRIBUTING.md)
- [Security policy](SECURITY.md)
- [Code of conduct](CODE_OF_CONDUCT.md)
- [Interface design](docs/DESIGN.md)
- [Release process](docs/RELEASING.md)
- [Changelog](CHANGELOG.md)
- [Third-party notices](THIRD_PARTY_NOTICES.md)

Pull requests run the Windows CI workflow. The release workflow is manually triggered and does not run on each commit. See [CONTRIBUTING.md](CONTRIBUTING.md) for checks and review expectations.

## License

RustyRecords is licensed under GPL-3.0-only. Third-party dependencies and bundled assets retain their own licenses. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
