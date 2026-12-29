//! Deterministic regression coverage for the compact Studio workspace.
//!
//! This module is included from `ui.rs` after the Studio layout is assembled.
//! It deliberately exercises the rendered controls through GPUI's test input
//! path, rather than calling `EditorView` methods directly.

use super::*;
use gpui_kit::{Modifiers, TestAppContext, VisualTestContext};

fn studio_document() -> Document {
    let mut document = Document::new(64, 48);
    document.layers[0].image =
        Some(image::RgbaImage::from_pixel(64, 48, image::Rgba([42, 96, 180, 255])).into());
    document
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} must be visible"));
    cx.simulate_click(bounds.center(), Modifiers::default());
    draw(cx);
}

fn assert_in_window(selector: &'static str, cx: &mut VisualTestContext) {
    let bounds = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} must be visible"));
    let left = f32::from(bounds.origin.x);
    let top = f32::from(bounds.origin.y);
    let right = left + f32::from(bounds.size.width);
    let bottom = top + f32::from(bounds.size.height);
    assert!(
        left >= 0. && top >= 0.,
        "{selector} starts outside the window: {bounds:?}"
    );
    assert!(
        right <= 800. && bottom <= 600.,
        "{selector} exceeds 800x600: {bounds:?}"
    );
    assert!(
        bounds.size.width > px(0.) && bounds.size.height > px(0.),
        "{selector} is empty"
    );
}

fn tool_catalog() -> [Tool; 23] {
    [
        Tool::Brush,
        Tool::Pencil,
        Tool::Eraser,
        Tool::Fill,
        Tool::Gradient,
        Tool::Rectangle,
        Tool::Ellipse,
        Tool::Move,
        Tool::Picker,
        Tool::Clone,
        Tool::Heal,
        Tool::SpotHeal,
        Tool::Wand,
        Tool::Object,
        Tool::ShapeRect,
        Tool::ShapeEllipse,
        Tool::Line,
        Tool::Lasso,
        Tool::Hand,
        Tool::BlurBrush,
        Tool::Smudge,
        Tool::Liquify,
        Tool::Text,
    ]
}

#[gpui_kit::test]
fn studio_minimum_window_keeps_every_workspace_component_usable(cx: &mut TestAppContext) {
    cx.update(crate::init_test_theme);
    let recovery = tempfile::tempdir().unwrap();
    let recovery_dir = recovery.path().to_owned();
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = EditorView::new(None, window, cx);
        view.recovery = Recovery::at(recovery_dir);
        view.dialog = Dialog::None;
        view.editor = Editor::new(studio_document());
        view.refresh(cx);
        view
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    draw(cx);

    for selector in [
        "studio-header",
        "studio-context",
        "tools",
        "artwork",
        "inspector",
        "studio-footer",
        "inspector-toggle",
        "open-recent",
        "inspector-tab-layers",
        "inspector-tab-develop",
        "inspector-tab-selection",
        "inspector-tab-canvas",
        "tool-settings",
        "color-picker-trigger",
        "export",
        "save",
        "zoom-in",
    ] {
        assert_in_window(selector, cx);
    }
    let inspector = cx.debug_bounds("inspector").unwrap();
    let heading = cx.debug_bounds("inspector-heading-Layers").unwrap();
    assert!(
        heading.size.height <= px(64.),
        "the heading must leave room for editing controls at minimum size: {heading:?}"
    );
    assert_eq!(
        inspector.size.width,
        px(320.),
        "compact inspector must use the minimum-window width"
    );
    let tab_widths = [
        "inspector-tab-layers",
        "inspector-tab-develop",
        "inspector-tab-selection",
        "inspector-tab-canvas",
    ]
    .map(|selector| cx.debug_bounds(selector).unwrap().size.width);
    for width in tab_widths.iter().skip(1) {
        assert!(
            (f32::from(*width) - f32::from(tab_widths[0])).abs() <= 1.,
            "inspector tabs must share the available width: {tab_widths:?}"
        );
    }
    let canvas = cx.debug_bounds("artwork").unwrap();
    assert!(
        canvas.size.width > px(350.),
        "minimum workspace leaves too little canvas width: {canvas:?}"
    );
    cx.update(|_, cx| assert!(view.read(cx).inspector_visible));
}

