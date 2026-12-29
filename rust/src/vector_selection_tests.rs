use super::*;
use omuse::vector_scene::{VectorObject, VectorScene};

#[gpui_kit::test]
fn escape_cancels_shape_builder_gesture_before_the_draft(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.set_scene_selection([0, 1].into_iter().collect(), Some(1), window, cx);
            view.start_scene_builder(window, cx);
        })
    });
    cx.run_until_parked();
    draw(cx);
    let before = snapshot(&view, cx);
    view.update(cx, |view, _| {
        assert!(
            view.vector_draft
                .as_ref()
                .unwrap()
                .scene
                .as_ref()
                .unwrap()
                .builder
                .is_some()
        )
    });
    let from = canvas_point(&view, cx, 5., 6.);
    let to = canvas_point(&view, cx, 21., 8.);
    cx.simulate_event(MouseDownEvent {
        position: from,
        button: MouseButton::Left,
        modifiers: Modifiers::default(),
        click_count: 1,
        first_mouse: false,
    });
    cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::default());
    cx.simulate_keystrokes("escape");
    assert_eq!(snapshot(&view, cx), before);
    view.update(cx, |view, _| {
        assert!(
            view.vector_draft
                .as_ref()
                .unwrap()
                .scene
                .as_ref()
                .unwrap()
                .builder
                .as_ref()
                .unwrap()
                .chosen
                .is_empty()
        )
    });
    cx.simulate_event(MouseUpEvent {
        position: to,
        button: MouseButton::Left,
        modifiers: Modifiers::default(),
        click_count: 1,
    });
    cx.run_until_parked();
    assert_eq!(snapshot(&view, cx), before);
    cx.simulate_keystrokes("escape");
    view.update(cx, |view, _| {
        assert!(view.vector_scene_active());
        assert!(
            view.vector_draft
                .as_ref()
                .unwrap()
                .scene
                .as_ref()
                .unwrap()
                .builder
                .is_none()
        );
    });
}

fn artwork() -> VectorScene {
    VectorScene {
        version: 1,
        width: 40,
        height: 30,
        objects: vec![
            VectorObject::rectangle("Red", 2., 3., 8., 6., Some([220, 50, 30, 255]), None).unwrap(),
            VectorObject::rectangle("Blue", 18., 5., 8., 6., Some([30, 70, 230, 255]), None)
                .unwrap(),
            VectorObject::rectangle(
                "Red small",
                30.,
                20.,
                6.,
                6.,
                Some([220, 50, 30, 255]),
                None,
            )
            .unwrap(),
        ],
    }
}

fn open(cx: &mut TestAppContext) -> (Entity<EditorView>, &mut VisualTestContext) {
    let (view, cx) = setup(cx);
    view.update(cx, |view, _| view.zoom = 8.);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_vector_scene(window, cx);
            view.replace_scene_artwork(artwork(), [0].into_iter().collect(), window, cx)
                .unwrap();
            view.command("tool-move", window, cx);
        })
    });
    cx.run_until_parked();
    draw(cx);
    (view, cx)
}

fn snapshot(view: &Entity<EditorView>, cx: &mut VisualTestContext) -> VectorScene {
    view.update(cx, |view, _| {
        view.vector_draft
            .as_ref()
            .unwrap()
            .scene_snapshot()
            .unwrap()
    })
}

fn chosen(view: &Entity<EditorView>, cx: &mut VisualTestContext) -> Vec<usize> {
    view.update(cx, |view, _| {
        view.vector_draft
            .as_ref()
            .unwrap()
            .scene
            .as_ref()
            .unwrap()
            .selected_objects
            .iter()
            .copied()
            .collect()
    })
}

#[gpui_kit::test]
fn shift_selection_drag_and_keyboard_undo_move_all_objects_once(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    let red = canvas_point(&view, cx, 5., 6.);
    let blue = canvas_point(&view, cx, 21., 8.);
    cx.simulate_click(red, Modifiers::default());
    cx.simulate_click(
        blue,
        Modifiers {
            shift: true,
            ..Default::default()
        },
    );
    assert_eq!(chosen(&view, cx), vec![0, 1]);
    let before = snapshot(&view, cx);
    let to = canvas_point(&view, cx, 23., 10.);
    drag(cx, blue, to, MouseButton::Left);
    let moved = snapshot(&view, cx);
    for i in 0..2 {
        let a = before.objects[i].path.subpaths[0].anchors[0].position;
        let b = moved.objects[i].path.subpaths[0].anchors[0].position;
        assert!((b.x - a.x - 2.).abs() < 0.001);
        assert!((b.y - a.y - 2.).abs() < 0.001);
    }
    assert_eq!(moved.objects[2], before.objects[2]);
    cx.simulate_keystrokes("ctrl-z");
    assert_eq!(snapshot(&view, cx), before);
    cx.simulate_keystrokes("ctrl-shift-z");
    assert_eq!(snapshot(&view, cx), moved);
    cx.simulate_keystrokes("right");
    let nudged = snapshot(&view, cx);
    assert_eq!(
        nudged.objects[0].path.subpaths[0].anchors[0].position.x,
        moved.objects[0].path.subpaths[0].anchors[0].position.x + 1.
    );
    assert_eq!(
        nudged.objects[1].path.subpaths[0].anchors[0].position.x,
        moved.objects[1].path.subpaths[0].anchors[0].position.x + 1.
    );
    cx.simulate_keystrokes("ctrl-shift-d");
    let copied_nudge = snapshot(&view, cx);
    assert_eq!(copied_nudge.objects.len(), 5);
    assert_eq!(
        copied_nudge.objects[3].path.subpaths[0].anchors[0]
            .position
            .x,
        nudged.objects[0].path.subpaths[0].anchors[0].position.x + 1.
    );
    assert_eq!(
        copied_nudge.objects[4].path.subpaths[0].anchors[0]
            .position
            .x,
        nudged.objects[1].path.subpaths[0].anchors[0].position.x + 1.
    );
    cx.simulate_keystrokes("escape");
    view.update(cx, |view, _| {
        assert!(!view.vector_scene_active());
        assert_eq!(view.editor.undo_depth(), 0);
        assert_eq!(view.editor.document.layers.len(), 1);
    });
}

