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
    /// A template worker owns a full-size authored document/composite before
    /// publishing its bounded thumbnail; do not overlap optional heavy jobs.
    pub(super) fn is_loading(&self) -> bool {
        self.loading
    }
}
// imageops::thumbnail alone stretches every page to the same rectangle.
// Fit a 2x preview into the card while preserving the authored aspect ratio.
fn template_thumbnail(pixels: image::RgbaImage) -> Option<image::RgbaImage> {
    (pixels.width() > 0 && pixels.height() > 0).then(|| {
        image::DynamicImage::ImageRgba8(pixels)
            .thumbnail(288, 232)
            .into_rgba8()
    })
}

impl EditorView {
    pub(super) fn load_template_previews(&mut self, cx: &mut Context<Self>) {
        if self.create.template_previews.loading || !self.create.template_previews.images.is_empty()
        {
            return;
        }
        self.create.template_previews.loading = true;
        cx.spawn(async move |view, cx| {
            for template in omuse::create::templates() {
                let id = template.id;
                let pixels = cx
                    .background_executor()
                    .spawn(async move {
                        let document = omuse::create::instantiate_template(id, None).ok()?;
                        template_thumbnail(raster::composite(&document))
                    })
                    .await;
                // Publish as each thumbnail finishes. The first card no longer
                // waits behind the entire catalogue, and closing the window
                // prevents the remaining work from being scheduled.
                if view
                    .update(cx, |this, cx| {
                        if let Some(pixels) = pixels {
                            this.create
                                .template_previews
                                .images
                                .insert(id.to_owned(), render_image(&pixels));
                        } else {
                            this.create.template_previews.failed.insert(id.to_owned());
                        }
                        cx.notify();
                    })
                    .is_err()
                {
                    return;
                }
            }
            let _ = view.update(cx, |this, cx| {
                this.create.template_previews.loading = false;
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
    for (w, h) in [(400, 400), (320, 400), (360, 640), (640, 360)] {
        let thumb = template_thumbnail(image::RgbaImage::new(w, h)).unwrap();
        assert!(thumb.width() <= 288 && thumb.height() <= 232);
        assert!((thumb.width() * h).abs_diff(thumb.height() * w) <= w.max(h));
    }
    assert!(template_thumbnail(image::RgbaImage::new(0, 1)).is_none());
}
