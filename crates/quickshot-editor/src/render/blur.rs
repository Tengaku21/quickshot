use image::{Rgba, RgbaImage};

pub fn apply_pixelate(
    image: &mut RgbaImage,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    block: i32,
) {
    let (w, h) = (image.width() as i32, image.height() as i32);
    let left = x0.min(x1).clamp(0, w);
    let right = x0.max(x1).clamp(0, w);
    let top = y0.min(y1).clamp(0, h);
    let bottom = y0.max(y1).clamp(0, h);
    if right <= left || bottom <= top {
        return;
    }

    for by in (top..bottom).step_by(block as usize) {
        let by_end = (by + block).min(bottom);
        for bx in (left..right).step_by(block as usize) {
            let bx_end = (bx + block).min(right);
            let (mut sr, mut sg, mut sb, mut count) = (0u64, 0u64, 0u64, 0u64);

            for y in by..by_end {
                for x in bx..bx_end {
                    let p = image.get_pixel(x as u32, y as u32);
                    sr += p[0] as u64;
                    sg += p[1] as u64;
                    sb += p[2] as u64;
                    count += 1;
                }
            }

            if count > 0 {
                let avg = Rgba([(sr / count) as u8, (sg / count) as u8, (sb / count) as u8, 255]);
                for y in by..by_end {
                    for x in bx..bx_end {
                        image.put_pixel(x as u32, y as u32, avg);
                    }
                }
            }
        }
    }
}
