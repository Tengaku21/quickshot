use image::RgbaImage;
use quickshot_core::structs::{CapturedScreen, MonitorInfo, Selection};
use xcap::Monitor;

fn sanitize_scale(raw: f32) -> f32 {
    if raw.is_finite() {
        raw.clamp(1.0, 4.0)
    } else {
        1.0
    }
}

pub fn capture_virtual_screen() -> Result<CapturedScreen, String> {
    let monitors = Monitor::all().map_err(|e| format!("Failed to list monitors: {e}"))?;
    if monitors.is_empty() {
        return Err("No monitors detected".to_string());
    }

    if monitors.len() == 1 {
        let mon = &monitors[0];
        let origin_x = mon.x().unwrap_or(0);
        let origin_y = mon.y().unwrap_or(0);
        let scale_factor = sanitize_scale(mon.scale_factor().unwrap_or(1.0));
        let image = mon
            .capture_image()
            .map_err(|e| format!("Failed to capture monitor: {e}"))?;
        let primary_rect = Selection {
            left: 0,
            top: 0,
            right: image.width() as i32,
            bottom: image.height() as i32,
        };
        return Ok(CapturedScreen {
            origin_x,
            origin_y,
            primary_rect,
            monitors: vec![MonitorInfo {
                rect: primary_rect,
                scale_factor,
                is_primary: true,
            }],
            image,
        });
    }

    let mut min_x = i32::MAX;
    let mut min_y = i32::MAX;
    let mut max_x = i32::MIN;
    let mut max_y = i32::MIN;

    let mut shots = Vec::with_capacity(monitors.len());
    for mon in monitors {
        let x = mon.x().unwrap_or(0);
        let y = mon.y().unwrap_or(0);
        let is_primary = mon.is_primary().unwrap_or(false);
        let scale_factor = sanitize_scale(mon.scale_factor().unwrap_or(1.0));
        let img = mon
            .capture_image()
            .map_err(|e| format!("Failed to capture monitor: {e}"))?;
        let w = img.width() as i32;
        let h = img.height() as i32;

        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x + w);
        max_y = max_y.max(y + h);
        shots.push((x, y, is_primary, scale_factor, img));
    }

    let total_w = (max_x - min_x).max(1) as u32;
    let total_h = (max_y - min_y).max(1) as u32;
    let mut canvas = RgbaImage::new(total_w, total_h);
    let dst_stride = (total_w as usize) * 4;
    let dst_raw = canvas.as_mut();

    let mut primary_rect = Selection {
        left: 0,
        top: 0,
        right: total_w as i32,
        bottom: total_h as i32,
    };
    let mut monitor_infos = Vec::with_capacity(shots.len());

    for (x, y, is_primary, scale_factor, shot) in shots {
        let ox = (x - min_x) as usize;
        let oy = (y - min_y) as usize;
        let sw = shot.width() as usize;
        let sh = shot.height() as usize;
        let rect = Selection {
            left: ox as i32,
            top: oy as i32,
            right: (ox + sw) as i32,
            bottom: (oy + sh) as i32,
        };
        if is_primary {
            primary_rect = rect;
        }
        monitor_infos.push(MonitorInfo {
            rect,
            scale_factor,
            is_primary,
        });
        let src_stride = sw * 4;
        let src_raw = shot.as_raw();

        for row in 0..sh {
            let dst_off = (oy + row) * dst_stride + ox * 4;
            let src_off = row * src_stride;
            dst_raw[dst_off..dst_off + src_stride]
                .copy_from_slice(&src_raw[src_off..src_off + src_stride]);
        }
    }

    Ok(CapturedScreen {
        origin_x: min_x,
        origin_y: min_y,
        primary_rect,
        monitors: monitor_infos,
        image: canvas,
    })
}
