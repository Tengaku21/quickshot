use image::RgbaImage;

#[derive(Clone)]
pub struct CapturedScreen {
    pub origin_x: i32,
    pub origin_y: i32,
    pub primary_rect: Selection,
    pub image: RgbaImage,
}

impl CapturedScreen {
    pub fn width(&self) -> u32 {
        self.image.width()
    }

    pub fn height(&self) -> u32 {
        self.image.height()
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
