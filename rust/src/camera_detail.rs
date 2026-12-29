//! Opt-in, coverage-weighted detail processing in the layer's encoded primaries.
//! A rolling row cache keeps the working set independent of the canvas height.
use super::*;
use std::collections::VecDeque;

#[derive(Default, Clone, Copy)]
struct Sample {
    rgb: [f64; 3],
    lum: f64,
    alpha: f64,
}

pub(super) fn adaptive<P: Copy>(
    pixels: &mut [P],
    width: usize,
    s: &DetailSettings,
    cancel: &AtomicBool,
    read: impl Fn(P) -> ([f64; 3], f64),
    luma: impl Fn([f64; 3]) -> f64,
    write: impl Fn(&mut P, [f64; 3], f64),
) -> Result<()> {
    let height = pixels.len() / width;
    let denoise = f64::from(s.noise_luminance) / 100.;
    let chroma = f64::from(s.noise_color) / 100.;
    let amount = f64::from(s.sharpen_amount) / 100.;
    if denoise + chroma + amount == 0. {
        return Ok(());
    }
    let radius = 1 + (s.sharpen_radius / 45.) as usize;
    let colour_radius = 1 + (s.noise_color_smoothness / 45.) as usize;
    let reach = radius.max(if chroma > 0. { colour_radius } else { 1 });
    let range = 0.035 + 0.12 * denoise * (1. - f64::from(s.noise_luminance_detail) / 125.);
    let colour_range = 0.04 + 0.16 * (1. - f64::from(s.noise_color_detail) / 100.);
    let mut rows = VecDeque::<Vec<Sample>>::new();
    let mut next = 0;
    for y in 0..height {
        check_cancel(cancel)?;
        let top = y.saturating_sub(reach);
        let mut reuse = if y > reach { rows.pop_front() } else { None };
        while next < height && next <= y + reach {
            let mut row = reuse.take().unwrap_or_default();
            row.clear();
            row.extend(pixels[next * width..(next + 1) * width].iter().map(|&p| {
                let (rgb, alpha) = read(p);
                Sample {
                    rgb,
                    alpha,
                    lum: luma(rgb),
                }
            }));
            rows.push_back(row);
            next += 1;
        }
        for x in 0..width {
            if x % 512 == 0 {
                check_cancel(cancel)?;
            }
            let center = rows[y - top][x];
            if center.alpha == 0. {
                continue;
            }
            let mut sum = [0.; 3];
            let (mut cw, mut lw, mut smooth, mut base, mut weight) = (0., 0., 0., 0., 0.);
            let (mut low, mut high) = (center.lum, center.lum);
            for (r, row) in rows.iter().enumerate() {
                for xx in x.saturating_sub(reach)..=(x + reach).min(width - 1) {
                    let n = row[xx];
                    if n.alpha == 0. {
                        continue;
                    }
                    let dx = xx.abs_diff(x);
                    let dy = (top + r).abs_diff(y);
                    let d = dx.max(dy);
                    let spatial = n.alpha / (1 + (dx * dx + dy * dy)) as f64;
                    let delta = n.lum - center.lum;
                    if d <= radius {
                        base += spatial * n.lum;
                        weight += spatial;
                        low = low.min(n.lum);
                        high = high.max(n.lum);
                        let w = spatial / (1. + (delta / range).powi(4));
                        smooth += w * n.lum;
                        lw += w;
                    }
                    if chroma > 0. && d <= colour_radius {
                        let w = spatial / (1. + (delta / colour_range).powi(4));
                        for (v, channel) in sum.iter_mut().zip(n.rgb) {
                            *v += w * (channel - n.lum);
                        }
                        cw += w;
                    }
                }
            }
            let clean = center.lum
                + (smooth / lw - center.lum)
                    * denoise
                    * (1. - f64::from(s.noise_luminance_contrast) / 200.);
            // Suppress grain below the mask threshold. Limit overshoot to
            // the local range to prevent bright or dark halos on cutouts.
            let band = clean - base / weight;
            let gate =
                (band.abs() - f64::from(s.sharpen_masking) * 0.001 - denoise * 0.014).max(0.);
            let target = (clean
                + band.signum() * gate * amount * (0.5 + f64::from(s.sharpen_detail) / 100.))
                .clamp(low, high);
            let mut rgb = center.rgb;
            if cw > 0. {
                for (v, c) in rgb.iter_mut().zip(sum) {
                    *v = (*v + chroma * (center.lum + c / cw - *v)).clamp(0., 1.);
                }
            }
            write(&mut pixels[y * width + x], rgb, target);
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn suppresses_coloured_grain_without_halo_or_transparent_bleed() {
        let mut image = RgbaImage::from_fn(39, 16, |x, y| {
            if x == 0 {
                return image::Rgba([255, 0, 255, 0]);
            }
            let v = if x < 20 { 70 } else { 200 };
            let delta = if (x + y) % 2 == 0 { 14 } else { -14 };
            image::Rgba([(v + delta) as u8, v as u8, (v - delta) as u8, 255])
        });
        let s = DetailSettings {
            adaptive: true,
            noise_luminance: 75.,
            noise_color: 90.,
            sharpen_amount: 35.,
            sharpen_masking: 40.,
            ..Default::default()
        };
        apply_detail(
            &mut image,
            &s,
            ToneMapping::SmoothV1,
            &AtomicBool::new(false),
        )
        .unwrap();
        for (x, _, p) in image.enumerate_pixels() {
            if x == 0 {
                assert_eq!(p.0, [255, 0, 255, 0]);
                continue;
            }
            assert!(p[0].abs_diff(p[2]) < 15);
            assert!(p[1].abs_diff(if x < 20 { 70 } else { 200 }) < 6);
        }
    }
}
