# Changelog

Changes worth noting are recorded here for each release.

## Unreleased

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
