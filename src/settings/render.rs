use crate::core::helpers::draw::{
    draw_box_pixmap_with_border, draw_text_rgba, fill_rect_pixmap, measure_text_width,
    rgba_to_softbuffer,
};
use crate::settings::structs::controls::{
    AUTO_COPY_ROW, CHECKBOX_SIZE, FOLDER_BOX, HOTKEY_BOX, PAD_X, SEPARATOR, TITLE_Y,
};
use crate::settings::structs::{CONTROLS, ControlId, SettingsState};
use tiny_skia::{Color, LineCap, LineJoin, Paint, PathBuilder, PixmapMut, Stroke, Transform};

impl SettingsState {
    pub fn render_into(&self, dst_u32: &mut [u32], width: u32, height: u32, scale: f32) {
        if width == 0 || height == 0 {
            return;
        }
        let s = if scale.is_finite() { scale.clamp(1.0, 4.0) } else { 1.0 };
        let bw = s.max(1.0);
        let w = width;
        let h = height;
        let pixel_count = (w as usize) * (h as usize);
        if dst_u32.len() < pixel_count {
            return;
        }
        let mut rgba = vec![0u8; pixel_count * 4];

        for px in rgba.chunks_exact_mut(4) {
            px[0] = 24;
            px[1] = 24;
            px[2] = 30;
            px[3] = 255;
        }

        if let Some(mut pixmap) = PixmapMut::from_bytes(&mut rgba, w, h) {
            draw_box_pixmap_with_border(
                &mut pixmap,
                FOLDER_BOX.x as f32 * s,
                FOLDER_BOX.y as f32 * s,
                FOLDER_BOX.w as f32 * s,
                FOLDER_BOX.h as f32 * s,
                Color::from_rgba8(32, 32, 40, 255),
                Color::from_rgba8(72, 72, 86, 255),
                bw,
            );

            fill_rect_pixmap(
                &mut pixmap,
                SEPARATOR.x as f32 * s,
                SEPARATOR.y as f32 * s,
                SEPARATOR.w as f32 * s,
                (SEPARATOR.h as f32 * s).round().max(1.0),
                Color::from_rgba8(50, 50, 62, 255),
            );

            for c in CONTROLS {
                let hovered = self.hovered == Some(c.id);
                match c.id {
                    ControlId::ToggleAutoCopy => {
                        let cb_y = c.y as f32 + (c.h - CHECKBOX_SIZE) as f32 * 0.5;
                        draw_checkbox(&mut pixmap, c.x as f32 * s, cb_y * s, s, self.draft.auto_copy_on_save, hovered);
                    }
                    ControlId::HotkeyBox => {
                        let bg = if self.recording_hotkey {
                            Color::from_rgba8(32, 42, 62, 255)
                        } else if hovered {
                            Color::from_rgba8(42, 42, 52, 255)
                        } else {
                            Color::from_rgba8(32, 32, 40, 255)
                        };
                        let border = if self.recording_hotkey {
                            Color::from_rgba8(59, 130, 246, 255)
                        } else if hovered {
                            Color::from_rgba8(110, 110, 128, 255)
                        } else {
                            Color::from_rgba8(72, 72, 86, 255)
                        };
                        draw_box_pixmap_with_border(
                            &mut pixmap,
                            c.x as f32 * s,
                            c.y as f32 * s,
                            c.w as f32 * s,
                            c.h as f32 * s,
                            bg,
                            border,
                            bw,
                        );
                    }
                    _ => {
                        let (bg, border) = match c.id {
                            ControlId::Save => (
                                if hovered { Color::from_rgba8(37, 99, 235, 255) } else { Color::from_rgba8(59, 130, 246, 255) },
                                Color::from_rgba8(96, 165, 250, 255),
                            ),
                            _ => (
                                if hovered { Color::from_rgba8(58, 58, 70, 255) } else { Color::from_rgba8(40, 40, 50, 255) },
                                Color::from_rgba8(82, 82, 98, 255),
                            ),
                        };
                        draw_box_pixmap_with_border(
                            &mut pixmap,
                            c.x as f32 * s,
                            c.y as f32 * s,
                            c.w as f32 * s,
                            c.h as f32 * s,
                            bg,
                            border,
                            bw,
                        );
                    }
                }
            }
        }

        let pad_x = PAD_X as f32 * s;
        draw_text_rgba(&mut rgba, w, h, pad_x, TITLE_Y as f32 * s, "Quickshot Settings", [245, 245, 250], 19.0 * s, false);
        draw_text_rgba(&mut rgba, w, h, pad_x, (HOTKEY_BOX.y as f32 + 7.0) * s, "Screenshot Hotkey:", [200, 200, 212], 14.0 * s, false);
        draw_text_rgba(&mut rgba, w, h, pad_x, (FOLDER_BOX.y as f32 + 7.0) * s, "Save Folder:", [200, 200, 212], 14.0 * s, false);

        let (hk_txt, hk_col) = if self.recording_hotkey {
            ("Press key... (Esc = default)".to_string(), [147, 197, 253])
        } else {
            (self.draft.hotkey.display(), [255, 255, 255])
        };
        draw_text_rgba(&mut rgba, w, h, (HOTKEY_BOX.x as f32 + 10.0) * s, (HOTKEY_BOX.y as f32 + 7.0) * s, &hk_txt, hk_col, 14.0 * s, false);

        let dir_str = self.draft.save_dir.to_string_lossy();
        let fitted_dir = fit_path_to_width(&dir_str, 13.0 * s, (FOLDER_BOX.w as f32 - 18.0) * s);
        draw_text_rgba(&mut rgba, w, h, (FOLDER_BOX.x as f32 + 8.0) * s, (FOLDER_BOX.y as f32 + 8.0) * s, &fitted_dir, [230, 230, 240], 13.0 * s, false);

        draw_text_rgba(
            &mut rgba,
            w,
            h,
            (AUTO_COPY_ROW.x + CHECKBOX_SIZE + 8) as f32 * s,
            (AUTO_COPY_ROW.y as f32 + 3.0) * s,
            "Copy screenshot to clipboard automatically when saving",
            [225, 225, 235],
            13.5 * s,
            false,
        );

        if let Some(ref err) = self.status_error {
            draw_text_rgba(&mut rgba, w, h, pad_x, (SEPARATOR.y as f32 - 11.0) * s, err, [239, 68, 68], 12.0 * s, false);
        }

        let btn_font = 13.5 * s;
        for c in CONTROLS {
            let label = match c.id {
                ControlId::BrowseFolder => "Browse...",
                ControlId::OpenFolder => "Open Folder",
                ControlId::Save => "Save",
                ControlId::Cancel => "Cancel",
                ControlId::HotkeyBox | ControlId::ToggleAutoCopy => continue,
            };
            let tw = measure_text_width(label, btn_font);
            let tx = c.x as f32 * s + (c.w as f32 * s - tw) * 0.5;
            let ty = (c.y as f32 + 7.0) * s;
            draw_text_rgba(&mut rgba, w, h, tx, ty, label, [245, 245, 250], btn_font, false);
        }

        rgba_to_softbuffer(&rgba, &mut dst_u32[..pixel_count]);
    }
}

