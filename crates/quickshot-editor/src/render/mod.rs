pub mod blur;
pub mod text;
pub mod vector;

use image::RgbaImage;
use quickshot_core::structs::Annotation;
use tiny_skia::PixmapMut;

pub fn render_annotations_onto_image(
    image: &mut RgbaImage,
    offset_x: f32,
    offset_y: f32,
    annotations: &[Annotation],
    in_progress: Option<&Annotation>,
    active_text: Option<&Annotation>,
) {
    for ann in annotations.iter().chain(in_progress.into_iter()) {
        if let Annotation::Blur {
            start,
            end,
            block_size,
        } = ann
        {
            blur::apply_pixelate(
                image,
                (start.0 - offset_x).round() as i32,
                (start.1 - offset_y).round() as i32,
                (end.0 - offset_x).round() as i32,
                (end.1 - offset_y).round() as i32,
                (*block_size).max(4),
            );
        }
    }

    let (w, h) = (image.width(), image.height());
    if let Some(mut pixmap) = PixmapMut::from_bytes(image.as_mut(), w, h) {
        for ann in annotations.iter().chain(in_progress.into_iter()) {
            vector::render_vector_annotation(&mut pixmap, ann, offset_x, offset_y);
        }
    }

    text::render_text_annotations(image, offset_x, offset_y, annotations, active_text);
}
