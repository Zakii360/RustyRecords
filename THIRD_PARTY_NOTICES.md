# Third-party notices

RustyRecords is licensed under GPL-3.0-only. Third-party dependencies retain their own licenses.

## Runtime dependencies

- [egui / eframe](https://github.com/emilk/egui): native Rust UI. MIT OR Apache-2.0.
- [global-hotkey](https://github.com/tauri-apps/global-hotkey): global shortcut registration. Apache-2.0.
- [XCap](https://github.com/nashaofu/xcap): monitor/window enumeration and still-image capture. Apache-2.0.
- [windows-capture](https://github.com/NiiightmareXD/windows-capture): Windows Graphics Capture and video encoding. MIT.
- [image](https://github.com/image-rs/image): image buffers, cropping, blur, and resizing. MIT OR Apache-2.0.
- [arboard](https://github.com/1Password/arboard): clipboard image output. MIT OR Apache-2.0.
- [windows-sys](https://github.com/microsoft/windows-rs): Windows API bindings. MIT OR Apache-2.0.
- [anyhow](https://github.com/dtolnay/anyhow): error context. MIT OR Apache-2.0.

The exact resolved versions are recorded by Cargo when building. Check each crate's manifest and license files for the notices that apply to the resolved version.

## Feature references

- [ShareX](https://github.com/ShareX/ShareX) is licensed GPL-3.0 and is a reference for advanced capture workflows, annotation, redaction, and scrolling capture.
- [Greenshot](https://github.com/greenshot/greenshot) is licensed GPL-3.0 and is a reference for quick region selection and annotation workflows.
- Lightshot is a workflow reference only. It is not an open-source code dependency.

No source files from ShareX, Greenshot, or Lightshot were copied into this initial implementation. If code is reused later, preserve original copyright and license notices, identify modified files, and comply with the applicable source license and source distribution requirements.