#[gpui_kit::test]
fn marquee_group_pick_individual_ungroup_and_save_round_trip(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    let from = canvas_point(&view, cx, 0., 1.);
    let to = canvas_point(&view, cx, 28., 13.);
    drag(cx, from, to, MouseButton::Left);
    assert_eq!(chosen(&view, cx), vec![0, 1]);
    cx.simulate_keystrokes("ctrl-g");
    let grouped = snapshot(&view, cx);
    assert_eq!(grouped.version, 2);
    assert_eq!(grouped.objects[0].groups, grouped.objects[1].groups);
    assert_eq!(grouped.objects[0].groups.len(), 1);
    let red = canvas_point(&view, cx, 5., 6.);
    cx.simulate_keystrokes("ctrl-d");
    assert!(chosen(&view, cx).is_empty());
    cx.simulate_click(red, Modifiers::default());
    assert_eq!(chosen(&view, cx), vec![0, 1]);
    cx.simulate_click(
        red,
        Modifiers {
            control: true,
            ..Default::default()
        },
    );
    assert_eq!(chosen(&view, cx), vec![0]);
    cx.simulate_keystrokes("ctrl-shift-g");
    assert!(
        snapshot(&view, cx)
            .objects
            .iter()
            .all(|o| o.groups.is_empty())
    );
    cx.simulate_keystrokes("ctrl-z");
    assert_eq!(snapshot(&view, cx), grouped);
    cx.run_until_parked();
    click_id(cx, "scene-done");
    cx.run_until_parked();
    let doc = view.update(cx, |view, _| {
        assert!(!view.vector_scene_active(), "{}", view.status);
        assert_eq!(view.editor.undo_depth(), 1);
        view.editor.document.clone()
    });
    let temporary = tempfile::tempdir().unwrap();
    let file = temporary.path().join("grouped.omuse");
    omuse::document::save(&doc, &file).unwrap();
    let reopened = omuse::document::open(&file).unwrap();
    assert_eq!(reopened.layers[1].vector_scene, doc.layers[1].vector_scene);
}

#[gpui_kit::test]
fn matching_style_and_transform_apply_only_to_selected_objects(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    let before = snapshot(&view, cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.scene_select_matching("fill", window, cx);
            assert_eq!(
                view.vector_draft
                    .as_ref()
                    .unwrap()
                    .scene
                    .as_ref()
                    .unwrap()
                    .selected_objects
                    .len(),
                2
            );
            view.detail_inputs[0].update(cx, |input, cx| input.set_value("#00AA88", window, cx));
            view.update_vector_style(cx).unwrap();
            view.detail_inputs[4].update(cx, |input, cx| input.set_value("2", window, cx));
            view.detail_inputs[5].update(cx, |input, cx| input.set_value("-1", window, cx));
            view.scene_arrange_action("transform", window, cx);
        })
    });
    let result = snapshot(&view, cx);
    assert_eq!(result.objects[0].fill, Some([0, 170, 136, 255]));
    assert_eq!(result.objects[2].fill, Some([0, 170, 136, 255]));
    assert_eq!(result.objects[1], before.objects[1]);
    assert_eq!(
        result.objects[0].path.subpaths[0].anchors[0].position,
        VectorPoint { x: 4., y: 2. }
    );
    assert_eq!(
        result.objects[2].path.subpaths[0].anchors[0].position,
        VectorPoint { x: 32., y: 19. }
    );
}

#[gpui_kit::test]
fn boolean_command_is_async_reversible_and_keeps_unselected_artwork(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.set_scene_selection([0, 1].into_iter().collect(), Some(0), window, cx);
            view.scene_arrange_action("align-left", window, cx);
            view.scene_arrange_action("align-top", window, cx);
        })
    });
    let before = snapshot(&view, cx);
    cx.update(|window, cx| view.update(cx, |view, cx| view.command("vector-union", window, cx)));
    cx.run_until_parked();
    let result = snapshot(&view, cx);
    assert_eq!(result.objects.len(), 2);
    assert_eq!(result.objects[1], before.objects[2]);
    cx.simulate_keystrokes("ctrl-z");
    assert_eq!(snapshot(&view, cx), before);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.command("vector-union", window, cx);
            view.cancel_vector_canvas(window, cx);
        })
    });
    cx.run_until_parked();
    view.update(cx, |view, _| {
        assert!(!view.busy);
        assert!(!view.vector_scene_active());
        assert_eq!(view.editor.undo_depth(), 0);
    });
}

