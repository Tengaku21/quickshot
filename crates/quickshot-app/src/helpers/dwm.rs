use std::ffi::c_void;
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

const DWMWA_TRANSITIONS_FORCEDISABLED: u32 = 3;

#[link(name = "dwmapi")]
unsafe extern "system" {
    fn DwmSetWindowAttribute(
        hwnd: *mut c_void,
        dw_attribute: u32,
        pv_attribute: *const c_void,
        cb_attribute: u32,
    ) -> i32;
}

/// Disable Windows 11 DWM open/close zoom-in animations so the frozen overlay appears instantaneously.
pub fn disable_window_animations(window: &Window) {
    let Ok(handle) = window.window_handle() else {
        return;
    };
    if let RawWindowHandle::Win32(win32) = handle.as_raw() {
        let disabled: i32 = 1;
        unsafe {
            DwmSetWindowAttribute(
                win32.hwnd.get() as *mut c_void,
                DWMWA_TRANSITIONS_FORCEDISABLED,
                &disabled as *const i32 as *const c_void,
                std::mem::size_of::<i32>() as u32,
            );
        }
    }
}
