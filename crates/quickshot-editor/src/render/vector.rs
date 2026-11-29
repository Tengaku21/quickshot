use quickshot_core::structs::Annotation;
use tiny_skia::{
    Color, FillRule, LineCap, LineJoin, Paint, PathBuilder, PixmapMut, Rect, Stroke, Transform,
};

pub fn render_vector_annotation(
    pixmap: &mut PixmapMut<'_>,
    ann: &Annotation,
    offset_x: f32,
    offset_y: f32,
) {
    match ann {
        Annotation::Pen {
            points,
            color,
            width,
        } => draw_polyline(pixmap, points, offset_x, offset_y, *color, 255, *width),
        Annotation::Highlighter {
            points,
            color,
            width,
        } => draw_polyline(pixmap, points, offset_x, offset_y, *color, 110, *width),
        Annotation::Rectangle {
            start,
            end,
            color,
            width,
            filled,
        } => draw_rectangle(pixmap, *start, *end, offset_x, offset_y, *color, *width, *filled),
        Annotation::Arrow {
            start,
            end,
            color,
            width,
        } => draw_arrow(
            pixmap,
            (start.0 - offset_x, start.1 - offset_y),
            (end.0 - offset_x, end.1 - offset_y),
            *color,
            *width,
        ),
        Annotation::Blur { .. } | Annotation::Text { .. } => {}
    }
}

fn draw_polyline(
    pixmap: &mut PixmapMut<'_>,
    points: &[(f32, f32)],
    ox: f32,
    oy: f32,
    color: [u8; 3],
    alpha: u8,
    width: f32,
) {
    if points.is_empty() {
        return;
    }
    let mut paint = Paint::default();
    paint.set_color(Color::from_rgba8(color[0], color[1], color[2], alpha));
    paint.anti_alias = true;

    if points.len() == 1 {
        if let Some(dot) = PathBuilder::from_circle(points[0].0 - ox, points[0].1 - oy, width * 0.5)
        {
            pixmap.fill_path(&dot, &paint, FillRule::Winding, Transform::identity(), None);
        }
        return;
    }

    let mut pb = PathBuilder::new();
    pb.move_to(points[0].0 - ox, points[0].1 - oy);
    for &(x, y) in &points[1..] {
        pb.line_to(x - ox, y - oy);
    }
    if let Some(path) = pb.finish() {
        let stroke = Stroke {
            width,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Default::default()
        };
        pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
}

fn draw_rectangle(
    pixmap: &mut PixmapMut<'_>,
    start: (f32, f32),
    end: (f32, f32),
    ox: f32,
    oy: f32,
    color: [u8; 3],
    width: f32,
    filled: bool,
) {
    let x0 = (start.0 - ox).min(end.0 - ox);
    let y0 = (start.1 - oy).min(end.1 - oy);
    let rw = (end.0 - start.0).abs();
    let rh = (end.1 - start.1).abs();
    if rw < 1.0 || rh < 1.0 {
        return;
    }
    if let Some(rect) = Rect::from_xywh(x0, y0, rw, rh) {
        let mut paint = Paint::default();
        paint.set_color(Color::from_rgba8(color[0], color[1], color[2], 255));
        paint.anti_alias = true;
        if filled {
            pixmap.fill_rect(rect, &paint, Transform::identity(), None);
        } else {
            let path = PathBuilder::from_rect(rect);
            let stroke = Stroke {
                width,
                line_join: LineJoin::Round,
                ..Default::default()
            };
            pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
        }
    }
}

fn draw_arrow(
    pixmap: &mut PixmapMut<'_>,
    start: (f32, f32),
    end: (f32, f32),
    color: [u8; 3],
    width: f32,
) {
    let (dx, dy) = (end.0 - start.0, end.1 - start.1);
    let len = (dx * dx + dy * dy).sqrt();
    if len < 2.0 {
        return;
    }

    let (ux, uy) = (dx / len, dy / len);
    let head_len = (width * 4.2).clamp(12.0, 26.0).min(len * 0.65);
    let head_half_w = head_len * 0.45;
    let (base_x, base_y) = (end.0 - ux * head_len, end.1 - uy * head_len);

    let mut paint = Paint::default();
    paint.set_color(Color::from_rgba8(color[0], color[1], color[2], 255));
    paint.anti_alias = true;

    let mut shaft = PathBuilder::new();
    shaft.move_to(start.0, start.1);
    shaft.line_to(base_x + ux * (width * 0.4), base_y + uy * (width * 0.4));
    if let Some(path) = shaft.finish() {
        let stroke = Stroke {
            width,
            line_cap: LineCap::Round,
            ..Default::default()
        };
        pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }

    let mut head = PathBuilder::new();
    head.move_to(end.0, end.1);
    head.line_to(base_x - uy * head_half_w, base_y + ux * head_half_w);
    head.line_to(base_x + uy * head_half_w, base_y - ux * head_half_w);
    head.close();
    if let Some(path) = head.finish() {
        pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
    }
}
