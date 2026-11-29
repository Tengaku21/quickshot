use image::RgbaImage;
use quickshot_core::helpers::draw::draw_text_rgba;
use quickshot_core::structs::Annotation;

pub fn render_text_annotations(
    image: &mut RgbaImage,
    offset_x: f32,
    offset_y: f32,
    annotations: &[Annotation],
    active_text: Option<&Annotation>,
) {
    let (w, h) = (image.width(), image.height());
    let buf = image.as_mut();
    for (is_active, ann) in annotations
        .iter()
        .map(|a| (false, a))
        .chain(active_text.into_iter().map(|a| (true, a)))
    {
        if let Annotation::Text {
            pos,
            text,
            color,
            font_size,
        } = ann
        {
            let display = if is_active {
                format!("{text}|")
            } else {
                text.clone()
            };
            draw_text_rgba(
                buf,
                w,
                h,
                pos.0 - offset_x,
                pos.1 - offset_y,
                &display,
                *color,
                *font_size as f32,
                true,
            );
        }
    }
}
