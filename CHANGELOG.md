# Changelog

Changes worth noting are recorded here for each release.

## Unreleased

### Fixed
- Use XCap's default GDI backend for still-image desktop captures.
- Restore the main window after capture errors and timeouts.
- Capture monitors one at a time and allocate the combined desktop image fallibly.
- Bound the selection and editor preview textures to reduce GPU memory use.
- Limit editor undo history and oversized clipboard copies.
- Catch recording-worker panics and record local diagnostics.
- Include the final row and column in editor selections.
- Keep Print Screen available from the editor without swallowing it while capture is disabled.
- Restore the editor window to a visible position after selection.

### Changed
- Replace the old home screen with a focused capture workspace and a separate shortcuts, appearance, and updates panel.
- Use the light appearance by default, with a dark theme option.
- Limit virtual-desktop screenshots to 32 million pixels and recording regions to 8.3 million pixels.
- Save crash logs under %LOCALAPPDATA%\RustyRecords\logs.

### Added
- A button in the app to open the local diagnostic log folder.

### Known limitations
- Region recording is limited to one display.
- System audio and microphone recording are not included.
- Interactive scrolling capture is not connected to the interface.
- Text, arrow, and numbering annotations and aspect-ratio constraints are not implemented yet.
- Mixed-DPI monitor layouts still need physical-device testing.