fn draw_checkbox(
    pixmap: &mut PixmapMut<'_>,
    x: f32,
    y: f32,
    scale: f32,
    checked: bool,
    hovered: bool,
) {
    let fill = if checked {
        Color::from_rgba8(59, 130, 246, 255)
    } else if hovered {
        Color::from_rgba8(48, 48, 60, 255)
    } else {
        Color::from_rgba8(32, 32, 40, 255)
    };
    let border = if checked {
        Color::from_rgba8(96, 165, 250, 255)
    } else if hovered {
        Color::from_rgba8(130, 130, 150, 255)
    } else {
        Color::from_rgba8(90, 90, 108, 255)
    };
    let size = CHECKBOX_SIZE as f32 * scale;
    draw_box_pixmap_with_border(pixmap, x, y, size, size, fill, border, scale.max(1.0));

    if checked {
        let mut pb = PathBuilder::new();
        pb.move_to(x + 3.5 * scale, y + 8.5 * scale);
        pb.line_to(x + 6.5 * scale, y + 11.5 * scale);
        pb.line_to(x + 12.5 * scale, y + 4.5 * scale);
        if let Some(path) = pb.finish() {
            let mut paint = Paint::default();
            paint.set_color(Color::WHITE);
            paint.anti_alias = true;
            let stroke = Stroke {
                width: 2.0 * scale,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Default::default()
            };
            pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
        }
    }
}

fn fit_path_to_width(path: &str, font_size: f32, max_px: f32) -> String {
    if measure_text_width(path, font_size) <= max_px {
        return path.to_string();
    }
    let chars: Vec<char> = path.chars().collect();
    for start in 1..chars.len() {
        let candidate = format!("...{}", chars[start..].iter().collect::<String>());
        if measure_text_width(&candidate, font_size) <= max_px {
            return candidate;
        }
    }
    "...".to_string()
}
