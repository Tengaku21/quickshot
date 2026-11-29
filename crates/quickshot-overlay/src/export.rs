use crate::structs::OverlaySession;
use image::{RgbaImage, imageops};
use quickshot_capture::{copy_to_clipboard, notify_screenshot_saved, save_png};
use quickshot_core::structs::Selection;
use quickshot_editor::render_annotations_onto_image;

impl OverlaySession {
    pub fn export_cropped(&self, sel: Selection) -> Option<RgbaImage> {
        let (max_w, max_h) = (self.screen.width() as i32, self.screen.height() as i32);
        let left = sel.left.clamp(0, max_w) as u32;
        let top = sel.top.clamp(0, max_h) as u32;
        let right = sel.right.clamp(0, max_w) as u32;
        let bottom = sel.bottom.clamp(0, max_h) as u32;
        let (w, h) = (right.saturating_sub(left), bottom.saturating_sub(top));
        if w == 0 || h == 0 {
            return None;
        }

        let mut cropped = imageops::crop_imm(&self.screen.image, left, top, w, h).to_image();
        render_annotations_onto_image(&mut cropped, left as f32, top as f32, &self.annotations, None, None);
        Some(cropped)
    }

    pub fn action_copy(&mut self) -> bool {
        self.commit_active_text();
        let Some(sel) = self.selection.filter(|s| s.is_valid()) else {
            return false;
        };
        if let Some(img) = self.export_cropped(sel) {
            let _ = copy_to_clipboard(&img);
            return true;
        }
        false
    }

    pub fn action_save(&mut self) -> bool {
        self.commit_active_text();
        let Some(sel) = self.selection.filter(|s| s.is_valid()) else {
            return false;
        };
        if let Some(img) = self.export_cropped(sel) {
            if let Ok(saved_path) = save_png(&self.config.save_dir, &img) {
                let copied = if self.config.auto_copy_on_save {
                    copy_to_clipboard(&img).is_ok()
                } else {
                    false
                };
                notify_screenshot_saved(&saved_path, copied);
                return true;
            }
        }
        false
    }
}