#[gpui_kit::test]
fn studio_tool_dock_selects_all_tools_at_minimum_size(cx: &mut TestAppContext) {
    cx.update(crate::init_test_theme);
    let recovery = tempfile::tempdir().unwrap();
    let recovery_dir = recovery.path().to_owned();
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = EditorView::new(None, window, cx);
        view.recovery = Recovery::at(recovery_dir);
        view.dialog = Dialog::None;
        view.editor = Editor::new(studio_document());
        view.refresh(cx);
        view
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    draw(cx);

    for tool in tool_catalog() {
        assert_in_window(tool.studio_id(), cx);
        click(cx, tool.studio_id());
        assert_in_window("tool-settings", cx);
        assert_in_window("color-picker-trigger", cx);
        cx.update(|_, cx| assert_eq!(view.read(cx).tool, tool, "{} did not select", tool.name()));
    }
}

#[gpui_kit::test]
fn studio_inspector_tabs_keep_representative_actions_reachable(cx: &mut TestAppContext) {
    cx.update(crate::init_test_theme);
    let recovery = tempfile::tempdir().unwrap();
    let recovery_dir = recovery.path().to_owned();
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = EditorView::new(None, window, cx);
        view.recovery = Recovery::at(recovery_dir);
        view.dialog = Dialog::None;
        view.editor = Editor::new(studio_document());
        view.refresh(cx);
        view
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    draw(cx);

    click(cx, "inspector-tab-layers");
    cx.update(|window, cx| assert!(view.read(cx).focus.is_focused(window)));
    cx.update(|_, cx| assert_eq!(view.read(cx).inspector_tab, studio_ui::InspectorTab::Layers));
    assert_in_window("add", cx);

    click(cx, "inspector-tab-develop");
    cx.update(|window, cx| assert!(view.read(cx).focus.is_focused(window)));
    cx.update(|_, cx| {
        assert_eq!(
            view.read(cx).inspector_tab,
            studio_ui::InspectorTab::Develop
        )
    });
    assert_in_window("camera-raw", cx);
    click(cx, "camera-raw");
    cx.update(|_, cx| assert_eq!(view.read(cx).dialog, Dialog::CameraRaw));
    cx.simulate_keystrokes("escape");
    cx.update(|_, cx| assert_eq!(view.read(cx).dialog, Dialog::None));
    draw(cx);

    assert_in_window("studio-looks", cx);
    click(cx, "studio-looks");
    cx.update(|_, cx| assert_eq!(view.read(cx).dialog, Dialog::Pro));
    assert!(cx.debug_bounds("look-tile-0").is_some());
    cx.simulate_keystrokes("escape");
    cx.update(|_, cx| assert_eq!(view.read(cx).dialog, Dialog::None));
    draw(cx);

    click(cx, "inspector-tab-selection");
    cx.update(|window, cx| assert!(view.read(cx).focus.is_focused(window)));
    cx.update(|_, cx| {
        assert_eq!(
            view.read(cx).inspector_tab,
            studio_ui::InspectorTab::Selection
        )
    });
    assert_in_window("select-subject", cx);
    click(cx, "select-all");
    assert_in_window("feather-selection", cx);
    click(cx, "feather-selection");
    cx.update(|_, cx| assert_eq!(view.read(cx).dialog, Dialog::Selection));
    cx.simulate_keystrokes("escape");
    cx.update(|_, cx| {
        assert!(!view.read(cx).busy);
        assert_eq!(view.read(cx).dialog, Dialog::None);
    });
    draw(cx);

    click(cx, "inspector-tab-canvas");
    cx.update(|window, cx| assert!(view.read(cx).focus.is_focused(window)));
    cx.update(|_, cx| assert_eq!(view.read(cx).inspector_tab, studio_ui::InspectorTab::Canvas));
    assert_in_window("resize", cx);
    click(cx, "resize");
    cx.update(|_, cx| assert_eq!(view.read(cx).dialog, Dialog::Resize));
    cx.simulate_keystrokes("escape");
    cx.update(|_, cx| assert_eq!(view.read(cx).dialog, Dialog::None));
}

