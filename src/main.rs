#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
mod app;
#[cfg(windows)]
mod capture;
#[cfg(windows)]
mod editor;
#[cfg(windows)]
mod geometry;
#[cfg(windows)]
mod icons;
#[cfg(windows)]
mod platform;
#[cfg(windows)]
mod recorder;
#[cfg(windows)]
pub mod scrolling;
#[cfg(windows)]
mod storage;

#[cfg(windows)]
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("RustyRecords")
            .with_inner_size([720.0, 500.0])
            .with_min_inner_size([560.0, 380.0]),
        ..Default::default()
    };

    eframe::run_native(
        "RustyRecords",
        options,
        Box::new(|context| Ok(Box::new(app::RustyRecordsApp::new(context)))),
    )
}

#[cfg(not(windows))]
fn main() {
    eprintln!("RustyRecords currently supports Windows only.");
}
