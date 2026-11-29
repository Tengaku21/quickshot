#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Select,
    Pen,
    Arrow,
    Rectangle,
    Highlighter,
    Blur,
    Text,
}

pub const COLOR_PALETTE: [[u8; 3]; 7] = [
    [239, 68, 68],
    [249, 115, 22],
    [250, 204, 21],
    [34, 197, 94],
    [59, 130, 246],
    [255, 255, 255],
    [0, 0, 0],
];

#[derive(Debug, Clone)]
pub enum Annotation {
    Pen {
        points: Vec<(f32, f32)>,
        color: [u8; 3],
        width: f32,
    },
    Arrow {
        start: (f32, f32),
        end: (f32, f32),
        color: [u8; 3],
        width: f32,
    },
    Rectangle {
        start: (f32, f32),
        end: (f32, f32),
        color: [u8; 3],
        width: f32,
        filled: bool,
    },
    Highlighter {
        points: Vec<(f32, f32)>,
        color: [u8; 3],
        width: f32,
    },
    Blur {
        start: (f32, f32),
        end: (f32, f32),
        block_size: i32,
    },
    Text {
        pos: (f32, f32),
        text: String,
        color: [u8; 3],
        font_size: i32,
    },
}
