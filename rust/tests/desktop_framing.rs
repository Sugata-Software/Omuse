use image::Rgba;
use omuse::{
    editor::{Editor, ImagePlacement},
    model::{Document, Layer},
    raster,
};
const CORNERS: [(u32, u32); 4] = [(0, 0), (1279, 0), (0, 719), (1279, 719)];
fn photo() -> Layer {
    let mut layer = Layer::paint("Photo", 1280, 720);
    for (x, y) in CORNERS {
        layer
            .image
            .as_mut()
            .unwrap()
            .put_pixel(x, y, Rgba([255, 32, 64, 255]));
    }
    layer
}
#[test]
fn expanded_photo_keeps_all_corners_in_export_and_undo_redo() {
    let mut e = Editor::new(Document::new(640, 480));
    let original = e.active_layer.clone();
    e.place_image(photo(), ImagePlacement::Expand).unwrap();
    let added = e.active_layer.clone();
    assert_ne!(original, added);
    assert_eq!(e.undo_depth(), 1);
    assert_eq!(e.expanded_bounds(), None);
    assert!(e.undo());
    assert_eq!(e.active_layer, original);
    assert_eq!((e.document.width, e.document.height), (640, 480));
    assert!(e.document.find_layer(&added).is_none());
    assert!(e.redo());
    let pixels = raster::composite(&e.document);
    assert_eq!(pixels.dimensions(), (1280, 720));
    for (x, y) in CORNERS {
        assert_eq!(pixels.get_pixel(x, y)[3], 255);
        assert_eq!(pixels.get_pixel(x, y)[0], 255);
    }
}
#[test]
fn fit_centres_without_resampling_or_upscaling() {
    let mut e = Editor::new(Document::new(640, 480));
    e.place_image(photo(), ImagePlacement::Fit).unwrap();
    let l = e.document.find_layer(&e.active_layer).unwrap();
    assert_eq!(
        (l.scale_x, l.scale_y, l.offset_x, l.offset_y),
        (0.5, 0.5, 0., 60.)
    );
    assert_eq!(l.image.as_ref().unwrap().dimensions(), (1280, 720));
    assert_eq!(e.expanded_bounds(), None);
    e.place_image(Layer::paint("Logo", 100, 100), ImagePlacement::Fit)
        .unwrap();
    let l = e.document.find_layer(&e.active_layer).unwrap();
    assert_eq!(
        (l.scale_x, l.scale_y, l.offset_x, l.offset_y),
        (1., 1., 270., 190.)
    );
}
#[test]
fn intentional_crop_can_be_recovered_with_rotated_and_negative_bounds() {
    let mut e = Editor::new(Document::new(640, 480));
    e.place_image(photo(), ImagePlacement::Clip).unwrap();
    assert_eq!(e.expanded_bounds(), Some((0, 0, 1280, 720)));
    let l = e.document.find_layer_mut(&e.active_layer).unwrap();
    l.rotation = 90.;
    l.offset_x = -300.;
    assert_eq!(e.expanded_bounds(), Some((-20, -280, 720, 1280)));
    let (x, y, w, h) = e.expanded_bounds().unwrap();
    assert!(e.crop_canvas(x, y, w, h));
    assert_eq!(e.expanded_bounds(), None);
    assert!(e.undo());
    assert_eq!(e.expanded_bounds(), Some((x, y, w, h)));
    e.document.find_layer_mut(&e.active_layer).unwrap().visible = false;
    assert!(e.expanded_bounds().is_none());
}