#[gpui_kit::test]
fn studio_inspector_actions_follow_document_applicability_and_toggle_state(
    cx: &mut TestAppContext,
) {
    cx.update(crate::init_test_theme);
    let recovery = tempfile::tempdir().unwrap();
    let recovery_dir = recovery.path().to_owned();
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = EditorView::new(None, window, cx);
        view.recovery = Recovery::at(recovery_dir);
        view.dialog = Dialog::None;
        view.editor = Editor::new(studio_document());
        view.refresh(cx);
        view
    });

    cx.update(|_, cx| {
        let view = view.read(cx);
        assert!(!view.studio_action_disabled("camera-raw"));
        assert!(view.studio_action_disabled("edit-adjustment"));
        assert!(view.studio_action_disabled("commit-selection"));
        assert!(view.studio_action_disabled("mask-enable"));
        assert!(view.studio_action_disabled("clipping"));
        assert_eq!(view.studio_action_selected("clipping"), Some(false));
        assert_eq!(view.studio_action_selected("mask-enable"), None);
    });

    view.update(cx, |view, _| {
        let id = view.editor.active_layer.clone();
        assert!(view.editor.add_mask(&id, true));
        let layer = view.editor.document.find_layer_mut(&id).unwrap();
        layer.metadata["maskEnabled"] = serde_json::json!(false);
        layer.metadata["maskLinked"] = serde_json::json!(false);
    });
    cx.update(|_, cx| {
        let view = view.read(cx);
        assert!(!view.studio_action_disabled("mask-enable"));
        assert!(!view.studio_action_disabled("mask-link"));
        assert_eq!(view.studio_action_selected("mask-enable"), Some(false));
        assert_eq!(view.studio_action_selected("mask-link"), Some(false));
    });

    view.update(cx, |view, _| {
        let id = view.editor.active_layer.clone();
        let layer = view.editor.document.find_layer_mut(&id).unwrap();
        layer.metadata["maskEnabled"] = serde_json::json!(true);
        layer.metadata["maskLinked"] = serde_json::json!(true);
        layer.metadata["maskSourceID"] = serde_json::json!("source-layer");
    });
    cx.update(|_, cx| {
        let view = view.read(cx);
        assert_eq!(view.studio_action_selected("mask-enable"), Some(true));
        assert_eq!(view.studio_action_selected("mask-link"), Some(true));
        assert_eq!(view.studio_action_selected("clipping"), Some(true));
        assert!(!view.studio_action_disabled("clipping"));
    });

    view.update(cx, |view, _| {
        let id = view.editor.active_layer.clone();
        view.editor
            .document
            .find_layer_mut(&id)
            .unwrap()
            .metadata
            .as_object_mut()
            .unwrap()
            .remove("maskSourceID");
        view.editor.select_rectangle(0., 0., 8., 8.);
        assert!(view.editor.begin_floating_selection().unwrap().is_some());
    });
    cx.update(|_, cx| {
        let view = view.read(cx);
        assert!(!view.studio_action_disabled("commit-selection"));
        assert!(!view.studio_action_disabled("cancel-selection"));
    });

    view.update(cx, |view, _| view.busy = true);
    cx.update(|_, cx| {
        let view = view.read(cx);
        assert!(view.studio_action_disabled("camera-raw"));
        assert!(view.studio_action_disabled("resize"));
    });
}