#[gpui_kit::test]
fn scene_svg_import_appends_objects_and_undo_restores_previous_artwork(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    let before = snapshot(&view, cx);
    let imported = omuse::vector_svg_scene::decode_scene(br##"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10"><g id="Mark"><rect x="1" y="1" width="4" height="4" fill="#FF0000"/><circle cx="15" cy="5" r="3" fill="#00FF00"/></g></svg>"##).unwrap();
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.import_vector_scene_artwork(imported, window, cx)
                .unwrap()
        })
    });
    let after = snapshot(&view, cx);
    assert_eq!(after.objects.len(), 5);
    assert_eq!(&after.objects[..3], &before.objects[..]);
    assert_eq!(chosen(&view, cx), vec![3, 4]);
    let encoded = omuse::vector_svg_scene::encode_scene(&after).unwrap();
    assert_eq!(
        omuse::vector_svg_scene::decode_scene(encoded.as_bytes())
            .unwrap()
            .objects
            .len(),
        5
    );
    cx.simulate_keystrokes("ctrl-z");
    assert_eq!(snapshot(&view, cx), before);
}

#[gpui_kit::test]
fn outline_view_does_not_change_artwork_or_history(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    let before = snapshot(&view, cx);
    cx.simulate_keystrokes("ctrl-y");
    view.update(cx, |view, _| assert!(view.vector_outline_active()));
    assert_eq!(snapshot(&view, cx), before);
    cx.simulate_keystrokes("ctrl-y");
    view.update(cx, |view, _| assert!(!view.vector_outline_active()));
}

#[gpui_kit::test]
fn builder_release_includes_final_segment_and_undo_restores_the_source(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    let before = snapshot(&view, cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.set_scene_selection([0, 1].into_iter().collect(), None, window, cx);
            view.command("vector-shape-builder", window, cx);
        })
    });
    cx.run_until_parked();
    draw(cx);
    view.update(cx, |view, _| {
        assert!(!view.busy, "{}", view.status);
        assert!(
            view.vector_draft
                .as_ref()
                .unwrap()
                .scene
                .as_ref()
                .unwrap()
                .builder
                .is_some(),
            "{}",
            view.status
        );
    });
    let from = canvas_point(&view, cx, 4., 6.);
    let to = canvas_point(&view, cx, 24., 6.);
    cx.simulate_event(MouseDownEvent {
        position: from,
        button: MouseButton::Left,
        modifiers: Modifiers {
            alt: true,
            ..Default::default()
        },
        click_count: 1,
        first_mouse: false,
    });
    // The release may carry a newer position than the final mouse-move event.
    cx.simulate_event(MouseUpEvent {
        position: to,
        button: MouseButton::Left,
        modifiers: Modifiers {
            alt: true,
            ..Default::default()
        },
        click_count: 1,
    });
    cx.run_until_parked();
    draw(cx);
    let result = snapshot(&view, cx);
    assert_eq!(result.objects.last(), before.objects.last());
    assert_eq!(result.objects, vec![before.objects[2].clone()]);
    cx.simulate_keystrokes("ctrl-z");
    assert_eq!(snapshot(&view, cx), before);
    cx.simulate_keystrokes("ctrl-shift-z");
    assert_eq!(snapshot(&view, cx), result);
}

#[gpui_kit::test]
fn builder_rejects_interleaved_stacks_and_selection_changes_disarm_it(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    let before = snapshot(&view, cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.set_scene_selection([0, 2].into_iter().collect(), None, window, cx);
            view.start_scene_builder(window, cx);
            assert!(view.status.contains("consecutive"));
            assert!(!view.busy);
            view.set_scene_selection([0, 1].into_iter().collect(), None, window, cx);
            view.start_scene_builder(window, cx);
        })
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            assert!(
                view.vector_draft
                    .as_ref()
                    .unwrap()
                    .scene
                    .as_ref()
                    .unwrap()
                    .builder
                    .is_some()
            );
            view.set_scene_selection([2].into_iter().collect(), None, window, cx);
            assert!(
                view.vector_draft
                    .as_ref()
                    .unwrap()
                    .scene
                    .as_ref()
                    .unwrap()
                    .builder
                    .is_none()
            );
        })
    });
    assert_eq!(snapshot(&view, cx), before);
}

