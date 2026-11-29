use crate::core::structs::{
    Annotation, COLOR_PALETTE, CapturedScreen, Config, ResizeHandle, Selection, Tool,
};
use crate::editor::{ToolbarAction, ToolbarLayout};
use image::RgbaImage;

pub const HANDLE_HIT_PX: i32 = 10;
pub const STROKE_WIDTHS: [f32; 3] = [2.5, 4.5, 8.0];

pub struct CommittedCache {
    pub rect: Selection,
    pub rev: u64,
    pub rgba: RgbaImage,
    pub u32_buf: Vec<u32>,
    pub scratch: RgbaImage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragMode {
    None,
    Creating {
        anchor_x: i32,
        anchor_y: i32,
        prev: Option<Selection>,
        dragged: bool,
    },
    Moving {
        start_x: i32,
        start_y: i32,
        orig: Selection,
    },
    Resizing {
        handle: ResizeHandle,
        orig: Selection,
    },
    Annotating,
}

pub struct OverlaySession {
    pub screen: CapturedScreen,
    pub bright_u32: Vec<u32>,
    pub dimmed_u32: Vec<u32>,
    pub config: Config,

    pub selection: Option<Selection>,
    pub drag_mode: DragMode,

    pub active_tool: Tool,
    pub active_color_idx: usize,
    pub stroke_idx: usize,
    pub rect_filled: bool,

    pub annotations: Vec<Annotation>,
    pub annotations_rev: u64,
    pub committed_cache: Option<CommittedCache>,
    pub in_progress: Option<Annotation>,
    pub active_text: Option<Annotation>,
    pub hovered_action: Option<ToolbarAction>,
    pub hovered_label: Option<&'static str>,
}

impl OverlaySession {
    pub fn new(screen: CapturedScreen, config: Config) -> Self {
        let raw = screen.image.as_raw();
        let pixel_count = (screen.width() as usize) * (screen.height() as usize);
        let mut bright_u32 = Vec::with_capacity(pixel_count);
        let mut dimmed_u32 = Vec::with_capacity(pixel_count);

        for px in raw.chunks_exact(4) {
            let (r, g, b) = (px[0] as u32, px[1] as u32, px[2] as u32);
            bright_u32.push((r << 16) | (g << 8) | b);
            // Dim background to ~48% brightness (122 / 256)
            let dr = (r * 122) >> 8;
            let dg = (g * 122) >> 8;
            let db = (b * 122) >> 8;
            dimmed_u32.push((dr << 16) | (dg << 8) | db);
        }

        Self {
            screen,
            bright_u32,
            dimmed_u32,
            config,
            selection: None,
            drag_mode: DragMode::None,
            active_tool: Tool::Select,
            active_color_idx: 0,
            stroke_idx: 1,
            rect_filled: false,
            annotations: Vec::new(),
            annotations_rev: 0,
            committed_cache: None,
            in_progress: None,
            active_text: None,
            hovered_action: None,
            hovered_label: None,
        }
    }

    pub fn current_color(&self) -> [u8; 3] {
        COLOR_PALETTE[self.active_color_idx]
    }

    pub fn current_stroke(&self) -> f32 {
        STROKE_WIDTHS[self.stroke_idx]
    }

    pub fn ui_scale(&self) -> f32 {
        if let Some(sel) = self.selection.filter(|s| s.is_valid()) {
            self.screen.scale_factor_for_selection(sel)
        } else {
            self.screen.primary_scale_factor()
        }
    }

    pub fn toolbar(&self) -> Option<ToolbarLayout> {
        let sel = self.selection.filter(|s| s.is_valid())?;
        if matches!(self.drag_mode, DragMode::Creating { .. }) {
            return None;
        }
        Some(ToolbarLayout::compute(
            sel.top,
            sel.right,
            sel.bottom,
            self.screen.width() as i32,
            self.screen.height() as i32,
            self.screen.scale_factor_for_selection(sel),
        ))
    }

    pub fn hit_resize_handle(&self, x: i32, y: i32) -> Option<ResizeHandle> {
        let sel = self.selection.filter(|s| s.is_valid())?;
        let hit_px = (HANDLE_HIT_PX as f32 * self.screen.scale_factor_for_selection(sel)).round() as i32;
        sel.resize_handles()
            .into_iter()
            .find(|&(_, hx, hy)| (x - hx).abs() <= hit_px && (y - hy).abs() <= hit_px)
            .map(|(h, _, _)| h)
    }

    pub fn commit_active_text(&mut self) {
        if let Some(ann) = self.active_text.take() {
            if let Annotation::Text { ref text, .. } = ann {
                if !text.trim().is_empty() {
                    self.annotations.push(ann);
                    self.annotations_rev += 1;
                }
            }
        }
    }
}