#[gpui_kit::test]
fn studio_themes_preserve_geometry_pixels_and_inspector_toggle_expands_canvas(
    cx: &mut TestAppContext,
) {
    cx.update(crate::init_test_theme);
    let recovery = tempfile::tempdir().unwrap();
    let recovery_dir = recovery.path().to_owned();
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = EditorView::new(None, window, cx);
        view.recovery = Recovery::at(recovery_dir);
        view.dialog = Dialog::None;
        view.editor = Editor::new(studio_document());
        view.refresh(cx);
        view
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    draw(cx);
    let before = cx.debug_bounds("artwork").unwrap();
    let pixels = cx.update(|_, cx| view.read(cx).pixels.clone());

    for theme in [
        gpui_omarchy::Theme::flexoki_light(),
        gpui_omarchy::Theme::tokyo_night(),
    ] {
        cx.update(|window, cx| {
            theme.apply(cx);
            window.draw(cx).clear(cx);
        });
        let after = cx.debug_bounds("artwork").unwrap();
        assert_eq!(before.origin, after.origin, "theme moved the canvas");
        assert_eq!(before.size, after.size, "theme changed workspace geometry");
        assert_eq!(cx.update(|_, cx| view.read(cx).pixels.clone()), pixels);
        assert_in_window("studio-header", cx);
        assert_in_window("studio-context", cx);
        assert_in_window("studio-footer", cx);
    }

    let before_toggle = cx.debug_bounds("artwork").unwrap();
    click(cx, "inspector-toggle");
    cx.update(|_, cx| assert!(!view.read(cx).inspector_visible));
    assert!(
        cx.debug_bounds("inspector").is_none(),
        "hidden inspector still occupies bounds"
    );
    let expanded = cx.debug_bounds("artwork").unwrap();
    assert!(expanded.size.width > before_toggle.size.width);
    click(cx, "inspector-toggle");
    cx.update(|_, cx| assert!(view.read(cx).inspector_visible));
    assert!(cx.debug_bounds("inspector").is_some());
}

#[gpui_kit::test]
fn studio_navigation_preserves_canvas_and_focus_at_header_breakpoints(cx: &mut TestAppContext) {
    cx.update(crate::init_test_theme);
    let recovery = tempfile::tempdir().unwrap();
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut v = EditorView::new(None, window, cx);
        v.recovery = Recovery::at(recovery.path().to_owned());
        v.dialog = Dialog::None;
        v.editor.document.name = "Sunset Lake\n".into();
        assert_eq!(v.document_title(), "Sunset Lake");
        v.path = Some(PathBuf::from(format!("{}.omuse", "long-title-".repeat(12))));
        v
    });
    for width in [800., 959., 960., 1079., 1080., 1239., 1240., 1440.] {
        cx.simulate_resize(size(px(width), px(800.)));
        draw(cx);
        let mut right = px(0.);
        for id in [
            "workspace-editor",
            "workspace-vector",
            "workspace-create",
            "workspace-assistant",
            "new",
            "open",
            "open-recent",
            "import",
            "studio-document-status",
            "command-search",
            "undo",
            "redo",
            "save",
            "save-as",
            "export",
            "inspector-toggle",
        ] {
            let bounds = cx
                .debug_bounds(id)
                .unwrap_or_else(|| panic!("missing {id}"));
            assert!(
                bounds.left() >= right && bounds.right() <= px(width),
                "{width} {id} after {right:?} at {bounds:?}"
            );
            right = bounds.right();
        }
    }
    click(cx, "workspace-create");
    assert!(cx.debug_bounds("create-inspector").is_some());
    click(cx, "inspector-toggle");
    click(cx, "workspace-editor");
    assert!(cx.debug_bounds("inspector").is_some());
    cx.update(|window, cx| {
        let v = view.read(cx);
        assert!(v.focus.is_focused(window));
        assert_eq!(v.inspector_tab, studio_ui::InspectorTab::Layers);
        assert_eq!(v.editor.undo_depth(), 0);
    });
}

