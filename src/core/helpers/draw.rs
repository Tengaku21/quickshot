use ab_glyph::{Font, FontVec, PxScale, ScaleFont, point};
use std::path::PathBuf;
use std::sync::OnceLock;
use tiny_skia::{Color, FillRule, Paint, Path, PathBuilder, PixmapMut, Rect, Stroke, Transform};

static SYSTEM_FONT: OnceLock<Option<FontVec>> = OnceLock::new();

pub fn system_font() -> Option<&'static FontVec> {
    SYSTEM_FONT
        .get_or_init(|| {
            let windir = std::env::var_os("WINDIR")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
            let fonts_dir = windir.join("Fonts");
            for name in ["seguisb.ttf", "segoeui.ttf", "arial.ttf"] {
                if let Ok(bytes) = std::fs::read(fonts_dir.join(name)) {
                    if let Ok(font) = FontVec::try_from_vec(bytes) {
                        return Some(font);
                    }
                }
            }
            None
        })
        .as_ref()
}

pub fn fill_rect_pixmap(pixmap: &mut PixmapMut<'_>, x: f32, y: f32, w: f32, h: f32, color: Color) {
    if let Some(r) = Rect::from_xywh(x, y, w, h) {
        let mut paint = Paint::default();
        paint.set_color(color);
        pixmap.fill_rect(r, &paint, Transform::identity(), None);
    }
}

pub fn draw_box_pixmap(
    pixmap: &mut PixmapMut<'_>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    fill: Color,
    border: Color,
) {
    draw_box_pixmap_with_border(pixmap, x, y, w, h, fill, border, 1.0);
}

pub fn draw_box_pixmap_with_border(
    pixmap: &mut PixmapMut<'_>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    fill: Color,
    border: Color,
    border_width: f32,
) {
    fill_rect_pixmap(pixmap, x, y, w, h, fill);
    let bw = border_width.max(1.0);
    let half = bw * 0.5;
    if let Some(r) = Rect::from_xywh(x + half, y + half, w - bw, h - bw) {
        let mut paint = Paint::default();
        paint.set_color(border);
        let stroke = Stroke {
            width: bw,
            ..Default::default()
        };
        pixmap.stroke_path(
            &PathBuilder::from_rect(r),
            &paint,
            &stroke,
            Transform::identity(),
            None,
        );
    }
}

