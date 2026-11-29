use crate::overlay::structs::{DragMode, OverlaySession, STROKE_WIDTHS};
use crate::core::structs::{Annotation, COLOR_PALETTE, ResizeHandle, Selection, Tool};
use crate::editor::ToolbarAction;
use winit::keyboard::{Key, ModifiersState, NamedKey};
use winit::window::CursorIcon;

impl OverlaySession {
    pub fn cursor_for(&self, px: i32, py: i32) -> CursorIcon {
        if self.toolbar().is_some_and(|tb| tb.contains(px, py)) {
            return CursorIcon::Default;
        }
        if self.active_tool == Tool::Text {
            return CursorIcon::Text;
        }
        if self.active_tool != Tool::Select {
            return CursorIcon::Crosshair;
        }
        if let Some(h) = self.hit_resize_handle(px, py) {
            return match h {
                ResizeHandle::NW | ResizeHandle::SE => CursorIcon::NwseResize,
                ResizeHandle::NE | ResizeHandle::SW => CursorIcon::NeswResize,
                ResizeHandle::N | ResizeHandle::S => CursorIcon::NsResize,
                ResizeHandle::E | ResizeHandle::W => CursorIcon::EwResize,
            };
        }
        if self.selection.filter(|s| s.is_valid()).is_some_and(|s| s.contains(px, py)) {
            return CursorIcon::Move;
        }
        CursorIcon::Crosshair
    }

    pub fn on_left_down(&mut self, x: i32, y: i32) -> bool {
        if let Some(tb) = self.toolbar() {
            if let Some(btn) = tb.hit_test(x, y) {
                return self.apply_toolbar_action(btn.action);
            }
        }

        if self.selection.is_none() {
            self.drag_mode = DragMode::Creating { anchor_x: x, anchor_y: y, prev: None, dragged: false };
            self.selection = Some(Selection::normalized(x, y, x, y));
            return false;
        }
        if self.active_tool == Tool::Text {
            self.commit_active_text();
            self.active_text = Some(Annotation::Text {
                pos: (x as f32, y as f32),
                text: String::new(),
                color: self.current_color(),
                font_size: 20 + (self.stroke_idx as i32) * 6,
            });
            return false;
        }
        if self.active_tool != Tool::Select {
            self.commit_active_text();
            let (color, width, p) = (self.current_color(), self.current_stroke(), (x as f32, y as f32));
            self.in_progress = Some(match self.active_tool {
                Tool::Pen => Annotation::Pen { points: vec![p], color, width },
                Tool::Highlighter => Annotation::Highlighter { points: vec![p], color, width: width * 4.5 },
                Tool::Arrow => Annotation::Arrow { start: p, end: p, color, width },
                Tool::Rectangle => Annotation::Rectangle { start: p, end: p, color, width, filled: self.rect_filled },
                Tool::Blur => Annotation::Blur { start: p, end: p, block_size: 10 + (self.stroke_idx as i32) * 4 },
                Tool::Select | Tool::Text => return false,
            });
            self.drag_mode = DragMode::Annotating;
            return false;
        }

        if let Some(handle) = self.hit_resize_handle(x, y) {
            if let Some(orig) = self.selection {
                self.drag_mode = DragMode::Resizing { handle, orig };
                return false;
            }
        }
        if let Some(orig) = self.selection.filter(|s| s.is_valid()) {
            if orig.contains(x, y) {
                self.drag_mode = DragMode::Moving { start_x: x, start_y: y, orig };
                return false;
            }
        }

        let prev = self.selection;
        self.drag_mode = DragMode::Creating { anchor_x: x, anchor_y: y, prev, dragged: false };
        false
    }