#[gpui_kit::test]
fn studio_artwork_swatch_sets_foreground_without_editing_the_source(cx: &mut TestAppContext) {
    cx.update(crate::init_test_theme);
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut v = EditorView::new(None, window, cx);
        v.dialog = Dialog::None;
        let mut doc = studio_document();
        doc.layers[0].image = Some(
            image::RgbaImage::from_fn(64, 48, |x, _| {
                if x < 32 {
                    image::Rgba([34, 12, 78, 255])
                } else {
                    image::Rgba([225, 178, 20, 255])
                }
            })
            .into(),
        );
        v.editor = Editor::new(doc);
        v.refresh(cx);
        v
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    draw(cx);
    let original = cx.update(|_, cx| view.read(cx).pixels.clone());
    for (id, expected) in [
        ("sample-colour-0", [34, 12, 78, 255]),
        ("sample-colour-1", [225, 178, 20, 255]),
    ] {
        assert_in_window(id, cx);
        click(cx, id);
        cx.update(|window, cx| {
            let v = view.read(cx);
            assert_eq!(v.editor.brush.color, expected);
            assert_eq!(v.editor.undo_depth(), 0);
            assert_eq!(v.pixels, original);
            assert!(v.focus.is_focused(window));
        });
    }
    click(cx, "palette-sugata");
    click(cx, "sample-colour-4");
    cx.update(|_, cx| {
        let v = view.read(cx);
        assert_eq!(
            v.editor.brush.color,
            omuse::create::sugata_brand_kit().colors["pink"]
        );
        assert_eq!(v.editor.undo_depth(), 0);
        assert_eq!(v.pixels, original);
    });
    click(cx, "palette-artwork");
    assert!(cx.debug_bounds("sample-colour-4").is_none());
}

#[gpui_kit::test]
fn new_canvas_formats_only_edit_dimensions_until_confirmed(cx: &mut TestAppContext) {
    cx.update(crate::init_test_theme);
    let recovery = tempfile::tempdir().unwrap();
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut v = EditorView::new(None, window, cx);
        v.recovery = Recovery::at(recovery.path().to_owned());
        v.dialog = Dialog::None;
        v
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    draw(cx);
    let original = cx.update(|_, cx| view.read(cx).editor.instance_id());
    click(cx, "new");
    for (id, w, h) in [
        ("format-square", "1080", "1080"),
        ("format-portrait", "1080", "1350"),
        ("format-wide", "1920", "1080"),
        ("format-story", "1080", "1920"),
    ] {
        assert_in_window(id, cx);
        click(cx, id);
        cx.update(|_, cx| {
            let v = view.read(cx);
            assert_eq!(v.editor.instance_id(), original);
            assert_eq!(v.width_input.read(cx).value().as_ref(), w);
            assert_eq!(v.height_input.read(cx).value().as_ref(), h);
        });
    }
    cx.update(|window, cx| {
        view.update(cx, |v, cx| {
            v.width_input
                .update(cx, |s, cx| s.set_value("8193", window, cx));
            assert!(v.valid_dimensions(cx).is_none());
        });
    });
    draw(cx);
    click(cx, "confirm-dialog");
    cx.update(|_, cx| {
        let v = view.read(cx);
        assert_eq!(v.dialog, Dialog::New);
        assert_eq!(v.editor.instance_id(), original);
    });
    click(cx, "cancel-dialog");
    cx.update(|_, cx| assert_eq!(view.read(cx).editor.instance_id(), original));
    click(cx, "new");
    click(cx, "format-story");
    click(cx, "confirm-dialog");
    cx.update(|_, cx| {
        let v = view.read(cx);
        assert_eq!(
            (v.editor.document.width, v.editor.document.height),
            (1080, 1920)
        );
        assert!(v.zoom * 1920. <= f32::from(v.viewport.get().size.height));
        assert_eq!(v.dialog, Dialog::None);
    });
}