pub fn rounded_rect_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    let r = r.min(w * 0.5).min(h * 0.5);
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.quad_to(x + w, y, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.quad_to(x + w, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.quad_to(x, y + h, x, y + h - r);
    pb.line_to(x, y + r);
    pb.quad_to(x, y, x + r, y);
    pb.close();
    pb.finish()
}

pub fn draw_rounded_rect(
    pixmap: &mut PixmapMut<'_>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    color: Color,
) {
    if let Some(path) = rounded_rect_path(x, y, w, h, r) {
        let mut paint = Paint::default();
        paint.set_color(color);
        paint.anti_alias = true;
        pixmap.fill_path(
            &path,
            &paint,
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }
}

pub fn stroke_rounded_rect(
    pixmap: &mut PixmapMut<'_>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    color: Color,
    width: f32,
) {
    if let Some(path) = rounded_rect_path(x, y, w, h, r) {
        let mut paint = Paint::default();
        paint.set_color(color);
        paint.anti_alias = true;
        let stroke = Stroke {
            width,
            ..Default::default()
        };
        pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
}

pub fn measure_text_width(text: &str, font_size: f32) -> f32 {
    let Some(font) = system_font() else {
        return text.len() as f32 * font_size * 0.55;
    };
    let scaled = font.as_scaled(PxScale::from(font_size));
    text.chars()
        .map(|c| scaled.h_advance(scaled.scaled_glyph(c).id))
        .sum()
}

pub fn draw_text_rgba(
    rgba: &mut [u8],
    width: u32,
    height: u32,
    x: f32,
    y: f32,
    text: &str,
    rgb: [u8; 3],
    font_size: f32,
    shadow: bool,
) {
    let Some(font) = system_font() else {
        return;
    };
    let scale = PxScale::from(font_size);
    let scaled = font.as_scaled(scale);
    let mut cursor_x = x;
    let baseline_y = y + scaled.ascent();

    for ch in text.chars() {
        let glyph = scaled.scaled_glyph(ch);
        let positioned = glyph
            .id
            .with_scale_and_position(scale, point(cursor_x, baseline_y));
        if let Some(outlined) = font.outline_glyph(positioned) {
            let bounds = outlined.px_bounds();
            outlined.draw(|gx, gy, cov| {
                let px = bounds.min.x as i32 + gx as i32;
                let py = bounds.min.y as i32 + gy as i32;
                if shadow {
                    blend_rgba(rgba, width, height, px + 1, py + 1, [0, 0, 0], cov * 0.7);
                }
                blend_rgba(rgba, width, height, px, py, rgb, cov);
            });
        }
        cursor_x += scaled.h_advance(glyph.id);
    }
}

fn blend_rgba(rgba: &mut [u8], width: u32, height: u32, x: i32, y: i32, rgb: [u8; 3], alpha: f32) {
    if x < 0 || y < 0 || x >= width as i32 || y >= height as i32 || alpha <= 0.01 {
        return;
    }
    let idx = ((y as usize) * (width as usize) + (x as usize)) * 4;
    let a = alpha.clamp(0.0, 1.0);
    let inv = 1.0 - a;
    rgba[idx] = (rgb[0] as f32 * a + rgba[idx] as f32 * inv).round() as u8;
    rgba[idx + 1] = (rgb[1] as f32 * a + rgba[idx + 1] as f32 * inv).round() as u8;
    rgba[idx + 2] = (rgb[2] as f32 * a + rgba[idx + 2] as f32 * inv).round() as u8;
    rgba[idx + 3] = 255;
}

// softbuffer expects packed 0x00RRGGBB u32 pixels.
pub fn rgba_to_softbuffer(rgba: &[u8], dst: &mut [u32]) {
    for (px, out) in rgba.chunks_exact(4).zip(dst.iter_mut()) {
        *out = ((px[0] as u32) << 16) | ((px[1] as u32) << 8) | (px[2] as u32);
    }
}

pub fn fill_rect_u32(
    dst: &mut [u32],
    dst_w: i32,
    dst_h: i32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    rgb: u32,
) {
    let x0 = x.clamp(0, dst_w);
    let y0 = y.clamp(0, dst_h);
    let x1 = (x + w).clamp(0, dst_w);
    let y1 = (y + h).clamp(0, dst_h);
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    for row in y0..y1 {
        let start = (row * dst_w + x0) as usize;
        let end = (row * dst_w + x1) as usize;
        dst[start..end].fill(rgb);
    }
}

// tiny-skia Pixmaps store premultiplied RGBA.
pub fn blit_premul_rgba_to_u32(
    dst: &mut [u32],
    dst_w: i32,
    dst_h: i32,
    x: i32,
    y: i32,
    src_rgba: &[u8],
    src_w: i32,
    src_h: i32,
) {
    let x0 = x.max(0);
    let y0 = y.max(0);
    let x1 = (x + src_w).min(dst_w);
    let y1 = (y + src_h).min(dst_h);
    if x1 <= x0 || y1 <= y0 {
        return;
    }

    for dy in y0..y1 {
        let sy = (dy - y) as usize;
        let dst_row = (dy * dst_w) as usize;
        let src_row = sy * (src_w as usize);
        for dx in x0..x1 {
            let sx = (dx - x) as usize;
            let si = (src_row + sx) * 4;
            let a = src_rgba[si + 3] as u32;
            if a == 0 {
                continue;
            }
            let sr = src_rgba[si] as u32;
            let sg = src_rgba[si + 1] as u32;
            let sb = src_rgba[si + 2] as u32;
            let di = dst_row + dx as usize;
            if a == 255 {
                dst[di] = (sr << 16) | (sg << 8) | sb;
            } else {
                let inv = 255 - a;
                let bg = dst[di];
                let br = (bg >> 16) & 0xFF;
                let bg_g = (bg >> 8) & 0xFF;
                let bb = bg & 0xFF;
                let r = (sr + ((br * inv) >> 8)).min(255);
                let g = (sg + ((bg_g * inv) >> 8)).min(255);
                let b = (sb + ((bb * inv) >> 8)).min(255);
                dst[di] = (r << 16) | (g << 8) | b;
            }
        }
    }
}
