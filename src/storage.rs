use anyhow::{Context, Result};
use image::RgbaImage;
use std::borrow::Cow;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn output_path(extension: &str) -> Result<PathBuf> {
    let home = env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .context("Windows did not provide a user profile directory")?;
    let directory = home.join("Pictures").join("RustyRecords");
    fs::create_dir_all(&directory).context("Could not create the RustyRecords output folder")?;

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();

    Ok(directory.join(format!("Capture-{timestamp}.{extension}")))
}

pub fn save_png(image: &RgbaImage) -> Result<PathBuf> {
    let path = output_path("png")?;
    image.save(&path).context("Could not write the PNG file")?;
    Ok(path)
}

pub fn copy_to_clipboard(image: &RgbaImage) -> Result<()> {
    let mut clipboard =
        arboard::Clipboard::new().context("Could not open the Windows clipboard")?;

    clipboard
        .set_image(arboard::ImageData {
            width: image.width() as usize,
            height: image.height() as usize,
            bytes: Cow::Owned(image.as_raw().clone()),
        })
        .context("Could not copy the image to the clipboard")
}
