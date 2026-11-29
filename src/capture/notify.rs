use crate::capture::shell::reveal_file_in_explorer;
use std::path::Path;
use std::sync::Once;
use tauri_winrt_notification::{Duration, Toast};
use winreg::RegKey;
use winreg::enums::HKEY_CURRENT_USER;

const APP_ID: &str = "Quickshot.App";
static REGISTER_AUMID: Once = Once::new();

/// Register Quickshot's AppUserModelID in HKCU so Windows shows "Quickshot" (not "PowerShell")
/// as the notification sender, without requiring admin privileges or an MSIX package.
fn ensure_aumid_registered() {
    REGISTER_AUMID.call_once(|| {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let key_path = format!("Software\\Classes\\AppUserModelId\\{APP_ID}");
        if let Ok((key, _)) = hkcu.create_subkey(&key_path) {
            let _ = key.set_value("DisplayName", &"Quickshot");
        }
    });
}

pub fn notify_screenshot_saved(path: &Path, copied_to_clipboard: bool) {
    ensure_aumid_registered();

    let saved_path = path.to_path_buf();
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string_lossy().to_string());

    let line2 = if copied_to_clipboard {
        "Saved & copied to clipboard â€” Click to show in folder"
    } else {
        "Click to show in folder"
    };

    std::thread::spawn(move || {
        let _ = Toast::new(APP_ID)
            .title("Screenshot Saved")
            .text1(&file_name)
            .text2(line2)
            .duration(Duration::Short)
            .on_activated(move |_| {
                reveal_file_in_explorer(&saved_path);
                Ok(())
            })
            .show();
    });
}
