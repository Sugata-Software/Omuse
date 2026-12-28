use super::*;
use gpui_kit::{Modifiers, TestAppContext, VisualTestContext};

fn setup(
    cx: &mut TestAppContext,
) -> (
    Entity<EditorView>,
    &mut VisualTestContext,
    tempfile::TempDir,
) {
    cx.update(|cx| {
        crate::init_test_theme(cx);
        install_shortcuts(&Shortcuts::default(), &Shortcuts::default(), cx);
    });
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("recovery");
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = EditorView::new(None, window, cx);
        view.recovery = Recovery::at(path);
        let mut doc = Document::new(48, 32);
        let mut source = Layer::paint("Source artwork", 24, 18);
        source.mask = Some(image::RgbaImage::from_fn(12, 10, |x, y| {
            let value = ((x + y) * 11) as u8;
            image::Rgba([value, value, value, 255])
        }).into());
        source.metadata = serde_json::json!({"maskEnabled":false,"maskLinked":false,
            "maskPlacement":{"origin":[7.,4.],"size":[16.,12.],"rotation":17.,"flipX":false,"flipY":true,"sampling":"Nearest"}});
        let target = Layer::paint("Empty destination", 12, 12);
        let mut occupied = Layer::paint("Masked destination", 18, 18);
        occupied.mask = Some(image::RgbaImage::from_pixel(18,18,image::Rgba([255;4])).into());
        occupied.metadata["retained-note"] = serde_json::json!("keep this");
        let mut locked = Layer::paint("Locked destination", 8, 8);
        locked.locked = true;
        let mut folder = Layer::paint("Folder", 1, 1);
        folder.image = None;
        folder.metadata["isGroup"] = serde_json::json!(true);
        let source_id = source.id.clone();
        doc.layers = vec![source, target, occupied, locked, folder];
        view.editor = Editor::new(doc);
        view.editor.active_layer = source_id.clone();
        view.select_layer_ids(vec![source_id]);
        view.dialog = Dialog::None;
        view.refresh(cx);
        view.focus.focus(window,cx);
        view
    });
    cx.simulate_resize(size(px(1100.), px(900.)));
    draw(cx);
    (view, cx, temp)
}
fn draw(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| window.draw(cx).clear(cx));
}
fn click(cx: &mut VisualTestContext, selector: &'static str) {
    draw(cx);
    let bounds = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing {selector}"));
    cx.simulate_mouse_down(bounds.center(), MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(bounds.center(), MouseButton::Left, Modifiers::default());
    draw(cx);
}
fn target_index(view: &EditorView, name: &str) -> usize {
    view.mask_transfer
        .draft
        .as_ref()
        .unwrap()
        .targets
        .iter()
        .position(|t| t.stamp.name == name)
        .unwrap()
}
fn choose(view: &Entity<EditorView>, cx: &mut VisualTestContext, name: &str) {
    let index = cx.update(|_, cx| target_index(view.read(cx), name));
    let id: &'static str = Box::leak(format!("mask-transfer-target-{index}").into_boxed_str());
    click(cx, id);
}

#[gpui_kit::test]
fn copy_controls_preserve_document_placement_one_undo_redo_and_save_reopen(
    cx: &mut TestAppContext,
) {
    let (view, cx, temp) = setup(cx);
    view.update_in(cx, |view, window, cx| {
        view.command("mask-transfer", window, cx)
    });
    draw(cx);
    cx.update(|_, cx| assert_eq!(view.read(cx).dialog, Dialog::MaskTransfer));
    choose(&view, cx, "Empty destination");
    click(cx, "mask-transfer-apply");
    let (source, target, placement, mask) = cx.update(|_, cx| {
        let v = view.read(cx);
        let source = &v.editor.document.layers[0];
        let target = &v.editor.document.layers[1];
        assert_eq!(v.dialog, Dialog::None);
        assert!(v.mask_transfer.draft.is_none());
        assert_eq!(v.editor.undo_depth(), 1);
        assert!(source.mask.is_some());
        assert_eq!(source.mask, target.mask);
        assert_eq!(
            v.editor.mask_placement(&source.id),
            v.editor.mask_placement(&target.id)
        );
        assert_eq!(target.metadata["maskEnabled"], false);
        assert_eq!(target.metadata["maskLinked"], false);
        (
            source.id.clone(),
            target.id.clone(),
            v.editor.mask_placement(&source.id).unwrap(),
            source.mask.clone().unwrap(),
        )
    });
    view.update_in(cx, |v, _, _| {
        assert!(v.editor.undo());
        assert!(
            v.editor
                .document
                .find_layer(&target)
                .unwrap()
                .mask
                .is_none()
        );
        assert!(
            v.editor
                .document
                .find_layer(&source)
                .unwrap()
                .mask
                .is_some()
        );
        assert!(v.editor.redo());
        let path = temp.path().join("transferred.omuse");
        document::save(&v.editor.document, &path).unwrap();
        let reopened = Editor::new(document::open(&path).unwrap());
        assert_eq!(reopened.mask_placement(&target), Some(placement));
        assert_eq!(
            reopened.document.find_layer(&target).unwrap().mask,
            Some(mask)
        );
    });
}

#[gpui_kit::test]
fn move_requires_explicit_replacement_review_and_is_one_atomic_undo(cx: &mut TestAppContext) {
    let (view, cx, _temp) = setup(cx);
    let before = cx.update(|_, cx| view.read(cx).editor.document.clone());
    view.update_in(cx, |v, w, cx| v.open_mask_transfer(w, cx));
    click(cx, "mask-transfer-move");
    choose(&view, cx, "Masked destination");
    click(cx, "mask-transfer-apply");
    cx.update(|_, cx| {
        let v = view.read(cx);
        assert_eq!(v.editor.undo_depth(), 0);
        assert!(v.editor.document.layers[0].mask.is_some());
        assert_eq!(v.editor.document.layers[2].mask, before.layers[2].mask);
        assert!(v.mask_transfer.draft.as_ref().unwrap().replacing);
    });
    assert!(
        cx.debug_bounds("mask-transfer-replacement-review")
            .is_some()
    );
    click(cx, "mask-transfer-confirm-replace");
    view.update_in(cx, |v, _, _| {
        assert_eq!(v.editor.undo_depth(), 1);
        assert!(v.editor.document.layers[0].mask.is_none());
        assert_eq!(v.editor.document.layers[2].mask, before.layers[0].mask);
        assert_eq!(
            v.editor.document.layers[2].metadata["retained-note"],
            "keep this"
        );
        assert!(v.editor.undo());
        assert_eq!(v.editor.document.layers[0].mask, before.layers[0].mask);
        assert_eq!(v.editor.document.layers[2].mask, before.layers[2].mask);
        assert_eq!(
            v.editor.document.layers[0].metadata,
            before.layers[0].metadata
        );
        assert_eq!(
            v.editor.document.layers[2].metadata,
            before.layers[2].metadata
        );
        assert!(v.editor.redo());
        assert!(v.editor.document.layers[0].mask.is_none());
    });
}

#[gpui_kit::test]
fn escape_and_cancel_clear_draft_restore_focus_and_never_edit(cx: &mut TestAppContext) {
    let (view, cx, _temp) = setup(cx);
    for escape in [true, false] {
        view.update_in(cx, |v, w, cx| v.open_mask_transfer(w, cx));
        choose(&view, cx, "Masked destination");
        click(cx, "mask-transfer-move");
        click(cx, "mask-transfer-apply");
        if escape {
            cx.simulate_keystrokes("escape");
            draw(cx);
        } else {
            click(cx, "mask-transfer-cancel");
        }
        view.update_in(cx, |v, w, cx| {
            assert_eq!(v.dialog, Dialog::None);
            assert!(v.mask_transfer.draft.is_none());
            assert_eq!(v.editor.undo_depth(), 0);
            assert!(v.editor.document.layers[0].mask.is_some());
            assert!(v.focus.is_focused(w));
            cx.notify();
        });
    }
}

#[gpui_kit::test]
fn stale_editor_revision_page_source_target_lock_or_active_layer_cannot_apply(
    cx: &mut TestAppContext,
) {
    let (view, cx, _temp) = setup(cx);
    let base = cx.update(|_, cx| view.read(cx).editor.document.clone());
    for case in [
        "instance",
        "revision",
        "page",
        "source-mask",
        "target-mask",
        "target-lock",
        "source-lock",
        "active-layer",
        "group-target",
    ] {
        view.update_in(cx, |v, w, cx| {
            v.editor = Editor::new(base.clone());
            v.editor.active_layer = base.layers[0].id.clone();
            v.select_layer_ids(vec![v.editor.active_layer.clone()]);
            v.open_mask_transfer(w, cx);
            let target = target_index(v, "Empty destination");
            v.select_mask_transfer_target(target, cx);
            match case {
                "instance" => {
                    let doc = v.editor.document.clone();
                    v.editor = Editor::new(doc);
                }
                "revision" => {
                    v.editor.set_visibility(&base.layers[1].id, false);
                }
                "page" => v.create.epoch = v.create.epoch.wrapping_add(1),
                "source-mask" => v.editor.document.layers[0].mask = None,
                "target-mask" => {
                    v.editor.document.layers[1].mask = Some(image::RgbaImage::new(12, 12).into())
                }
                "target-lock" => v.editor.document.layers[1].locked = true,
                "source-lock" => v.editor.document.layers[0].locked = true,
                "active-layer" => v.editor.active_layer = base.layers[1].id.clone(),
                "group-target" => {
                    v.editor.document.layers[1].metadata["isGroup"] = serde_json::json!(true)
                }
                _ => unreachable!(),
            }
            let revision = v.editor.revision();
            let undo = v.editor.undo_depth();
            v.apply_mask_transfer(w, cx);
            assert_eq!(v.editor.revision(), revision, "{case}");
            assert_eq!(v.editor.undo_depth(), undo, "{case}");
            assert_eq!(v.dialog, Dialog::MaskTransfer, "{case}");
            assert!(
                !v.mask_transfer.draft.as_ref().unwrap().message.is_empty(),
                "{case}"
            );
            v.close_mask_transfer(w, cx);
        });
    }
}

#[gpui_kit::test]
fn locked_rows_groups_source_admission_and_same_mask_noop_are_safe(cx: &mut TestAppContext) {
    let (view, cx, _temp) = setup(cx);
    view.update_in(cx, |v, w, cx| v.open_mask_transfer(w, cx));
    choose(&view, cx, "Locked destination");
    cx.update(|_, cx| {
        let draft = view.read(cx).mask_transfer.draft.as_ref().unwrap();
        assert!(draft.target.is_none());
        assert!(!draft.targets.iter().any(|t| t.stamp.name == "Folder"));
        assert!(
            !draft
                .targets
                .iter()
                .any(|t| t.stamp.name == "Source artwork")
        );
    });
    choose(&view, cx, "Empty destination");
    click(cx, "mask-transfer-apply");
    view.update_in(cx, |v, w, cx| {
        let source = v.editor.document.layers[0].id.clone();
        v.editor.active_layer = source.clone();
        v.select_layer_ids(vec![source]);
        v.open_mask_transfer(w, cx);
    });
    choose(&view, cx, "Empty destination");
    click(cx, "mask-transfer-apply");
    click(cx, "mask-transfer-confirm-replace");
    view.update_in(cx, |v, w, cx| {
        assert_eq!(v.editor.undo_depth(), 1);
        assert_eq!(v.status, "Mask is unchanged");
        let source = v.editor.document.layers[0].id.clone();
        v.editor.active_layer = source.clone();
        v.editor.document.find_layer_mut(&source).unwrap().locked = true;
        v.open_mask_transfer(w, cx);
        assert_eq!(v.dialog, Dialog::None);
        assert!(v.status.contains("Unlock"));
        v.editor.document.find_layer_mut(&source).unwrap().locked = false;
        v.editor.document.find_layer_mut(&source).unwrap().metadata["isGroup"] =
            serde_json::json!(true);
        v.open_mask_transfer(w, cx);
        assert_eq!(v.dialog, Dialog::None);
        assert!(v.status.contains("bitmap mask"));
    });
}

#[gpui_kit::test]
fn replacement_must_be_presented_and_changing_mode_requires_new_review(cx: &mut TestAppContext) {
    let (view, cx, _temp) = setup(cx);
    view.update_in(cx, |v, w, cx| {
        v.open_mask_transfer(w, cx);
        let index = target_index(v, "Masked destination");
        v.select_mask_transfer_target(index, cx);
        v.apply_mask_transfer(w, cx);
        assert!(v.mask_transfer.draft.as_ref().unwrap().replacing);
        assert!(!v.mask_transfer.draft.as_ref().unwrap().review_visible);
        // Repeated events before rendering cannot skip the review.
        v.apply_mask_transfer(w, cx);
        assert_eq!(v.editor.undo_depth(), 0);
    });
    draw(cx);
    view.update_in(cx, |v, w, cx| {
        assert!(v.mask_transfer.draft.as_ref().unwrap().review_visible);
        v.set_mask_transfer_copy(false, cx);
        assert!(!v.mask_transfer.draft.as_ref().unwrap().replacing);
        assert!(!v.mask_transfer.draft.as_ref().unwrap().review_visible);
        v.apply_mask_transfer(w, cx);
        assert_eq!(v.editor.undo_depth(), 0);
    });
    draw(cx);
    click(cx, "mask-transfer-confirm-replace");
    cx.update(|_, cx| {
        let v = view.read(cx);
        assert_eq!(v.editor.undo_depth(), 1);
        assert!(v.editor.document.layers[0].mask.is_none());
    });
}

#[gpui_kit::test]
fn duplicate_layer_names_show_folder_paths_and_transfer_to_exact_chosen_layer(
    cx: &mut TestAppContext,
) {
    let (view, cx, _temp) = setup(cx);
    let (source, first, chosen, same_folder, same_root) = view.update_in(cx, |v, w, cx| {
        let mut source = v.editor.document.layers[0].clone();
        source.name = "Portrait".into();
        let first = Layer::paint("Portrait", 12, 12);
        let chosen = Layer::paint("Portrait", 12, 12);
        let same_folder = Layer::paint("Portrait", 12, 12);
        let same_root = Layer::paint("Portrait", 12, 12);
        let ids = (
            source.id.clone(),
            first.id.clone(),
            chosen.id.clone(),
            same_folder.id.clone(),
            same_root.id.clone(),
        );
        let group = |name: &str, children: Vec<Layer>| {
            let mut layer = Layer::paint(name, 1, 1);
            layer.image = None;
            layer.metadata["isGroup"] = serde_json::json!(true);
            layer.children = children;
            layer
        };
        let mut doc = Document::new(48, 32);
        doc.layers = vec![
            source,
            group("Campaign A", vec![first]),
            group("Campaign B", vec![chosen, same_folder]),
            same_root,
        ];
        v.editor = Editor::new(doc);
        v.editor.active_layer = ids.0.clone();
        v.select_layer_ids(vec![ids.0.clone()]);
        v.open_mask_transfer(w, cx);
        let draft = v.mask_transfer.draft.as_ref().unwrap();
        assert!(draft.source.label.starts_with("Portrait · "));
        let first = draft.targets.iter().find(|t| t.stamp.id == ids.1).unwrap();
        assert_eq!(first.stamp.label, "Campaign A / Portrait");
        let chosen = draft.targets.iter().find(|t| t.stamp.id == ids.2).unwrap();
        let duplicate = draft.targets.iter().find(|t| t.stamp.id == ids.3).unwrap();
        assert!(chosen.stamp.label.starts_with("Campaign B / Portrait · "));
        assert!(
            duplicate
                .stamp
                .label
                .starts_with("Campaign B / Portrait · ")
        );
        assert_ne!(chosen.stamp.label, duplicate.stamp.label);
        ids
    });
    let index = cx.update(|_, cx| {
        view.read(cx)
            .mask_transfer
            .draft
            .as_ref()
            .unwrap()
            .targets
            .iter()
            .position(|t| t.stamp.id == chosen)
            .unwrap()
    });
    let selector: &'static str =
        Box::leak(format!("mask-transfer-target-{index}").into_boxed_str());
    click(cx, selector);
    click(cx, "mask-transfer-apply");
    cx.update(|_, cx| {
        let v = view.read(cx);
        assert_eq!(v.dialog, Dialog::None);
        assert_eq!(v.editor.undo_depth(), 1);
        assert_eq!(
            v.editor.document.find_layer(&chosen).unwrap().mask,
            v.editor.document.find_layer(&source).unwrap().mask
        );
        for id in [&first, &same_folder, &same_root] {
            assert!(v.editor.document.find_layer(id).unwrap().mask.is_none());
        }
        assert!(v.status.contains("Campaign B / Portrait · "));
    });
}
