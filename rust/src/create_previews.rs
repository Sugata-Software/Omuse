//! Bounded, background thumbnails for the native template browser.
use super::*;
use std::collections::{BTreeMap, BTreeSet};
#[derive(Default)]
pub(super) struct TemplatePreviews {
    pub images: BTreeMap<String, Arc<RenderImage>>,
    failed: BTreeSet<String>,
    loading: bool,
}
impl TemplatePreviews {
    pub(super) fn is_loading(&self) -> bool {
        self.loading
    }
}

#[path = "template_art.rs"]
mod template_art;

impl EditorView {
    pub(super) fn load_template_previews(&mut self, cx: &mut Context<Self>) {
        if self.create.template_previews.loading || !self.create.template_previews.images.is_empty()
        {
            return;
        }
        self.create.template_previews.loading = true;
        cx.spawn(async move |view, cx| {
            // Only decode the small built-in previews. Construct the editable
            // document when the user chooses a template, never while browsing.
            let cards = cx
                .background_executor()
                .spawn(async {
                    omuse::create::templates()
                        .iter()
                        .map(|template| (template.id, template_art::decode(template.id)))
                        .collect::<Vec<_>>()
                })
                .await;
            let _ = view.update(cx, |this, cx| {
                let previews = &mut this.create.template_previews;
                for (id, pixels) in cards {
                    if let Some(pixels) = pixels {
                        previews.images.insert(id.to_owned(), render_image(&pixels));
                    } else {
                        previews.failed.insert(id.to_owned());
                    }
                }
                previews.loading = false;
                cx.notify();
            });
        })
        .detach();
    }
    pub(super) fn create_template_preview(&self, id: &str, cx: &App) -> AnyElement {
        let t = cx.omarchy();
        let frame = div()
            .h(px(116.))
            .flex_shrink_0()
            .w_full()
            .overflow_hidden()
            .rounded(px(4.))
            .flex()
            .items_center()
            .justify_center()
            .bg(t.inset);
        if let Some(image) = self.create.template_previews.images.get(id) {
            frame
                .child(
                    gpui_kit::img(image.clone())
                        .h_full()
                        .max_w_full()
                        .object_fit(gpui_kit::ObjectFit::Contain),
                )
                .into_any_element()
        } else {
            frame
                .child(div().text_size(px(11.)).text_color(t.secondary).child(
                    if self.create.template_previews.failed.contains(id) {
                        "Preview unavailable"
                    } else {
                        "Preparing preview…"
                    },
                ))
                .into_any_element()
        }
    }
}

#[test]
fn studio_template_previews_preserve_page_proportions() {
    let mut ids = BTreeSet::new();
    for template in omuse::create::templates() {
        let (w, h) = (template.width, template.height);
        assert!(ids.insert(template.id));
        let thumb = template_art::decode(template.id).expect("missing or invalid gallery PNG");
        assert!(thumb.width() <= 288 && thumb.height() <= 232);
        assert!(thumb.width() == 288 || thumb.height() == 232);
        assert!((thumb.width() * h).abs_diff(thumb.height() * w) <= w.max(h));
        assert!(thumb.pixels().any(|pixel| pixel[3] != 0));
    }
    assert!(template_art::decode("unknown").is_none());
}
