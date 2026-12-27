# RustyRecords

<img width="1920" height="1080" alt="Firefly (7)" src="https://github.com/user-attachments/assets/a8c03aef-92ca-44ab-94c7-9a0bbb0e221c" />


A native Rust screen capture and recording application for Windows. The capture path uses Windows APIs directly and the desktop interface is built in Rust.

## Features

- Global Print Screen shortcut for region capture.
- Ctrl + Shift + R to select a recording region and stop the active recording.
- Desktop-wide screenshot capture across the Windows virtual desktop, including negative display coordinates.
- Selection magnifier, pixel dimensions, and snapping against visible top-level windows.
- PNG export and clipboard copying.
- Image editor with pen, blur, pixelation, crop, save, copy, and undo.
- MP4 recording of a selected region on one monitor using Windows Graphics Capture and Media Foundation.
- Recording toolbar with capture exclusion, pointer pass-through outside its controls, and reduced idle emphasis.
- Vertical overlap stitching primitive for scrolling-capture development.

RustyRecords is under active development. The current implementation has not yet been validated across a physical multi-monitor Windows test matrix.

## Interface design

The interface combines a compact Windows desktop workspace with separated capture actions, a restrained dark/light palette, and layered surfaces. The layout uses persistent navigation, a focused work area, compact shortcut hints, and visible status information. Floating recording controls remain secondary until the pointer enters their window.

The visual direction takes cues from three open-source Windows applications:

- [rustyfiles](https://github.com/gelenmedya/rustyfiles): restrained Fluent-style composition, navigation hierarchy, and theme-aware surfaces.
- [Argus](https://github.com/Ray-lea/Argus): Mica-inspired surfaces, system-accent selection states, compact information hierarchy, and readable data presentation.
- [Smooth](https://github.com/fursonek/smooth): quiet floating controls, subtle motion, and deliberate pointer-interaction behavior.

These are design references only. No source files, GPUI components, theme files, or visual assets from these projects are included. The design principles are documented in [DESIGN.md](docs/DESIGN.md) and attribution is in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## Build

Requirements:

- Windows 10 version 2004 or newer for recording-toolbar exclusion, or Windows 11.
- Rust 1.95 or newer.
- The x86_64-pc-windows-msvc target.
- Visual Studio Build Tools with the Desktop development with C++ workload.

~~~powershell
rustup toolchain install stable
rustup target add x86_64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
~~~

The executable is written to target/x86_64-pc-windows-msvc/release/rustyrecords.exe.

The Windows build and release workflow is manually triggered. It formats the source, runs tests and Clippy, builds the release executable, creates a portable ZIP, calculates its SHA-256 checksum, and creates or updates the specified GitHub Release.

## Shortcuts

| Shortcut | Action |
|---|---|
| Print Screen | Start a screenshot selection |
| Ctrl + Shift + R | Select a recording region, or stop the active recording |
| Enter | Confirm a selection |
| Escape | Cancel selection or leave the editor |
| Ctrl + S | Save the edited image |
| Ctrl + C | Copy the edited image |
| Ctrl + Z | Undo the last editor action |

Windows may reserve Print Screen for Snipping Tool. The system shortcut may need to be disabled under Settings → Accessibility → Keyboard.

## Capture behavior and current limits

- Still screenshots can span the combined virtual desktop, including three or more displays when Windows and the display drivers expose them correctly.
- Region recording currently must fit inside one monitor. Multi-monitor recording requires synchronized capture sessions and a compositor.
- The recorder currently produces MP4 video with the system cursor. System audio and microphone capture are not included yet.
- The toolbar exclusion uses SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE). This must be validated with real Windows Graphics Capture and DXGI recordings. Recording is refused when Windows rejects the exclusion request.
- Mixed-DPI layouts need physical-device testing before being described as fully supported.
- Window snapping uses visible top-level window rectangles. Taskbar snapping still needs explicit testing for secondary and auto-hidden taskbars.
- Scroll stitching is an image-processing primitive. Interactive scroll automation and capture of arbitrary apps are not wired into the UI yet.
- The editor currently has pen, blur, pixelation, crop, and undo. Text, arrows, numbering stamps, aspect-ratio locks, and non-destructive layers remain future work.

## Privacy and file safety

Captures are stored locally in Pictures/RustyRecords. RustyRecords does not upload captures or include telemetry. Redaction operations modify exported pixels instead of hiding reversible overlays. The current blur and pixelation operations modify the image buffer directly.

The recorder requests capture exclusion for visible RustyRecords windows before starting. This is defense in depth, not a substitute for reviewing recordings before sharing them.

## Project structure

- capture.rs: display enumeration, screenshot composition, and window bounds.
- app.rs and geometry.rs: region selection, dimensions, snapping, and magnifier.
- recorder.rs: Windows Graphics Capture and MP4 encoder lifecycle.
- editor.rs: image operations and canvas coordinate conversion.
- scrolling.rs: vertical screenshot overlap detection and stitching.
- storage.rs: local output paths and clipboard operations.
- platform.rs: Windows monitor selection, mouse pass-through, and capture exclusion.

## Contributing

See CONTRIBUTING.md. Bug reports should include the Windows build, display count, scaling percentage for each display, GPU, and HDR state. Do not attach captures containing private information.

## Third-party code and licensing

RustyRecords is licensed under GPL-3.0-only. See LICENSE and THIRD_PARTY_NOTICES.md.

Third-party crates are used as dependencies under their own licenses. ShareX, Greenshot, Lightshot, rustyfiles, Argus, and Smooth are feature or design references only. No source code from those applications is included. Any future code reuse requires a license review, attribution, preserved notices, and compliance with the original project's terms.
