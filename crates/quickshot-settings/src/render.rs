use crate::structs::{CONTROLS, ControlId, SETTINGS_HEIGHT, SETTINGS_WIDTH, SettingsState};
use quickshot_core::helpers::draw::{
    draw_box_pixmap, draw_text_rgba, fill_rect_pixmap, measure_text_width, rgba_to_softbuffer,
};
use tiny_skia::{Color, LineCap, LineJoin, Paint, PathBuilder, PixmapMut, Stroke, Transform};

impl SettingsState {
    pub fn render_into(&self, dst_u32: &mut [u32], width: u32, height: u32) {
        let w = width.max(SETTINGS_WIDTH);
        let h = height.max(SETTINGS_HEIGHT);
        let mut rgba = vec![0u8; (w as usize) * (h as usize) * 4];

        for px in rgba.chunks_exact_mut(4) {
            px[0] = 24;
            px[1] = 24;
            px[2] = 30;
            px[3] = 255;
        }

        if let Some(mut pixmap) = PixmapMut::from_bytes(&mut rgba, w, h) {
            let hk_hover = self.hovered == Some(ControlId::HotkeyBox);
            draw_box_pixmap(
                &mut pixmap,
                150.0,
                56.0,
                310.0,
                30.0,
                if self.recording_hotkey {
                    Color::from_rgba8(32, 42, 62, 255)
                } else if hk_hover {
                    Color::from_rgba8(42, 42, 52, 255)
                } else {
                    Color::from_rgba8(32, 32, 40, 255)
                },
                if self.recording_hotkey {
                    Color::from_rgba8(59, 130, 246, 255)
                } else if hk_hover {
                    Color::from_rgba8(110, 110, 128, 255)
                } else {
                    Color::from_rgba8(72, 72, 86, 255)
                },
            );

            draw_box_pixmap(
                &mut pixmap,
                150.0,
                98.0,
                218.0,
                30.0,
                Color::from_rgba8(32, 32, 40, 255),
                Color::from_rgba8(72, 72, 86, 255),
            );

            fill_rect_pixmap(&mut pixmap, 20.0, 176.0, 440.0, 1.0, Color::from_rgba8(50, 50, 62, 255));

            for c in CONTROLS {
                match c.id {
                    ControlId::HotkeyBox => {}
                    ControlId::ToggleAutoCopy => {
                        draw_checkbox(
                            &mut pixmap,
                            c.x as f32,
                            c.y as f32 + 4.0,
                            self.draft.auto_copy_on_save,
                            self.hovered == Some(ControlId::ToggleAutoCopy),
                        );
                    }
                    _ => {
                        let hovered = self.hovered == Some(c.id);
                        let (bg, border) = match c.id {
                            ControlId::Save => (
                                if hovered { Color::from_rgba8(37, 99, 235, 255) }
                                else { Color::from_rgba8(59, 130, 246, 255) },
                                Color::from_rgba8(96, 165, 250, 255),
                            ),
                            _ => (
                                if hovered { Color::from_rgba8(58, 58, 70, 255) }
                                else { Color::from_rgba8(40, 40, 50, 255) },
                                Color::from_rgba8(82, 82, 98, 255),
                            ),
                        };
                        draw_box_pixmap(&mut pixmap, c.x as f32, c.y as f32, c.w as f32, c.h as f32, bg, border);
                    }
                }
            }
        }

        draw_text_rgba(&mut rgba, w, h, 20.0, 16.0, "Quickshot Settings", [245, 245, 250], 19.0, false);
        draw_text_rgba(&mut rgba, w, h, 20.0, 63.0, "Screenshot Hotkey:", [200, 200, 212], 14.0, false);
        draw_text_rgba(&mut rgba, w, h, 20.0, 105.0, "Save Folder:", [200, 200, 212], 14.0, false);

        let (hk_txt, hk_col) = if self.recording_hotkey {
            ("Press key... (Esc = default)".to_string(), [147, 197, 253])
        } else {
            (self.draft.hotkey.display(), [255, 255, 255])
        };
        draw_text_rgba(&mut rgba, w, h, 160.0, 63.0, &hk_txt, hk_col, 14.0, false);

        let dir_str = self.draft.save_dir.to_string_lossy();
        let fitted_dir = fit_path_to_width(&dir_str, 13.0, 200.0);
        draw_text_rgba(&mut rgba, w, h, 158.0, 106.0, &fitted_dir, [230, 230, 240], 13.0, false);

        draw_text_rgba(
            &mut rgba,
            w,
            h,
            44.0,
            147.0,
            "Copy screenshot to clipboard automatically when saving",
            [225, 225, 235],
            13.5,
            false,
        );

        if let Some(ref err) = self.status_error {
            draw_text_rgba(&mut rgba, w, h, 20.0, 165.0, err, [239, 68, 68], 12.0, false);
        }

        for c in CONTROLS {
            let label = match c.id {
                ControlId::BrowseFolder => "Browse...",
                ControlId::OpenFolder => "Open Folder",
                ControlId::Save => "Save",
                ControlId::Cancel => "Cancel",
                ControlId::HotkeyBox | ControlId::ToggleAutoCopy => continue,
            };
            let tw = measure_text_width(label, 13.5);
            let tx = c.x as f32 + (c.w as f32 - tw) * 0.5;
            let ty = c.y as f32 + 7.0;
            draw_text_rgba(&mut rgba, w, h, tx, ty, label, [245, 245, 250], 13.5, false);
        }

        for y in 0..height.min(h) as usize {
            let src_row = &rgba[y * (w as usize) * 4..][..(width as usize) * 4];
            let dst_row = &mut dst_u32[y * (width as usize)..][..(width as usize)];
            rgba_to_softbuffer(src_row, dst_row);
        }
    }
}

fn draw_checkbox(pixmap: &mut PixmapMut<'_>, x: f32, y: f32, checked: bool, hovered: bool) {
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
    draw_box_pixmap(pixmap, x, y, 16.0, 16.0, fill, border);

    if checked {
        let mut pb = PathBuilder::new();
        pb.move_to(x + 3.5, y + 8.5);
        pb.line_to(x + 6.5, y + 11.5);
        pb.line_to(x + 12.5, y + 4.5);
        if let Some(path) = pb.finish() {
            let mut paint = Paint::default();
            paint.set_color(Color::WHITE);
            paint.anti_alias = true;
            let stroke = Stroke {
                width: 2.0,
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
