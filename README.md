# RustyRecords

A native Rust screen capture and recording application for Windows. No Electron, no embedded browser, and no web UI.

## Current implementation

- Native Rust desktop interface using egui/eframe.
- Global Print Screen shortcut for area capture.
- Ctrl + Shift + R to choose a recording region and to stop the active recording.
- Desktop-wide screenshot capture by enumerating active displays and composing their images, including negative display coordinates.
- Selection magnifier, pixel dimensions, and edge snapping against visible top-level windows.
- PNG export and clipboard copying.
- Initial image editor with pen, blur, pixelation, crop, save, copy, and undo.
- MP4 recording of a region on one monitor using Windows Graphics Capture and Media Foundation.
- The recording toolbar is marked with WDA_EXCLUDEFROMCAPTURE before capture begins. The recorder refuses to start when Windows cannot apply the exclusion.
- The floating toolbar becomes mouse-pass-through while the pointer is outside it, and its background and text become less prominent. Its native-window hit testing is polled so the controls can become interactive when the pointer returns.
- A vertical overlap stitcher with a unit test is included as the base for scrolling capture.
- GitHub Actions builds are manual only.

This is an initial implementation, not a claim that all advanced features are finished. It has not yet been tested on a physical Windows multi-monitor setup in this environment.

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

The executable is at target/x86_64-pc-windows-msvc/release/rustyrecords.exe.

Run the Windows build workflow manually from the Actions tab to run formatting, tests, Clippy, and a release build.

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

Windows may reserve Print Screen for Snipping Tool. Open Settings → Accessibility → Keyboard and turn off **Use the Print Screen button to open screen snipping**. Restart RustyRecords afterwards.

## Capture behavior and current limits

- Still screenshots can span the combined virtual desktop. This includes three or more displays when Windows and the display drivers expose them correctly.
- Region recording currently must fit inside one monitor. Multi-monitor recording requires synchronized capture sessions and a compositor and is not represented as complete.
- The recorder currently produces MP4 video with the system cursor. System audio and microphone capture are not included in this initial implementation.
- The toolbar exclusion uses SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE). This must be validated with real Windows Graphics Capture and DXGI test recordings. If Windows rejects the request, recording is not started.
- The selection overlay maps the composed desktop image to one native viewport. Mixed-DPI layouts need physical-device testing before being described as fully supported.
- Window snapping uses visible top-level window rectangles. Taskbar snapping depends on the taskbar being exposed through the Windows window enumeration API and still needs explicit testing for secondary and auto-hidden taskbars.
- Scroll stitching is an image-processing primitive. Interactive scroll automation and capture of arbitrary apps are not yet wired into the UI.
- The editor currently has pen, blur, pixelation, crop, and undo. Text, arrows, numbering stamps, aspect-ratio locks, and a non-destructive layer model are future work.

## Privacy and file safety

Captures are stored locally in Pictures/RustyRecords. This project does not upload captures or include telemetry. Redaction tools must be applied to exported pixels rather than hidden as reversible overlays. The current blur and pixelation operations modify the image buffer directly.

The recorder checks that the toolbar can be excluded from capture before starting. This is defense in depth, not a substitute for reviewing recordings before sharing them.

## Project structure

- capture.rs: display enumeration, screenshot composition, and window bounds.
- app.rs and geometry.rs: region selection, dimensions, snapping, and magnifier.
- recorder.rs: Windows Graphics Capture and MP4 encoder lifecycle.
- editor.rs: image operations and canvas coordinate conversion.
- scrolling.rs: vertical screenshot overlap detection and stitching.
- storage.rs: local output paths and clipboard operations.
- platform.rs: Windows monitor selection and capture exclusion.

## Contributing

See CONTRIBUTING.md. Bug reports should include the Windows build, number of monitors, scaling percentage for each display, GPU, and whether HDR is enabled. Do not attach captures containing private information.

## Third-party code and licensing

RustyRecords is GPL-3.0-only. See LICENSE and THIRD_PARTY_NOTICES.md.

The first implementation uses third-party libraries as dependencies. It does not copy source files from ShareX, Greenshot, or Lightshot. Their workflows are feature references. Any future code reuse must preserve original notices and satisfy the source project's license before it is merged.
