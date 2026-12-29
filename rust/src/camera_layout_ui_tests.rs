use super::*;
use gpui_kit::{Focusable, Modifiers, TestAppContext, VisualTestContext};

fn setup(
    cx: &mut TestAppContext,
) -> (
    Entity<EditorView>,
    &mut VisualTestContext,
    tempfile::TempDir,
) {
    cx.update(crate::init_test_theme);
    let recovery = tempfile::tempdir().unwrap();
    let recovery_directory = recovery.path().to_owned();
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = EditorView::new(None, window, cx);
        view.dialog = Dialog::None;
        view.recovery = Recovery::at(recovery_directory);
        let mut document = Document::new(1600, 1000);
        document.layers[0].image =
            Some(image::RgbaImage::from_pixel(1600, 1000, image::Rgba([80, 120, 160, 255])).into());
        view.editor = Editor::new(document);
        view.refresh(cx);
        view
    });
    cx.simulate_resize(size(px(1200.), px(900.)));
    draw(cx);
    (view, cx, recovery)
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

fn settle(cx: &mut VisualTestContext) {
    draw(cx);
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    draw(cx);
}

fn assert_fitted(view: &Entity<EditorView>, cx: &mut VisualTestContext) {
    cx.update(|_, cx| {
        let v = view.read(cx);
        let bounds = v.viewport.get();
        let expected = ((f32::from(bounds.size.width) - 48.) / v.editor.document.width as f32)
            .min((f32::from(bounds.size.height) - 48.) / v.editor.document.height as f32)
            .clamp(0.02, 16.);
        assert!(
            (v.zoom - expected).abs() < 0.0001,
            "photo must use the available canvas"
        );
        assert!(v.zoom * v.editor.document.width as f32 <= f32::from(bounds.size.width) - 47.);
        assert!(v.zoom * v.editor.document.height as f32 <= f32::from(bounds.size.height) - 47.);
        assert_eq!(v.pan, (0., 0.));
    });
}

#[gpui_kit::test]
fn fitted_photo_refits_for_camera_panel_and_numeric_escape_restores_focus(cx: &mut TestAppContext) {
    let (view, cx, _recovery) = setup(cx);
    view.update_in(cx, |v, window, cx| {
        v.fit_canvas_view(cx);
        v.open_camera_raw(window, cx);
    });
    settle(cx);
    assert_fitted(&view, cx);
    assert!(
        cx.debug_bounds("camera-canvas").is_none(),
        "sample reference is opt-in"
    );
    view.update_in(cx, |v, window, cx| {
        v.detail_inputs[0]
            .read(cx)
            .focus_handle(cx)
            .focus(window, cx);
        assert!(v.modal_focus.contains_focused(window, cx));
    });
    cx.simulate_keystrokes("escape");
    view.update_in(cx, |v, window, _| {
        assert_eq!(v.dialog, Dialog::None);
        assert!(v.focus.is_focused(window));
        assert_eq!(v.editor.undo_depth(), 0);
    });
}

#[gpui_kit::test]
fn detail_zoom_is_preserved_until_fit_photo_control_is_clicked(cx: &mut TestAppContext) {
    let (view, cx, _recovery) = setup(cx);
    view.update_in(cx, |v, window, cx| {
        v.zoom = 1.;
        v.pan = (30., -20.);
        v.open_camera_raw(window, cx);
    });
    settle(cx);
    cx.update(|_, cx| {
        assert_eq!(view.read(cx).zoom, 1.);
        assert_eq!(view.read(cx).pan, (30., -20.));
    });
    let fit = cx.debug_bounds("camera-fit").unwrap();
    cx.simulate_click(fit.center(), Modifiers::default());
    settle(cx);
    assert_fitted(&view, cx);
    cx.update(|window, cx| {
        let v = view.read(cx);
        assert!(v.modal_focus.contains_focused(window, cx));
        assert_eq!(v.editor.undo_depth(), 0);
    });
}

