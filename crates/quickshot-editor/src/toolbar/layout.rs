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
    pub fn compute(
        sel_top: i32,
        sel_right: i32,
        sel_bottom: i32,
        sw: i32,
        sh: i32,
        scale: f32,
    ) -> Self {
        let s = if scale.is_finite() { scale.clamp(1.0, 4.0) } else { 1.0 };
        let sc = |v: i32| -> i32 { (v as f32 * s).round().max(1.0) as i32 };

        let btn = sc(BTN);
        let gap = sc(GAP);
        let pad_x = sc(PAD_X);
        let pad_y = sc(PAD_Y);
        let sep = sc(SEP);
        let swatch = sc(SWATCH);
        let swatch_gap = sc(SWATCH_GAP);
        let margin = sc(8);
        let edge_pad = sc(4);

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

        let tools_w = tools.len() as i32 * btn + (tools.len() as i32 - 1) * gap;
        let colors_w =
            COLOR_PALETTE.len() as i32 * swatch + (COLOR_PALETTE.len() as i32 - 1) * swatch_gap;
        let acts_w = actions.len() as i32 * btn + (actions.len() as i32 - 1) * gap;

        let bar_w = pad_x * 2 + tools_w + sep + colors_w + sep + acts_w;
        let bar_h = pad_y * 2 + btn;
        let bar_x = (sel_right - bar_w).clamp(margin, (sw - bar_w - margin).max(margin));
        let bar_y = if sel_bottom + margin + bar_h <= sh - edge_pad {
            sel_bottom + margin
        } else if sel_top - margin - bar_h >= edge_pad {
            sel_top - margin - bar_h
        } else {
            (sel_bottom - bar_h - margin).clamp(margin, (sh - bar_h - margin).max(margin))
        };

        let mut buttons = Vec::with_capacity(tools.len() + COLOR_PALETTE.len() + actions.len());
        let mut cx = bar_x + pad_x;
        let cy = bar_y + pad_y;

        for &(action, label) in tools {
            buttons.push(ButtonRect { x: cx, y: cy, w: btn, h: btn, action, label });
            cx += btn + gap;
        }
        cx = cx - gap + sep;

        let sy = bar_y + (bar_h - swatch) / 2;
        for idx in 0..COLOR_PALETTE.len() {
            buttons.push(ButtonRect {
                x: cx,
                y: sy,
                w: swatch,
                h: swatch,
                action: ToolbarAction::Color(idx),
                label: "Color",
            });
            cx += swatch + swatch_gap;
        }
        cx = cx - swatch_gap + sep;

        for &(action, label) in actions {
            buttons.push(ButtonRect { x: cx, y: cy, w: btn, h: btn, action, label });
            cx += btn + gap;
        }

        Self { bar_x, bar_y, bar_w, bar_h, scale: s, buttons }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scales_toolbar_dimensions_and_renders() {
        let tb1 = ToolbarLayout::compute(100, 1200, 600, 1920, 1080, 1.0);
        let tb2 = ToolbarLayout::compute(200, 2400, 1200, 3840, 2160, 2.0);

        assert_eq!(tb2.bar_h, tb1.bar_h * 2);
        assert_eq!(tb2.bar_w, tb1.bar_w * 2);
        assert_eq!(tb2.buttons[0].w, tb1.buttons[0].w * 2);
        assert!(tb2.render_pixmap(Tool::Select, 0, 1, false, None, true).is_some());

        let tb15 = ToolbarLayout::compute(150, 1800, 900, 2560, 1440, 1.5);
        assert!(tb15.bar_w > tb1.bar_w && tb15.bar_w < tb2.bar_w);
        assert!(tb15.render_pixmap(Tool::Rectangle, 2, 0, true, Some(ToolbarAction::Save), false).is_some());
    }
}
