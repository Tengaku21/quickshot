use quickshot::core::structs::Tool;
use quickshot::editor::{ToolbarAction, ToolbarLayout};

#[test]
fn toolbar_scales_with_dpi_and_renders() {
    let tb1 = ToolbarLayout::compute(100, 1200, 600, 1920, 1080, 1.0);
    let tb2 = ToolbarLayout::compute(200, 2400, 1200, 3840, 2160, 2.0);

    assert_eq!(tb2.bar_h, tb1.bar_h * 2);
    assert_eq!(tb2.bar_w, tb1.bar_w * 2);
    assert_eq!(tb2.buttons[0].w, tb1.buttons[0].w * 2);
    assert!(tb2.render_pixmap(Tool::Select, 0, 1, false, None, true).is_some());

    let tb15 = ToolbarLayout::compute(150, 1800, 900, 2560, 1440, 1.5);
    assert!(tb15.bar_w > tb1.bar_w && tb15.bar_w < tb2.bar_w);
    assert!(
        tb15.render_pixmap(Tool::Rectangle, 2, 0, true, Some(ToolbarAction::Save), false)
            .is_some()
    );
}

#[test]
fn toolbar_hit_tests_buttons_and_clamps_to_screen() {
    // Selection near the bottom-left edge should keep the toolbar inside screen bounds
    let tb = ToolbarLayout::compute(10, 80, 1070, 1920, 1080, 1.0);
    assert!(tb.bar_x >= 0);
    assert!(tb.bar_y >= 0);
    assert!(tb.bar_x + tb.bar_w <= 1920);
    assert!(tb.bar_y + tb.bar_h <= 1080);

    let save_btn = tb
        .buttons
        .iter()
        .find(|b| b.action == ToolbarAction::Save)
        .expect("save button");
    let hit = tb
        .hit_test(save_btn.x + save_btn.w / 2, save_btn.y + save_btn.h / 2)
        .expect("hit save button");
    assert_eq!(hit.action, ToolbarAction::Save);
    assert!(tb.contains(save_btn.x, save_btn.y));
    assert!(!tb.contains(tb.bar_x - 1, tb.bar_y));
}
