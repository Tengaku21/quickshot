use quickshot_core::structs::Tool;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolbarAction {
    Tool(Tool),
    Color(usize),
    CycleStroke,
    Undo,
    Copy,
    Save,
    Cancel,
}

#[derive(Debug, Clone, Copy)]
pub struct ButtonRect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub action: ToolbarAction,
    pub label: &'static str,
}

impl ButtonRect {
    pub fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }
}

pub struct ToolbarLayout {
    pub bar_x: i32,
    pub bar_y: i32,
    pub bar_w: i32,
    pub bar_h: i32,
    pub scale: f32,
    pub buttons: Vec<ButtonRect>,
}

