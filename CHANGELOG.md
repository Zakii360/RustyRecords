# Changelog

Changes worth noting are recorded here for each release.

## Unreleased

### Fixed
- Use the GDI still-image path for desktop screenshots.
- Restore the main window when display capture fails or times out.
- Bound desktop preview and editor texture sizes to reduce GPU memory use.
- Capture monitors one at a time and cap the total virtual desktop size.
- Limit editor undo history and large clipboard copies to avoid excessive memory use.
- Catch recording worker panics and log runtime failures locally.
- Include the final row and column in editor selections.

### Changed
- Replace the home screen with a lighter, simpler capture workspace.
- Use a light appearance by default, with a dark theme option.
- Record application panics and runtime errors under %LOCALAPPDATA%\\RustyRecords\\logs.


### Fixed
- Use XCap's GDI still-image backend instead of the Windows Graphics Capture path for screenshots.
- Restore the main window with a clear error if display capture stalls for 20 seconds.
- Report the specific display and error when all screenshot capture attempts fail.

### Changed
- Replace the minimal home screen with a sidebar-based capture workspace and a larger default window.


### Added
- Windows keyboard hook for Print Screen and Ctrl + Shift + R.
- In-app GitHub release checks and one-click executable updates.
- Standalone executable alongside the portable ZIP release.

### Changed
- Reworked the capture workspace around the two primary actions and recent output.
- Limited virtual-desktop captures to a safer memory budget.
- Removed release-mode panic aborts and catch panics in the desktop capture worker.

### Known limitations
- Region recording is limited to one monitor.
- System audio and microphone recording are not included.
- Interactive scrolling capture is not connected to the interface.
- Text, arrow, and numbering annotations and aspect-ratio constraints are not implemented yet.
