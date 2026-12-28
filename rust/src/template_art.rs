//! Default template snapshots. Refresh with the render_template_previews example.
macro_rules! previews {
    ($id:expr, $($name:literal),+ $(,)?) => {
        match $id {
            $($name => include_bytes!(concat!("../assets/template-previews/", $name, ".png")).as_slice(),)+
            _ => return None,
        }
    };
}

pub(super) fn decode(id: &str) -> Option<image::RgbaImage> {
    let bytes = previews!(
        id,
        "action-card",
        "article-card",
        "before-after",
        "bold-notice",
        "case-study-result",
        "customer-voice",
        "editorial-quote",
        "event-poster",
        "lesson-cover",
        "lesson-step",
        "limited-offer",
        "milestone-marker",
        "minimal-story",
        "photo-grid",
        "podcast-episode",
        "product-arrival",
        "service-feature",
        "team-spotlight",
        "video-title",
        "workshop-invite",
    );
    Some(
        image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
            .ok()?
            .into_rgba8(),
    )
}