#[gpui_kit::test]
fn node_split_and_nearest_join_each_have_one_undo(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    let before = snapshot(&view, cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.vector_draft.as_mut().unwrap().selected = Some((0, 1));
            view.command("vector-split-node", window, cx);
        })
    });
    let split = snapshot(&view, cx);
    assert!(!split.objects[0].path.subpaths[0].closed);
    assert_eq!(split.objects[0].path.subpaths[0].anchors.len(), 5);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.vector_draft.as_mut().unwrap().selected = Some((0, 0));
            view.command("vector-join-endpoints", window, cx);
        })
    });
    assert!(snapshot(&view, cx).objects[0].path.subpaths[0].closed);
    cx.simulate_keystrokes("ctrl-z");
    assert_eq!(snapshot(&view, cx), split);
    cx.simulate_keystrokes("ctrl-z");
    assert_eq!(snapshot(&view, cx), before);
}

#[gpui_kit::test]
fn node_drag_snaps_to_grid_and_other_anchors_with_reversible_edits(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    let before = snapshot(&view, cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.preferences.snapping = true;
            view.preferences.grid_spacing = 8;
            view.preferences.grid_subdivisions = 1;
            view.show_grid = true;
            view.command("vector-nodes", window, cx);
        })
    });
    let from = canvas_point(&view, cx, 2., 3.);
    let to = canvas_point(&view, cx, 7.6, 8.4);
    drag(cx, from, to, MouseButton::Left);
    let actual = snapshot(&view, cx).objects[0].path.subpaths[0].anchors[0].position;
    assert_eq!(actual, VectorPoint { x: 8., y: 8. });
    view.update(cx, |view, _| {
        assert!(view.vector_draft.as_ref().unwrap().snap_cache.is_none());
        assert!(view.vector_draft.as_ref().unwrap().snap_indicator.is_none());
    });
    cx.simulate_keystrokes("ctrl-z");
    assert_eq!(snapshot(&view, cx), before);
    let target = canvas_point(&view, cx, 17.7, 5.2);
    drag(cx, from, target, MouseButton::Left);
    let actual = snapshot(&view, cx).objects[0].path.subpaths[0].anchors[0].position;
    assert_eq!(actual, VectorPoint { x: 18., y: 5. });
    cx.simulate_keystrokes("ctrl-z");
    assert_eq!(snapshot(&view, cx), before);
}

#[gpui_kit::test]
fn shift_bypasses_node_snapping_while_preserving_angle_constraint(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    let before = snapshot(&view, cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.preferences.snapping = true;
            view.preferences.grid_spacing = 8;
            view.preferences.grid_subdivisions = 1;
            view.show_grid = true;
            view.command("vector-nodes", window, cx);
        })
    });
    let from = canvas_point(&view, cx, 2., 3.);
    let to = canvas_point(&view, cx, 7.6, 8.4);
    drag_with_modifiers(
        cx,
        from,
        to,
        MouseButton::Left,
        Modifiers {
            shift: true,
            ..Default::default()
        },
    );
    let actual = snapshot(&view, cx).objects[0].path.subpaths[0].anchors[0].position;
    assert!((actual.x - 7.5009).abs() < 0.002);
    assert!((actual.y - 8.5009).abs() < 0.002);
    assert!((actual.x - 2. - (actual.y - 3.)).abs() < 0.001);
    assert_ne!(actual, VectorPoint { x: 8., y: 8. });
    cx.simulate_keystrokes("ctrl-z");
    assert_eq!(snapshot(&view, cx), before);
}

#[gpui_kit::test]
fn node_release_uses_final_snap_target_without_a_move_event(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    let before = snapshot(&view, cx);
    view.update_in(cx, |view, window, cx| {
        view.preferences.snapping = true;
        view.preferences.grid_spacing = 8;
        view.preferences.grid_subdivisions = 1;
        view.show_grid = true;
        view.command("vector-nodes", window, cx);
    });
    let from = canvas_point(&view, cx, 2., 3.);
    let to = canvas_point(&view, cx, 7.6, 8.4);
    cx.simulate_event(MouseDownEvent {
        position: from,
        button: MouseButton::Left,
        modifiers: Modifiers::default(),
        click_count: 1,
        first_mouse: false,
    });
    cx.simulate_event(MouseUpEvent {
        position: to,
        button: MouseButton::Left,
        modifiers: Modifiers::default(),
        click_count: 1,
    });
    draw(cx);
    assert_eq!(
        snapshot(&view, cx).objects[0].path.subpaths[0].anchors[0].position,
        VectorPoint { x: 8., y: 8. }
    );
    cx.simulate_keystrokes("ctrl-z");
    assert_eq!(snapshot(&view, cx), before);
}

#[gpui_kit::test]
fn snap_settings_stay_in_the_vector_draft_and_clear_cached_targets(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    let before = snapshot(&view, cx);
    for command in [
        "snapping",
        "grid-spacing",
        "grid-subdivisions",
        "guides",
        "grid",
    ] {
        view.update_in(cx, |view, window, cx| {
            let draft = view.vector_draft.as_mut().unwrap();
            draft.snap_cache = Some(Err("cached error from previous drag".into()));
            draft.snap_indicator = Some(VectorPoint { x: 8., y: 8. });
            view.command(command, window, cx);
            assert!(
                view.vector_scene_active(),
                "{command} must keep the edit open"
            );
            let draft = view.vector_draft.as_ref().unwrap();
            assert!(draft.snap_cache.is_none());
            assert!(draft.snap_indicator.is_none());
            assert_eq!(view.editor.undo_depth(), 0);
        });
        assert_eq!(snapshot(&view, cx), before);
    }
}

