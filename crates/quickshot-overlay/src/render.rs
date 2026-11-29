use crate::structs::{DragMode, OverlaySession};
use image::imageops;
use quickshot_core::helpers::draw::{
    blit_premul_rgba_to_u32, draw_rounded_rect, draw_text_rgba, fill_rect_u32, measure_text_width,
    rgba_to_softbuffer,
};
use quickshot_editor::render_annotations_onto_image;
use tiny_skia::{Color, Pixmap};

const BORDER_BLUE: u32 = 0x003B82F6;
const HANDLE_BLUE: u32 = 0x002563EB;
const WHITE: u32 = 0x00FFFFFF;

impl OverlaySession {
    pub fn render_into(&mut self, dst_u32: &mut [u32]) {
        let w = self.screen.width() as i32;
        let h = self.screen.height() as i32;
        let copy_len = dst_u32.len().min(self.dimmed_u32.len());

        dst_u32[..copy_len].copy_from_slice(&self.dimmed_u32[..copy_len]);

        if let Some(sel) = self.selection.filter(|s| s.is_valid()) {
            let l = sel.left.clamp(0, w);
            let r = sel.right.clamp(0, w);
            let t = sel.top.clamp(0, h);
            let b = sel.bottom.clamp(0, h);
            let sw = (r - l) as u32;
            let sh = (b - t) as u32;

            if sw > 0 && sh > 0 {
                let has_anns = !self.annotations.is_empty()
                    || self.in_progress.is_some()
                    || self.active_text.is_some();

                if !has_anns {
                    for y in t..b {
                        let start = (y * w + l) as usize;
                        let end = (y * w + r) as usize;
                        if end <= copy_len {
                            dst_u32[start..end].copy_from_slice(&self.bright_u32[start..end]);
                        }
                    }
                } else {
                    let mut cropped =
                        imageops::crop_imm(&self.screen.image, l as u32, t as u32, sw, sh)
                            .to_image();
                    render_annotations_onto_image(
                        &mut cropped,
                        l as f32,
                        t as f32,
                        &self.annotations,
                        self.in_progress.as_ref(),
                        self.active_text.as_ref(),
                    );
                    let raw = cropped.as_raw();
                    for row in 0..(sh as usize) {
                        let dy = (t as usize) + row;
                        let dst_start = dy * (w as usize) + (l as usize);
                        let dst_end = dst_start + (sw as usize);
                        if dst_end <= copy_len {
                            let src_start = row * (sw as usize) * 4;
                            rgba_to_softbuffer(
                                &raw[src_start..src_start + (sw as usize) * 4],
                                &mut dst_u32[dst_start..dst_end],
                            );
                        }
                    }
                }
            }

            fill_rect_u32(dst_u32, w, h, l, t, r - l, 2, BORDER_BLUE);
            fill_rect_u32(dst_u32, w, h, l, b - 2, r - l, 2, BORDER_BLUE);
            fill_rect_u32(dst_u32, w, h, l, t, 2, b - t, BORDER_BLUE);
            fill_rect_u32(dst_u32, w, h, r - 2, t, 2, b - t, BORDER_BLUE);

            if !matches!(self.drag_mode, DragMode::Creating { .. }) {
                for (_, hx, hy) in sel.resize_handles() {
                    fill_rect_u32(dst_u32, w, h, hx - 5, hy - 5, 10, 10, HANDLE_BLUE);
                    fill_rect_u32(dst_u32, w, h, hx - 3, hy - 3, 6, 6, WHITE);
                }
            }

            let badge = format!("{} × {}", sel.width(), sel.height());
            let bx = sel.left.clamp(8, (w - 110).max(8));
            let by = if sel.top >= 30 { sel.top - 26 } else { sel.top + 6 };
            blit_pill_text(dst_u32, w, h, bx, by, &badge, 13.0);

            if let Some(tb) = self.toolbar() {
                let can_undo = !self.annotations.is_empty() || self.active_text.is_some();
                if let Some(pm) = tb.render_pixmap(
                    self.active_tool,
                    self.active_color_idx,
                    self.stroke_idx,
                    self.rect_filled,
                    self.hovered_action,
                    can_undo,
                ) {
                    blit_premul_rgba_to_u32(
                        dst_u32,
                        w,
                        h,
                        tb.bar_x,
                        tb.bar_y,
                        pm.data(),
                        tb.bar_w,
                        tb.bar_h,
                    );
                }
                if let Some(label) = self.hovered_label {
                    let tooltip = if self.hovered_action == Some(quickshot_editor::ToolbarAction::Tool(quickshot_core::structs::Tool::Rectangle)) {
                        if self.rect_filled {
                            "Rectangle (Filled — click for outline)"
                        } else {
                            "Rectangle (Outline — click to fill)"
                        }
                    } else {
                        label
                    };
                    let ty = if tb.bar_y + tb.bar_h + 26 < h {
                        tb.bar_y + tb.bar_h + 4
                    } else {
                        tb.bar_y - 24
                    };
                    blit_pill_text(dst_u32, w, h, tb.bar_x, ty, tooltip, 12.0);
                }
            }
        } else {
            let hint = "Drag to select area  •  Esc to cancel";
            let pw = (measure_text_width(hint, 13.5) + 24.0).ceil() as i32;
            let p = self.screen.primary_rect;
            let hx = p.left + (p.width() - pw) / 2;
            let hy = p.top + 18;
            blit_pill_text(dst_u32, w, h, hx, hy, hint, 13.5);
        }
    }
}

fn blit_pill_text(dst_u32: &mut [u32], dst_w: i32, dst_h: i32, x: i32, y: i32, text: &str, size: f32) {
    let pw = (measure_text_width(text, size) + 18.0).ceil().max(48.0) as u32;
    let ph = (size + 10.0).ceil() as u32;
    let Some(mut pm) = Pixmap::new(pw, ph) else {
        return;
    };
    draw_rounded_rect(
        &mut pm.as_mut(),
        0.0,
        0.0,
        pw as f32,
        ph as f32,
        5.0,
        Color::from_rgba8(24, 24, 30, 228),
    );
    draw_text_rgba(pm.data_mut(), pw, ph, 9.0, 4.0, text, [248, 248, 252], size, false);
    blit_premul_rgba_to_u32(dst_u32, dst_w, dst_h, x, y, pm.data(), pw as i32, ph as i32);
}
