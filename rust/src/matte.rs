//! Subject-mask refinement, following SubjectRemoval.swift and GuidedMatte.swift.
use anyhow::{Result, ensure};
use image::{GrayImage, RgbaImage, imageops};
use std::sync::atomic::{AtomicBool, Ordering};
#[derive(Clone, Copy, Debug, Default)]
pub struct Settings {
    pub refine: f32,
    pub contrast: f32,
    pub shift: f32,
}
// Keep the sliding-sum order identical to the original dense filter: changing
// the accumulation order changes rounding at matte edges. One shared horizontal
// pass suffices because the vertical pass can overwrite its original input.
fn box_mean_in_place(
    source: &mut [f32],
    pass: &mut [f32],
    w: usize,
    h: usize,
    r: usize,
    check: &mut impl FnMut() -> Result<()>,
) -> Result<()> {
    let span = (r * 2 + 1) as f32;
    for y in 0..h {
        check()?;
        let mut sum = 0.;
        for k in -(r as isize)..=r as isize {
            sum += source[y * w + k.clamp(0, w as isize - 1) as usize];
        }
        for x in 0..w {
            pass[y * w + x] = sum / span;
            sum -= source[y * w + (x as isize - r as isize).clamp(0, w as isize - 1) as usize];
            sum += source[y * w + (x + r + 1).min(w - 1)];
        }
    }
    for x in 0..w {
        check()?;
        let mut sum = 0.;
        for k in -(r as isize)..=r as isize {
            sum += pass[k.clamp(0, h as isize - 1) as usize * w + x];
        }
        for y in 0..h {
            source[y * w + x] = sum / span;
            sum -= pass[(y as isize - r as isize).clamp(0, h as isize - 1) as usize * w + x];
            sum += pass[(y + r + 1).min(h - 1) * w + x];
        }
    }
    check()
}
fn guided(
    mask: &GrayImage,
    guide: &RgbaImage,
    radius: f32,
    check: &mut impl FnMut() -> Result<()>,
) -> Result<GrayImage> {
    let factor = (1400. / mask.width().max(mask.height()) as f32).min(1.);
    let w = (mask.width() as f32 * factor).round().max(1.) as u32;
    let h = (mask.height() as f32 * factor).round().max(1.) as u32;
    // image's resampler has no cancellation hook. Check on both sides of each
    // bounded resize instead of tiling (which changes global sample positions).
    check()?;
    let small = imageops::resize(mask, w, h, imageops::FilterType::Triangle);
    check()?;
    let color = imageops::resize(guide, w, h, imageops::FilterType::Triangle);
    check()?;
    let (w, h) = (w as usize, h as usize);
    let mut guide = Vec::with_capacity(w * h);
    let mut a = Vec::with_capacity(w * h);
    for (n, (color, mask)) in color.pixels().zip(small.pixels()).enumerate() {
        if n % 4096 == 0 {
            check()?;
        }
        guide.push(
            (0.2126 * color[0] as f32 + 0.7152 * color[1] as f32 + 0.0722 * color[2] as f32) / 255.,
        );
        a.push(mask[0] as f32 / 255.);
    }
    drop(color);
    drop(small);
    let r = (radius * factor).round().max(1.) as usize;
    let mut pass = vec![0.; w * h];
    let mut mean_i = guide.clone();
    check()?;
    box_mean_in_place(&mut mean_i, &mut pass, w, h, r, check)?;
    let mut mean_p = a.clone();
    check()?;
    box_mean_in_place(&mut mean_p, &mut pass, w, h, r, check)?;
    // Reuse p as corr_ip/a and corr_i as b. At most six proxy-sized f32
    // planes are alive, including the shared horizontal scratch pass.
    let mut b = Vec::with_capacity(w * h);
    for n in 0..w * h {
        if n % 4096 == 0 {
            check()?;
        }
        b.push(guide[n] * guide[n]);
        a[n] = guide[n] * a[n];
    }
    box_mean_in_place(&mut b, &mut pass, w, h, r, check)?;
    box_mean_in_place(&mut a, &mut pass, w, h, r, check)?;
    for n in 0..w * h {
        if n % 4096 == 0 {
            check()?;
        }
        a[n] = (a[n] - mean_i[n] * mean_p[n]) / (b[n] - mean_i[n] * mean_i[n] + 1e-4);
        b[n] = mean_p[n] - a[n] * mean_i[n];
    }
    drop(mean_i);
    drop(mean_p);
    box_mean_in_place(&mut a, &mut pass, w, h, r, check)?;
    box_mean_in_place(&mut b, &mut pass, w, h, r, check)?;
    drop(pass);
    let mut out = GrayImage::new(w as u32, h as u32);
    for (n, pixel) in out.pixels_mut().enumerate() {
        if n % 4096 == 0 {
            check()?;
        }
        pixel[0] = ((a[n] * guide[n] + b[n]).clamp(0., 1.) * 255.).round() as u8;
    }
    drop(a);
    drop(b);
    drop(guide);
    check()?;
    let result = imageops::resize(
        &out,
        mask.width(),
        mask.height(),
        imageops::FilterType::Triangle,
    );
    check()?;
    Ok(result)
}
/// Refine a matte without cancellation. Existing callers retain identical output.
pub fn refine(mask: &GrayImage, guide: &RgbaImage, settings: Settings) -> Result<GrayImage> {
    refine_cancellable(mask, guide, settings, &AtomicBool::new(false))
}
/// Refine a matte cooperatively, returning an error when cancellation is set.
///
/// Cancellation is checked between bounded filter rows/columns and pixel batches.
/// The image crate's resize and Gaussian blur operations are opaque; cancellation
/// requested during one of those calls takes effect immediately after it returns.
/// A cancelled operation never returns a partial matte.
pub fn refine_cancellable(
    mask: &GrayImage,
    guide: &RgbaImage,
    settings: Settings,
    cancelled: &AtomicBool,
) -> Result<GrayImage> {
    refine_with_check(mask, guide, settings, &mut || {
        ensure!(
            !cancelled.load(Ordering::Relaxed),
            "Matte refinement cancelled"
        );
        Ok(())
    })
}
fn refine_with_check(
    mask: &GrayImage,
    guide: &RgbaImage,
    settings: Settings,
    check: &mut impl FnMut() -> Result<()>,
) -> Result<GrayImage> {
    ensure!(
        mask.dimensions() == guide.dimensions()
            && crate::model::valid_dimensions(mask.width(), mask.height()),
        "Matte dimensions do not match the image"
    );
    ensure!(
        u64::from(mask.width()) * u64::from(mask.height()) <= 16_777_216,
        "Matte refinement supports images up to 16 million pixels"
    );
    ensure!(
        settings.refine.is_finite()
            && (0.0..=100.).contains(&settings.refine)
            && settings.contrast.is_finite()
            && (0.0..=100.).contains(&settings.contrast)
            && settings.shift.is_finite()
            && (-100.0..=100.).contains(&settings.shift),
        "Invalid matte settings"
    );
    check()?;
    let mut result = if settings.refine > 0. {
        guided(mask, guide, settings.refine, check)?
    } else {
        mask.clone()
    };
    check()?;
    if settings.shift != 0. {
        // Preserve image's existing Gaussian kernel, clamp and quantization.
        // It has no cooperative cancellation API; check before and after it.
        result = imageops::blur(&result, settings.shift.abs() / 2.);
        check()?;
        let level = if settings.shift < 0. { 0.75 } else { 0.25 };
        for (n, p) in result.pixels_mut().enumerate() {
            if n % 4096 == 0 {
                check()?;
            }
            p[0] = ((p[0] as f32 / 255. - level) * 1000.)
                .clamp(0., 1.)
                .mul_add(255., 0.)
                .round() as u8;
        }
    }
    if settings.contrast > 0. {
        let slope = 1. / (1. - settings.contrast / 100. * 0.98).max(0.02);
        for (n, p) in result.pixels_mut().enumerate() {
            if n % 4096 == 0 {
                check()?;
            }
            p[0] = ((p[0] as f32 / 255. - 0.5) * slope + 0.5)
                .clamp(0., 1.)
                .mul_add(255., 0.)
                .round() as u8;
        }
    }
    check()?;
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    use image::Luma;

    fn box_mean(source: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
        let mut result = source.to_vec();
        box_mean_in_place(&mut result, &mut vec![0.; w * h], w, h, r, &mut || Ok(())).unwrap();
        result
    }
    #[test]
    fn box_matches_bruteforce_edge_extension() {
        let p: Vec<f32> = (0..35).map(|i| i as f32 / 35.).collect();
        let out = box_mean(&p, 7, 5, 3);
        for y in 0..5 {
            for x in 0..7 {
                let mut sum = 0.;
                for dy in -3..=3 {
                    for dx in -3..=3 {
                        sum += p[(y + dy).clamp(0, 4) as usize * 7 + (x + dx).clamp(0, 6) as usize];
                    }
                }
                assert!((out[y as usize * 7 + x as usize] - sum / 49.).abs() < 1e-6);
            }
        }
    }
    #[test]
    fn refinement_preserves_flat_matte_and_dimensions() {
        let m = GrayImage::from_pixel(32, 24, Luma([128]));
        let g = RgbaImage::from_fn(32, 24, |x, _| {
            image::Rgba([if x < 16 { 0 } else { 255 }, 0, 0, 255])
        });
        let output = refine(
            &m,
            &g,
            Settings {
                refine: 8.,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(output, m);
        assert!(
            refine(
                &m,
                &g,
                Settings {
                    refine: f32::NAN,
                    ..Default::default()
                }
            )
            .is_err()
        );
    }
    #[test]
    fn shift_grows_and_shrinks() {
        let m = GrayImage::from_fn(40, 40, |x, y| {
            Luma([if (12..28).contains(&x) && (12..28).contains(&y) {
                255
            } else {
                0
            }])
        });
        let g = RgbaImage::new(40, 40);
        let count = |m: &GrayImage| m.pixels().filter(|p| p[0] > 128).count();
        assert!(
            count(
                &refine(
                    &m,
                    &g,
                    Settings {
                        shift: 4.,
                        ..Default::default()
                    }
                )
                .unwrap()
            ) > count(&m)
        );
        assert!(
            count(
                &refine(
                    &m,
                    &g,
                    Settings {
                        shift: -4.,
                        ..Default::default()
                    }
                )
                .unwrap()
            ) < count(&m)
        );
    }

    // Frozen pre-cancellation dense implementation: compare byte-for-byte, not
    // merely within a float tolerance, including proxy/global resize behavior.
    mod dense_oracle {
        use super::{GrayImage, Luma, RgbaImage, Settings, imageops};
        use anyhow::{Result, ensure};
        fn box_mean(source: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
            let mut pass = vec![0.; w * h];
            let mut out = vec![0.; w * h];
            let span = (r * 2 + 1) as f32;
            for y in 0..h {
                let mut sum = 0.;
                for k in -(r as isize)..=r as isize {
                    sum += source[y * w + k.clamp(0, w as isize - 1) as usize];
                }
                for x in 0..w {
                    pass[y * w + x] = sum / span;
                    sum -=
                        source[y * w + (x as isize - r as isize).clamp(0, w as isize - 1) as usize];
                    sum += source[y * w + (x + r + 1).min(w - 1)];
                }
            }
            for x in 0..w {
                let mut sum = 0.;
                for k in -(r as isize)..=r as isize {
                    sum += pass[k.clamp(0, h as isize - 1) as usize * w + x];
                }
                for y in 0..h {
                    out[y * w + x] = sum / span;
                    sum -=
                        pass[(y as isize - r as isize).clamp(0, h as isize - 1) as usize * w + x];
                    sum += pass[(y + r + 1).min(h - 1) * w + x];
                }
            }
            out
        }
        fn guided(mask: &GrayImage, guide: &RgbaImage, radius: f32) -> GrayImage {
            let factor = (1400. / mask.width().max(mask.height()) as f32).min(1.);
            let w = (mask.width() as f32 * factor).round().max(1.) as u32;
            let h = (mask.height() as f32 * factor).round().max(1.) as u32;
            let small = imageops::resize(mask, w, h, imageops::FilterType::Triangle);
            let color = imageops::resize(guide, w, h, imageops::FilterType::Triangle);
            let guide: Vec<f32> = color
                .pixels()
                .map(|p| {
                    (0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32) / 255.
                })
                .collect();
            let p: Vec<f32> = small.pixels().map(|p| p[0] as f32 / 255.).collect();
            let (w, h) = (w as usize, h as usize);
            let r = (radius * factor).round().max(1.) as usize;
            let mean_i = box_mean(&guide, w, h, r);
            let mean_p = box_mean(&p, w, h, r);
            let corr_i = box_mean(&guide.iter().map(|v| v * v).collect::<Vec<_>>(), w, h, r);
            let corr_ip = box_mean(
                &guide.iter().zip(&p).map(|(i, p)| i * p).collect::<Vec<_>>(),
                w,
                h,
                r,
            );
            let a: Vec<f32> = (0..w * h)
                .map(|n| {
                    (corr_ip[n] - mean_i[n] * mean_p[n])
                        / (corr_i[n] - mean_i[n] * mean_i[n] + 1e-4)
                })
                .collect();
            let b: Vec<f32> = (0..w * h).map(|n| mean_p[n] - a[n] * mean_i[n]).collect();
            let a = box_mean(&a, w, h, r);
            let b = box_mean(&b, w, h, r);
            let out = GrayImage::from_fn(w as u32, h as u32, |x, y| {
                let n = y as usize * w + x as usize;
                Luma([((a[n] * guide[n] + b[n]).clamp(0., 1.) * 255.).round() as u8])
            });
            imageops::resize(
                &out,
                mask.width(),
                mask.height(),
                imageops::FilterType::Triangle,
            )
        }
        pub fn refine(
            mask: &GrayImage,
            guide: &RgbaImage,
            settings: Settings,
        ) -> Result<GrayImage> {
            ensure!(
                mask.dimensions() == guide.dimensions()
                    && crate::model::valid_dimensions(mask.width(), mask.height()),
                "Matte dimensions do not match the image"
            );
            ensure!(
                u64::from(mask.width()) * u64::from(mask.height()) <= 16_777_216,
                "Matte refinement supports images up to 16 million pixels"
            );
            ensure!(
                settings.refine.is_finite()
                    && (0.0..=100.).contains(&settings.refine)
                    && settings.contrast.is_finite()
                    && (0.0..=100.).contains(&settings.contrast)
                    && settings.shift.is_finite()
                    && (-100.0..=100.).contains(&settings.shift),
                "Invalid matte settings"
            );
            let mut result = if settings.refine > 0. {
                guided(mask, guide, settings.refine)
            } else {
                mask.clone()
            };
            if settings.shift != 0. {
                result = imageops::blur(&result, settings.shift.abs() / 2.);
                let level = if settings.shift < 0. { 0.75 } else { 0.25 };
                for p in result.pixels_mut() {
                    p[0] = ((p[0] as f32 / 255. - level) * 1000.)
                        .clamp(0., 1.)
                        .mul_add(255., 0.)
                        .round() as u8;
                }
            }
            if settings.contrast > 0. {
                let slope = 1. / (1. - settings.contrast / 100. * 0.98).max(0.02);
                for p in result.pixels_mut() {
                    p[0] = ((p[0] as f32 / 255. - 0.5) * slope + 0.5)
                        .clamp(0., 1.)
                        .mul_add(255., 0.)
                        .round() as u8;
                }
            }
            Ok(result)
        }
    }

    fn fixture(w: u32, h: u32) -> (GrayImage, RgbaImage) {
        let mask = GrayImage::from_fn(w, h, |x, y| {
            Luma([((x * 71 + y * 43 + (x ^ y) * 19) % 256) as u8])
        });
        let guide = RgbaImage::from_fn(w, h, |x, y| {
            image::Rgba([
                ((x * 31 + y * 17) % 256) as u8,
                if x < w / 2 { 0 } else { 255 },
                ((x * 13 + y * 97) % 256) as u8,
                ((x + y) % 256) as u8,
            ])
        });
        (mask, guide)
    }

    #[test]
    fn dense_oracle_parity_including_tiny_edges_proxy_and_postprocessing() {
        for (w, h) in [
            (1, 1),
            (1, 37),
            (41, 1),
            (7, 5),
            (63, 47),
            (1401, 37),
            (701, 1403),
        ] {
            let (mask, guide) = fixture(w, h);
            for settings in [
                Settings::default(),
                Settings {
                    refine: 0.1,
                    contrast: 0.,
                    shift: 0.,
                },
                Settings {
                    refine: 8.5,
                    contrast: 37.,
                    shift: 0.,
                },
                Settings {
                    refine: 100.,
                    contrast: 100.,
                    shift: -1.5,
                },
                Settings {
                    refine: 2.,
                    contrast: 23.,
                    shift: 2.5,
                },
                Settings {
                    refine: 0.,
                    contrast: 51.,
                    shift: -7.,
                },
            ] {
                assert_eq!(
                    refine(&mask, &guide, settings).unwrap(),
                    dense_oracle::refine(&mask, &guide, settings).unwrap(),
                    "dimensions {w}x{h}, settings {settings:?}"
                );
            }
        }
    }

    #[test]
    fn invalid_dimensions_settings_and_pixel_limit_are_rejected() {
        let (mask, guide) = fixture(3, 2);
        assert!(refine(&mask, &RgbaImage::new(2, 3), Settings::default()).is_err());
        assert!(
            refine(
                &GrayImage::new(0, 0),
                &RgbaImage::new(0, 0),
                Settings::default()
            )
            .is_err()
        );
        for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1., 101.] {
            for settings in [
                Settings {
                    refine: value,
                    ..Settings::default()
                },
                Settings {
                    contrast: value,
                    ..Settings::default()
                },
            ] {
                assert!(refine(&mask, &guide, settings).is_err());
            }
        }
        for shift in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -101., 101.] {
            assert!(
                refine(
                    &mask,
                    &guide,
                    Settings {
                        shift,
                        ..Settings::default()
                    }
                )
                .is_err()
            );
        }
        let mask = GrayImage::new(4097, 4096);
        let guide = RgbaImage::new(4097, 4096);
        assert!(
            refine(&mask, &guide, Settings::default())
                .unwrap_err()
                .to_string()
                .contains("16 million")
        );
    }

    #[test]
    fn cancellation_before_start_and_at_every_pipeline_checkpoint() {
        let (mask, guide) = fixture(9, 7);
        let settings = Settings {
            refine: 100.,
            contrast: 43.,
            shift: -3.,
        };
        assert!(
            refine_cancellable(&mask, &guide, settings, &AtomicBool::new(true))
                .unwrap_err()
                .to_string()
                .contains("cancelled")
        );
        let mut checkpoints = 0;
        let expected = refine_with_check(&mask, &guide, settings, &mut || {
            checkpoints += 1;
            Ok(())
        })
        .unwrap();
        assert_eq!(
            expected,
            dense_oracle::refine(&mask, &guide, settings).unwrap()
        );
        // Includes both box passes, coefficient/output conversion, resize/blur
        // boundaries, and shift/contrast postprocessing. No timing-dependent race.
        assert!(checkpoints > 100);
        for stop_at in 1..=checkpoints {
            let cancel = AtomicBool::new(false);
            let mut current = 0;
            let error = refine_with_check(&mask, &guide, settings, &mut || {
                current += 1;
                if current == stop_at {
                    cancel.store(true, Ordering::Relaxed);
                }
                ensure!(
                    !cancel.load(Ordering::Relaxed),
                    "cancelled at checkpoint {current}"
                );
                Ok(())
            })
            .unwrap_err();
            assert!(error.to_string().contains("cancelled"));
            assert_eq!(current, stop_at);
        }
    }

    #[test]
    fn cancellation_during_large_pixel_batches_and_both_box_passes() {
        let (w, h, radius) = (129, 67, 100);
        let input: Vec<_> = (0..w * h).map(|n| (n % 251) as f32 / 251.).collect();
        for stop_at in [2, h, h + 1, h + 3, h + w] {
            let mut result = input.clone();
            let mut pass = vec![0.; w * h];
            let mut current = 0;
            assert!(
                box_mean_in_place(&mut result, &mut pass, w, h, radius, &mut || {
                    current += 1;
                    ensure!(current < stop_at, "cancelled");
                    Ok(())
                })
                .is_err()
            );
            assert_eq!(current, stop_at);
        }
        let (mask, guide) = fixture(129, 67);
        let mut current = 0;
        assert!(
            refine_with_check(
                &mask,
                &guide,
                Settings {
                    contrast: 50.,
                    ..Settings::default()
                },
                &mut || {
                    current += 1;
                    // Initial check, clone boundary, batch 0, then batch 4096.
                    ensure!(current < 4, "cancelled in pixel batch");
                    Ok(())
                }
            )
            .is_err()
        );
        assert_eq!(current, 4);
    }
}
