//! Bounded edge search in the displayed composite. Coordinates are pixel edges.
use image::RgbaImage;
type Point = (f32, f32);

fn sample(image: &RgbaImage, x: u32, y: u32) -> [i32; 4] {
    let [r, g, b, a] = image.get_pixel(x, y).0;
    let premul = |v: u8| (v as i32 * a as i32 + 127) / 255;
    [premul(r), premul(g), premul(b), a as i32]
}

/// Search across the dominant motion axis. Seven adjacent scan lines must
/// agree on a colour or opacity transition. A coherent faint edge near the
/// pointer wins over a much stronger but more distant background contour.
pub fn snap(
    image: &RgbaImage,
    p: Point,
    direction: Point,
    zoom: f32,
    previous: Option<Point>,
) -> Point {
    let (dx, dy) = direction;
    if ![p.0, p.1, dx, dy, zoom].into_iter().all(f32::is_finite)
        || zoom <= 0.
        || dx == 0. && dy == 0.
    {
        return p;
    }
    let vertical = dy.abs() >= dx.abs();
    let (across, along, slope, width, height) = if vertical {
        (p.0, p.1, dx / dy, image.width(), image.height())
    } else {
        (p.1, p.0, dy / dx, image.height(), image.width())
    };
    if across < 0. || across >= width as f32 || along < 3. || along + 3. >= height as f32 {
        return p;
    }
    let radius = (7. / zoom).min(12.);
    let read = |u, v| {
        if vertical {
            sample(image, u, v)
        } else {
            sample(image, v, u)
        }
    };
    let mut best = f32::INFINITY;
    let mut edge = across;
    for x in (across - radius).ceil() as i32..=(across + radius).floor() as i32 {
        let distance = (x as f32 - across).abs();
        let continuity = previous.map_or(0., |last| {
            let (u, v) = if vertical { last } else { (last.1, last.0) };
            (x as f32 - u - (along - v) * slope).abs().min(radius)
        });
        // A single hair has *two* opposite edges. A defocused boundary
        // has a run of weak slopes. Check both using the same tangent as
        // the coarse edge search, requiring consistent sign across all rows.
        if distance <= 3. && x >= 4 && x + 3 < width as i32 {
            let v = along.floor() as u32;
            let step = |x: u32| {
                let a = read(x - 1, v);
                let b = read(x, v);
                std::array::from_fn::<_, 4, _>(|c| b[c] - a[c])
            };
            let center = step(x as u32);
            let c = (0..4).max_by_key(|&k| center[k].abs()).unwrap();
            let sign = center[c].signum();
            let peak = center[c].abs();
            if peak >= 2 {
                let hair = peak >= 18;
                let mut valid = true;
                let mut contrast = 0;
                for offset in -3..=3 {
                    let u = x + (slope * offset as f32).round() as i32;
                    if u < 4 || u + 3 >= width as i32 {
                        valid = false;
                        break;
                    }
                    let value = |k: i32| read((u + k) as u32, (v as i32 + offset) as u32)[c] * sign;
                    let rise = value(0) - value(-1);
                    let agrees = if hair {
                        let reverse = (value(-2) - value(-1)).max(value(0) - value(1));
                        rise >= 14 && reverse >= 14 && (rise - reverse).abs() <= rise / 3
                    } else {
                        let d = std::array::from_fn::<_, 7, _>(|j| {
                            value(j as i32 - 3) - value(j as i32 - 4)
                        });
                        let span = value(3) - value(-4);
                        contrast += span;
                        span >= 12
                            && rise >= 2
                            && d.iter().all(|&a| a >= 0 && a <= rise)
                            && d[..3].iter().sum::<i32>() >= 4
                            && d[4..].iter().sum::<i32>() >= 4
                            && d[0] < rise
                            && d[6] < rise
                    };
                    if !agrees {
                        valid = false;
                        break;
                    }
                }
                if valid {
                    let score = distance
                        + 1.6 * continuity
                        + if hair {
                            0.35
                        } else {
                            0.6 + 42. / contrast as f32
                        };
                    if score < best {
                        best = score;
                        edge = x as f32;
                    }
                }
            }
        }
        // Test both shoulders of the edge. Sampling one pixel farther out
        // lets a diagonal boundary step across pixel rows without vanishing.
        let mut sides = [([0; 4], [0; 4]); 7];
        let mut sum = [0i32; 4];
        for (i, (a, b)) in sides.iter_mut().enumerate() {
            let offset = i as i32 - 3;
            let u = x + (slope * offset as f32).round() as i32;
            if u < 2 || u + 1 >= width as i32 {
                continue;
            }
            let v = (along.floor() as i32 + offset) as u32;
            *a = read(u as u32 - 2, v);
            *b = read(u as u32 + 1, v);
            for c in 0..4 {
                sum[c] += b[c] - a[c];
            }
        }
        let c = (0..4).max_by_key(|&c| sum[c].abs()).unwrap();
        let strength = sum[c].abs() as f32 / 7.;
        if strength < 10. || x < 1 || x >= width as i32 {
            continue;
        }
        let v = along.floor() as u32;
        let immediate = (read(x as u32, v)[c] - read(x as u32 - 1, v)[c]) * sum[c].signum();
        if immediate < 6 {
            continue;
        }
        // Reject texture whose variation along the proposed edge rivals
        // the contrast across it. Ignore at most one outlying pair.
        let mut aligned = 0;
        let mut variation = 0;
        let (a0, b0) = sides[3];
        for (a, b) in sides {
            if (b[c] - a[c]) * sum[c].signum() >= 6 {
                aligned += 1;
                variation += (a[c] - a0[c]).abs() + (b[c] - b0[c]).abs();
            }
        }
        if aligned < 6 || variation as f32 > strength * 2.4 {
            continue;
        }
        // A long pull needs stronger evidence than a small correction.
        if distance > 3. && (aligned < 7 || variation as f32 > 1.5 * strength) {
            continue;
        }
        let score = distance + 1.6 * continuity + 6. / strength;
        if score < best {
            best = score;
            edge = x as f32;
        }
    }
    if vertical { (edge, p.1) } else { (p.0, edge) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    #[test]
    fn follows_a_single_strand_and_the_peak_of_a_soft_edge() {
        for horizontal in [false, true] {
            for hair in [false, true] {
                let img = RgbaImage::from_fn(64, 64, |x, y| {
                    let u = if horizontal { y } else { x };
                    let v = if hair {
                        if u == 30 {
                            50
                        } else if u >= 35 {
                            10
                        } else {
                            170
                        }
                    } else {
                        [110, 111, 113, 116, 121, 124, 126, 127]
                            [u.saturating_sub(26).min(7) as usize]
                    };
                    Rgba([v, v, v, 255])
                });
                let p = if horizontal { (20., 28.) } else { (28., 20.) };
                let d = if horizontal { (1., 0.) } else { (0., 1.) };
                assert_eq!(
                    snap(&img, p, d, 1., None),
                    if horizontal { (20., 30.) } else { (30., 20.) }
                );
            }
        }
    }

    #[test]
    fn pale_subject_competing_edges_and_flat_noise_at_two_zooms() {
        for zoom in [0.5, 2.] {
            for scene in 0..3 {
                let image = RgbaImage::from_fn(96, 1024, |x, y| {
                    let noise = ((x * 31 + y * 17 + x * y * 13) % 7) as u8;
                    let value = match scene {
                        2 => 140 + noise,
                        1 if x >= 51 => 30 + noise,
                        _ if x >= 48 => 218 + noise,
                        _ => 200 + noise,
                    };
                    Rgba([value, value, value, 255])
                });
                let mut last = None;
                let mut misses = 0;
                let mut manual_error = 0.;
                let start = std::time::Instant::now();
                for y in 10..1010 {
                    let p = (48. + ((y % 5) as f32 - 2.) * 0.5, y as f32);
                    let q = snap(&image, p, (0., 1.), zoom, last);
                    let expected = if scene == 2 { p.0 } else { 48. };
                    manual_error += (p.0 - expected).abs();
                    if q != (expected, p.1) {
                        misses += 1;
                    }
                    last = Some(q);
                }
                eprintln!(
                    "scene {scene} zoom {zoom}: {misses} misses / 1000, manual mean error {:.2}px, {:.2} us/sample",
                    manual_error / 1000.,
                    start.elapsed().as_secs_f64() * 1000.
                );
                assert_eq!(misses, 0);
            }
        }
    }

    #[test]
    fn tracks_a_pale_rim_beside_a_stronger_ring_but_ignores_random_grain() {
        for grain in [false, true] {
            let mut rng = 23423u32;
            let image = RgbaImage::from_fn(256, 256, |x, y| {
                rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
                let radius = (x as f32 - 127.5).hypot(y as f32 - 127.5);
                let v = if grain {
                    110 + (rng >> 27) as u8
                } else if radius < 80. {
                    220
                } else if radius > 84. {
                    50
                } else {
                    202
                };
                Rgba([v, v, v, 255])
            });
            for zoom in [0.5, 2.] {
                let mut last = None;
                let mut error = 0.;
                for t in 0..720 {
                    let (y, x) = (t as f32 * std::f32::consts::TAU / 720.).sin_cos();
                    let p = (128. + 81.5 * x, 128. + 81.5 * y);
                    let q = snap(&image, p, (-y, x), zoom, last);
                    if grain {
                        assert_eq!(q, p);
                    } else {
                        let d = ((q.0 - 128.).hypot(q.1 - 128.) - 80.).abs();
                        assert!(d <= 2., "jump at {t} with zoom {zoom}: {d}");
                        error += d;
                    }
                    last = Some(q);
                }
                assert!(error / 720. < 0.5);
            }
        }
    }

    #[test]
    fn follows_horizontal_alpha_and_ignores_hidden_colour_or_isolated_noise() {
        let mut image = RgbaImage::from_fn(64, 64, |x, y| {
            Rgba([
                if x < 20 { 0 } else { 255 },
                0,
                0,
                if y < 32 { 0 } else { 255 },
            ])
        });
        assert_eq!(snap(&image, (18., 30.), (1., 0.), 1., None), (18., 32.));
        assert_eq!(snap(&image, (18., 12.), (0., 1.), 1., None), (18., 12.));
        image.put_pixel(18, 12, Rgba([255; 4]));
        assert_eq!(snap(&image, (18., 12.), (0., 1.), 1., None), (18., 12.));
        assert_eq!(snap(&image, (18., 28.), (1., 0.), 4., None), (18., 28.));
        assert_eq!(snap(&image, (-1., 0.), (0., 1.), 1., None), (-1., 0.));
    }
}
