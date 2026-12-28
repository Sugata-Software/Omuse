//! Local restoration controls with background, revision-bound previews.
use super::create_ui::{note, section};
use super::inspector_ui::panel_button as button;
use super::inspector_ui::panel_input as input;
use super::*;
use omuse::restoration::Settings;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone)]
struct RestoreSource {
    instance: u64,
    epoch: u64,
    revision: u64,
    layer: String,
}
impl RestoreSource {
    fn matches(&self, view: &EditorView) -> bool {
        self.instance == view.editor.instance_id()
            && self.epoch == view.create.epoch
            && self.revision == view.editor.revision()
            && self.layer == view.editor.active_layer
    }
}

fn same_settings(a: Settings, b: Settings) -> bool {
    a.denoise == b.denoise
        && a.sharpen == b.sharpen
        && a.scale == b.scale
        && a.enlarge_page == b.enlarge_page
}

struct Draft {
    document: Document,
    restored_layer_id: String,
    before: Arc<RenderImage>,
    after: Arc<RenderImage>,
    source: RestoreSource,
    settings: Settings,
}
pub(super) struct RestoreState {
    denoise: Entity<InputState>,
    sharpen: Entity<InputState>,
    scale: u32,
    enlarge_page: bool,
    pending: Option<Arc<AtomicBool>>,
    generation: u64,
    draft: Option<Draft>,
}
impl RestoreState {
    /// A ready restoration owns a full prepared document after its worker
    /// exits. It remains resident even if another Create tab is selected.
    pub(super) fn resident_context_bytes(&self) -> anyhow::Result<u64> {
        anyhow::ensure!(
            self.pending.is_none(),
            "Finish or cancel the active restoration and wait for its worker before starting another image job"
        );
        self.draft.as_ref().map_or(Ok(0), |draft| {
            let document =
                omuse::create_project::resident_memory::document_resident_bytes(&draft.document)?;
            // Two bounded640x640 frames plus upload/owner headroom; this is an
            // admission reserve, not a GPU/process RSS measurement.
            Ok(document
                .saturating_add(8 * 1024 * 1024)
                .saturating_add(draft.restored_layer_id.capacity() as u64))
        })
    }
    pub(super) fn new(window: &mut Window, cx: &mut Context<EditorView>) -> Self {
        let denoise = cx.new(|cx| InputState::new(window, cx).default_value("0.35"));
        let sharpen = cx.new(|cx| InputState::new(window, cx).default_value("0.25"));
        for input in [&denoise, &sharpen] {
            cx.subscribe(input, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            })
            .detach();
        }
        Self {
            denoise,
            sharpen,
            scale: 1,
            enlarge_page: false,
            pending: None,
            generation: 0,
            draft: None,
        }
    }
    fn settings(&self, cx: &App) -> anyhow::Result<Settings> {
        Ok(Settings {
            denoise: self.denoise.read(cx).value().trim().parse()?,
            sharpen: self.sharpen.read(cx).value().trim().parse()?,
            scale: self.scale,
            enlarge_page: self.enlarge_page,
        })
    }
    pub(super) fn release(&mut self, cx: &mut App) {
        self.generation = self.generation.wrapping_add(1);
        // Cancellation does not release admission: the worker still owns its
        // source, scratch buffers and possibly a non-interruptible composite.
        if let Some(cancel) = &self.pending {
            cancel.store(true, Ordering::Relaxed);
        }
        if let Some(draft) = self.draft.take() {
            cx.drop_image(draft.before, None);
            cx.drop_image(draft.after, None);
        }
    }
}
impl Drop for RestoreState {
    fn drop(&mut self) {
        if let Some(cancel) = &self.pending {
            cancel.store(true, Ordering::Relaxed);
        }
    }
}
impl EditorView {
    pub(super) fn create_restoration_section(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let state = &self.create.restore;
        let busy = state.pending.is_some();
        let mut body=section("PHOTO RESTORATION · ON THIS COMPUTER",cx)
            .child(note("Denoise and sharpen the selected photo. Enlargement interpolates pixels; it does not recover missing detail. Originals remain in the project.",cx))
            .child(note("Denoise · 0–1",cx)).child(input("restore-denoise",&state.denoise,window,cx))
            .child(note("Sharpen · 0–2",cx)).child(input("restore-sharpen",&state.sharpen,window,cx));
        let mut sizes = div().flex().gap_1();
        for scale in [1, 2, 4] {
            sizes = sizes.child(
                button(
                    SharedString::from(format!("restore-scale-{scale}")),
                    SharedString::from(format!("{scale}× pixels")),
                    ButtonVariant::Secondary,
                    cx,
                )
                .flex_1()
                .selected(state.scale == scale)
                .disabled(busy)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.create.restore.scale = scale;
                    cx.notify();
                })),
            );
        }
        body = body
            .child(sizes)
            .child(
                button(
                    "restore-page-size",
                    "Enlarge the page too",
                    ButtonVariant::Secondary,
                    cx,
                )
                .w_full()
                .selected(state.enlarge_page)
                .disabled(busy || state.scale == 1)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.create.restore.enlarge_page = !this.create.restore.enlarge_page;
                    cx.notify();
                })),
            )
            .child(
                button(
                    "restore-preview",
                    "Preview restoration",
                    ButtonVariant::Primary,
                    cx,
                )
                .w_full()
                .disabled(busy)
                .on_click(cx.listener(|this, _, _, cx| {
                    let result = this.start_restoration(cx);
                    this.create_error(result, cx);
                })),
            )
            .child(
                button(
                    "restore-local-remove",
                    "Remove using nearby pixels…",
                    ButtonVariant::Secondary,
                    cx,
                )
                .w_full()
                .disabled(busy)
                .on_click(cx.listener(|this, _, window, cx| {
                    this.open_pro(advanced_ui::Kind::Remove, window, cx)
                })),
            );
        if busy {
            let cancelling = state
                .pending
                .as_ref()
                .is_some_and(|cancel| cancel.load(Ordering::Relaxed));
            body = body.child(note(
                if cancelling {
                    "Restoration cancelled; waiting for its worker to finish. You can keep editing."
                } else {
                    "Preparing a local draft… You can keep editing."
                },
                cx,
            ));
        }
        if let Some(draft) = &state.draft {
            let stale = !draft.source.matches(self)
                || state
                    .settings(cx)
                    .map_or(true, |settings| !same_settings(settings, draft.settings));
            for (label, image) in [
                ("Original", &draft.before),
                ("Restoration draft", &draft.after),
            ] {
                body = body.child(note(label, cx)).child(
                    gpui_kit::img(image.clone())
                        .w_full()
                        .h(px(160.))
                        .object_fit(gpui_kit::ObjectFit::Contain),
                );
            }
            body = body
                .child(note(
                    if stale {
                        "Artwork, target or settings changed. Preview again before keeping."
                    } else {
                        "Compare the draft. Keeping it is one undo step."
                    },
                    cx,
                ))
                .child(
                    button(
                        "restore-keep",
                        "Keep restoration",
                        ButtonVariant::Primary,
                        cx,
                    )
                    .w_full()
                    .disabled(stale || busy)
                    .on_click(cx.listener(|this, _, _, cx| {
                        let result = this.keep_restoration(cx);
                        this.create_error(result, cx);
                    })),
                );
        }
        if busy || state.draft.is_some() {
            body = body.child(
                button(
                    "restore-discard",
                    if busy {
                        "Cancel restoration"
                    } else {
                        "Discard draft"
                    },
                    ButtonVariant::Secondary,
                    cx,
                )
                .w_full()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.create.restore.release(cx);
                    this.status =
                        "Restoration draft discarded; source artwork is unchanged.".into();
                    cx.notify();
                })),
            );
        }
        body.into_any_element()
    }
    fn start_restoration(&mut self, cx: &mut Context<Self>) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.create.restore.pending.is_none(),
            "A restoration is still finishing. Wait before previewing again."
        );
        self.finish_interaction(cx);
        let settings = self.create.restore.settings(cx)?;
        self.create.restore.release(cx);
        let generation = self.create.restore.generation;
        let identity = RestoreSource {
            instance: self.editor.instance_id(),
            epoch: self.create.epoch,
            revision: self.editor.revision(),
            layer: self.editor.active_layer.clone(),
        };
        let dialog = (self.dialog, self.dialog_generation);
        let source = self.editor.document.clone();
        let layer = identity.layer.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        self.create.restore.pending = Some(cancel.clone());
        let worker_cancel = cancel.clone();
        self.status = "Preparing restoration on this computer…".into();
        cx.spawn(async move |view, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    let cancel = worker_cancel;
                    let result = (|| -> anyhow::Result<_> {
                        let prepared =
                            omuse::restoration::prepare(&source, &layer, settings, &cancel)?;
                        anyhow::ensure!(!cancel.load(Ordering::Relaxed), "Restoration cancelled");
                        // The reference compositor has no cancellation hook;
                        // `prepare` limits this draft path to 16 MP. Check at
                        // each bounded composite boundary so no stale result is
                        // promoted after the non-interruptible work completes.
                        let before =
                            image::imageops::thumbnail(&raster::composite(&source), 640, 640);
                        anyhow::ensure!(!cancel.load(Ordering::Relaxed), "Restoration cancelled");
                        let after = image::imageops::thumbnail(
                            &raster::composite(&prepared.document),
                            640,
                            640,
                        );
                        anyhow::ensure!(!cancel.load(Ordering::Relaxed), "Restoration cancelled");
                        Ok((prepared, before, after))
                    })();
                    result.map_err(|error| format!("{error:#}"))
                })
                .await;
            let _ = view.update(cx, |this, cx| {
                this.finish_restoration(cancel, generation, identity, dialog, settings, result, cx);
            });
        })
        .detach();
        cx.notify();
        Ok(())
    }
    #[allow(clippy::too_many_arguments)]
    fn finish_restoration(
        &mut self,
        cancel: Arc<AtomicBool>,
        generation: u64,
        source: RestoreSource,
        dialog: (Dialog, u64),
        settings: Settings,
        result: Result<
            (
                omuse::restoration::Prepared,
                image::RgbaImage,
                image::RgbaImage,
            ),
            String,
        >,
        cx: &mut Context<Self>,
    ) {
        if self
            .create
            .restore
            .pending
            .as_ref()
            .is_none_or(|pending| !Arc::ptr_eq(pending, &cancel))
        {
            return;
        }
        // Always drain our own slot, even if Cancel/page replacement invalidated
        // the draft generation. Never release another worker's admission.
        self.create.restore.pending = None;
        if self.create.restore.generation != generation
            || cancel.load(Ordering::Relaxed)
            || !source.matches(self)
            || (self.dialog, self.dialog_generation) != dialog
        {
            cx.notify();
            return;
        }
        match result {
            Ok((prepared, before, after)) => {
                self.create.restore.draft = Some(Draft {
                    document: prepared.document,
                    restored_layer_id: prepared.restored_layer_id,
                    before: render_image(&before),
                    after: render_image(&after),
                    source,
                    settings,
                });
                self.status = "Restoration ready to compare in Create → Assets.".into();
            }
            Err(error) => self.status = format!("Restoration: {error}"),
        }
        cx.notify();
    }
    fn keep_restoration(&mut self, cx: &mut Context<Self>) -> anyhow::Result<()> {
        self.finish_interaction(cx);
        let draft = self
            .create
            .restore
            .draft
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Preview a restoration first"))?;
        anyhow::ensure!(
            self.create.restore.pending.is_none()
                && draft.source.matches(self)
                && same_settings(draft.settings, self.create.restore.settings(cx)?),
            "Artwork, target or settings changed. Preview the restoration again."
        );
        let document = draft.document.clone();
        let restored_layer_id = draft.restored_layer_id.clone();
        self.editor.replace_document_transaction(document)?;
        anyhow::ensure!(
            self.editor.select_layer(&restored_layer_id),
            "Restoration draft lost its visible layer"
        );
        self.layer_selection.clear();
        self.layer_selection
            .click(restored_layer_id, SelectionAction::Replace);
        self.create.restore.release(cx);
        self.changed(cx);
        self.status="Restoration kept. The original photo is retained as a hidden layer; Undo restores the previous document.".into();
        Ok(())
    }
}

#[cfg(all(test, feature = "ui-test"))]
#[path = "restore_ui_tests.rs"]
mod tests;
