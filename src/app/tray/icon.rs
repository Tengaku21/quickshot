use image::imageops::FilterType;
use tray_icon::Icon as TrayIconImage;
use winit::window::Icon as WindowIcon;

const LOGO_PNG: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/quickshot.png"));

fn load_icon_rgba(size: u32) -> Result<(Vec<u8>, u32, u32), String> {
    let img = image::load_from_memory(LOGO_PNG)
        .map_err(|e| format!("Failed to decode embedded logo: {e}"))?
        .resize_exact(size, size, FilterType::Lanczos3)
        .to_rgba8();
    Ok((img.into_raw(), size, size))
}

pub fn create_tray_icon() -> Result<TrayIconImage, String> {
    let (rgba, w, h) = load_icon_rgba(64)?;
    TrayIconImage::from_rgba(rgba, w, h).map_err(|e| format!("Failed to create tray icon: {e}"))
}

pub fn create_window_icon() -> Option<WindowIcon> {
    let (rgba, w, h) = load_icon_rgba(64).ok()?;
    WindowIcon::from_rgba(rgba, w, h).ok()
}
