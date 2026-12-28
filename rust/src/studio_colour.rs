//! A small view of the current composite. No full-size copy or proof/export
//! conversion. Both displays are estimates from at most 48 × 48 pixel centres.
use super::*;
use gpui_kit::{Div, FontWeight};
use gpui_omarchy::with_tooltip;

const SAMPLES: u32 = 48;
use crate::startup::{INK, PAPER, SUNSET};
const SUGATA: [u32; 8] = [
    INK, SUNSET[0], SUNSET[1], SUNSET[2], SUNSET[3], 0xb3206a, 0x6b2a86, PAPER,
];

fn sample(image: &image::RgbaImage, mut visit: impl FnMut([u8; 3], u32)) {
    let (w, h) = image.dimensions();
    let centre = |i: u32, length: u32| {
        ((2 * i as u64 + 1) * length as u64 / (2 * length.min(SAMPLES) as u64)) as u32
    };
    for y in 0..h.min(SAMPLES) {
        let row = centre(y, h);
        for x in 0..w.min(SAMPLES) {
            let [r, g, b, alpha] = image.get_pixel(centre(x, w), row).0;
            if alpha != 0 {
                visit([r, g, b], u32::from(alpha));
            }
        }
    }
}

/// Order representative colours by brightness. Prefer frequent bins, then
/// favour colours far from earlier picks so a large sky can't fill the row.
fn palette(image: &image::RgbaImage) -> Vec<[u8; 3]> {
    let mut bins = [[0u32; 4]; 512];
    sample(image, |[r, g, b], weight| {
        let slot = |v: u8| usize::from(v >> 5);
        let bin = &mut bins[slot(r) * 64 + slot(g) * 8 + slot(b)];
        for (sum, value) in bin.iter_mut().zip([r, g, b, 1]) {
            *sum += weight * u32::from(value);
        }
    });
    let mut choices: Vec<_> = bins
        .into_iter()
        .filter(|b| b[3] > 0)
        .map(|[r, g, b, n]| ([r, g, b].map(|v| ((v + n / 2) / n) as u8), n, u32::MAX))
        .collect();
    let mut result = Vec::with_capacity(8);
    while result.len() < 8 && !choices.is_empty() {
        let index = choices
            .iter()
            .enumerate()
            .max_by_key(|(_, (_, n, d))| u64::from(*n) * u64::from(*d))
            .unwrap()
            .0;
        let (pick, _, distance) = choices.swap_remove(index);
        if distance < 144 {
            continue;
        }
        result.push(pick);
        for (other, _, nearest) in &mut choices {
            let distance = other
                .iter()
                .zip(pick)
                .map(|(&a, b)| u32::from(a.abs_diff(b)).pow(2))
                .sum();
            *nearest = (*nearest).min(distance);
        }
    }
    result.sort_by_key(|&[r, g, b]| 54 * r as u32 + 183 * g as u32 + 19 * b as u32);
    result
}

fn histogram(image: &image::RgbaImage) -> [[u32; 96]; 3] {
    let mut bins = [[0; 96]; 3];
    sample(image, |pixel, weight| {
        for (bins, value) in bins.iter_mut().zip(pixel) {
            bins[usize::from(value) * 96 / 256] += weight;
        }
    });
    bins
}

