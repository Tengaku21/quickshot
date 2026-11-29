use crate::editor::structs::{ToolbarAction, ToolbarLayout};
use crate::editor::toolbar::icons::draw_button_icon;
use crate::core::helpers::draw::{draw_rounded_rect, stroke_rounded_rect};
use crate::core::structs::{COLOR_PALETTE, Tool};
use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Transform};

impl ToolbarLayout {
    pub fn render_pixmap(
        &self,
        active_tool: Tool,
        active_color_idx: usize,
        stroke_idx: usize,
        rect_filled: bool,
        hovered: Option<ToolbarAction>,
        can_undo: bool,
    ) -> Option<Pixmap> {
        let mut pixmap = Pixmap::new(self.bar_w as u32, self.bar_h as u32)?;
        let mut pm = pixmap.as_mut();
        let ox = self.bar_x as f32;
        let oy = self.bar_y as f32;
        let s = self.scale;
        let border_w = s.max(1.0);
        let half_bw = border_w * 0.5;

        draw_rounded_rect(
            &mut pm,
            0.0,
            0.0,
            self.bar_w as f32,
            self.bar_h as f32,
            8.0 * s,
            Color::from_rgba8(28, 28, 34, 240),
        );
        stroke_rounded_rect(
            &mut pm,
            half_bw,
            half_bw,
            self.bar_w as f32 - border_w,
            self.bar_h as f32 - border_w,
            8.0 * s,
            Color::from_rgba8(85, 85, 98, 225),
            border_w,
        );

        for btn in &self.buttons {
            let is_hover = hovered == Some(btn.action);
            let is_active = matches!(btn.action, ToolbarAction::Tool(t) if t == active_tool);
            let bx = btn.x as f32 - ox;
            let by = btn.y as f32 - oy;

            match btn.action {
                ToolbarAction::Color(idx) => {
                    let c = COLOR_PALETTE[idx];
                    let cx = bx + btn.w as f32 * 0.5;
                    let cy = by + btn.h as f32 * 0.5;
                    let r = (if idx == active_color_idx { 6.5 } else { 5.2 }) * s;
                    if let Some(ring) = PathBuilder::from_circle(
                        cx,
                        cy,
                        if idx == active_color_idx || is_hover {
                            r + 2.0 * s
                        } else {
                            r + 1.0 * s
                        },
                    ) {
                        let mut p = Paint::default();
                        p.set_color(if idx == active_color_idx || is_hover {
                            Color::WHITE
                        } else {
                            Color::from_rgba8(255, 255, 255, 95)
                        });
                        p.anti_alias = true;
                        pm.fill_path(&ring, &p, FillRule::Winding, Transform::identity(), None);
                    }
                    if let Some(dot) = PathBuilder::from_circle(cx, cy, r) {
                        let mut p = Paint::default();
                        p.set_color(Color::from_rgba8(c[0], c[1], c[2], 255));
                        p.anti_alias = true;
                        pm.fill_path(&dot, &p, FillRule::Winding, Transform::identity(), None);
                    }
                }
                _ => {
                    if is_active {
                        draw_rounded_rect(
                            &mut pm,
                            bx,
                            by,
                            btn.w as f32,
                            btn.h as f32,
                            5.0 * s,
                            Color::from_rgba8(59, 130, 246, 230),
                        );
                    } else if is_hover {
                        let bg = match btn.action {
                            ToolbarAction::Save => Color::from_rgba8(34, 197, 94, 190),
                            ToolbarAction::Cancel => Color::from_rgba8(239, 68, 68, 190),
                            _ => Color::from_rgba8(68, 68, 80, 230),
                        };
                        draw_rounded_rect(&mut pm, bx, by, btn.w as f32, btn.h as f32, 5.0 * s, bg);
                    }

                    let alpha = if btn.action == ToolbarAction::Undo && !can_undo { 90 } else { 245 };
                    let icon_color = match btn.action {
                        ToolbarAction::Save => Color::from_rgba8(134, 239, 172, alpha),
                        ToolbarAction::Cancel => Color::from_rgba8(252, 165, 165, alpha),
                        _ => Color::from_rgba8(240, 240, 246, alpha),
                    };
                    draw_button_icon(&mut pm, btn, ox, oy, icon_color, stroke_idx, rect_filled, s);
                }
            }
        }

        Some(pixmap)
    }
}
