//! Momentary channel inspection. The ordinary display, scopes, warning
//! preferences and saved recipe are never replaced by this surface.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::ui) enum Limit {
    Shadows,
    Highlights,
}

impl Limit {
    pub(in crate::ui) fn for_path(path: &str) -> Option<Self> {
        match path {
            "/exposure" | "/whites" | "/highlights" => Some(Self::Highlights),
            "/blacks" | "/shadows" => Some(Self::Shadows),
            _ => None,
        }
    }

    pub(super) fn inspect(self, mut pixels: image::RgbaImage) -> DisplaySurface {
        let endpoint = if self == Self::Shadows { 0 } else { 255 };
        for p in pixels.pixels_mut() {
            if p[3] == 0 {
                continue;
            }
            for channel in &mut p.0[..3] {
                *channel = if *channel == endpoint { 255 } else { 0 };
            }
        }
        DisplaySurface::new(&pixels)
    }
}

pub(super) struct Inspection {
    key: SourceKey,
    keyboard: bool,
    previous_status: String,
    pub(super) surface: Option<DisplaySurface>,
}

impl EditorView {
    pub(in crate::ui) fn inspecting_clips(&self) -> bool {
        self.camera_preview.inspection.is_some()
    }

    pub(in crate::ui) fn clip_display(&self) -> Option<&DisplaySurface> {
        let hold = self.camera_preview.inspection.as_ref()?;
        if self.dialog != Dialog::CameraRaw || hold.key != self.camera_source_key() {
            return None;
        }
        hold.surface.as_ref()
    }

    pub(in crate::ui) fn inspect_clips(
        &mut self,
        limit: Limit,
        keyboard: bool,
        cx: &mut Context<Self>,
    ) {
        if self.dialog != Dialog::CameraRaw
            || (self.busy && !self.inspecting_clips())
            || self.camera_preview.xmp.promotion.is_some()
        {
            return;
        }
        if let Some(hold) = &self.camera_preview.inspection {
            if keyboard || hold.keyboard {
                return;
            }
            if hold.key != self.camera_source_key() {
                self.end_clip_inspection(cx);
                return;
            }
        }
        let settings: Settings = match self
            .camera_form_value(cx)
            .and_then(|value| Ok(serde_json::from_value(value)?))
        {
            Ok(settings) => settings,
            Err(error) => {
                self.end_clip_inspection(cx);
                self.status = error.to_string();
                cx.notify();
                return;
            }
        };
        if settings.mixer.points.iter().any(|p| p.visualize) {
            self.status = "Turn off point colour range visualization to inspect clipping".into();
            cx.notify();
            return;
        }
        if !self.inspecting_clips() {
            self.camera_preview.inspection = Some(Inspection {
                key: self.camera_source_key(),
                keyboard,
                previous_status: self.status.clone(),
                surface: None,
            });
        }
        self.request_camera_raw(settings, true, Some(limit), cx);
        if !self.busy {
            self.camera_preview.inspection = None;
        }
    }

    pub(in crate::ui) fn end_clip_drag(&mut self, cx: &mut Context<Self>) {
        if self
            .camera_preview
            .inspection
            .as_ref()
            .is_some_and(|hold| !hold.keyboard)
        {
            self.end_clip_inspection(cx);
        }
    }

    pub(in crate::ui) fn release_clip_key(&mut self, cx: &mut Context<Self>) {
        if self
            .camera_preview
            .inspection
            .as_ref()
            .is_some_and(|hold| hold.keyboard)
        {
            self.end_clip_inspection(cx);
        }
    }

    pub(in crate::ui) fn end_clip_inspection(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(hold) = self.camera_preview.inspection.take() else {
            return false;
        };
        if let Some(active) = &self.camera_preview.active
            && active.inspect.is_some()
        {
            active.cancel.store(true, Ordering::Relaxed);
        }
        if self
            .camera_preview
            .queued
            .as_ref()
            .is_some_and(|q| q.inspect.is_some())
        {
            self.camera_preview.queued = None;
        }
        if self.dialog == Dialog::CameraRaw && hold.key.dialog == self.dialog_generation {
            self.busy = false;
            self.status = hold.previous_status;
        }
        cx.notify();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn isolates_each_clipped_channel_and_preserves_transparency() {
        let source =
            image::RgbaImage::from_raw(3, 1, vec![255, 0, 251, 128, 1, 2, 0, 255, 255, 0, 0, 0])
                .unwrap();
        for (limit, expected) in [
            (
                Limit::Highlights,
                vec![255, 0, 0, 128, 0, 0, 0, 255, 255, 0, 0, 0],
            ),
            (
                Limit::Shadows,
                vec![0, 255, 0, 128, 0, 0, 255, 255, 255, 0, 0, 0],
            ),
        ] {
            let mut surface = limit.inspect(source.clone());
            assert_eq!(
                surface
                    .replace(&image::RgbaImage::from_raw(3, 1, expected).unwrap())
                    .replaced_tiles,
                0
            );
        }
    }
}
