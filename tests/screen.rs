use image::RgbaImage;
use quickshot::core::structs::{CapturedScreen, MonitorInfo, ResizeHandle, Selection};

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
fn selection_normalizes_and_validates() {
    let sel = Selection::normalized(300, 200, 100, 50);
    assert_eq!(sel, Selection { left: 100, top: 50, right: 300, bottom: 200 });
    assert_eq!(sel.width(), 200);
    assert_eq!(sel.height(), 150);
    assert!(sel.is_valid());
    assert!(sel.contains(150, 100));
    assert!(!sel.contains(50, 100));

    let tiny = Selection::normalized(10, 10, 12, 12);
    assert!(!tiny.is_valid());
}

#[test]
fn selection_move_and_resize_clamp_to_bounds() {
    let sel = Selection { left: 100, top: 100, right: 300, bottom: 250 };

    let moved = sel.moved_clamped(-500, 900, 1000, 800);
    assert_eq!(moved, Selection { left: 0, top: 650, right: 200, bottom: 800 });

    let resized = sel.resized(ResizeHandle::SE, 1500, 900, 1000, 800);
    assert_eq!(resized, Selection { left: 100, top: 100, right: 1000, bottom: 800 });

    // Dragging NW past SE normalizes cleanly
    let flipped = sel.resized(ResizeHandle::NW, 400, 350, 1000, 800);
    assert_eq!(flipped, Selection { left: 300, top: 250, right: 400, bottom: 350 });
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