#[gpui_kit::test]
fn sampler_is_explicit_stable_during_processing_and_can_be_hidden(cx: &mut TestAppContext) {
    let (view, cx, _recovery) = setup(cx);
    view.update_in(cx, |v, window, cx| v.open_camera_raw(window, cx));
    settle(cx);
    assert!(cx.debug_bounds("camera-canvas").is_none());
    let pick = cx.debug_bounds("camera-gesture-0").unwrap();
    cx.simulate_click(pick.center(), Modifiers::default());
    settle(cx);
    let reference = cx
        .debug_bounds("camera-canvas")
        .expect("tool prepares a sampling reference");
    let footer = cx.debug_bounds("dialog-footer").unwrap();
    view.update_in(cx, |v, _, cx| {
        v.busy = true;
        cx.notify();
    });
    draw(cx);
    assert_eq!(cx.debug_bounds("camera-canvas").unwrap(), reference);
    assert_eq!(cx.debug_bounds("dialog-footer").unwrap(), footer);
    view.update_in(cx, |v, _, cx| {
        v.busy = false;
        cx.notify();
    });
    draw(cx);
    let hide = cx.debug_bounds("camera-hide-reference").unwrap();
    cx.simulate_click(hide.center(), Modifiers::default());
    settle(cx);
    assert!(cx.debug_bounds("camera-canvas").is_none());
    cx.update(|_, cx| assert_eq!(view.read(cx).editor.undo_depth(), 0));
}

#[gpui_kit::test]
fn initial_fit_waits_for_layout_and_does_not_override_a_new_view_choice(cx: &mut TestAppContext) {
    let (view, cx, _recovery) = setup(cx);
    view.update_in(cx, |v, window, cx| {
        v.viewport.set(Bounds::default());
        v.queue_initial_view(true, window, cx);
    });
    // Native frame callbacks can precede the first canvas prepaint.
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.update(|_, cx| assert_ne!(view.read(cx).zoom, 0.02));
    settle(cx);
    assert_fitted(&view, cx);
    view.update_in(cx, |v, window, cx| {
        v.queue_initial_view(true, window, cx);
        v.zoom = 1.;
        v.pan = (12., 8.);
    });
    settle(cx);
    cx.update(|_, cx| {
        assert_eq!(view.read(cx).zoom, 1.);
        assert_eq!(view.read(cx).pan, (12., 8.));
    });
}

#[gpui_kit::test]
fn opened_file_is_fitted_and_keyboard_ready_after_splash_path_handoff(cx: &mut TestAppContext) {
    cx.update(|cx| {
        crate::init_test_theme(cx);
        install_shortcuts(&Shortcuts::default(), &Shortcuts::default(), cx);
    });
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("Large-photo.png");
    image::RgbaImage::from_pixel(1600, 1000, image::Rgba([80, 120, 160, 255]))
        .save(&path)
        .unwrap();
    let (startup, cx) = cx.add_window_view(|window, cx| {
        crate::startup::StartupView::new(Some(path), None, window, cx)
    });
    cx.simulate_resize(size(px(1200.), px(900.)));
    settle(cx);
    settle(cx);
    cx.executor()
        .advance_clock(crate::startup::MAX_TRANSITION + std::time::Duration::from_millis(1));
    cx.run_until_parked();
    settle(cx);
    let editor = cx.update(|_, cx| startup.read(cx).editor_for_test().unwrap());
    assert_fitted(&editor, cx);
    cx.update(|window, cx| {
        let v = editor.read(cx);
        assert_eq!(
            (v.editor.document.width, v.editor.document.height),
            (1600, 1000)
        );
        assert!(v.focus.is_focused(window));
    });
    // The first editor action is a shortcut, with no canvas click/refocus.
    cx.simulate_keystrokes("ctrl-shift-a");
    cx.update(|_, cx| assert_eq!(editor.read(cx).dialog, Dialog::CameraRaw));
}
