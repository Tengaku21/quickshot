pub mod annotation;
pub mod config;
pub mod screen;

pub use annotation::{Annotation, COLOR_PALETTE, Tool};
pub use config::{Config, HotkeySpec};
pub use screen::{CapturedScreen, MonitorInfo, ResizeHandle, Selection};
