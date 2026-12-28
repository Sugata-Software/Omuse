use image::{ImageDecoder, Rgba, RgbaImage};
use omuse::{
    advanced::LayerState,
    color_management,
    model::{Document, Layer},
    precision::{Rgba16Image, TiledImage16},
    raster::{self, Export16Options},
};
use std::{
    io::Cursor,
    sync::{Arc, atomic::AtomicBool},
};

fn document() -> Document {
    let exact = Rgba16Image::from_fn(2, 2, |x, y| {
        Rgba([
            1001 + x as u16 * 101,
            32769 + y as u16 * 113,
            50003,
            19001 + (x + y) as u16 * 251,
        ])
    });
    let mut state = LayerState::from_image(&RgbaImage::new(2, 2), "Precise source").unwrap();
    state.source = Arc::new(TiledImage16::from_rgba16(&exact).unwrap());
    state.result = state.source.clone();
    let mut layer = Layer::paint("Precise source", 2, 2);
    layer.image = Some(state.proxy().unwrap().into());
    layer.advanced = Some(Arc::new(state));
    let mut document = Document::new(2, 2);
    document.layers = vec![layer];
    document.metadata["resolution"] = serde_json::json!(300.);
    document
}

#[test]
fn destination_icc_exports_are_real_u16_conversions_with_exact_profile_alpha_and_resolution() {
    let doc = document();
    let original = raster::composite16(&doc).unwrap();
    let profile = include_bytes!("fixtures/photoshop/linear-srgb16.icc").to_vec();
    color_management::rgb_destination_profile_metadata(&profile).unwrap();
    let options = Export16Options {
        destination_icc: Some(profile.clone()),
        intent: 1,
        black_point_compensation: true,
    };
    let directory = tempfile::tempdir().unwrap();
    for extension in ["png", "tiff"] {
        let path = directory.path().join(format!("converted.{extension}"));
        raster::export16_with_options_cancellable(&doc, &path, &options, &AtomicBool::new(false))
            .unwrap();
        let decoded = image::open(&path).unwrap();
        assert_eq!(decoded.color(), image::ColorType::Rgba16);
        let actual = decoded.to_rgba16();
        for (input, output) in original.pixels().zip(actual.pixels()) {
            assert_eq!(output[3], input[3]);
            for channel in 0..3 {
                let encoded = input[channel] as f64 / 65535.;
                let linear = if encoded <= 0.04045 {
                    encoded / 12.92
                } else {
                    ((encoded + 0.055) / 1.055).powf(2.4)
                };
                assert!(
                    (output[channel] as f64 - linear * 65535.).abs() <= 32.,
                    "{extension}: {input:?} -> {output:?}"
                );
            }
        }
        assert_ne!(
            actual, original,
            "destination pixels must be converted, not merely retagged"
        );
        let bytes = std::fs::read(&path).unwrap();
        if extension == "png" {
            let mut decoder = image::ImageReader::open(&path)
                .unwrap()
                .into_decoder()
                .unwrap();
            assert_eq!(decoder.icc_profile().unwrap().unwrap(), profile);
            let reader = png::Decoder::new(Cursor::new(&bytes)).read_info().unwrap();
            let dimensions = reader.info().pixel_dims.unwrap();
            assert_eq!(dimensions.xppu, 11811);
            assert_eq!(dimensions.yppu, 11811);
        } else {
            assert_eq!(
                color_management::tiff_icc_profile(&bytes).unwrap().unwrap(),
                profile
            );
            let mut decoder = tiff::decoder::Decoder::new(Cursor::new(&bytes)).unwrap();
            let resolution = match decoder.get_tag(tiff::tags::Tag::XResolution).unwrap() {
                tiff::decoder::ifd::Value::Rational(n, d) => n as f64 / d as f64,
                value => panic!("Unexpected TIFF resolution: {value:?}"),
            };
            assert!((resolution - 300.).abs() < 0.001);
            assert_eq!(
                decoder
                    .get_tag_unsigned::<u16>(tiff::tags::Tag::ResolutionUnit)
                    .unwrap(),
                2
            );
            assert_eq!(
                decoder
                    .get_tag_u16_vec(tiff::tags::Tag::ExtraSamples)
                    .unwrap(),
                vec![2]
            );
        }
        assert_eq!(
            raster::composite16(&doc).unwrap(),
            original,
            "export must not change retained pixels"
        );
    }
}

#[test]
fn default_and_explicit_canonical_srgb_keep_all_retained_u16_levels() {
    let doc = document();
    let expected = raster::composite16(&doc).unwrap();
    let directory = tempfile::tempdir().unwrap();
    for extension in ["png", "tiff"] {
        let path = directory.path().join(format!("default.{extension}"));
        raster::export16(&doc, &path).unwrap();
        assert_eq!(image::open(&path).unwrap().to_rgba16(), expected);
        let options = Export16Options {
            destination_icc: Some(color_management::srgb_profile().unwrap()),
            ..Default::default()
        };
        raster::export16_with_options_cancellable(&doc, &path, &options, &AtomicBool::new(false))
            .unwrap();
        assert_eq!(image::open(&path).unwrap().to_rgba16(), expected);
    }
}

#[test]
fn invalid_output_profile_intent_and_cancellation_preserve_existing_files_without_staging_leaks() {
    let doc = document();
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("preserve.png");
    let old = b"previous finished export";
    std::fs::write(&path, old).unwrap();
    let mut non_rgb = color_management::srgb_profile().unwrap();
    non_rgb[16..20].copy_from_slice(b"GRAY");
    for bytes in [
        vec![],
        b"malformed".to_vec(),
        vec![0; 16 * 1024 * 1024 + 1],
        non_rgb,
    ] {
        let options = Export16Options {
            destination_icc: Some(bytes),
            ..Default::default()
        };
        assert!(
            raster::export16_with_options_cancellable(
                &doc,
                &path,
                &options,
                &AtomicBool::new(false)
            )
            .is_err()
        );
        assert_eq!(std::fs::read(&path).unwrap(), old);
        assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 1);
    }
    let invalid_intent = Export16Options {
        intent: 4,
        ..Default::default()
    };
    assert!(
        raster::export16_with_options_cancellable(
            &doc,
            &path,
            &invalid_intent,
            &AtomicBool::new(false)
        )
        .is_err()
    );
    assert!(
        raster::export16_with_options_cancellable(
            &doc,
            &path,
            &Default::default(),
            &AtomicBool::new(true)
        )
        .is_err()
    );
    assert_eq!(std::fs::read(&path).unwrap(), old);
    assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 1);
}
