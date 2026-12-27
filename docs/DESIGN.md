# Interface design

RustyRecords uses a compact Windows desktop layout. The interface should feel like a focused utility, not a web dashboard or an overloaded control panel.

## Visual direction

The visual direction draws from three Windows applications:

- rustyfiles: restrained Fluent-style hierarchy, quiet surfaces, theme-aware colors, and clear navigation.
- Argus: Mica-inspired window surfaces, system-accent selection states, strong information hierarchy, and readable data presentation.
- Smooth: small floating controls, subtle motion, and deliberate pointer interaction.

These are visual references, not source dependencies. No source code, GPUI components, theme files, or assets are copied.

## Layout

- Keep primary capture actions visible in navigation and in the main workspace.
- Use a stable sidebar, a short page header, and a central work area.
- Keep controls close to the content they affect.
- Keep editor tools in one compact toolbar.
- Preserve the workspace size when images are opened or edited.
- Prefer straightforward labels and standard keyboard shortcuts over decorative captions.

## Color and surfaces

- Support dark and light appearances.
- Use a small number of layered neutral surfaces rather than a different color for every feature.
- Use the active accent for selection, focus, and the primary action. Do not use it as ambient decoration.
- Use red for recording status and destructive actions.
- Maintain readable contrast for selected, hovered, and disabled states.
- Use Mica where native Windows materials can be applied safely. Keep a solid, theme-aware fallback.

The initial palette uses cool slate surfaces with a muted frost-blue accent. The light appearance uses soft neutral surfaces and the same accent family.

## Motion and interaction

- Controls use locally bundled useAnimations Lottie icons with matching static SVG fallbacks.
- Hover and click interactions are short and reversible where the icon supports it.
- A Reduce motion option keeps the interface on static icon states.
- No animation assets are fetched at runtime.
- Toolbar controls become interactive when the pointer enters the toolbar window.
- Outside the toolbar, pointer input passes through to the application underneath.
- Keep idle toolbar opacity low enough to avoid obscuring content, while preserving readable recording status.
- Avoid animations on the capture path. Selection geometry and magnifier movement should follow the pointer directly.
- Use short, restrained transitions for ordinary workspace changes.
- Do not repaint continuously when nothing is changing unless a native input mechanism requires it.

## Capture-specific rules

- The selection overlay must remain visually distinct from the image being captured.
- Recording controls, hover labels, selection borders, and magnifiers must never be included in recorded frames.
- Pixel dimensions refer to physical capture pixels.
- Snapping should use real window and taskbar bounds, not estimates from cursor movement.
- Redaction is destructive at export time. Hidden reversible overlays are not accepted as redaction.

## Accessibility

- Keyboard navigation is available for capture, confirmation, cancellation, and editor operations.
- Focus indication remains visible in both appearances.
- Status must not rely on color alone.
- Tooltips must not be the only way to discover an action.