#[gpui_kit::test]
fn studio_gallery_filters_are_reversible_and_do_not_add_pages(cx: &mut TestAppContext) {
    cx.update(crate::init_test_theme);
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut v = EditorView::new(None, window, cx);
        v.dialog = Dialog::None;
        // Pin a loaded thumbnail so this layout test doesn't spawn the catalogue worker.
        v.create.template_previews.images.insert(
            "video-title".into(),
            render_image(&image::RgbaImage::new(16, 9)),
        );
        v
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    draw(cx);
    click(cx, "workspace-create");
    click(cx, "create-templates");
    assert_in_window("design-wide", cx);
    click(cx, "design-wide");
    assert_in_window("create-template-video-title", cx);
    assert_in_window("create-template-article-card", cx);
    assert!(cx.debug_bounds("create-template-editorial-quote").is_none());
    click(cx, "design-square");
    assert!(cx.debug_bounds("create-template-video-title").is_none());
    assert_in_window("create-template-editorial-quote", cx);
    click(cx, "design-all");
    assert_in_window("create-template-customer-voice", cx);
    cx.update(|_, cx| {
        let v = view.read(cx);
        assert!(v.create.session.is_none());
        assert_eq!(v.editor.undo_depth(), 0);
    });
}

#[gpui_kit::test]
fn studio_template_click_restores_page_shortcuts(cx: &mut TestAppContext) {
    cx.update(crate::init_test_theme);
    cx.update(bind_keys);
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut v = EditorView::new(None, window, cx);
        v.dialog = Dialog::None;
        v.create.template_previews.images.insert(
            "editorial-quote".into(),
            render_image(&image::RgbaImage::new(16, 16)),
        );
        v
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    draw(cx);
    click(cx, "workspace-create");
    click(cx, "create-templates");
    click(cx, "create-template-editorial-quote");
    let active = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            let v = view.read(cx);
            assert!(v.focus.is_focused(window));
            let project = &v.create.session.as_ref().unwrap().project;
            assert_eq!(project.page_ids().len(), 2);
            project.active_page_id().to_string()
        })
    };
    let added = active(cx);
    cx.simulate_keystrokes("alt-pageup");
    assert_ne!(active(cx), added);
    cx.simulate_keystrokes("alt-pagedown");
    assert_eq!(active(cx), added);
}

