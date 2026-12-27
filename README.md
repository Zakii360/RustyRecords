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

- Print Screen starts a desktop-wide screenshot selection.
- Ctrl + Shift + R starts a recording selection or stops the active recording.
- Still captures span the virtual desktop, including negative display coordinates.
- Selection magnifier, pixel dimensions, and snapping to visible top-level windows.
- PNG export and clipboard copying.
- Editor tools for pen, blur, pixelation, crop, save, copy, and undo.
- H.264 MP4 recording of a selected region on one display.
- Recording controls with capture exclusion and pointer pass-through outside the controls.
- Locally bundled animated icons from useAnimations, with static SVG fallbacks and a reduced-motion option.
- Dark and light appearances.

## Interface

The interface uses compact navigation, neutral surfaces, a restrained slate palette, and a single muted accent. The logo uses a flat crop-frame and record mark. No glow effects or external icon requests are used.

The interface direction references [rustyfiles](https://github.com/gelenmedya/rustyfiles), [Argus](https://github.com/Ray-lea/Argus), and [Smooth](https://github.com/fursonek/smooth). These projects informed visual and interaction choices only. Their source files and visual assets are not included.

## Download

Run the [Windows build and release workflow](https://github.com/Zakii360/RustyRecords/actions/workflows/windows.yml) on `master` to create a portable Windows x64 ZIP and SHA-256 checksum. Published packages include the executable, project license, third-party notices, design notes, and the original MIT license for the bundled useAnimations assets.

The first public release has not been published yet. The build is not code-signed. Review the release notes and checksum before running a downloaded build.

## Build from source

Requirements:

- Windows 10 version 2004 or newer, or Windows 11.
- Rust 1.95 or newer.
- The `x86_64-pc-windows-msvc` target.
- Visual Studio Build Tools with the Desktop development with C++ workload.

~~~powershell
rustup toolchain install stable
rustup target add x86_64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
~~~

The executable is written to `target/x86_64-pc-windows-msvc/release/rustyrecords.exe`.

## Shortcuts

| Shortcut | Action |
|---|---|
| Print Screen | Start screenshot selection |
| Ctrl + Shift + R | Select a recording region or stop recording |
| Enter | Confirm selection |
| Escape | Cancel selection or leave the editor |
| Ctrl + S | Save the edited image |
| Ctrl + C | Copy the edited image |
| Ctrl + Z | Undo the last editor action |

Windows may reserve Print Screen for Snipping Tool. The system shortcut may need to be disabled under Settings → Accessibility → Keyboard.

## Current limitations

- Region recording must fit on one display.
- System audio and microphone capture are not included.
- Multi-monitor recording and mixed-DPI layouts need physical-device testing.
- The recording toolbar uses Windows capture exclusion. Recording is refused if Windows rejects the exclusion request.
- Window snapping uses visible top-level window rectangles. Secondary and auto-hidden taskbars still need explicit testing.
- Scrolling overlap stitching exists as an image-processing primitive. Interactive scrolling capture is not connected to the UI.
- Text, arrows, numbering stamps, aspect-ratio locks, and non-destructive editor layers are not implemented yet.

## Privacy

Captures are stored locally in `Pictures/RustyRecords`. The application has no telemetry, no automatic uploads, and no network requests at runtime. Blur and pixelation modify exported pixels.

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
