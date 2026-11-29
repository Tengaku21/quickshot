use crate::structs::{ButtonRect, ToolbarAction, ToolbarLayout};
use quickshot_core::structs::{COLOR_PALETTE, Tool};

const BTN: i32 = 30;
const GAP: i32 = 3;
const PAD_X: i32 = 6;
const PAD_Y: i32 = 5;
const SEP: i32 = 9;
const SWATCH: i32 = 16;
const SWATCH_GAP: i32 = 4;

impl ToolbarLayout {
    pub fn compute(sel_top: i32, sel_right: i32, sel_bottom: i32, sw: i32, sh: i32) -> Self {
        let tools: &[(ToolbarAction, &str)] = &[
            (ToolbarAction::Tool(Tool::Select), "Select / Move"),
            (ToolbarAction::Tool(Tool::Pen), "Pen"),
            (ToolbarAction::Tool(Tool::Arrow), "Arrow"),
            (ToolbarAction::Tool(Tool::Rectangle), "Rectangle"),
            (ToolbarAction::Tool(Tool::Highlighter), "Highlighter"),
            (ToolbarAction::Tool(Tool::Blur), "Blur / Pixelate"),
            (ToolbarAction::Tool(Tool::Text), "Text"),
            (ToolbarAction::CycleStroke, "Stroke Width"),
            (ToolbarAction::Undo, "Undo (Ctrl+Z)"),
        ];
        let actions: &[(ToolbarAction, &str)] = &[
            (ToolbarAction::Copy, "Copy (Ctrl+C)"),
            (ToolbarAction::Save, "Save (Ctrl+S)"),
            (ToolbarAction::Cancel, "Cancel (Esc)"),
        ];

        let tools_w = tools.len() as i32 * BTN + (tools.len() as i32 - 1) * GAP;
        let colors_w =
            COLOR_PALETTE.len() as i32 * SWATCH + (COLOR_PALETTE.len() as i32 - 1) * SWATCH_GAP;
        let acts_w = actions.len() as i32 * BTN + (actions.len() as i32 - 1) * GAP;

        let bar_w = PAD_X * 2 + tools_w + SEP + colors_w + SEP + acts_w;
        let bar_h = PAD_Y * 2 + BTN;
        let bar_x = (sel_right - bar_w).clamp(8, (sw - bar_w - 8).max(8));
        let bar_y = if sel_bottom + 8 + bar_h <= sh - 4 {
            sel_bottom + 8
        } else if sel_top - 8 - bar_h >= 4 {
            sel_top - 8 - bar_h
        } else {
            (sel_bottom - bar_h - 8).clamp(8, (sh - bar_h - 8).max(8))
        };

        let mut buttons = Vec::with_capacity(tools.len() + COLOR_PALETTE.len() + actions.len());
        let mut cx = bar_x + PAD_X;
        let cy = bar_y + PAD_Y;

        for &(action, label) in tools {
            buttons.push(ButtonRect { x: cx, y: cy, w: BTN, h: BTN, action, label });
            cx += BTN + GAP;
        }
        cx = cx - GAP + SEP;

        let sy = bar_y + (bar_h - SWATCH) / 2;
        for idx in 0..COLOR_PALETTE.len() {
            buttons.push(ButtonRect {
                x: cx,
                y: sy,
                w: SWATCH,
                h: SWATCH,
                action: ToolbarAction::Color(idx),
                label: "Color",
            });
            cx += SWATCH + SWATCH_GAP;
        }
        cx = cx - SWATCH_GAP + SEP;

        for &(action, label) in actions {
            buttons.push(ButtonRect { x: cx, y: cy, w: BTN, h: BTN, action, label });
            cx += BTN + GAP;
        }

        Self { bar_x, bar_y, bar_w, bar_h, buttons }
    }

    pub fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.bar_x
            && px < self.bar_x + self.bar_w
            && py >= self.bar_y
            && py < self.bar_y + self.bar_h
    }

    pub fn hit_test(&self, px: i32, py: i32) -> Option<&ButtonRect> {
        self.buttons.iter().find(|b| b.contains(px, py))
    }
}
