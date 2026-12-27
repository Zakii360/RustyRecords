# Interface design

RustyRecords is a focused Windows desktop utility. The interface should make the two capture actions obvious, keep settings out of the way, and avoid the look of a web dashboard.

## Layout

- Use a compact title area with the application identity and shortcut status.
- Keep screenshot capture as the primary action.
- Keep recording visible as a secondary action directly below it.
- Put shortcuts, appearance, and update controls in a narrow side panel.
- Show the latest output and capture status under the primary actions.
- Keep editor tools in one compact toolbar and preserve the workspace size when opening an image.
- Do not add navigation items that lead to unfinished screens.

## Visual direction

Use a restrained Windows desktop palette. The default appearance is light, with a dark alternative. Keep surfaces neutral, borders quiet, and the accent reserved for the primary capture action and keyboard focus. Avoid gradients, glows, decorative labels, and oversized empty panels.

Use the bundled RustyRecords logo and local SVG icons. Do not fetch icons or interface resources at runtime.

## Motion and interaction

- Keep the capture path free of animation.
- Use the reduced-motion setting for animated editor controls.
- Keep button labels visible without requiring tooltips.
- Make capture, cancel, save, copy, and undo available through clear controls and documented shortcuts.
- Only intercept Print Screen when screenshot capture is available. Pass unrelated keys through to Windows.

## Capture-specific rules

- The selection overlay must remain visually distinct from the image being captured.
- Use a downscaled preview for the overlay while keeping the source image at full resolution for the final crop.
- Keep preview texture and undo memory bounded.
- Recording controls and selection overlays must not appear in recorded frames.
- Pixel dimensions refer to physical capture pixels.
- Do not silently publish partial captures when a display capture fails.

## Diagnostics

Write application panics and runtime errors to the local RustyRecords log folder. Keep the log available through an in-app action so runtime problems can be reported without requiring a console window.

## Accessibility

- Keyboard navigation is available for capture, confirmation, cancellation, and editor operations.
- Focus indication remains visible in both appearances.
- Status must not rely on color alone.
- Tooltips must not be the only way to discover an action.
