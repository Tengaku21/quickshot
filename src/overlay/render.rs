use crate::core::helpers::draw::{
    blit_premul_rgba_to_u32, draw_rounded_rect, draw_text_rgba, fill_rect_u32, measure_text_width,
    rgba_to_softbuffer,
};
use crate::core::structs::Selection;
use crate::editor::render_annotations_onto_image;
use crate::overlay::structs::{CommittedCache, DragMode, OverlaySession};
use image::imageops;
use tiny_skia::{Color, Pixmap};

const BORDER_BLUE: u32 = 0x003B82F6;
const HANDLE_BLUE: u32 = 0x002563EB;
const WHITE: u32 = 0x00FFFFFF;

impl OverlaySession {
    fn ensure_committed_cache(&mut self, rect: Selection) {
        if self
            .committed_cache
            .as_ref()
            .is_some_and(|c| c.rect == rect && c.rev == self.annotations_rev)
        {
            return;
        }
        let sw = rect.width() as u32;
        let sh = rect.height() as u32;
        let mut rgba =
            imageops::crop_imm(&self.screen.image, rect.left as u32, rect.top as u32, sw, sh)
                .to_image();
        if !self.annotations.is_empty() {
            render_annotations_onto_image(
                &mut rgba,
                rect.left as f32,
                rect.top as f32,
                &self.annotations,
                None,
                None,
            );
        }
        let mut u32_buf = vec![0u32; (sw as usize) * (sh as usize)];
        rgba_to_softbuffer(rgba.as_raw(), &mut u32_buf);
        let scratch = rgba.clone();

        self.committed_cache = Some(CommittedCache {
            rect,
            rev: self.annotations_rev,
            rgba,
            u32_buf,
            scratch,
        });
    }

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
                    let clamped = Selection { left: l, top: t, right: r, bottom: b };
                    self.ensure_committed_cache(clamped);
                    let cache = self.committed_cache.as_mut().unwrap();

                    if self.in_progress.is_none() && self.active_text.is_none() {
                        for row in 0..(sh as usize) {
                            let dy = (t as usize) + row;
                            let dst_start = dy * (w as usize) + (l as usize);
                            let dst_end = dst_start + (sw as usize);
                            if dst_end <= copy_len {
                                let src_start = row * (sw as usize);
                                dst_u32[dst_start..dst_end]
                                    .copy_from_slice(&cache.u32_buf[src_start..src_start + (sw as usize)]);
                            }
                        }
                    } else {
                        cache.scratch.as_mut().copy_from_slice(cache.rgba.as_raw());
                        render_annotations_onto_image(
                            &mut cache.scratch,
                            l as f32,
                            t as f32,
                            &[],
                            self.in_progress.as_ref(),
                            self.active_text.as_ref(),
                        );
                        let raw = cache.scratch.as_raw();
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
            }

            let scale = self.screen.scale_factor_for_selection(sel);
            let border = (2.0 * scale).round().max(2.0) as i32;
            fill_rect_u32(dst_u32, w, h, l, t, r - l, border, BORDER_BLUE);
            fill_rect_u32(dst_u32, w, h, l, b - border, r - l, border, BORDER_BLUE);
            fill_rect_u32(dst_u32, w, h, l, t, border, b - t, BORDER_BLUE);
            fill_rect_u32(dst_u32, w, h, r - border, t, border, b - t, BORDER_BLUE);

            if !matches!(self.drag_mode, DragMode::Creating { .. }) {
                let outer_half = (5.0 * scale).round().max(5.0) as i32;
                let inner_half = (3.0 * scale).round().max(3.0) as i32;
                for (_, hx, hy) in sel.resize_handles() {
                    fill_rect_u32(
                        dst_u32,
                        w,
                        h,
                        hx - outer_half,
                        hy - outer_half,
                        outer_half * 2,
                        outer_half * 2,
                        HANDLE_BLUE,
                    );
                    fill_rect_u32(
                        dst_u32,
                        w,
                        h,
                        hx - inner_half,
                        hy - inner_half,
                        inner_half * 2,
                        inner_half * 2,
                        WHITE,
                    );
                }
            }

            let badge = format!("{} Ã— {}", sel.width(), sel.height());
            let (badge_w, badge_h) = pill_text_size(&badge, 13.0, scale);
            let margin = (8.0 * scale).round() as i32;
            let badge_gap = (4.0 * scale).round() as i32;
            let bx = sel.left.clamp(margin, (w - badge_w as i32 - margin).max(margin));
            let by = if sel.top >= badge_h as i32 + badge_gap + margin / 2 {
                sel.top - badge_h as i32 - badge_gap
            } else {
                sel.top + (6.0 * scale).round() as i32
            };
            blit_pill_text(dst_u32, w, h, bx, by, &badge, 13.0, scale);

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
                    let tooltip = if self.hovered_action == Some(crate::editor::ToolbarAction::Tool(crate::core::structs::Tool::Rectangle)) {
                        if self.rect_filled {
                            "Rectangle (Filled â€” click for outline)"
                        } else {
                            "Rectangle (Outline â€” click to fill)"
                        }
                    } else {
                        label
                    };
                    let (tip_w, tip_h) = pill_text_size(tooltip, 12.0, scale);
                    let tip_gap = (4.0 * scale).round() as i32;
                    let tx = tb.bar_x.clamp(margin, (w - tip_w as i32 - margin).max(margin));
                    let ty = if tb.bar_y + tb.bar_h + tip_h as i32 + tip_gap < h {
                        tb.bar_y + tb.bar_h + tip_gap
                    } else {
                        tb.bar_y - tip_h as i32 - tip_gap
                    };
                    blit_pill_text(dst_u32, w, h, tx, ty, tooltip, 12.0, scale);
                }
            }
        } else {
            let scale = self.screen.primary_scale_factor();
            let hint = "Drag to select area  â€¢  Esc to cancel";
            let (pw, _) = pill_text_size(hint, 13.5, scale);
            let p = self.screen.primary_rect;
            let hx = p.left + (p.width() - pw as i32) / 2;
            let hy = p.top + (18.0 * scale).round() as i32;
            blit_pill_text(dst_u32, w, h, hx, hy, hint, 13.5, scale);
        }
    }
}

fn pill_text_size(text: &str, size: f32, scale: f32) -> (u32, u32) {
    let s = scale.max(1.0);
    let scaled_size = size * s;
    let pw = (measure_text_width(text, scaled_size) + 18.0 * s)
        .ceil()
        .max(48.0 * s) as u32;
    let ph = (scaled_size + 10.0 * s).ceil() as u32;
    (pw, ph)
}

fn blit_pill_text(
    dst_u32: &mut [u32],
    dst_w: i32,
    dst_h: i32,
    x: i32,
    y: i32,
    text: &str,
    size: f32,
    scale: f32,
) {
    let s = scale.max(1.0);
    let scaled_size = size * s;
    let (pw, ph) = pill_text_size(text, size, s);
    let Some(mut pm) = Pixmap::new(pw, ph) else {
        return;
    };
    draw_rounded_rect(
        &mut pm.as_mut(),
        0.0,
        0.0,
        pw as f32,
        ph as f32,
        5.0 * s,
        Color::from_rgba8(24, 24, 30, 228),
    );
    draw_text_rgba(
        pm.data_mut(),
        pw,
        ph,
        9.0 * s,
        4.0 * s,
        text,
        [248, 248, 252],
        scaled_size,
        false,
    );
    blit_premul_rgba_to_u32(dst_u32, dst_w, dst_h, x, y, pm.data(), pw as i32, ph as i32);
}