impl EditorView {
    pub(super) fn document_colours(&self, cx: &mut Context<Self>) -> Div {
        let t = cx.omarchy().clone();
        let mut colours = palette(&self.pixels);
        let sampled = colours.len() >= 2;
        let sugata = self.sugata_swatches || !sampled;
        if sugata {
            colours = SUGATA
                .map(|v| [(v >> 16) as u8, (v >> 8) as u8, v as u8])
                .to_vec();
        }
        let mut sources = div().flex().items_center().gap_1();
        if sampled {
            for (is_brand, id, label) in [
                (false, "palette-artwork", "Artwork"),
                (true, "palette-sugata", "Sugata"),
            ] {
                sources = sources.child(
                    button(id, label, ButtonVariant::Secondary, cx)
                        .debug_selector(move || id.into())
                        .selected(is_brand == sugata)
                        .accessibility_label(format!("Show {label} colours"))
                        .text_size(px(11.))
                        .h(px(24.))
                        .px_2()
                        .py_0()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(if is_brand == sugata {
                            t.bright
                        } else {
                            t.secondary
                        })
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.sugata_swatches = is_brand;
                            this.focus.focus(window, cx);
                            cx.notify();
                        })),
                );
            }
        } else {
            sources = sources.child(
                div()
                    .text_color(t.bright)
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Sugata colours"),
            );
        }
        let [r, g, b, _] = self.editor.brush.color;
        let mut strip = div().flex().gap_1().flex_shrink_0();
        for (i, [r, g, b]) in colours.into_iter().enumerate() {
            let color = [r, g, b, 255];
            let active = self.editor.brush.color == color;
            let label = format!("Set foreground to #{r:02X}{g:02X}{b:02X}");
            let chip = button(("sample-colour", i), "", ButtonVariant::Secondary, cx)
                .debug_selector(move || format!("sample-colour-{i}"))
                .accessibility_label(label.clone())
                .flex_1()
                .min_w_0()
                .p_0()
                .h(px(30.))
                .border_color(if active {
                    t.accent
                } else {
                    t.foreground.opacity(0.)
                })
                .disabled(self.studio_controls_blocked())
                .child(
                    div()
                        .size_full()
                        .rounded(control_radius())
                        .bg(rgba(u32::from_be_bytes(color)))
                        .border_1()
                        .border_color(t.divider())
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(active, |v| {
                            v.child(
                                crate::studio_icons::glyph("check")
                                    .size(px(15.))
                                    .text_color(
                                        if 54 * r as u32 + 183 * g as u32 + 19 * b as u32 > 35000 {
                                            rgb(0x101010)
                                        } else {
                                            rgb(0xffffff)
                                        },
                                    ),
                            )
                        }),
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    if this.studio_controls_blocked() || this.dialog != Dialog::None {
                        return;
                    }
                    this.finish_interaction(cx);
                    this.editor.brush.color = color;
                    this.color.update(cx, |state, cx| {
                        state.set_value(rgba(u32::from_be_bytes(color)), window, cx)
                    });
                    this.focus.focus(window, cx);
                    cx.notify();
                }));
            strip = strip.child(with_tooltip(chip, label));
        }
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap_2()
            .py_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_size(px(12.))
                    .child(sources)
                    .child(
                        div()
                            .font_family(t.mono_font)
                            .text_color(t.secondary)
                            .text_size(px(11.))
                            .child(format!("#{r:02X}{g:02X}{b:02X}")),
                    ),
            )
            .child(strip)
    }

    pub(super) fn studio_histogram(&self, cx: &App) -> Div {
        let t = cx.omarchy();
        let bins = histogram(&self.pixels);
        let peak = bins.iter().flatten().copied().max().unwrap_or(0).max(1) as f32;
        let grid = t.divider();
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap_1()
            .child(
                div()
                    .flex()
                    .justify_between()
                    .text_size(px(11.))
                    .text_color(t.secondary)
                    .child("RGB histogram")
                    .child("Sampled composite"),
            )
            .child(
                div().h(px(74.)).p_1().bg(t.inset).rounded(px(5.)).child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, window, _| {
                            let step = bounds.size.width / 96.;
                            for x in [24., 48., 72.] {
                                window.paint_quad(fill(
                                    Bounds::new(
                                        bounds.origin + point(step * x, px(0.)),
                                        size(px(1.), bounds.size.height),
                                    ),
                                    grid,
                                ));
                            }
                            for (channel, color) in
                                bins.iter().zip([0xf2626388, 0x42c99388, 0x5b94fe99])
                            {
                                for (x, &count) in channel.iter().enumerate() {
                                    if count == 0 {
                                        continue;
                                    }
                                    let h = bounds.size.height * (count as f32 / peak).sqrt();
                                    window.paint_quad(fill(
                                        Bounds::new(
                                            point(
                                                bounds.left() + step * x as f32,
                                                bounds.bottom() - h,
                                            ),
                                            size(step, h),
                                        ),
                                        rgba(color),
                                    ));
                                }
                            }
                        },
                    )
                    .size_full(),
                ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    #[test]
    fn sample_budget_and_hidden_colours() {
        let mut image = RgbaImage::from_pixel(401, 257, Rgba([9, 20, 230, 255]));
        let mut n = 0;
        sample(&image, |_, _| n += 1);
        assert_eq!(n, 48 * 48);
        assert_eq!(palette(&image), vec![[9, 20, 230]]);
        image.fill(0);
        image.put_pixel(4, 2, Rgba([255, 0, 0, 0]));
        assert!(palette(&image).is_empty());
        assert_eq!(histogram(&image), [[0; 96]; 3]);
        assert!(palette(&RgbaImage::new(0, 1)).is_empty());
    }

    #[test]
    fn swatches_are_stable_and_weighted_by_coverage() {
        let image = RgbaImage::from_fn(4, 1, |x, _| {
            Rgba(match x {
                0 => [0, 0, 0, 255],
                1 => [255, 255, 255, 255],
                2 => [250, 0, 0, 255],
                _ => [230, 0, 0, 85],
            })
        });
        assert_eq!(
            palette(&image),
            vec![[0, 0, 0], [245, 0, 0], [255, 255, 255]]
        );
        let bins = histogram(&image);
        assert_eq!(bins[0][95], 255);
        assert_eq!(bins[2][0], 595);
    }
}