#[gpui_kit::test]
fn grid_repeat_command_keeps_originals_and_one_draft_undo(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    let before = snapshot(&view, cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.command("vector-repeat-grid", window, cx);
        })
    });
    cx.run_until_parked();
    draw(cx);
    let after = snapshot(&view, cx);
    assert_eq!(&after.objects[..3], &before.objects[..]);
    assert_eq!(after.objects.len(), 8);
    cx.simulate_keystrokes("ctrl-z");
    assert_eq!(snapshot(&view, cx), before);
    cx.simulate_keystrokes("ctrl-shift-z");
    assert_eq!(snapshot(&view, cx), after);
}

#[gpui_kit::test]
fn stale_async_operations_release_busy_and_leave_newer_document_intact(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.set_scene_selection([0, 1].into_iter().collect(), Some(0), window, cx);
            view.command("vector-union", window, cx);
            let id = view.editor.active_layer.clone();
            assert!(view.editor.rename_layer(&id, "Newer document"));
        })
    });
    cx.run_until_parked();
    draw(cx);
    view.update(cx, |view, _| {
        assert!(!view.busy);
        assert_eq!(view.editor.undo_depth(), 1);
        assert_eq!(view.editor.document.layers.len(), 1);
        assert_eq!(view.editor.document.layers[0].name, "Newer document");
    });
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.open_vector_scene(window, cx);
            view.replace_scene_artwork(artwork(), [0].into_iter().collect(), window, cx)
                .unwrap();
            view.apply_vector_scene(cx);
            let id = view.editor.active_layer.clone();
            assert!(view.editor.rename_layer(&id, "Changed during apply"));
        })
    });
    cx.run_until_parked();
    draw(cx);
    view.update(cx, |view, _| {
        assert!(!view.busy);
        assert_eq!(view.editor.undo_depth(), 2);
        assert_eq!(view.editor.document.layers.len(), 1);
        assert_eq!(view.editor.document.layers[0].name, "Changed during apply");
    });
}

#[gpui_kit::test]
fn copying_a_member_and_adding_shapes_preserve_existing_groups(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.set_scene_selection([0, 1].into_iter().collect(), Some(0), window, cx);
            view.scene_arrange_action("group", window, cx);
            view.set_scene_selection([0].into_iter().collect(), Some(0), window, cx);
        })
    });
    let before = snapshot(&view, cx);
    cx.simulate_keystrokes("ctrl-j");
    let copied = snapshot(&view, cx);
    assert_eq!(copied.objects.len(), 4);
    assert_eq!(&copied.objects[..2], &before.objects[..2]);
    assert_ne!(copied.objects[2].groups, before.objects[0].groups);
    copied.validate().unwrap();
    cx.simulate_keystrokes("ctrl-z");
    assert_eq!(snapshot(&view, cx), before);
    cx.update(|window, cx| view.update(cx, |view, cx| view.scene_action("rectangle", window, cx)));
    let added = snapshot(&view, cx);
    added.validate().unwrap();
    assert_eq!(&added.objects[..2], &before.objects[..2]);
    assert_eq!(added.objects.len(), 4);
}

#[gpui_kit::test]
fn zoom_preview_changes_resolution_without_editing_geometry(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    let before = snapshot(&view, cx);
    view.update(cx, |view, cx| {
        view.zoom = 1.;
        view.validate_vector_canvas(cx);
    });
    cx.run_until_parked();
    let first = view.update(cx, |view, _| {
        view.vector_canvas_display().unwrap().dimensions()
    });
    view.update(cx, |view, cx| {
        view.zoom = 2.;
        view.validate_vector_canvas(cx);
        view.zoom = 3.;
        view.validate_vector_canvas(cx);
    });
    cx.run_until_parked();
    let high = view.update(cx, |view, _| {
        view.vector_canvas_display().unwrap().dimensions()
    });
    assert_eq!(high, (first.0 * 3, first.1 * 3));
    assert_eq!(snapshot(&view, cx), before);
    view.update(cx, |view, _| assert_eq!(view.editor.undo_depth(), 0));
}

#[gpui_kit::test]
fn compact_inspector_exposes_style_and_selection_controls_in_context(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    for id in [
        "vector-style-0",
        "vector-group",
        "vector-transform-apply",
        "vector-align-left",
        "vector-union",
        "vector-same-fill",
        "vector-svg-export",
    ] {
        scroll_to_id(cx, id, "inspector-content");
    }
    cx.update(|window, cx| view.update(cx, |view, cx| view.command("vector-path", window, cx)));
    draw(cx);
    assert!(cx.debug_bounds("vector-transform-apply").is_none());
    scroll_to_id(cx, "vector-style-0", "inspector-content");
    scroll_to_id(cx, "vector-new-subpath", "inspector-content");
    cx.update(|window, cx| view.update(cx, |view, cx| view.focus.focus(window, cx)));
    cx.simulate_keystrokes("ctrl-t");
    cx.run_until_parked();
    draw(cx);
    let field = cx.debug_bounds("vector-transform-0").unwrap();
    let viewport = cx.debug_bounds("inspector-content").unwrap();
    assert!(
        field.origin.y >= viewport.origin.y && field.bottom_right().y <= viewport.bottom_right().y,
        "Ctrl+T must reveal its field: {field:?} inside {viewport:?}"
    );
}

