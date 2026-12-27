use anyhow::{Context, Result, bail};
use image::{RgbaImage, imageops};
use xcap::{Monitor, Window};

use crate::geometry::RectI;

const MAX_VIRTUAL_WIDTH: u32 = 32_768;
const MAX_VIRTUAL_HEIGHT: u32 = 32_768;
const MAX_VIRTUAL_PIXELS: u64 = 32_000_000;

pub struct MonitorBounds {
    pub rect: RectI,
}

pub struct ScreenCapture {
    pub bounds: RectI,
    pub image: RgbaImage,
    pub monitors: Vec<MonitorBounds>,
    pub snap_targets: Vec<RectI>,
}

impl ScreenCapture {
    pub fn monitor_containing(&self, region: RectI) -> Option<RectI> {
        self.monitors
            .iter()
            .map(|monitor| monitor.rect)
            .find(|monitor| monitor.contains_rect(region))
    }

    pub fn crop(&self, region: RectI) -> Result<RgbaImage> {
        if !self.bounds.contains_rect(region) {
            bail!("The selected rectangle is outside the captured desktop");
        }

        let x = (region.left - self.bounds.left) as u32;
        let y = (region.top - self.bounds.top) as u32;

        Ok(imageops::crop_imm(&self.image, x, y, region.width(), region.height()).to_image())
    }
}

pub fn capture_virtual_desktop() -> Result<ScreenCapture> {
    let monitors = Monitor::all().context("Could not enumerate displays")?;
    if monitors.is_empty() {
        bail!("Windows did not report any active displays");
    }

    let mut displays = Vec::with_capacity(monitors.len());
    let mut capture_errors = Vec::new();

    for monitor in monitors {
        let name = monitor
            .friendly_name()
            .unwrap_or_else(|_| "Unknown display".to_owned());

        let x = match monitor.x() {
            Ok(value) => value,
            Err(error) => {
                capture_errors.push(format!(
                    "{name}: could not read horizontal position: {error:#}"
                ));
                continue;
            }
        };

        let y = match monitor.y() {
            Ok(value) => value,
            Err(error) => {
                capture_errors.push(format!(
                    "{name}: could not read vertical position: {error:#}"
                ));
                continue;
            }
        };

        let width = match monitor.width() {
            Ok(value) => value,
            Err(error) => {
                capture_errors.push(format!("{name}: could not read width: {error:#}"));
                continue;
            }
        };

        let height = match monitor.height() {
            Ok(value) => value,
            Err(error) => {
                capture_errors.push(format!("{name}: could not read height: {error:#}"));
                continue;
            }
        };

        let bounds = RectI::from_xywh(x, y, width, height);
        if bounds.is_valid() {
            displays.push((monitor, name, bounds));
        } else {
            capture_errors.push(format!(
                "{name}: Windows returned invalid display dimensions"
            ));
        }
    }

    if displays.is_empty() {
        if capture_errors.is_empty() {
            bail!("Windows did not report any usable displays");
        }

        bail!("No usable display was found: {}", capture_errors.join("; "));
    }

    let left = displays
        .iter()
        .map(|(_, _, bounds)| bounds.left)
        .min()
        .unwrap_or(0);
    let top = displays
        .iter()
        .map(|(_, _, bounds)| bounds.top)
        .min()
        .unwrap_or(0);
    let right = displays
        .iter()
        .map(|(_, _, bounds)| bounds.right)
        .max()
        .unwrap_or(0);
    let bottom = displays
        .iter()
        .map(|(_, _, bounds)| bounds.bottom)
        .max()
        .unwrap_or(0);

    let bounds = RectI {
        left,
        top,
        right,
        bottom,
    };
    let width = bounds.width();
    let height = bounds.height();
    let pixels = u64::from(width) * u64::from(height);

    if width > MAX_VIRTUAL_WIDTH || height > MAX_VIRTUAL_HEIGHT {
        bail!("The combined desktop dimensions are too large to capture safely");
    }
    if pixels > MAX_VIRTUAL_PIXELS {
        bail!(
            "The combined desktop is {width} × {height}. RustyRecords currently limits screenshots to {MAX_VIRTUAL_PIXELS} pixels to avoid exhausting system memory."
        );
    }

    let byte_count = usize::try_from(
        pixels
            .checked_mul(4)
            .context("Screenshot size overflowed")?,
    )
    .context("Screenshot is too large for this version of Windows")?;
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(byte_count)
        .context("There is not enough memory to prepare the desktop screenshot")?;
    bytes.resize(byte_count, 0);

    let mut image = RgbaImage::from_raw(width, height, bytes)
        .context("Could not allocate the desktop screenshot image")?;
    let mut captured_monitors = Vec::with_capacity(displays.len());

    // Capture and release one display at a time so multi-monitor desktops do not
    // keep every full-resolution monitor image alive alongside the combined image.
    for (monitor, name, expected_bounds) in displays {
        let monitor_image = match monitor.capture_image() {
            Ok(image) => image,
            Err(error) => {
                capture_errors.push(format!("{name}: screenshot failed: {error:#}"));
                continue;
            }
        };

        if monitor_image.width() != expected_bounds.width()
            || monitor_image.height() != expected_bounds.height()
        {
            capture_errors.push(format!(
                "{name}: display size changed while the screenshot was being prepared"
            ));
            continue;
        }

        let x = i64::from(expected_bounds.left - bounds.left);
        let y = i64::from(expected_bounds.top - bounds.top);
        imageops::replace(&mut image, &monitor_image, x, y);
        captured_monitors.push(MonitorBounds {
            rect: expected_bounds,
        });
    }

    if captured_monitors.is_empty() {
        if capture_errors.is_empty() {
            bail!("No display could be captured");
        }

        bail!(
            "No display could be captured: {}",
            capture_errors.join("; ")
        );
    }

    if !capture_errors.is_empty() {
        crate::diagnostics::write(&format!(
            "Some displays could not be captured: {}",
            capture_errors.join("; ")
        ));
    }

    Ok(ScreenCapture {
        bounds,
        image,
        monitors: captured_monitors,
        snap_targets: visible_window_bounds(),
    })
}

fn visible_window_bounds() -> Vec<RectI> {
    let windows = match Window::all() {
        Ok(windows) => windows,
        Err(error) => {
            crate::diagnostics::write(&format!("Window snapping is unavailable: {error:#}"));
            return Vec::new();
        }
    };

    let own_process = std::process::id();

    windows
        .into_iter()
        .filter_map(|window| {
            if window.pid().ok() == Some(own_process) || window.is_minimized().unwrap_or(true) {
                return None;
            }

            let x = window.x().ok()?;
            let y = window.y().ok()?;
            let width = window.width().ok()?;
            let height = window.height().ok()?;
            let rect = RectI::from_xywh(x, y, width, height);

            (rect.is_valid() && width >= 32 && height >= 24).then_some(rect)
        })
        .collect()
}
