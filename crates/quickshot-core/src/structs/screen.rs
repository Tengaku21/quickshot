use image::RgbaImage;

#[derive(Debug, Clone, Copy)]
pub struct MonitorInfo {
    pub rect: Selection,
    pub scale_factor: f32,
    pub is_primary: bool,
}

#[derive(Clone)]
pub struct CapturedScreen {
    pub origin_x: i32,
    pub origin_y: i32,
    pub primary_rect: Selection,
    pub monitors: Vec<MonitorInfo>,
    pub image: RgbaImage,
}

impl CapturedScreen {
    pub fn width(&self) -> u32 {
        self.image.width()
    }

    pub fn height(&self) -> u32 {
        self.image.height()
    }

    pub fn primary_scale_factor(&self) -> f32 {
        self.monitors
            .iter()
            .find(|m| m.is_primary)
            .or_else(|| self.monitors.first())
            .map(|m| m.scale_factor)
            .unwrap_or(1.0)
    }

    pub fn scale_factor_at(&self, x: i32, y: i32) -> f32 {
        self.monitors
            .iter()
            .find(|m| m.rect.contains(x, y))
            .map(|m| m.scale_factor)
            .unwrap_or_else(|| self.primary_scale_factor())
    }

    pub fn scale_factor_for_selection(&self, sel: Selection) -> f32 {
        let mut best: Option<(i64, f32)> = None;
        for m in &self.monitors {
            let ix = (sel.right.min(m.rect.right) - sel.left.max(m.rect.left)).max(0) as i64;
            let iy = (sel.bottom.min(m.rect.bottom) - sel.top.max(m.rect.top)).max(0) as i64;
            let area = ix * iy;
            if area > 0 && best.is_none_or(|(best_area, _)| area > best_area) {
                best = Some((area, m.scale_factor));
            }
        }
        best.map(|(_, sf)| sf).unwrap_or_else(|| {
            let cx = (sel.left + sel.right) / 2;
            let cy = (sel.top + sel.bottom) / 2;
            self.scale_factor_at(cx, cy)
        })
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Selection {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Selection {
    pub fn normalized(x0: i32, y0: i32, x1: i32, y1: i32) -> Self {
        Self {
            left: x0.min(x1),
            top: y0.min(y1),
            right: x0.max(x1),
            bottom: y0.max(y1),
        }
    }

    pub fn width(&self) -> i32 {
        (self.right - self.left).max(0)
    }

    pub fn height(&self) -> i32 {
        (self.bottom - self.top).max(0)
    }

    pub fn is_valid(&self) -> bool {
        self.width() >= 4 && self.height() >= 4
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.left && x <= self.right && y >= self.top && y <= self.bottom
    }

    pub fn resize_handles(&self) -> [(ResizeHandle, i32, i32); 8] {
        let mx = (self.left + self.right) / 2;
        let my = (self.top + self.bottom) / 2;
        [
            (ResizeHandle::NW, self.left, self.top),
            (ResizeHandle::N, mx, self.top),
            (ResizeHandle::NE, self.right, self.top),
            (ResizeHandle::E, self.right, my),
            (ResizeHandle::SE, self.right, self.bottom),
            (ResizeHandle::S, mx, self.bottom),
            (ResizeHandle::SW, self.left, self.bottom),
            (ResizeHandle::W, self.left, my),
        ]
    }

    pub fn moved_clamped(&self, dx: i32, dy: i32, max_w: i32, max_h: i32) -> Self {
        let dx = dx.clamp(-self.left, max_w - self.right);
        let dy = dy.clamp(-self.top, max_h - self.bottom);
        Self {
            left: self.left + dx,
            top: self.top + dy,
            right: self.right + dx,
            bottom: self.bottom + dy,
        }
    }

    pub fn resized(&self, handle: ResizeHandle, x: i32, y: i32, max_w: i32, max_h: i32) -> Self {
        let cx = x.clamp(0, max_w);
        let cy = y.clamp(0, max_h);
        let (mut l, mut t, mut r, mut b) = (self.left, self.top, self.right, self.bottom);
        match handle {
            ResizeHandle::NW => {
                l = cx;
                t = cy;
            }
            ResizeHandle::N => t = cy,
            ResizeHandle::NE => {
                r = cx;
                t = cy;
            }
            ResizeHandle::E => r = cx,
            ResizeHandle::SE => {
                r = cx;
                b = cy;
            }
            ResizeHandle::S => b = cy,
            ResizeHandle::SW => {
                l = cx;
                b = cy;
            }
            ResizeHandle::W => l = cx,
        }
        Self::normalized(l, t, r, b)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResizeHandle {
    NW,
    N,
    NE,
    E,
    SE,
    S,
    SW,
    W,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn multi_monitor_screen() -> CapturedScreen {
        let mon_1080p = MonitorInfo {
            rect: Selection { left: 0, top: 0, right: 1920, bottom: 1080 },
            scale_factor: 1.0,
            is_primary: true,
        };
        let mon_4k = MonitorInfo {
            rect: Selection { left: 1920, top: 0, right: 5760, bottom: 2160 },
            scale_factor: 2.0,
            is_primary: false,
        };
        CapturedScreen {
            origin_x: 0,
            origin_y: 0,
            primary_rect: mon_1080p.rect,
            monitors: vec![mon_1080p, mon_4k],
            image: RgbaImage::new(1, 1),
        }
    }

    #[test]
    fn resolves_per_monitor_scale_factor() {
        let screen = multi_monitor_screen();
        assert_eq!(screen.primary_scale_factor(), 1.0);
        assert_eq!(screen.scale_factor_at(500, 500), 1.0);
        assert_eq!(screen.scale_factor_at(3000, 1000), 2.0);
        assert_eq!(
            screen.scale_factor_for_selection(Selection { left: 2000, top: 100, right: 2600, bottom: 500 }),
            2.0
        );
        // Straddling selection picks the monitor with the larger overlap area
        assert_eq!(
            screen.scale_factor_for_selection(Selection { left: 1800, top: 100, right: 2400, bottom: 500 }),
            2.0
        );
    }
}