#[gpui_kit::test]
fn adding_a_shape_restores_canvas_shortcuts(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    click_inspector_id(cx, "scene-ellipse");
    view.update_in(cx, |view, window, _| assert!(view.focus.is_focused(window)));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    view.update(cx, |view, _| {
        assert!(!view.vector_scene_active());
        assert_eq!(view.editor.undo_depth(), 0);
    });
}

#[gpui_kit::test]
fn matching_and_outline_buttons_keep_canvas_keyboard_control(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    click_inspector_id(cx, "vector-same-fill");
    assert_eq!(chosen(&view, cx), vec![0, 2]);
    view.update_in(cx, |view, window, _| assert!(view.focus.is_focused(window)));
    let before = snapshot(&view, cx);
    cx.simulate_keystrokes("right");
    cx.run_until_parked();
    let moved = snapshot(&view, cx);
    for index in [0, 2] {
        let x = |scene: &VectorScene| scene.objects[index].path.subpaths[0].anchors[0].position.x;
        assert_eq!(x(&moved), x(&before) + 1.);
    }
    assert_eq!(moved.objects[1], before.objects[1]);
    click_inspector_id(cx, "vector-outline");
    view.update_in(cx, |view, window, _| {
        assert!(view.vector_outline_active());
        assert!(view.focus.is_focused(window));
    });
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    view.update(cx, |view, _| {
        assert!(!view.vector_scene_active());
        assert_eq!(view.editor.undo_depth(), 0);
    });
}

#[gpui_kit::test]
fn raise_can_move_a_lower_selection_when_the_active_object_is_already_on_top(
    cx: &mut TestAppContext,
) {
    let (view, cx) = open(cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.set_scene_selection([0, 2].into_iter().collect(), Some(2), window, cx);
        })
    });
    let before = snapshot(&view, cx);
    click_inspector_id(cx, "scene-forward");
    let scene = snapshot(&view, cx);
    let names: Vec<_> = scene
        .objects
        .iter()
        .map(|object| object.name.as_str())
        .collect();
    assert_eq!(names, ["Blue", "Red", "Red small"]);
    cx.simulate_keystrokes("ctrl-z");
    cx.run_until_parked();
    assert_eq!(snapshot(&view, cx), before);
}

#[gpui_kit::test]
fn transformed_copy_repeat_swap_and_undo_stay_on_shared_canvas(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    let original = snapshot(&view, cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            for (index, value) in [(4, "10"), (5, "2"), (6, "100"), (7, "0")] {
                view.detail_inputs[index]
                    .update(cx, |input, cx| input.set_value(value, window, cx));
            }
            view.scene_quick_action("transform-copy", window, cx);
        })
    });
    let first = snapshot(&view, cx);
    assert_eq!(first.objects.len(), 4);
    assert_eq!(&first.objects[..3], &original.objects);
    assert_eq!(chosen(&view, cx), vec![3]);
    let point = first.objects[3].path.subpaths[0].anchors[0].position;
    assert_eq!((point.x, point.y), (12., 5.));
    // The numeric fields reset to identity after applying. Applying those
    // defaults again must not erase the previous useful repeat operation.
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.scene_arrange_action("transform", window, cx)
        })
    });
    assert_eq!(snapshot(&view, cx), first);
    cx.simulate_keystrokes("ctrl-shift-d");
    let second = snapshot(&view, cx);
    assert_eq!(second.objects.len(), 5);
    assert_eq!(chosen(&view, cx), vec![4]);
    let point = second.objects[4].path.subpaths[0].anchors[0].position;
    assert_eq!((point.x, point.y), (22., 7.));
    cx.simulate_keystrokes("x");
    let swapped = snapshot(&view, cx);
    assert_eq!(swapped.objects[4].fill, None);
    assert_eq!(
        swapped.objects[4].stroke.unwrap().color,
        original.objects[0].fill.unwrap()
    );
    cx.simulate_keystrokes("ctrl-z");
    assert_eq!(snapshot(&view, cx), second);
    cx.simulate_keystrokes("ctrl-z");
    assert_eq!(snapshot(&view, cx), first);
    cx.simulate_keystrokes("ctrl-z");
    assert_eq!(snapshot(&view, cx), original);
    view.update(cx, |view, _| assert!(view.vector_scene_active()));
}

