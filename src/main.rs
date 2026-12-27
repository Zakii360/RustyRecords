#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
mod app;
#[cfg(windows)]
mod capture;
#[cfg(windows)]
mod diagnostics;
#[cfg(windows)]
mod editor;
#[cfg(windows)]
mod geometry;
#[cfg(windows)]
mod hotkeys;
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
mod updates;

#[cfg(windows)]
fn main() -> eframe::Result<()> {
    diagnostics::install();

    match updates::resume_from_args() {
        Ok(true) => return Ok(()),
        Ok(false) => {}
        Err(error) => {
            diagnostics::write(&format!("Could not resume the application update: {error}"))
        }
    }

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("RustyRecords")
            .with_inner_size([1120.0, 760.0])
            .with_min_inner_size([900.0, 650.0]),
        ..Default::default()
    };

    let result = eframe::run_native(
        "RustyRecords",
        options,
        Box::new(|context| Ok(Box::new(app::RustyRecordsApp::new(context)))),
    );

    if let Err(error) = &result {
        diagnostics::write(&format!("The application window failed: {error}"));
    }

    result
}

#[cfg(not(windows))]
fn main() {
    eprintln!("RustyRecords currently supports Windows only.");
}
