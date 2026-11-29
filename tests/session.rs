use image::{Rgba, RgbaImage};
use quickshot::core::structs::{CapturedScreen, Config, MonitorInfo, Selection, Tool};
use quickshot::editor::ToolbarAction;
use quickshot::overlay::OverlaySession;
use winit::keyboard::{Key, ModifiersState, NamedKey};

fn test_session(w: u32, h: u32, scale: f32) -> OverlaySession {
    let rect = Selection { left: 0, top: 0, right: w as i32, bottom: h as i32 };
    let screen = CapturedScreen {
        origin_x: 0,
        origin_y: 0,
        primary_rect: rect,
        monitors: vec![MonitorInfo { rect, scale_factor: scale, is_primary: true }],
        image: RgbaImage::from_pixel(w, h, Rgba([100, 120, 140, 255])),
    };
    OverlaySession::new(screen, Config::default())
}

#[test]
fn drag_select_annotate_undo_and_cancel() {
    let mut session = test_session(800, 600, 1.5);

    assert!(!session.on_left_down(100, 100));
    assert!(session.on_mouse_move(400, 300));
    session.on_left_up();
    assert_eq!(
        session.selection,
        Some(Selection { left: 100, top: 100, right: 400, bottom: 300 })
    );

    let tb = session.toolbar().expect("toolbar visible");
    let pen_btn = tb
        .buttons
        .iter()
        .find(|b| b.action == ToolbarAction::Tool(Tool::Pen))
        .expect("pen button");
    assert!(!session.on_left_down(pen_btn.x + pen_btn.w / 2, pen_btn.y + pen_btn.h / 2));
    session.on_left_up();
    assert_eq!(session.active_tool, Tool::Pen);

    assert!(!session.on_left_down(150, 150));
    assert!(session.on_mouse_move(250, 200));
    session.on_left_up();
    assert_eq!(session.annotations.len(), 1);

    assert!(!session.on_key_press(&Key::Character("z".into()), ModifiersState::CONTROL, None));
    assert!(session.annotations.is_empty());

    let mut frame = vec![0u32; 800 * 600];
    session.render_into(&mut frame);
    assert!(frame.iter().any(|&px| px != 0));

    assert!(!session.on_right_click());
    assert_eq!(session.active_tool, Tool::Select);
    assert!(session.on_right_click());
}

#[test]
fn text_annotation_typing_and_commit() {
    let mut session = test_session(800, 600, 1.0);
    session.on_left_down(50, 50);
    session.on_mouse_move(450, 350);
    session.on_left_up();

    session.active_tool = Tool::Text;
    session.on_left_down(120, 120);
    assert!(session.active_text.is_some());

    session.on_key_press(&Key::Character("H".into()), ModifiersState::empty(), Some("H"));
    session.on_key_press(&Key::Character("i".into()), ModifiersState::empty(), Some("i"));
    session.on_key_press(&Key::Named(NamedKey::Enter), ModifiersState::empty(), None);

    assert!(session.active_text.is_none());
    assert_eq!(session.annotations.len(), 1);
}

#[test]
fn committed_annotation_cache_reuses_and_invalidates_on_change() {
    let mut session = test_session(400, 300, 1.0);
    let mut frame = vec![0u32; 400 * 300];

    session.on_left_down(50, 50);
    session.on_mouse_move(250, 200);
    session.on_left_up();

    session.active_tool = Tool::Pen;
    session.on_left_down(80, 80);
    session.on_mouse_move(140, 120);
    session.on_left_up();
    session.render_into(&mut frame);
    let rev1 = session.committed_cache.as_ref().expect("cache populated").rev;

    session.on_left_down(100, 100);
    session.on_mouse_move(180, 150);
    session.render_into(&mut frame);
    assert_eq!(session.committed_cache.as_ref().unwrap().rev, rev1);

    session.on_left_up();
    session.render_into(&mut frame);
    let rev2 = session.committed_cache.as_ref().unwrap().rev;
    assert!(rev2 > rev1);
}

#[test]
fn clicking_outside_selection_preserves_annotations_until_new_drag() {
    let mut session = test_session(800, 600, 1.0);
    session.on_left_down(100, 100);
    session.on_mouse_move(300, 300);
    session.on_left_up();

    session.active_tool = Tool::Pen;
    session.on_left_down(150, 150);
    session.on_mouse_move(200, 200);
    session.on_left_up();
    assert_eq!(session.annotations.len(), 1);

    session.active_tool = Tool::Select;
    session.on_left_down(500, 500);
    session.on_left_up();
    assert_eq!(
        session.selection,
        Some(Selection { left: 100, top: 100, right: 300, bottom: 300 })
    );
    assert_eq!(session.annotations.len(), 1);

    session.on_left_down(400, 400);
    session.on_mouse_move(600, 550);
    session.on_left_up();
    assert_eq!(
        session.selection,
        Some(Selection { left: 400, top: 400, right: 600, bottom: 550 })
    );
    assert!(session.annotations.is_empty());
}
