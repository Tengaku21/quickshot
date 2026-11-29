use crate::core::config::default_save_dir;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HotkeySpec {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub super_key: bool,
    pub key: String,
    #[serde(default)]
    pub label: Option<String>,
}

impl Default for HotkeySpec {
    fn default() -> Self {
        Self {
            ctrl: false,
            alt: false,
            shift: false,
            super_key: false,
            key: "PrintScreen".to_string(),
            label: None,
        }
    }
}

impl HotkeySpec {
    pub fn display(&self) -> String {
        let mut parts: Vec<&str> = Vec::new();
        if self.ctrl {
            parts.push("Ctrl");
        }
        if self.alt {
            parts.push("Alt");
        }
        if self.shift {
            parts.push("Shift");
        }
        if self.super_key {
            parts.push("Win");
        }
        let nice_key = self
            .label
            .as_deref()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| {
                self.key
                    .strip_prefix("Key")
                    .or_else(|| self.key.strip_prefix("Digit"))
                    .unwrap_or(&self.key)
            });
        parts.push(nice_key);
        parts.join(" + ")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Config {
    pub hotkey: HotkeySpec,
    pub save_dir: PathBuf,
    pub auto_copy_on_save: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            hotkey: HotkeySpec::default(),
            save_dir: default_save_dir(),
            auto_copy_on_save: true,
        }
    }
}