    pub fn on_mouse_move(&mut self, x: i32, y: i32) -> bool {
        let (max_w, max_h) = (self.screen.width() as i32, self.screen.height() as i32);
        match self.drag_mode {
            DragMode::Creating { anchor_x, anchor_y, prev, ref mut dragged } => {
                let next = Selection::normalized(anchor_x, anchor_y, x.clamp(0, max_w), y.clamp(0, max_h));
                if prev.is_none() || *dragged || next.is_valid() {
                    *dragged = true;
                    self.selection = Some(next);
                    true
                } else {
                    false
                }
            }
            DragMode::Moving { start_x, start_y, orig } => {
                self.selection = Some(orig.moved_clamped(x - start_x, y - start_y, max_w, max_h));
                true
            }
            DragMode::Resizing { handle, orig } => {
                self.selection = Some(orig.resized(handle, x, y, max_w, max_h));
                true
            }
            DragMode::Annotating => {
                let p = (x as f32, y as f32);
                if let Some(ref mut ann) = self.in_progress {
                    match ann {
                        Annotation::Pen { points, .. } | Annotation::Highlighter { points, .. } => points.push(p),
                        Annotation::Arrow { end, .. } | Annotation::Rectangle { end, .. } | Annotation::Blur { end, .. } => *end = p,
                        Annotation::Text { .. } => {}
                    }
                }
                true
            }
            DragMode::None => {
                let hit = self.toolbar().and_then(|tb| tb.hit_test(x, y).copied());
                let next_hover = hit.map(|b| b.action);
                if next_hover != self.hovered_action {
                    self.hovered_action = next_hover;
                    self.hovered_label = hit.map(|b| b.label);
                    true
                } else {
                    false
                }
            }
        }
    }

    pub fn on_left_up(&mut self) {
        if self.drag_mode == DragMode::Annotating {
            if let Some(ann) = self.in_progress.take() {
                self.annotations.push(ann);
                self.annotations_rev += 1;
            }
        } else if let DragMode::Creating { prev, dragged, .. } = self.drag_mode {
            if dragged && self.selection.is_some_and(|s| s.is_valid()) {
                if prev.is_some() {
                    self.annotations.clear();
                    self.annotations_rev += 1;
                    self.active_text = None;
                }
            } else {
                self.selection = prev;
            }
        }
        if self.selection.is_some_and(|s| !s.is_valid()) {
            self.selection = None;
        }
        self.drag_mode = DragMode::None;
    }

    pub fn on_right_click(&mut self) -> bool {
        if self.active_text.is_some() {
            self.active_text = None;
            return false;
        }
        if self.active_tool != Tool::Select {
            self.active_tool = Tool::Select;
            return false;
        }
        true
    }

    pub fn on_key_press(&mut self, key: &Key, mods: ModifiersState, text: Option<&str>) -> bool {
        if *key == Key::Named(NamedKey::Escape) {
            if self.active_text.is_some() {
                self.active_text = None;
                return false;
            }
            return true;
        }

        if self.active_text.is_some() {
            if *key == Key::Named(NamedKey::Backspace) {
                if let Some(Annotation::Text { ref mut text, .. }) = self.active_text {
                    text.pop();
                }
            } else if *key == Key::Named(NamedKey::Enter) {
                self.commit_active_text();
            } else if let Some(s) = text {
                if !mods.control_key() && !mods.alt_key() {
                    if let Some(Annotation::Text { ref mut text, .. }) = self.active_text {
                        for ch in s.chars().filter(|c| !c.is_control()) {
                            text.push(ch);
                        }
                    }
                }
            }
            return false;
        }

        if mods.control_key() {
            if let Key::Character(ch) = key {
                match ch.to_lowercase().as_str() {
                    "z" => {
                        if self.annotations.pop().is_some() {
                            self.annotations_rev += 1;
                        }
                        return false;
                    }
                    "c" => return self.action_copy(),
                    "s" => return self.action_save(),
                    _ => {}
                }
            }
        }
        if *key == Key::Named(NamedKey::Enter) {
            return self.action_save();
        }
        false
    }

    fn apply_toolbar_action(&mut self, action: ToolbarAction) -> bool {
        match action {
            ToolbarAction::Tool(t) => {
                self.commit_active_text();
                if t == Tool::Rectangle && self.active_tool == Tool::Rectangle {
                    self.rect_filled = !self.rect_filled;
                } else {
                    self.active_tool = t;
                }
                false
            }
            ToolbarAction::Color(idx) => {
                self.active_color_idx = idx;
                if let Some(Annotation::Text { ref mut color, .. }) = self.active_text {
                    *color = COLOR_PALETTE[idx];
                }
                false
            }
            ToolbarAction::CycleStroke => {
                self.stroke_idx = (self.stroke_idx + 1) % STROKE_WIDTHS.len();
                false
            }
            ToolbarAction::Undo => {
                if self.active_text.is_some() {
                    self.active_text = None;
                } else if self.annotations.pop().is_some() {
                    self.annotations_rev += 1;
                }
                false
            }
            ToolbarAction::Copy => self.action_copy(),
            ToolbarAction::Save => self.action_save(),
            ToolbarAction::Cancel => true,
        }
    }
}
