//! Non-destructive format choices. Only the normal New dialog confirmation
//! allocates or replaces a document, after validating the editable dimensions.
use super::*;
use gpui_kit::{Div, FontWeight};

struct Format {
    id: &'static str,
    name: &'static str,
    width: u32,
    height: u32,
    ink: [u32; 4],
}

const FORMATS: [Format; 4] = [
    Format {
        id: "format-square",
        name: "Square",
        width: 1080,
        height: 1080,
        ink: [0xffc397, 0xfff3cc, 0xef5b47, 0x8d284a],
    },
    Format {
        id: "format-portrait",
        name: "Portrait",
        width: 1080,
        height: 1350,
        ink: [0xb8afea, 0xf5d7ee, 0x7855ba, 0x372b6a],
    },
    Format {
        id: "format-story",
        name: "Story",
        width: 1080,
        height: 1920,
        ink: [0x90ded5, 0xfff4bc, 0x189290, 0x164258],
    },
    Format {
        id: "format-wide",
        name: "Widescreen",
        width: 1920,
        height: 1080,
        ink: [0xffacbd, 0xffe29b, 0xf45680, 0x6f294c],
    },
];

impl Format {
    // A miniature artboard preserves the actual aspect ratio, including on
    // compact displays. The landscape is decorative and never enters the file.
    fn thumbnail(&self) -> Div {
        let scale = 84. / self.width.max(self.height) as f32;
        let (w, h) = (self.width as f32 * scale, self.height as f32 * scale);
        let [sky, sun, back, front] = self.ink;
        div()
            .h(px(104.))
            .w_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .relative()
                    .overflow_hidden()
                    .w(px(w))
                    .h(px(h))
                    .rounded(px(2.))
                    .bg(rgb(sky))
                    .child(
                        div()
                            .absolute()
                            .rounded_full()
                            .size(px(w.min(h) * 0.36))
                            .left(px(w * 0.16))
                            .top(px(h * 0.16))
                            .bg(rgb(sun)),
                    )
                    .child(
                        div()
                            .absolute()
                            .rounded_full()
                            .size(px(w.max(h) * 1.5))
                            .right(px(-w * 0.68))
                            .top(px(h * 0.42))
                            .bg(rgb(back)),
                    )
                    .child(
                        div()
                            .absolute()
                            .rounded_full()
                            .size(px(w.max(h) * 1.42))
                            .left(px(-w * 0.75))
                            .top(px(h * 0.61))
                            .bg(rgb(front)),
                    ),
            )
    }
}

impl EditorView {
    pub(super) fn canvas_formats(&self, cx: &mut Context<Self>) -> Div {
        let t = cx.omarchy().clone();
        let current = (
            self.width_input.read(cx).value().parse::<u32>().ok(),
            self.height_input.read(cx).value().parse::<u32>().ok(),
        );
        let mut row = div().flex().flex_shrink_0().gap_2();
        for format in &FORMATS {
            let Format {
                id,
                name,
                width,
                height,
                ..
            } = *format;
            let selected = current == (Some(width), Some(height));
            let label = format!("{width} × {height}");
            row = row.child(
                inspector_ui::panel_button(id, "", ButtonVariant::Secondary, cx)
                    .debug_selector(move || id.into())
                    .accessibility_label(format!("{name}, {label} pixels"))
                    .flex_1()
                    .min_w_0()
                    .h(px(158.))
                    .flex_col()
                    .gap_1()
                    .px_1()
                    .selected(selected)
                    .child(format.thumbnail())
                    .child(
                        div()
                            .text_color(t.bright)
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(name),
                    )
                    .child(
                        div()
                            .text_color(t.secondary)
                            .text_size(px(11.))
                            .child(label),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if this.dialog != Dialog::New {
                            return;
                        }
                        this.width_input
                            .update(cx, |s, cx| s.set_value(width.to_string(), window, cx));
                        this.height_input
                            .update(cx, |s, cx| s.set_value(height.to_string(), window, cx));
                        this.modal_focus.focus(window, cx);
                        cx.notify();
                    })),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap_3()
            .flex_shrink_0()
            .child(row)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().font_weight(FontWeight::SEMIBOLD).child("Canvas size"))
                    .child(inspector_ui::panel_note("Pixels", cx)),
            )
    }
}

/// Keep the fixed brand colours inside the illustration. The controls inherit
/// the desktop theme. The same composition fits the narrower Create inspector.
pub(super) fn orbit_banner(title: &'static str, compact: bool) -> Div {
    use crate::startup::{INK, PAPER};
    div()
        .relative()
        .flex()
        .flex_col()
        .justify_center()
        .gap_2()
        .flex_shrink_0()
        .overflow_hidden()
        .h(px(if compact { 60. } else { 96. }))
        .px_5()
        .rounded(px(6.))
        .bg(rgb(INK))
        .child(
            div().absolute().inset_0().child(
                gpui_kit::img("sugata-orbit.svg")
                    .size_full()
                    .object_fit(gpui_kit::ObjectFit::Cover),
            ),
        )
        .child(
            gpui_kit::svg()
                .path("studio-wordmark.svg")
                .w(px(62.))
                .h(px(11.))
                .text_color(rgb(PAPER)),
        )
        .child(
            div()
                .text_size(px(if compact { 17. } else { 24. }))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(PAPER))
                .child(title),
        )
}
