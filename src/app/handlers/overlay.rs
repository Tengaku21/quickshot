use crate::app::structs::OverlayWindow;
use std::num::NonZeroU32;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::keyboard::ModifiersState;

pub fn handle_overlay_event(
    ov: &mut OverlayWindow,
    event: WindowEvent,
    modifiers: ModifiersState,
) -> bool {
    match event {
        WindowEvent::CloseRequested => return true,
        WindowEvent::Resized(size) => {
            if let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) {
                let _ = ov.surface.resize(w, h);
            }
        }
        WindowEvent::RedrawRequested => {
            if let Ok(mut buf) = ov.surface.buffer_mut() {
                ov.session.render_into(&mut buf);
                let _ = buf.present();
            }
        }
        WindowEvent::CursorMoved { position, .. } => {
            let (x, y) = (position.x.round() as i32, position.y.round() as i32);
            ov.cursor_pos = (x, y);
            ov.window.set_cursor(ov.session.cursor_for(x, y));
            if ov.session.on_mouse_move(x, y) {
                ov.window.request_redraw();
            }
        }
        WindowEvent::MouseInput { state, button, .. } => {
            let (x, y) = ov.cursor_pos;
            let close = match (button, state) {
                (MouseButton::Left, ElementState::Pressed) => ov.session.on_left_down(x, y),
                (MouseButton::Left, ElementState::Released) => {
                    ov.session.on_left_up();
                    false
                }
                (MouseButton::Right, ElementState::Pressed) => ov.session.on_right_click(),
                _ => return false,
            };
            ov.window.request_redraw();
            return close;
        }
        WindowEvent::KeyboardInput { event: key_ev, .. }
            if key_ev.state == ElementState::Pressed =>
        {
            let close = ov.session.on_key_press(
                &key_ev.logical_key,
                modifiers,
                key_ev.text.as_deref(),
            );
            ov.window.request_redraw();
            return close;
        }
        _ => {}
    }
    false
}
