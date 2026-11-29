use image::{Rgba, RgbaImage};
use quickshot::core::structs::Annotation;
use quickshot::editor::render_annotations_onto_image;

fn blank_image(w: u32, h: u32) -> RgbaImage {
    RgbaImage::from_pixel(w, h, Rgba([20, 20, 20, 255]))
}

#[test]
fn renders_vector_annotations_onto_image() {
    let mut img = blank_image(200, 200);
    let before = img.clone();

    let annotations = vec![
        Annotation::Pen {
            points: vec![(10.0, 10.0), (80.0, 40.0)],
            color: [239, 68, 68],
            width: 4.0,
        },
        Annotation::Arrow {
            start: (20.0, 120.0),
            end: (140.0, 120.0),
            color: [59, 130, 246],
            width: 4.0,
        },
        Annotation::Rectangle {
            start: (100.0, 20.0),
            end: (180.0, 80.0),
            color: [34, 197, 94],
            width: 3.0,
            filled: true,
        },
        Annotation::Highlighter {
            points: vec![(10.0, 160.0), (150.0, 160.0)],
            color: [250, 204, 21],
            width: 16.0,
        },
    ];

    render_annotations_onto_image(&mut img, 0.0, 0.0, &annotations, None, None);
    assert_ne!(img.as_raw(), before.as_raw());
    // Center of filled green rectangle should be painted green
    assert_eq!(*img.get_pixel(140, 50), Rgba([34, 197, 94, 255]));
}

#[test]
fn blur_only_modifies_selected_region() {
    let mut img = RgbaImage::from_fn(100, 100, |x, y| {
        if (x + y) % 2 == 0 {
            Rgba([255, 255, 255, 255])
        } else {
            Rgba([0, 0, 0, 255])
        }
    });
    let original_corner = *img.get_pixel(5, 5);

    let blur = Annotation::Blur {
        start: (30.0, 30.0),
        end: (70.0, 70.0),
        block_size: 10,
    };
    render_annotations_onto_image(&mut img, 0.0, 0.0, &[blur], None, None);

    // Outside blur region stays untouched
    assert_eq!(*img.get_pixel(5, 5), original_corner);
    // Inside blur region, checkerboard averages toward gray
    let px = img.get_pixel(45, 45);
    assert!(px[0] > 80 && px[0] < 180);
}
