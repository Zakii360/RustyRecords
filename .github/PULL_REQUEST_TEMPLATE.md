## Summary

<!-- Describe the change and the problem it addresses. -->

## Changes

<!-- Keep this focused. Note visible behavior and any relevant implementation details. -->

## Verification

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo test --target x86_64-pc-windows-msvc --all-targets`
- [ ] `cargo clippy --target x86_64-pc-windows-msvc --all-targets -- -D warnings`
- [ ] `cargo build --release --target x86_64-pc-windows-msvc`

**Windows build:**  
**Display count and scaling:**  
**GPU and HDR:**  

If a check or hardware test could not be run, state that here.

## UI changes

<!-- Add a screenshot or short recording for visible changes. Use a blank desktop and remove private information. -->

## Compatibility and licensing

- [ ] No telemetry, capture uploads, or runtime network requests were added.
- [ ] Third-party source, assets, and license notices are documented.
- [ ] User-facing documentation is updated where needed.
