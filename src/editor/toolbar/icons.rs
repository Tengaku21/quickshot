use crate::editor::structs::{ButtonRect, ToolbarAction};
use crate::core::structs::Tool;
use tiny_skia::{
    Color, FillRule, LineCap, LineJoin, Paint, PathBuilder, PixmapMut, Rect, Stroke, Transform,
};

pub fn draw_button_icon(
    pixmap: &mut PixmapMut<'_>,
    btn: &ButtonRect,
    offset_x: f32,
    offset_y: f32,
    color: Color,
    stroke_idx: usize,
    rect_filled: bool,
    scale: f32,
) {
    let cx = btn.x as f32 - offset_x + btn.w as f32 * 0.5;
    let cy = btn.y as f32 - offset_y + btn.h as f32 * 0.5;
    let s = scale.max(1.0);
    let px = |dx: f32| cx + dx * s;
    let py = |dy: f32| cy + dy * s;

    let mut paint = Paint::default();
    paint.set_color(color);
    paint.anti_alias = true;
    let stroke = Stroke {
        width: 1.8 * s,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Default::default()
    };

    match btn.action {
        ToolbarAction::Tool(Tool::Select) => {
            let mut pb = PathBuilder::new();
            pb.move_to(px(-5.0), py(-7.0));
            pb.line_to(px(-5.0), py(6.0));
            pb.line_to(px(-1.5), py(2.5));
            pb.line_to(px(2.0), py(7.5));
            pb.line_to(px(4.5), py(6.0));
            pb.line_to(px(1.0), py(1.5));
            pb.line_to(px(5.5), py(1.5));
            pb.close();
            if let Some(p) = pb.finish() {
                pixmap.fill_path(&p, &paint, FillRule::Winding, Transform::identity(), None);
            }
        }
        ToolbarAction::Tool(Tool::Pen) => {
            let mut pb = PathBuilder::new();
            pb.move_to(px(-6.0), py(6.0));
            pb.line_to(px(-4.0), py(1.0));
            pb.line_to(px(3.5), py(-6.5));
            pb.line_to(px(6.5), py(-3.5));
            pb.line_to(px(-1.0), py(4.0));
            pb.close();
            if let Some(p) = pb.finish() {
                pixmap.stroke_path(&p, &paint, &stroke, Transform::identity(), None);
            }
        }
        ToolbarAction::Tool(Tool::Arrow) => {
            let mut pb = PathBuilder::new();
            pb.move_to(px(-6.0), py(6.0));
            pb.line_to(px(6.0), py(-6.0));
            pb.move_to(px(0.5), py(-6.0));
            pb.line_to(px(6.0), py(-6.0));
            pb.line_to(px(6.0), py(-0.5));
            if let Some(p) = pb.finish() {
                pixmap.stroke_path(&p, &paint, &stroke, Transform::identity(), None);
            }
        }
        ToolbarAction::Tool(Tool::Rectangle) => {
            if let Some(r) = Rect::from_xywh(px(-6.5), py(-5.0), 13.0 * s, 10.0 * s) {
                if rect_filled {
                    pixmap.fill_rect(r, &paint, Transform::identity(), None);
                } else {
                    pixmap.stroke_path(
                        &PathBuilder::from_rect(r),
                        &paint,
                        &stroke,
                        Transform::identity(),
                        None,
                    );
                }
            }
        }
        ToolbarAction::Tool(Tool::Highlighter) => {
            let mut pb = PathBuilder::new();
            pb.move_to(px(-6.0), py(3.0));
            pb.line_to(px(6.0), py(-3.0));
            if let Some(p) = pb.finish() {
                let wide = Stroke {
                    width: 5.5 * s,
                    line_cap: LineCap::Butt,
                    ..Default::default()
                };
                paint.set_color(Color::from_rgba8(250, 204, 21, 220));
                pixmap.stroke_path(&p, &paint, &wide, Transform::identity(), None);
            }
        }
        ToolbarAction::Tool(Tool::Blur) => {
            for gy in 0..3 {
                for gx in 0..3 {
                    let alpha = if (gx + gy) % 2 == 0 { 235 } else { 110 };
                    paint.set_color(Color::from_rgba8(230, 230, 240, alpha));
                    if let Some(r) = Rect::from_xywh(
                        px(-6.0 + (gx as f32) * 4.2),
                        py(-6.0 + (gy as f32) * 4.2),
                        3.6 * s,
                        3.6 * s,
                    ) {
                        pixmap.fill_rect(r, &paint, Transform::identity(), None);
                    }
                }
            }
        }
        ToolbarAction::Tool(Tool::Text) => {
            let mut pb = PathBuilder::new();
            pb.move_to(px(-5.5), py(-6.0));
            pb.line_to(px(5.5), py(-6.0));
            pb.move_to(px(0.0), py(-6.0));
            pb.line_to(px(0.0), py(6.5));
            if let Some(p) = pb.finish() {
                pixmap.stroke_path(&p, &paint, &stroke, Transform::identity(), None);
            }
        }
        ToolbarAction::CycleStroke => {
            let r = match stroke_idx {
                0 => 2.5,
                1 => 4.2,
                _ => 6.0,
            } * s;
            if let Some(dot) = PathBuilder::from_circle(cx, cy, r) {
                pixmap.fill_path(&dot, &paint, FillRule::Winding, Transform::identity(), None);
            }
        }
        ToolbarAction::Undo => {
            let mut pb = PathBuilder::new();
            pb.move_to(px(-6.0), py(-1.5));
            pb.line_to(px(-2.0), py(-5.5));
            pb.move_to(px(-6.0), py(-1.5));
            pb.line_to(px(-2.0), py(2.5));
            pb.move_to(px(-5.5), py(-1.5));
            pb.line_to(px(2.5), py(-1.5));
            pb.quad_to(px(6.5), py(-1.5), px(6.5), py(2.5));
            pb.quad_to(px(6.5), py(6.0), px(2.0), py(6.0));
            pb.line_to(px(-2.0), py(6.0));
            if let Some(p) = pb.finish() {
                pixmap.stroke_path(&p, &paint, &stroke, Transform::identity(), None);
            }
        }
        ToolbarAction::Copy => {
            if let Some(r1) = Rect::from_xywh(px(-5.5), py(-3.5), 8.0 * s, 9.5 * s) {
                pixmap.stroke_path(
                    &PathBuilder::from_rect(r1),
                    &paint,
                    &stroke,
                    Transform::identity(),
                    None,
                );
            }
            let mut pb = PathBuilder::new();
            pb.move_to(px(-2.5), py(-6.0));
            pb.line_to(px(5.5), py(-6.0));
            pb.line_to(px(5.5), py(3.0));
            if let Some(p) = pb.finish() {
                pixmap.stroke_path(&p, &paint, &stroke, Transform::identity(), None);
            }
        }
        ToolbarAction::Save => {
            let mut pb = PathBuilder::new();
            pb.move_to(px(0.0), py(-6.5));
            pb.line_to(px(0.0), py(2.5));
            pb.move_to(px(-3.5), py(-1.0));
            pb.line_to(px(0.0), py(2.5));
            pb.line_to(px(3.5), py(-1.0));
            pb.move_to(px(-6.0), py(3.5));
            pb.line_to(px(-6.0), py(6.5));
            pb.line_to(px(6.0), py(6.5));
            pb.line_to(px(6.0), py(3.5));
            if let Some(p) = pb.finish() {
                pixmap.stroke_path(&p, &paint, &stroke, Transform::identity(), None);
            }
        }
        ToolbarAction::Cancel => {
            let mut pb = PathBuilder::new();
            pb.move_to(px(-5.0), py(-5.0));
            pb.line_to(px(5.0), py(5.0));
            pb.move_to(px(5.0), py(-5.0));
            pb.line_to(px(-5.0), py(5.0));
            if let Some(p) = pb.finish() {
                pixmap.stroke_path(&p, &paint, &stroke, Transform::identity(), None);
            }
        }
        ToolbarAction::Color(_) => {}
    }
}
