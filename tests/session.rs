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

    // Drag to create a selection
    assert!(!session.on_left_down(100, 100));
    assert!(session.on_mouse_move(400, 300));
    session.on_left_up();
    assert_eq!(
        session.selection,
        Some(Selection { left: 100, top: 100, right: 400, bottom: 300 })
    );

    // Click Pen tool on the toolbar
    let tb = session.toolbar().expect("toolbar visible");
    let pen_btn = tb
        .buttons
        .iter()
        .find(|b| b.action == ToolbarAction::Tool(Tool::Pen))
        .expect("pen button");
    assert!(!session.on_left_down(pen_btn.x + pen_btn.w / 2, pen_btn.y + pen_btn.h / 2));
    session.on_left_up();
    assert_eq!(session.active_tool, Tool::Pen);

    // Draw a stroke inside the selection
    assert!(!session.on_left_down(150, 150));
    assert!(session.on_mouse_move(250, 200));
    session.on_left_up();
    assert_eq!(session.annotations.len(), 1);

    // Undo via Ctrl+Z
    assert!(!session.on_key_press(&Key::Character("z".into()), ModifiersState::CONTROL, None));
    assert!(session.annotations.is_empty());

    // Render frame into softbuffer-sized slice without panicking
    let mut frame = vec![0u32; 800 * 600];
    session.render_into(&mut frame);
    assert!(frame.iter().any(|&px| px != 0));

    // Right-click resets tool to Select first, second right-click closes overlay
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
