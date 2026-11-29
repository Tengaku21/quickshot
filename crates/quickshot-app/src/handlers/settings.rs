use crate::structs::SettingsWindow;
use quickshot_settings::SettingsEvent;
use std::num::NonZeroU32;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::keyboard::ModifiersState;

pub fn handle_settings_event(
    sw: &mut SettingsWindow,
    event: WindowEvent,
    modifiers: ModifiersState,
) -> Option<SettingsEvent> {
    match event {
        WindowEvent::CloseRequested => return Some(SettingsEvent::Closed),
        WindowEvent::Resized(size) => {
            if let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) {
                let _ = sw.surface.resize(w, h);
            }
        }
        WindowEvent::RedrawRequested => {
            let size = sw.window.inner_size();
            if let Ok(mut buf) = sw.surface.buffer_mut() {
                sw.state.render_into(&mut buf, size.width, size.height);
                let _ = buf.present();
            }
        }
        WindowEvent::CursorMoved { position, .. } => {
            let (x, y) = (position.x.round() as i32, position.y.round() as i32);
            sw.cursor_pos = (x, y);
            if sw.state.on_mouse_move(x, y) {
                sw.window.request_redraw();
            }
        }
        WindowEvent::MouseInput {
            state: ElementState::Pressed,
            button: MouseButton::Left,
            ..
        } => {
            let (x, y) = sw.cursor_pos;
            let result = sw.state.on_click(x, y);
            sw.window.request_redraw();
            return result;
        }
        WindowEvent::KeyboardInput { event: key_ev, .. }
            if key_ev.state == ElementState::Pressed =>
        {
            if sw
                .state
                .on_key_press(key_ev.physical_key, &key_ev.logical_key, modifiers)
            {
                sw.window.request_redraw();
            }
        }
        _ => {}
    }
    None
}
