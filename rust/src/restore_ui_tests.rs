use super::*;
use gpui_kit::{TestAppContext, VisualTestContext};
use image::{Rgba, RgbaImage};

fn setup(cx: &mut TestAppContext) -> (Entity<EditorView>, &mut VisualTestContext) {
    cx.update(|cx| {
        crate::init_test_theme(cx);
        install_shortcuts(&Shortcuts::default(), &Shortcuts::default(), cx);
    });
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = EditorView::new(None, window, cx);
        view.dialog = Dialog::None;
        let mut document = Document::new(24, 20);
        document.layers[0].image =
            Some(RgbaImage::from_pixel(24, 20, Rgba([41, 85, 127, 255])).into());
        let mut second = document.layers[0].clone();
        second.id = "SECOND-RESTORATION-TARGET".into();
        document.layers.push(second);
        view.editor = Editor::new(document);
        for field in [&view.create.restore.denoise, &view.create.restore.sharpen] {
            field.update(cx, |field, cx| field.set_value("0", window, cx));
        }
        view.refresh(cx);
        view.focus.focus(window, cx);
        view
    });
    (view, cx)
}

fn ready(view: &Entity<EditorView>, cx: &mut VisualTestContext) {
    view.update(cx, |view, cx| view.start_restoration(cx).unwrap());
    cx.run_until_parked();
    view.update(cx, |view, _| {
        assert!(view.create.restore.pending.is_none());
        assert!(view.create.restore.draft.is_some(), "{}", view.status);
        assert_eq!(view.editor.undo_depth(), 0);
    });
}

#[gpui_kit::test]
fn cancel_keeps_admission_and_resident_accounting_until_worker_drains(cx: &mut TestAppContext) {
    let (view, cx) = setup(cx);
    let before = view.update(cx, |view, _| raster::composite(&view.editor.document));
    view.update(cx, |view, cx| {
        view.start_restoration(cx).unwrap();
        let token = view.create.restore.pending.as_ref().unwrap().clone();
        for _ in 0..4 {
            view.create.restore.release(cx);
            assert!(token.load(Ordering::Relaxed));
            assert!(Arc::ptr_eq(
                view.create.restore.pending.as_ref().unwrap(),
                &token
            ));
            assert!(view.create.restore.resident_context_bytes().is_err());
            assert!(
                view.start_restoration(cx).is_err(),
                "cancel must not admit another worker"
            );
        }
        assert_eq!(view.editor.undo_depth(), 0);
    });
    cx.run_until_parked();
    view.update(cx, |view, _| {
        assert!(view.create.restore.pending.is_none());
        assert!(view.create.restore.draft.is_none());
        assert_eq!(view.create.restore.resident_context_bytes().unwrap(), 0);
        assert_eq!(raster::composite(&view.editor.document), before);
        assert_eq!(view.editor.undo_depth(), 0);
    });
    ready(&view, cx);
}

#[gpui_kit::test]
fn same_revision_editor_replacement_rejects_callback_and_ready_keep(cx: &mut TestAppContext) {
    let (view, cx) = setup(cx);
    view.update(cx, |view, cx| {
        view.start_restoration(cx).unwrap();
        let revision = view.editor.revision();
        view.editor = Editor::new(view.editor.document.clone());
        assert_eq!(view.editor.revision(), revision);
        view.status = "Replacement owns status".into();
    });
    cx.run_until_parked();
    view.update(cx, |view, _| {
        assert!(view.create.restore.pending.is_none());
        assert!(view.create.restore.draft.is_none());
        assert_eq!(view.status, "Replacement owns status");
    });
    ready(&view, cx);
    view.update(cx, |view, cx| {
        view.editor = Editor::new(view.editor.document.clone());
        assert!(view.keep_restoration(cx).is_err());
        assert_eq!(view.editor.undo_depth(), 0);
        assert_eq!(view.editor.document.layers.len(), 2);
    });
}

#[gpui_kit::test]
fn active_target_and_source_edits_reject_restoration_keep(cx: &mut TestAppContext) {
    let (view, cx) = setup(cx);
    ready(&view, cx);
    view.update(cx, |view, cx| {
        let other = view
            .editor
            .document
            .layers
            .iter()
            .find(|l| l.id != view.editor.active_layer)
            .unwrap()
            .id
            .clone();
        assert!(view.editor.select_layer(&other));
        assert!(view.keep_restoration(cx).is_err());
        assert_eq!(view.editor.undo_depth(), 0);
    });
    ready(&view, cx);
    view.update(cx, |view, cx| {
        let mut document = view.editor.document.clone();
        document.name = "Edited after preview".into();
        view.editor.replace_document_transaction(document).unwrap();
        assert!(view.keep_restoration(cx).is_err());
        assert_eq!(view.editor.document.name, "Edited after preview");
        assert_eq!(view.editor.undo_depth(), 1);
    });
}

#[gpui_kit::test]
fn changed_settings_require_refresh_and_keep_is_one_undo(cx: &mut TestAppContext) {
    let (view, cx) = setup(cx);
    ready(&view, cx);
    view.update(cx, |view, cx| {
        view.create.restore.scale = 2;
        assert!(view.keep_restoration(cx).is_err());
        assert_eq!(view.editor.undo_depth(), 0);
        view.create.restore.scale = 1;
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.create
                .restore
                .denoise
                .update(cx, |input, cx| input.set_value("0.5", window, cx));
            assert!(view.keep_restoration(cx).is_err());
            view.create
                .restore
                .denoise
                .update(cx, |input, cx| input.set_value("0", window, cx));
            let before = raster::composite(&view.editor.document);
            view.keep_restoration(cx).unwrap();
            assert_eq!(view.editor.undo_depth(), 1);
            assert_eq!(view.editor.document.layers.len(), 3);
            assert!(view.create.restore.draft.is_none());
            assert!(view.editor.undo());
            assert_eq!(view.editor.document.layers.len(), 2);
            assert_eq!(raster::composite(&view.editor.document), before);
            assert!(view.editor.redo());
            assert_eq!(view.editor.document.layers.len(), 3);
        })
    });
}

#[gpui_kit::test]
fn draining_completion_does_not_steal_new_dialog_busy_status_or_focus(cx: &mut TestAppContext) {
    let (view, cx) = setup(cx);
    let focus = cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.start_restoration(cx).unwrap();
            view.dialog = Dialog::Unsaved;
            view.dialog_generation += 1;
            view.busy = true;
            view.status = "New dialog owns status".into();
            let focus = view.modal_focus.clone();
            focus.focus(window, cx);
            focus
        })
    });
    cx.run_until_parked();
    view.update_in(cx, |view, window, _| {
        assert!(view.create.restore.pending.is_none());
        assert!(view.create.restore.draft.is_none());
        assert_eq!(view.dialog, Dialog::Unsaved);
        assert!(view.busy);
        assert_eq!(view.status, "New dialog owns status");
        assert!(focus.is_focused(window));
        assert_eq!(view.editor.undo_depth(), 0);
    });
}
