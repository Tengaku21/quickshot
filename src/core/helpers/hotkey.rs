use crate::core::structs::HotkeySpec;
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use std::str::FromStr;

#[cfg(windows)]
#[link(name = "user32")]
unsafe extern "system" {
    fn VkKeyScanW(ch: u16) -> i16;
}

pub fn to_global_hotkey(spec: &HotkeySpec) -> Result<HotKey, String> {
    let code = Code::from_str(&spec.key)
        .map_err(|_| format!("Unsupported hotkey key: '{}'", spec.key))?;

    let mut mods = Modifiers::empty();
    if spec.ctrl {
        mods |= Modifiers::CONTROL;
    }
    if spec.alt {
        mods |= Modifiers::ALT;
    }
    if spec.shift {
        mods |= Modifiers::SHIFT;
    }
    if spec.super_key {
        mods |= Modifiers::SUPER;
    }

    let modifiers = if mods.is_empty() { None } else { Some(mods) };
    Ok(HotKey::new(modifiers, code))
}

/// Resolve a typed character (e.g. `'#'`, `'+'`, `'Ã¤'`) on the user's active Windows keyboard layout
/// to the `global_hotkey::hotkey::Code` name that maps to that exact Windows `VK_*` code.
#[cfg(windows)]
pub fn char_to_layout_code_name(ch: char) -> Option<&'static str> {
    let mut utf16 = [0u16; 2];
    let encoded = ch.encode_utf16(&mut utf16);
    if encoded.len() != 1 {
        return None;
    }
    let res = unsafe { VkKeyScanW(encoded[0]) };
    if res == -1 {
        return None;
    }
    let vk = (res & 0xFF) as u16;
    vk_to_global_hotkey_code(vk)
}

#[cfg(not(windows))]
pub fn char_to_layout_code_name(_ch: char) -> Option<&'static str> {
    None
}

// global-hotkey's Windows backend hardcodes a US-QWERTY Code -> VK_OEM_* table,
// so we map the layout's actual Windows VK back to the matching Code name.
// maybe scuffed, who knows.
fn vk_to_global_hotkey_code(vk: u16) -> Option<&'static str> {
    Some(match vk {
        0x30 => "Digit0",
        0x31 => "Digit1",
        0x32 => "Digit2",
        0x33 => "Digit3",
        0x34 => "Digit4",
        0x35 => "Digit5",
        0x36 => "Digit6",
        0x37 => "Digit7",
        0x38 => "Digit8",
        0x39 => "Digit9",
        0x41 => "KeyA",
        0x42 => "KeyB",
        0x43 => "KeyC",
        0x44 => "KeyD",
        0x45 => "KeyE",
        0x46 => "KeyF",
        0x47 => "KeyG",
        0x48 => "KeyH",
        0x49 => "KeyI",
        0x4A => "KeyJ",
        0x4B => "KeyK",
        0x4C => "KeyL",
        0x4D => "KeyM",
        0x4E => "KeyN",
        0x4F => "KeyO",
        0x50 => "KeyP",
        0x51 => "KeyQ",
        0x52 => "KeyR",
        0x53 => "KeyS",
        0x54 => "KeyT",
        0x55 => "KeyU",
        0x56 => "KeyV",
        0x57 => "KeyW",
        0x58 => "KeyX",
        0x59 => "KeyY",
        0x5A => "KeyZ",
        0xBA => "Semicolon",
        0xBB => "Equal",
        0xBC => "Comma",
        0xBD => "Minus",
        0xBE => "Period",
        0xBF => "Slash",
        0xC0 => "Backquote",
        0xDB => "BracketLeft",
        0xDC => "Backslash",
        0xDD => "BracketRight",
        0xDE => "Quote",
        _ => return None,
    })
}