#[gpui_kit::test]
fn magnetic_lasso_snaps_bypasses_and_preserves_selection_on_escape(cx: &mut TestAppContext) {
    cx.update(crate::init_test_theme);
    let recovery = tempfile::tempdir().unwrap();
    let (view, cx) = cx.add_window_view(|window, cx| {
        let mut view = EditorView::new(None, window, cx);
        view.recovery = Recovery::at(recovery.path().to_owned());
        view.dialog = Dialog::None;
        let mut doc = studio_document();
        doc.layers[0].image = Some(
            image::RgbaImage::from_fn(64, 48, |x, _| {
                let v = if x < 32 { 200 } else { 220 };
                image::Rgba([v, v, v, 255])
            })
            .into(),
        );
        view.editor = Editor::new(doc);
        view.refresh(cx);
        view
    });
    cx.simulate_resize(size(px(800.), px(600.)));
    draw(cx);
    click(cx, Tool::Lasso.studio_id());
    assert_in_window("magnetic-lasso", cx);
    click(cx, "magnetic-lasso");
    view.update(cx, |v, cx| {
        assert!(v.magnetic_lasso);
        v.zoom = 2.;
        v.pan = (0., 0.);
        v.editor.select_rectangle(1., 1., 4., 4.);
        cx.notify();
    });
    draw(cx);
    let center = cx.debug_bounds("artwork").unwrap().center();
    let at = |x: f32, y: f32| center + point(px((x - 32.) * 2.), px((y - 24.) * 2.));
    let left = MouseButton::Left;
    let plain = Modifiers::default();
    let ctrl = Modifiers {
        control: true,
        ..plain
    };
    cx.simulate_mouse_down(at(30., 8.), left, plain);
    cx.simulate_mouse_move(at(30., 24.), Some(left), plain);
    view.update(cx, |v, _| assert_eq!(v.lasso.last(), Some(&(32., 24.))));
    cx.simulate_mouse_move(at(30., 28.), Some(left), ctrl);
    view.update(cx, |v, _| assert_eq!(v.lasso.last(), Some(&(30., 28.))));
    cx.simulate_keystrokes("escape");
    cx.simulate_mouse_up(at(30., 28.), left, plain);
    view.update(cx, |v, _| {
        assert!(v.drag_start.is_none());
        assert!(v.editor.selection.as_ref().unwrap().contains(2, 2));
        assert_eq!(v.editor.undo_depth(), 0);
    });
    for (add, subtract) in [(true, false), (false, true)] {
        let modifiers = Modifiers {
            shift: add,
            alt: subtract,
            ..plain
        };
        cx.simulate_mouse_down(at(30., 8.), left, modifiers);
        for p in [at(30., 38.), at(10., 38.), at(10., 8.)] {
            cx.simulate_mouse_move(p, Some(left), modifiers);
        }
        cx.simulate_mouse_up(at(10., 8.), left, modifiers);
        view.update(cx, |v, _| {
            let selection = v.editor.selection.as_ref().unwrap();
            assert!(selection.contains(2, 2));
            assert_eq!(selection.contains(31, 22), add);
            assert!(!selection.contains(32, 22));
        });
    }
    view.update(cx, |v, _| {
        assert!(v.editor.undo());
        assert!(v.editor.selection.as_ref().unwrap().contains(31, 22));
    });
}

#[gpui_kit::test]
fn workspace_switch_keeps_layers_and_undo_on_one_canvas(cx: &mut TestAppContext) {
    cx.update(crate::init_test_theme);
    let temp = tempfile::tempdir().unwrap();
    let (view, cx) = cx.add_window_view(|w, cx| {
        let mut v = EditorView::new(None, w, cx);
        v.recovery = Recovery::at(temp.path().to_owned());
        v.editor = Editor::new(studio_document());
        v.dialog = Dialog::None;
        v.refresh(cx);
        v
    });
    cx.simulate_resize(size(px(1280.), px(900.)));
    let id = view.update(cx, |v, _| v.editor.instance_id());
    draw(cx);
    click(cx, "workspace-vector");
    cx.run_until_parked();
    draw(cx);
    view.update(cx, |v, _| assert!(v.vector_scene_active()));
    click(cx, "scene-rectangle");
    cx.run_until_parked();
    draw(cx);
    click(cx, "workspace-create");
    cx.run_until_parked();
    draw(cx);
    view.update(cx, |v, _| {
        assert_eq!(
            v.inspector_tab,
            studio_ui::InspectorTab::Create,
            "{}",
            v.status
        );
        assert_eq!(v.editor.instance_id(), id);
        assert_eq!(v.editor.undo_depth(), 1);
        assert!(
            v.editor
                .document
                .layers
                .iter()
                .any(|l| l.vector_scene.is_some())
        );
    });
    click(cx, "workspace-editor");
    click(cx, "undo");
    cx.run_until_parked();
    view.update(cx, |v, _| {
        assert_eq!(v.editor.instance_id(), id);
        assert_eq!(v.editor.document.layers.len(), 1);
        assert_eq!(v.editor.undo_depth(), 0);
        assert_eq!(
            raster::composite(&v.editor.document),
            raster::composite(&studio_document())
        );
    });
}
