use crate::app::helpers::dwm::disable_window_animations;
use softbuffer::{Context as SoftContext, Surface};
use std::num::NonZeroU32;
use std::sync::Arc;
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowAttributes};

pub fn create_surface_window(
    event_loop: &ActiveEventLoop,
    attrs: WindowAttributes,
    exact_bounds: Option<(i32, i32, u32, u32)>,
    disable_dwm_anim: bool,
    render_first_frame: impl FnOnce(&mut [u32], u32, u32, f32),
) -> Option<(Arc<Window>, Surface<Arc<Window>, Arc<Window>>)> {
    // Start hidden and present frame 0 before showing to avoid a blank white flash
    // and multi-monitor DPI reposition jump.
    let window = Arc::new(event_loop.create_window(attrs.with_visible(false)).ok()?);

    if disable_dwm_anim {
        disable_window_animations(&window);
    }
    if let Some((x, y, w, h)) = exact_bounds {
        window.set_outer_position(PhysicalPosition::new(x, y));
        let _ = window.request_inner_size(PhysicalSize::new(w, h));
    }

    let ctx = SoftContext::new(window.clone()).ok()?;
    let mut surface = Surface::new(&ctx, window.clone()).ok()?;

    let actual = window.inner_size();
    let scale = window.scale_factor() as f32;
    if let (Some(nw), Some(nh)) = (NonZeroU32::new(actual.width), NonZeroU32::new(actual.height)) {
        let _ = surface.resize(nw, nh);
        if let Ok(mut buf) = surface.buffer_mut() {
            render_first_frame(&mut buf, actual.width, actual.height, scale);
            let _ = buf.present();
        }
    }

    window.set_visible(true);
    window.focus_window();
    Some((window, surface))
}
