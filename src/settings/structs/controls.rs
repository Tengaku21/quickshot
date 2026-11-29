#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlId {
    HotkeyBox,
    BrowseFolder,
    ToggleAutoCopy,
    OpenFolder,
    Save,
    Cancel,
}

#[derive(Debug, Clone, Copy)]
pub struct LayoutRect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

#[derive(Debug, Clone, Copy)]
pub struct HitBox {
    pub id: ControlId,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl HitBox {
    pub const fn new(id: ControlId, rect: LayoutRect) -> Self {
        Self {
            id,
            x: rect.x,
            y: rect.y,
            w: rect.w,
            h: rect.h,
        }
    }

    pub fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }
}

pub const PAD_X: i32 = 20;
pub const TITLE_Y: i32 = 16;
pub const CONTENT_W: i32 = 440;
pub const FIELD_X: i32 = 150;
pub const FIELD_W: i32 = PAD_X + CONTENT_W - FIELD_X;
pub const ROW_H: i32 = 30;
pub const ROW_GAP: i32 = 12;
pub const BTN_GAP: i32 = 8;
pub const CHECKBOX_SIZE: i32 = 16;
pub const CHECKBOX_ROW_H: i32 = 24;

const HOTKEY_Y: i32 = 56;
const FOLDER_Y: i32 = HOTKEY_Y + ROW_H + ROW_GAP;
const AUTO_COPY_Y: i32 = FOLDER_Y + ROW_H + 16;
const SEPARATOR_Y: i32 = AUTO_COPY_Y + CHECKBOX_ROW_H + 8;
const FOOTER_Y: i32 = SEPARATOR_Y + 10;

const BROWSE_W: i32 = 86;
const OPEN_FOLDER_W: i32 = 104;
const ACTION_BTN_W: i32 = 74;
const FOLDER_GAP: i32 = 6;

pub const SETTINGS_WIDTH: u32 = (PAD_X * 2 + CONTENT_W) as u32;
pub const SETTINGS_HEIGHT: u32 = (FOOTER_Y + ROW_H + 16) as u32;

pub const HOTKEY_BOX: LayoutRect = LayoutRect { x: FIELD_X, y: HOTKEY_Y, w: FIELD_W, h: ROW_H };
pub const BROWSE_BTN: LayoutRect = LayoutRect { x: PAD_X + CONTENT_W - BROWSE_W, y: FOLDER_Y, w: BROWSE_W, h: ROW_H };
pub const FOLDER_BOX: LayoutRect = LayoutRect { x: FIELD_X, y: FOLDER_Y, w: BROWSE_BTN.x - FIELD_X - FOLDER_GAP, h: ROW_H };
pub const AUTO_COPY_ROW: LayoutRect = LayoutRect { x: PAD_X, y: AUTO_COPY_Y, w: CONTENT_W, h: CHECKBOX_ROW_H };
pub const SEPARATOR: LayoutRect = LayoutRect { x: PAD_X, y: SEPARATOR_Y, w: CONTENT_W, h: 1 };
pub const OPEN_FOLDER_BTN: LayoutRect = LayoutRect { x: PAD_X, y: FOOTER_Y, w: OPEN_FOLDER_W, h: ROW_H };
pub const CANCEL_BTN: LayoutRect = LayoutRect { x: PAD_X + CONTENT_W - ACTION_BTN_W, y: FOOTER_Y, w: ACTION_BTN_W, h: ROW_H };
pub const SAVE_BTN: LayoutRect = LayoutRect { x: CANCEL_BTN.x - BTN_GAP - ACTION_BTN_W, y: FOOTER_Y, w: ACTION_BTN_W, h: ROW_H };

pub const CONTROLS: &[HitBox] = &[
    HitBox::new(ControlId::HotkeyBox, HOTKEY_BOX),
    HitBox::new(ControlId::BrowseFolder, BROWSE_BTN),
    HitBox::new(ControlId::ToggleAutoCopy, AUTO_COPY_ROW),
    HitBox::new(ControlId::OpenFolder, OPEN_FOLDER_BTN),
    HitBox::new(ControlId::Save, SAVE_BTN),
    HitBox::new(ControlId::Cancel, CANCEL_BTN),
];
