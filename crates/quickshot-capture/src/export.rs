use chrono::Local;
use image::RgbaImage;
use std::fs;
use std::path::{Path, PathBuf};

pub fn save_png(save_dir: &Path, image: &RgbaImage) -> Result<PathBuf, String> {
    fs::create_dir_all(save_dir).map_err(|e| format!("Failed to create save directory: {e}"))?;

    let stamp = Local::now().format("quickshot_%Y-%m-%d_%H-%M-%S").to_string();
    let mut path = save_dir.join(format!("{stamp}.png"));
    let mut counter = 1u32;
    while path.exists() {
        path = save_dir.join(format!("{stamp}_{counter}.png"));
        counter += 1;
    }

    image
        .save(&path)
        .map_err(|e| format!("Failed to save PNG: {e}"))?;
    Ok(path)
}