#[gpui_kit::test]
fn configurable_star_polygon_and_invalid_values_are_transactional(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    let original = snapshot(&view, cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.detail_inputs[29].update(cx, |input, cx| input.set_value("7", window, cx));
            view.detail_inputs[30].update(cx, |input, cx| input.set_value("40", window, cx));
            view.scene_add_regular_shape(true, window, cx);
        })
    });
    let star = snapshot(&view, cx);
    assert_eq!(star.objects.len(), 4);
    assert_eq!(star.objects[3].path.subpaths[0].anchors.len(), 14);
    assert!(star.objects[3].path.subpaths[0].closed);
    cx.simulate_keystrokes("ctrl-z");
    assert_eq!(snapshot(&view, cx), original);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.detail_inputs[29].update(cx, |input, cx| input.set_value("65", window, cx));
            view.scene_add_regular_shape(false, window, cx);
            assert!(view.status.contains("3–64"), "{}", view.status);
        })
    });
    assert_eq!(snapshot(&view, cx), original);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            view.detail_inputs[29].update(cx, |input, cx| input.set_value("6", window, cx));
            view.scene_add_regular_shape(false, window, cx);
        })
    });
    assert_eq!(
        snapshot(&view, cx).objects[3].path.subpaths[0]
            .anchors
            .len(),
        6
    );
}

#[gpui_kit::test]
fn nested_isolation_double_click_selection_escape_and_undo_restore_scope(cx: &mut TestAppContext) {
    use omuse::vector_scene::VectorGroup;
    let (view, cx) = open(cx);
    let outer = VectorGroup {
        id: uuid::Uuid::new_v4().to_string(),
        name: "Outer".into(),
    };
    let inner = VectorGroup {
        id: uuid::Uuid::new_v4().to_string(),
        name: "Inner".into(),
    };
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            let mut artwork = artwork();
            artwork.version = 2;
            artwork.objects[0].groups = vec![outer.clone(), inner.clone()];
            artwork.objects[1].groups = vec![outer.clone()];
            view.replace_scene_artwork(artwork, [0].into_iter().collect(), window, cx)
                .unwrap();
        })
    });
    let original = snapshot(&view, cx);
    let red = canvas_point(&view, cx, 5., 6.);
    double_click(cx, red);
    view.update(cx, |view, _| {
        assert_eq!(
            view.vector_draft
                .as_ref()
                .unwrap()
                .scene
                .as_ref()
                .unwrap()
                .isolation,
            vec![outer.id.clone()]
        )
    });
    cx.update(|window, cx| view.update(cx, |view, cx| view.scene_action("rectangle", window, cx)));
    let with_shape = snapshot(&view, cx);
    assert_eq!(with_shape.objects.len(), 4);
    assert_eq!(with_shape.objects[2].groups, vec![outer.clone()]);
    assert_eq!(chosen(&view, cx), vec![2]);
    cx.simulate_keystrokes("ctrl-z");
    assert_eq!(snapshot(&view, cx), original);
    view.update(cx, |view, _| {
        assert_eq!(
            view.vector_draft
                .as_ref()
                .unwrap()
                .scene
                .as_ref()
                .unwrap()
                .isolation,
            vec![outer.id.clone()],
            "Undo must restore the isolation view from immediately before the edit"
        )
    });
    double_click(cx, red);
    view.update(cx, |view, _| {
        assert_eq!(
            view.vector_draft
                .as_ref()
                .unwrap()
                .scene
                .as_ref()
                .unwrap()
                .isolation,
            vec![outer.id.clone(), inner.id.clone()]
        )
    });
    cx.simulate_keystrokes("ctrl-a");
    assert_eq!(chosen(&view, cx), vec![0]);
    let outsider = canvas_point(&view, cx, 33., 23.);
    cx.simulate_click(outsider, Modifiers::default());
    assert!(!chosen(&view, cx).contains(&2));
    assert_eq!(snapshot(&view, cx), original);
    cx.simulate_keystrokes("escape");
    view.update(cx, |view, _| {
        assert_eq!(
            view.vector_draft
                .as_ref()
                .unwrap()
                .scene
                .as_ref()
                .unwrap()
                .isolation,
            vec![outer.id.clone()]
        )
    });
    cx.simulate_keystrokes("ctrl-a");
    assert_eq!(chosen(&view, cx), vec![0, 1]);
    cx.simulate_keystrokes("ctrl-shift-g");
    let ungrouped = snapshot(&view, cx);
    assert_eq!(ungrouped.objects[0].groups, vec![outer.clone()]);
    assert_eq!(ungrouped.objects[1].groups, vec![outer.clone()]);
    view.update(cx, |view, _| {
        assert_eq!(
            view.vector_draft
                .as_ref()
                .unwrap()
                .scene
                .as_ref()
                .unwrap()
                .isolation,
            vec![outer.id.clone()]
        )
    });
    cx.simulate_keystrokes("ctrl-z");
    assert_eq!(snapshot(&view, cx), original);
    cx.simulate_keystrokes("backspace");
    view.update(cx, |view, _| {
        assert!(
            view.vector_draft
                .as_ref()
                .unwrap()
                .scene
                .as_ref()
                .unwrap()
                .isolation
                .is_empty()
        )
    });
    assert_eq!(snapshot(&view, cx).objects.len(), 1);
    cx.simulate_keystrokes("ctrl-z");
    assert_eq!(snapshot(&view, cx), original);
    view.update(cx, |view, _| {
        assert_eq!(
            view.vector_draft
                .as_ref()
                .unwrap()
                .scene
                .as_ref()
                .unwrap()
                .isolation,
            vec![outer.id.clone()]
        )
    });
    cx.simulate_keystrokes("escape");
    view.update(cx, |view, _| {
        assert!(view.vector_scene_active());
        assert!(
            view.vector_draft
                .as_ref()
                .unwrap()
                .scene
                .as_ref()
                .unwrap()
                .isolation
                .is_empty()
        );
    });
}

