use std::backtrace::Backtrace;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn install() {
    std::panic::set_hook(Box::new(|panic| {
        let message = format!(
            "Application panic: {panic}\n{}",
            Backtrace::force_capture()
        );
        write(&message);
    }));
}

pub fn open_log_folder() -> Result<(), String> {
    let profile = std::env::var_os("LOCALAPPDATA")
        .ok_or_else(|| "Windows did not provide a local application data folder".to_owned())?;
    let directory = PathBuf::from(profile)
        .join("RustyRecords")
        .join("logs");

    fs::create_dir_all(&directory)
        .map_err(|error| format!("Could not create the diagnostics folder: {error}"))?;

    std::process::Command::new("explorer.exe")
        .arg(&directory)
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("Could not open the diagnostics folder: {error}"))
}

pub fn write(message: &str) {
    let Some(profile) = std::env::var_os("LOCALAPPDATA") else {
        return;
    };

    let directory = PathBuf::from(profile)
        .join("RustyRecords")
        .join("logs");

    if fs::create_dir_all(&directory).is_err() {
        return;
    }

    let path = directory.join("rustyrecords.log");
    if fs::metadata(&path).is_ok_and(|metadata| metadata.len() > 5 * 1024 * 1024) {
        let backup = directory.join("rustyrecords.previous.log");
        let _ = fs::remove_file(&backup);
        let _ = fs::rename(&path, backup);
    }

    let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) else {
        return;
    };

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    let _ = writeln!(file, "[{timestamp}] {message}");
}
