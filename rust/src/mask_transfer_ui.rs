//! Explicit bitmap-mask transfer with an immutable source fence and replacement review.
use super::*;
use anyhow::{Context as _, Result, ensure};
use omuse::shared_image::SharedImage;

#[cfg(all(test, feature = "ui-test"))]
#[path = "mask_transfer_ui_tests.rs"]
mod tests;

#[derive(Default)]
pub(super) struct MaskTransferState {
    draft: Option<Draft>,
}
struct Draft {
    instance: u64,
    revision: u64,
    epoch: u64,
    page: Option<String>,
    dialog: u64,
    source: LayerStamp,
    targets: Vec<Target>,
    target: Option<usize>,
    copy: bool,
    replacing: bool,
    review_visible: bool,
    message: String,
    preview: Arc<RenderImage>,
}
struct Target {
    stamp: LayerStamp,
    locked: bool,
}
struct LayerStamp {
    id: String,
    name: String,
    breadcrumb: String,
    label: String,
    image: Option<SharedImage>,
    mask: Option<SharedImage>,
    metadata: serde_json::Value,
    geometry: [f32; 5],
}
impl LayerStamp {
    fn new(layer: &Layer) -> Self {
        Self {
            id: layer.id.clone(),
            name: layer.name.clone(),
            breadcrumb: layer.name.clone(),
            label: layer.name.clone(),
            image: layer.image.clone(),
            mask: layer.mask.clone(),
            metadata: layer.metadata.clone(),
            geometry: [
                layer.offset_x,
                layer.offset_y,
                layer.rotation,
                layer.scale_x,
                layer.scale_y,
            ],
        }
    }
    fn matches(&self, layer: &Layer) -> bool {
        let shared = |a: &Option<SharedImage>, b: &Option<SharedImage>| match (a, b) {
            (Some(a), Some(b)) => a.shares_pixels_with(b),
            (None, None) => true,
            _ => false,
        };
        self.id == layer.id
            && self.name == layer.name
            && !layer.is_group()
            && shared(&self.image, &layer.image)
            && shared(&self.mask, &layer.mask)
            && self.metadata == layer.metadata
            && self.geometry
                == [
                    layer.offset_x,
                    layer.offset_y,
                    layer.rotation,
                    layer.scale_x,
                    layer.scale_y,
                ]
    }
}
fn locked(layers: &[Layer], id: &str, parent: bool) -> Option<bool> {
    for layer in layers {
        let inherited = parent || layer.locked;
        if layer.id == id {
            return Some(inherited);
        }
        if let Some(value) = locked(&layer.children, id, inherited) {
            return Some(value);
        }
    }
    None
}
fn has_editable_destination(layers: &[Layer], source: &str, parent_locked: bool) -> bool {
    layers.iter().any(|layer| {
        let inherited = parent_locked || layer.locked;
        (!inherited && !layer.is_group() && layer.id != source)
            || has_editable_destination(&layer.children, source, inherited)
    })
}
fn breadcrumb(layers: &[Layer], id: &str, path: &mut Vec<String>) -> Option<String> {
    for layer in layers {
        path.push(layer.name.clone());
        if layer.id == id {
            return Some(path.join(" / "));
        }
        if let Some(value) = breadcrumb(&layer.children, id, path) {
            return Some(value);
        }
        path.pop();
    }
    None
}
fn targets(
    layers: &[Layer],
    source: &str,
    parent_locked: bool,
    path: &mut Vec<String>,
    out: &mut Vec<Target>,
) {
    for layer in layers.iter().rev() {
        let inherited = parent_locked || layer.locked;
        path.push(layer.name.clone());
        if !layer.is_group() && layer.id != source {
            let mut stamp = LayerStamp::new(layer);
            stamp.breadcrumb = path.join(" / ");
            stamp.label = stamp.breadcrumb.clone();
            out.push(Target {
                stamp,
                locked: inherited,
            });
        }
        targets(&layer.children, source, inherited, path, out);
        path.pop();
    }
}
fn disambiguate(source: &mut LayerStamp, targets: &mut [Target]) {
    // Folder names can repeat too. Only ambiguous full paths expose the shortest
    // stable ID prefix needed to distinguish those rows; ordinary names stay clean.
    let clean_id = |id: &str| {
        id.chars()
            .filter(char::is_ascii_alphanumeric)
            .collect::<String>()
    };
    let mut groups = std::collections::BTreeMap::<String, Vec<String>>::new();
    for stamp in std::iter::once(&*source).chain(targets.iter().map(|target| &target.stamp)) {
        groups
            .entry(stamp.breadcrumb.clone())
            .or_default()
            .push(clean_id(&stamp.id));
    }
    for stamp in std::iter::once(source).chain(targets.iter_mut().map(|target| &mut target.stamp)) {
        let ids = &groups[&stamp.breadcrumb];
        if ids.len() > 1 {
            let id = clean_id(&stamp.id);
            let mut count = 8.min(id.len());
            while count < id.len()
                && ids
                    .iter()
                    .filter(|other| other.starts_with(&id[..count]))
                    .count()
                    > 1
            {
                count = (count + 4).min(id.len());
            }
            stamp.label = format!("{} · {}", stamp.breadcrumb, &id[..count]);
        }
    }
}
impl EditorView {
    pub(super) fn mask_transfer_unavailable(&self) -> Option<&'static str> {
        if self.busy {
            return Some("Wait for the current operation to finish");
        }
        if self.editor.floating_selection_layer().is_some() {
            return Some("Commit or cancel the floating selection first");
        }
        let Some(source) = self.editor.document.find_layer(&self.editor.active_layer) else {
            return Some("Select a layer with a bitmap mask first");
        };
        if source.is_group() {
            return Some("Select an image, text or vector layer with a bitmap mask");
        }
        let Some(mask) = source.mask.as_ref() else {
            return Some("Select a layer with a bitmap mask to copy or move");
        };
        if !omuse::model::valid_dimensions(mask.width(), mask.height()) {
            return Some("The source mask has invalid dimensions");
        }
        if omuse::effects::validate_mask_metadata(&source.metadata).is_err() {
            return Some("The source mask has invalid settings; repair or replace it first");
        }
        if locked(&self.editor.document.layers, &source.id, false) != Some(false) {
            return Some("Unlock the source layer and its parent groups first");
        }
        if !has_editable_destination(&self.editor.document.layers, &source.id, false) {
            return Some("Add another editable layer or unlock a destination first");
        }
        None
    }
    pub(super) fn open_mask_transfer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(reason) = self.mask_transfer_unavailable() {
            self.status = reason.into();
            cx.notify();
            return;
        }
        let Some(source) = self.editor.document.find_layer(&self.editor.active_layer) else {
            return;
        };
        let Some(mask) = source.mask.as_ref() else {
            return;
        };
        let factor = (128. / mask.width().max(mask.height()).max(1) as f32).min(1.);
        let preview = render_image(&image::imageops::resize(
            &**mask,
            (mask.width() as f32 * factor).round().max(1.) as u32,
            (mask.height() as f32 * factor).round().max(1.) as u32,
            image::imageops::FilterType::Nearest,
        ));
        let mut source = LayerStamp::new(source);
        source.breadcrumb =
            breadcrumb(&self.editor.document.layers, &source.id, &mut Vec::new()).unwrap();
        source.label = source.breadcrumb.clone();
        let mut choices = Vec::new();
        targets(
            &self.editor.document.layers,
            &source.id,
            false,
            &mut Vec::new(),
            &mut choices,
        );
        disambiguate(&mut source, &mut choices);
        if let Some(old) = self.mask_transfer.draft.take() {
            cx.drop_image(old.preview, None);
        }
        self.dialog_generation = self.dialog_generation.wrapping_add(1);
        self.mask_transfer.draft = Some(Draft {
            instance: self.editor.instance_id(),
            revision: self.editor.revision(),
            epoch: self.create.epoch,
            page: self
                .create
                .session
                .as_ref()
                .map(|s| s.project.active_page_id().to_owned()),
            dialog: self.dialog_generation,
            source,
            targets: choices,
            target: None,
            copy: true,
            replacing: false,
            review_visible: false,
            message: String::new(),
            preview,
        });
        self.dialog = Dialog::MaskTransfer;
        self.modal_focus.focus(window, cx);
        cx.notify();
    }
    fn check_mask_transfer_source(&self) -> Result<&Draft> {
        ensure!(
            self.dialog == Dialog::MaskTransfer && !self.busy,
            "Mask transfer is no longer active"
        );
        let draft = self
            .mask_transfer
            .draft
            .as_ref()
            .context("Reopen Copy or move mask")?;
        ensure!(
            self.editor.instance_id() == draft.instance
                && self.editor.revision() == draft.revision
                && self.create.epoch == draft.epoch
                && self
                    .create
                    .session
                    .as_ref()
                    .map(|s| s.project.active_page_id().to_owned())
                    == draft.page
                && self.dialog_generation == draft.dialog
                && self.editor.active_layer == draft.source.id,
            "Artwork or active layer changed; reopen Copy or move mask"
        );
        ensure!(
            self.editor.floating_selection_layer().is_none(),
            "Commit or cancel the floating selection first"
        );
        let source = self
            .editor
            .document
            .find_layer(&draft.source.id)
            .context("Source layer disappeared")?;
        ensure!(
            draft.source.matches(source)
                && source.mask.is_some()
                && breadcrumb(&self.editor.document.layers, &source.id, &mut Vec::new()).as_ref()
                    == Some(&draft.source.breadcrumb),
            "Source mask changed; reopen Copy or move mask"
        );
        ensure!(
            locked(&self.editor.document.layers, &source.id, false) == Some(false),
            "Unlock the source layer and its parent groups first"
        );
        Ok(draft)
    }
    fn check_mask_transfer(&self) -> Result<(&Draft, &Target)> {
        let draft = self.check_mask_transfer_source()?;
        let target = draft
            .target
            .and_then(|n| draft.targets.get(n))
            .context("Choose a destination layer")?;
        let current = self
            .editor
            .document
            .find_layer(&target.stamp.id)
            .context("Destination layer disappeared")?;
        ensure!(
            current.id != draft.source.id
                && target.stamp.matches(current)
                && breadcrumb(&self.editor.document.layers, &current.id, &mut Vec::new()).as_ref()
                    == Some(&target.stamp.breadcrumb),
            "Destination changed; reopen Copy or move mask"
        );
        ensure!(
            locked(&self.editor.document.layers, &current.id, false) == Some(false),
            "Unlock the destination layer and its parent groups first"
        );
        Ok((draft, target))
    }
    fn close_mask_transfer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(draft) = self.mask_transfer.draft.take() {
            cx.drop_image(draft.preview, None);
        }
        self.dialog = Dialog::None;
        self.dialog_generation = self.dialog_generation.wrapping_add(1);
        self.focus.focus(window, cx);
        cx.notify();
    }
    fn select_mask_transfer_target(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.check_mask_transfer_source().is_err() {
            return;
        }
        if let Some(draft) = self.mask_transfer.draft.as_mut()
            && draft
                .targets
                .get(index)
                .is_some_and(|target| !target.locked)
        {
            draft.target = Some(index);
            draft.replacing = false;
            draft.review_visible = false;
            draft.message.clear();
            cx.notify();
        }
    }
    fn set_mask_transfer_copy(&mut self, copy: bool, cx: &mut Context<Self>) {
        if self.check_mask_transfer_source().is_err() {
            return;
        }
        if let Some(draft) = self.mask_transfer.draft.as_mut() {
            draft.copy = copy;
            draft.replacing = false;
            draft.review_visible = false;
            draft.message.clear();
            cx.notify();
        }
    }
    fn apply_mask_transfer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let result = (|| -> Result<Option<(bool, bool, String, String)>> {
            let (draft, target) = self.check_mask_transfer()?;
            if target.stamp.mask.is_some() && (!draft.replacing || !draft.review_visible) {
                return Ok(None);
            }
            let (source, destination, copy, source_name, target_name) = (
                draft.source.id.clone(),
                target.stamp.id.clone(),
                draft.copy,
                draft.source.label.clone(),
                target.stamp.label.clone(),
            );
            Ok(Some((
                self.editor.copy_layer_mask(&source, &destination, copy)?,
                copy,
                source_name,
                target_name,
            )))
        })();
        match result {
            Ok(None) => {
                self.mask_transfer.draft.as_mut().unwrap().replacing = true;
                self.modal_focus.focus(window, cx);
                cx.notify();
            }
            Ok(Some((changed, copy, source, target))) => {
                self.close_mask_transfer(window, cx);
                self.status = if changed {
                    format!(
                        "Mask {} from {source} to {target} · Undo restores the whole edit",
                        if copy { "copied" } else { "moved" }
                    )
                } else {
                    "Mask is unchanged".into()
                };
                if changed {
                    self.layer_selection
                        .click(self.editor.active_layer.clone(), SelectionAction::Replace);
                    self.changed(cx);
                }
                cx.notify();
            }
            Err(error) => {
                self.status = error.to_string();
                if let Some(draft) = self.mask_transfer.draft.as_mut() {
                    draft.message = error.to_string();
                }
                cx.notify();
            }
        }
    }
    pub(super) fn mask_transfer_key(
        &mut self,
        key: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.dialog != Dialog::MaskTransfer {
            return false;
        }
        if key == "escape" {
            self.close_mask_transfer(window, cx);
            return true;
        }
        if !self.modal_focus.contains_focused(window, cx) {
            return false;
        }
        match key {
            "enter" => self.apply_mask_transfer(window, cx),
            "up" | "down" => {
                if let Some(draft) = &self.mask_transfer.draft {
                    let available: Vec<_> = draft
                        .targets
                        .iter()
                        .enumerate()
                        .filter_map(|(n, t)| (!t.locked).then_some(n))
                        .collect();
                    if !available.is_empty() {
                        let index = draft
                            .target
                            .and_then(|n| available.iter().position(|v| *v == n));
                        let next = match (key, index) {
                            ("up", Some(0)) | ("up", None) => available.len() - 1,
                            ("up", Some(n)) => n - 1,
                            (_, Some(n)) => (n + 1) % available.len(),
                            (_, None) => 0,
                        };
                        self.select_mask_transfer_target(available[next], cx);
                    }
                }
            }
            _ => return false,
        }
        true
    }
    pub(super) fn render_mask_transfer(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.omarchy().clone();
        let stale = self
            .check_mask_transfer_source()
            .err()
            .map(|e| e.to_string());
        let Some(draft) = self.mask_transfer.draft.as_mut() else {
            return div().into_any_element();
        };
        if draft.replacing {
            draft.review_visible = true;
        }
        let replacing = draft.replacing;
        let selected = draft.target.and_then(|n| draft.targets.get(n));
        let mut body = div()
            .min_h_0()
            .flex_1()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .p_3()
                    .bg(theme.inset)
                    .rounded(control_radius())
                    .child(
                        gpui_kit::img(draft.preview.clone())
                            .size(px(64.))
                            .object_fit(gpui_kit::ObjectFit::Contain),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(div().text_color(theme.secondary).child("SOURCE MASK"))
                            .child(draft.source.label.clone())
                            .child(inspector_ui::panel_note(
                                "Placement and enabled/link settings travel with the mask.",
                                cx,
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        inspector_ui::panel_button(
                            "mask-transfer-copy",
                            "Copy mask",
                            if draft.copy {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Outline
                            },
                            cx,
                        )
                        .debug_selector(|| "mask-transfer-copy".into())
                        .disabled(stale.is_some())
                        .on_click(
                            cx.listener(|this, _, _, cx| this.set_mask_transfer_copy(true, cx)),
                        ),
                    )
                    .child(
                        inspector_ui::panel_button(
                            "mask-transfer-move",
                            "Move mask",
                            if !draft.copy {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Outline
                            },
                            cx,
                        )
                        .debug_selector(|| "mask-transfer-move".into())
                        .disabled(stale.is_some())
                        .on_click(
                            cx.listener(|this, _, _, cx| this.set_mask_transfer_copy(false, cx)),
                        ),
                    ),
            )
            .child(inspector_ui::panel_note(
                if draft.copy {
                    "The source keeps its mask. The destination receives an editable copy."
                } else {
                    "The source loses its mask after you confirm. Undo restores both layers."
                },
                cx,
            ))
            .child("Destination layer");
        let mut rows = div()
            .id("mask-transfer-targets")
            .min_h_0()
            .flex_1()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_2();
        for (index, target) in draft.targets.iter().enumerate() {
            let note = if target.locked {
                "Locked layer or parent"
            } else if target.stamp.mask.is_some() {
                "Existing mask · replacement review required"
            } else {
                "No mask · ready to receive"
            };
            rows = rows.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        inspector_ui::panel_button(
                            SharedString::from(format!("mask-transfer-target-{index}")),
                            target.stamp.label.clone(),
                            if draft.target == Some(index) {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Outline
                            },
                            cx,
                        )
                        .debug_selector(move || format!("mask-transfer-target-{index}"))
                        .w_full()
                        .disabled(target.locked || stale.is_some())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.select_mask_transfer_target(index, cx)
                        })),
                    )
                    .child(inspector_ui::panel_note(note, cx)),
            );
        }
        body = body.child(rows);
        if draft.replacing
            && let Some(target) = selected
        {
            body = body.child(div().id("mask-transfer-replacement-review").debug_selector(||"mask-transfer-replacement-review".into()).p_3().bg(theme.inset).rounded(control_radius()).border_1().border_color(theme.accent)
                .child(format!("Replace the existing mask on “{}” with the mask from “{}”? {}", target.stamp.label, draft.source.label,
                    if draft.copy {"The source mask stays in place."} else {"The source mask will be removed."}))
                .child(inspector_ui::panel_note("This replaces the destination's bitmap mask and mask settings. Undo restores both layers.",cx)));
        }
        let error = stale.or_else(|| (!draft.message.is_empty()).then(|| draft.message.clone()));
        if let Some(message) = error.as_ref() {
            body = body.child(div().text_color(theme.danger).child(message.clone()));
        }
        let occupied = selected.is_some_and(|t| t.stamp.mask.is_some());
        let label = if occupied && !draft.replacing {
            "Review replacement…"
        } else if occupied && draft.copy {
            "Replace & copy mask"
        } else if occupied {
            "Replace & move mask"
        } else if draft.copy {
            "Copy mask"
        } else {
            "Move mask"
        };
        let footer = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .pt_2()
            .border_t_1()
            .border_color(theme.divider())
            .child(inspector_ui::panel_note(
                "↑ ↓ choose · Enter continue · Esc cancel",
                cx,
            ))
            .child(div().flex_1())
            .child(
                inspector_ui::panel_button(
                    "mask-transfer-cancel",
                    "Cancel",
                    ButtonVariant::Outline,
                    cx,
                )
                .debug_selector(|| "mask-transfer-cancel".into())
                .on_click(cx.listener(|this, _, window, cx| this.close_mask_transfer(window, cx))),
            )
            .child(
                inspector_ui::panel_button(
                    if draft.replacing {
                        "mask-transfer-confirm-replace"
                    } else {
                        "mask-transfer-apply"
                    },
                    label,
                    ButtonVariant::Primary,
                    cx,
                )
                .debug_selector(move || {
                    if replacing {
                        "mask-transfer-confirm-replace"
                    } else {
                        "mask-transfer-apply"
                    }
                    .into()
                })
                .disabled(selected.is_none() || error.is_some())
                .on_click(cx.listener(move |this, _, window, cx| {
                    // A queued click from the previous button cannot approve a
                    // newly opened replacement review.
                    if this
                        .mask_transfer
                        .draft
                        .as_ref()
                        .is_some_and(|draft| draft.replacing == replacing)
                    {
                        this.apply_mask_transfer(window, cx);
                    }
                })),
            );
        let panel = div()
            .w(px(
                (f32::from(window.viewport_size().width) - 32.).clamp(280., 620.)
            ))
            .h(px(
                (f32::from(window.viewport_size().height) - 48.).clamp(240., 720.)
            ))
            .bg(theme.background)
            .border_1()
            .border_color(theme.divider())
            .rounded(control_radius())
            .p_4()
            .flex()
            .flex_col()
            .gap_3()
            .text_size(px(12.))
            .text_color(theme.foreground)
            .child(div().text_size(px(20.)).child("Copy or move mask"))
            .child(body)
            .child(footer);
        div()
            .id("modal-shield")
            .occlude()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgba(0x00000099))
            .child(panel.focus_trap("modal-focus", &self.modal_focus))
            .into_any_element()
    }
}