#[gpui_kit::test]
fn grid_repeat_spacing_changes_undo_and_cancel_without_touching_originals(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    let before = snapshot(&view, cx);
    let depth = view.update(cx, |v, _| v.editor.undo_depth());
    for (columns, spacing) in [(3, 9), (2, 14)] {
        view.update_in(cx, |v, window, cx| {
            for (index, value) in [(20, columns), (21, 1), (22, spacing)] {
                v.detail_inputs[index].update(cx, |field, cx| {
                    field.set_value(value.to_string(), window, cx)
                });
            }
            v.command("vector-repeat-grid", window, cx);
        });
        cx.run_until_parked();
        draw(cx);
        let preview = snapshot(&view, cx);
        assert_eq!(&preview.objects[..3], &before.objects);
        assert_eq!(preview.objects.len(), columns + 2);
        for (i, copy) in preview.objects[3..].iter().enumerate() {
            assert_eq!(
                copy.path.bounds().unwrap().0.x - before.objects[0].path.bounds().unwrap().0.x,
                ((i + 1) * spacing) as f32
            );
        }
        if columns == 3 {
            cx.simulate_keystrokes("ctrl-z");
            assert_eq!(snapshot(&view, cx), before);
        }
    }
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    view.update(cx, |v, _| {
        assert!(!v.vector_scene_active());
        assert_eq!(v.editor.undo_depth(), depth);
    });
}

#[gpui_kit::test]
fn keyboard_edits_curve_handles_independently_with_undo(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    view.update_in(cx, |v, w, cx| {
        v.set_scene_mode(scene::SceneMode::Nodes, w, cx);
        v.vector_draft.as_mut().unwrap().selected = Some((0, 0));
        v.focus.focus(w, cx);
    });
    let base = snapshot(&view, cx);
    cx.simulate_keystrokes("alt-right");
    let first = snapshot(&view, cx);
    let anchor = &first.objects[0].path.subpaths[0].anchors[0];
    assert_eq!(anchor.outgoing.unwrap().x, anchor.position.x + 1.);
    cx.simulate_keystrokes("alt-shift-down");
    let second = snapshot(&view, cx);
    let changed = &second.objects[0].path.subpaths[0].anchors[0];
    assert_eq!(changed.outgoing, anchor.outgoing);
    assert_eq!(changed.incoming.unwrap().y, anchor.position.y + 1.);
    cx.simulate_keystrokes("ctrl-z");
    assert_eq!(snapshot(&view, cx), first);
    cx.simulate_keystrokes("ctrl-z");
    assert_eq!(snapshot(&view, cx), base);
}

#[gpui_kit::test]
fn desktop_palette_commands_align_isolate_and_rasterize(cx: &mut TestAppContext) {
    let (view, cx) = open(cx);
    let run = |cx: &mut VisualTestContext, id: &'static str| {
        cx.update(|window, cx| {
            view.update(cx, |v, cx| {
                assert_eq!(v.command_search_unavailable(id), None, "{id}");
                v.command(id, window, cx);
            })
        });
        cx.run_until_parked();
    };
    run(cx, "vector-same-opacity");
    assert_eq!(chosen(&view, cx), vec![0, 1, 2]);
    run(cx, "vector-align-left");
    let aligned = snapshot(&view, cx);
    let pos = |i: usize| aligned.objects[i].path.subpaths[0].anchors[0].position;
    assert_eq!(pos(0).x, pos(1).x);
    assert_eq!(pos(1).x, pos(2).x);
    run(cx, "vector-align-bottom");
    let aligned = snapshot(&view, cx);
    let y = |i: usize| aligned.objects[i].path.subpaths[0].anchors[0].position.y;
    assert_eq!(y(0), y(1));
    run(cx, "vector-group");
    assert_eq!(snapshot(&view, cx).objects[0].groups.len(), 1);
    run(cx, "vector-isolate-group");
    view.update(cx, |v, _| {
        assert_eq!(
            v.vector_draft
                .as_ref()
                .unwrap()
                .scene
                .as_ref()
                .unwrap()
                .isolation
                .len(),
            1
        )
    });
    run(cx, "vector-isolation-exit");
    run(cx, "vector-ungroup");
    assert!(
        snapshot(&view, cx)
            .objects
            .iter()
            .all(|o| o.groups.is_empty())
    );
    draw(cx);
    click_id(cx, "scene-done");
    cx.run_until_parked();
    view.update(cx, |v, _| {
        assert!(v.selected_vector_artwork());
        assert_eq!(v.command_search_unavailable("vector-export-svg"), None);
    });
    run(cx, "rasterize");
    view.update(cx, |v, _| {
        assert!(!v.selected_vector_artwork());
    });
    run(cx, "undo");
    run(cx, "edit-object");
    view.update(cx, |v, _| assert!(v.vector_scene_active()));
}
