#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlId {
    HotkeyBox,
    BrowseFolder,
    ToggleAutoCopy,
    OpenFolder,
    Save,
    Cancel,
}

pub struct HitBox {
    pub id: ControlId,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl HitBox {
    pub fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }
}

pub const CONTROLS: &[HitBox] = &[
    HitBox { id: ControlId::HotkeyBox, x: 150, y: 56, w: 310, h: 30 },
    HitBox { id: ControlId::BrowseFolder, x: 374, y: 98, w: 86, h: 30 },
    HitBox { id: ControlId::ToggleAutoCopy, x: 20, y: 144, w: 440, h: 24 },
    HitBox { id: ControlId::OpenFolder, x: 20, y: 186, w: 104, h: 30 },
    HitBox { id: ControlId::Save, x: 304, y: 186, w: 74, h: 30 },
    HitBox { id: ControlId::Cancel, x: 386, y: 186, w: 74, h: 30 },
];
