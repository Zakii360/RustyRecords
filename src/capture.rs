use anyhow::{Context, Result, bail};
use image::{RgbaImage, imageops};
use xcap::{Monitor, Window};

use crate::geometry::RectI;

const MAX_VIRTUAL_WIDTH: u32 = 32_768;
const MAX_VIRTUAL_HEIGHT: u32 = 32_768;
const MAX_VIRTUAL_PIXELS: u64 = 45_000_000;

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

    let mut captured = Vec::new();
    let mut monitor_bounds = Vec::new();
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

        // A failed secondary display should not block captures on other displays.
        let image = match monitor.capture_image() {
            Ok(image) => image,
            Err(error) => {
                capture_errors.push(format!("{name}: {error:#}"));
                continue;
            }
        };

        let rect = RectI::from_xywh(x, y, image.width(), image.height());
        if !rect.is_valid() {
            capture_errors.push(format!("{name}: Windows returned invalid display dimensions"));
            continue;
        }

        monitor_bounds.push(MonitorBounds { rect });
        captured.push((rect, image));
    }

    if captured.is_empty() {
        if capture_errors.is_empty() {
            bail!("No display could be captured");
        }

        bail!("No display could be captured: {}", capture_errors.join("; "));
    }

    let left = captured
        .iter()
        .map(|(rect, _)| rect.left)
        .min()
        .unwrap_or(0);
    let top = captured.iter().map(|(rect, _)| rect.top).min().unwrap_or(0);
    let right = captured
        .iter()
        .map(|(rect, _)| rect.right)
        .max()
        .unwrap_or(0);
    let bottom = captured
        .iter()
        .map(|(rect, _)| rect.bottom)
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

    if width > MAX_VIRTUAL_WIDTH || height > MAX_VIRTUAL_HEIGHT || pixels > MAX_VIRTUAL_PIXELS {
        bail!("The combined desktop is too large to prepare safely");
    }

    let mut image = RgbaImage::new(width, height);
    for (rect, monitor_image) in captured {
        let x = i64::from(rect.left - bounds.left);
        let y = i64::from(rect.top - bounds.top);
        imageops::replace(&mut image, &monitor_image, x, y);
    }

    Ok(ScreenCapture {
        bounds,
        image,
        monitors: monitor_bounds,
        snap_targets: visible_window_bounds(),
    })
}

fn visible_window_bounds() -> Vec<RectI> {
    let windows = match Window::all() {
        Ok(windows) => windows,
        Err(_) => return Vec::new(),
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
