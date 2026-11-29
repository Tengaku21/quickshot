use crate::app::structs::SettingsWindow;
use crate::settings::{SETTINGS_HEIGHT, SETTINGS_WIDTH, SettingsEvent};
use std::num::NonZeroU32;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::keyboard::ModifiersState;

pub fn handle_settings_event(
    sw: &mut SettingsWindow,
    event: WindowEvent,
    modifiers: ModifiersState,
) -> Option<SettingsEvent> {
    match event {
        WindowEvent::CloseRequested => return Some(SettingsEvent::Closed),
        WindowEvent::ScaleFactorChanged {
            scale_factor,
            mut inner_size_writer,
        } => {
            let target =
                LogicalSize::new(SETTINGS_WIDTH, SETTINGS_HEIGHT).to_physical::<u32>(scale_factor);
            let _ = inner_size_writer.request_inner_size(target);
            sw.window.request_redraw();
        }
        WindowEvent::Resized(size) => {
            if let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) {
                let _ = sw.surface.resize(w, h);
                sw.window.request_redraw();
            }
        }
        WindowEvent::RedrawRequested => {
            let size = sw.window.inner_size();
            let scale = sw.window.scale_factor() as f32;
            if let Ok(mut buf) = sw.surface.buffer_mut() {
                sw.state.render_into(&mut buf, size.width, size.height, scale);
                let _ = buf.present();
            }
        }
        WindowEvent::CursorMoved { position, .. } => {
            let scale = sw.window.scale_factor().max(1.0);
            let (x, y) = (
                (position.x / scale).round() as i32,
                (position.y / scale).round() as i32,
            );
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
