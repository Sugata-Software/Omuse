use omuse::{
    document,
    editor::Editor,
    model::Document,
    svg_metadata,
    vector_path::{Anchor, FillRule, Point, StrokeStyle, Subpath, VectorPath},
    vector_repeat::{self, RepeatSpec},
    vector_scene::{
        GradientFill, GradientKind, GradientMethod, GradientSpread, GradientStop, TextOnPath,
        TextPathAlignment, VectorObject, VectorScene, text,
    },
    vector_scene_ops,
    vector_svg_scene::{decode_scene_with_report, encode_scene},
};
use std::sync::atomic::AtomicBool;

fn svg(body: &str) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:i="{}" xmlns:s="{}" width="32" height="24">{body}</svg>"#,
        svg_metadata::INKSCAPE,
        svg_metadata::SODIPODI
    )
}

fn curved_text_scene(words: &str) -> VectorScene {
    let guide = VectorPath {
        fill_rule: FillRule::NonZero,
        subpaths: vec![Subpath {
            closed: false,
            anchors: vec![
                Anchor {
                    position: Point { x: 20., y: 80. },
                    incoming: None,
                    outgoing: Some(Point { x: 600., y: 20. }),
                },
                Anchor {
                    position: Point { x: 2000., y: 80. },
                    incoming: Some(Point { x: 1400., y: 20. }),
                    outgoing: None,
                },
            ],
        }],
    };
    let recipe = TextOnPath {
        text: words.into(),
        font_family: "Outfit".into(),
        font_size: 18.,
        letter_spacing: 0.,
        start_offset: 0.,
        alignment: TextPathAlignment::Start,
        guide: guide.clone(),
        transform: [1., 0., 0., 1., 0., 0.],
        resolved_fonts: Vec::new(),
    };
    let object = VectorObject::new(
        "Editable curved headline",
        guide,
        Some([190, 60, 30, 255]),
        None,
    );
    let object = text::update_object(&object, &recipe, &AtomicBool::new(false)).unwrap();
    VectorScene {
        // Retained text requires v4. Plain v6 scenes are intentionally saved
        // as v5 for compatibility; that version policy is not geometry drift.
        version: omuse::vector_scene::VECTOR_SCENE_TEXT_VERSION,
        width: 2048,
        height: 128,
        objects: vec![object],
    }
}

#[test]
fn outlined_curved_text_names_survive_svg_and_native_roundtrips_without_changing_artwork() {
    let words = "Café Grüße & <Omuse> \"Muse\" 'Olá' data: url(x)";
    let scene = curved_text_scene(words);
    let original = scene.clone();
    let encoded = encode_scene(&scene).unwrap();
    let xml = roxmltree::Document::parse(&encoded).unwrap();
    let node = xml
        .descendants()
        .find(|node| node.has_tag_name("path") && node.attribute("role").is_some())
        .unwrap();
    assert_eq!(node.attribute("aria-label"), Some(words));
    assert_eq!(node.attribute("role"), Some("img"));
    assert_eq!(
        node.attribute("data-name"),
        Some("Editable curved headline")
    );
    assert!(!encoded.contains("<text"));
    assert!(
        encoded.contains("&amp;")
            && encoded.contains("&lt;Omuse&gt;")
            && encoded.contains("&quot;")
    );
    assert_eq!(
        scene, original,
        "SVG export must not mutate retained text or geometry"
    );

    let imported = decode_scene_with_report(encoded.as_bytes()).unwrap();
    assert!(imported.warnings.is_empty(), "{:?}", imported.warnings);
    assert_eq!(imported.scene.objects[0].name, scene.objects[0].name);
    assert!(
        imported.scene.objects[0].text_path.is_none(),
        "SVG remains outlined artwork, not a fabricated live text recipe"
    );
    assert_eq!(
        imported.scene.objects[0]
            .svg_metadata
            .iter()
            .find(|a| a.name == "aria-label")
            .unwrap()
            .value,
        words
    );
    let cancel = AtomicBool::new(false);
    assert_eq!(
        scene.render(&cancel).unwrap(),
        imported.scene.render(&cancel).unwrap()
    );
    let reencoded = encode_scene(&imported.scene).unwrap();
    let again = decode_scene_with_report(reencoded.as_bytes())
        .unwrap()
        .scene;
    assert_eq!(
        again.objects[0].svg_metadata,
        imported.scene.objects[0].svg_metadata
    );

    for (name, source) in [
        ("Live text", &scene),
        ("Imported outlines", &imported.scene),
    ] {
        let mut editor = Editor::new(Document::new(source.width, source.height));
        let id = editor
            .insert_vector_scene(
                name,
                editor.revision(),
                source.clone(),
                source.render(&cancel).unwrap(),
            )
            .unwrap();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Accessible.omuse");
        document::save(&editor.document, &path).unwrap();
        let reopened = document::open(&path).unwrap();
        assert!(
            reopened.find_layer(&id).unwrap().vector_scene.as_deref() == Some(source),
            "{name}: native roundtrip changed retained scene geometry, text or metadata"
        );
    }
}

#[test]
fn accessibility_is_derived_only_from_visible_retained_text_and_updates_stale_labels() {
    let mut scene = curved_text_scene("Real retained words");
    scene.version = omuse::vector_scene::VECTOR_SCENE_QUALITY_VERSION;
    let object = &mut scene.objects[0];
    object.svg_metadata.push(
        svg_metadata::from_xml(None, None, "aria-label", "Old words")
            .unwrap()
            .unwrap(),
    );
    let encoded = encode_scene(&scene).unwrap();
    assert!(encoded.contains("aria-label=\"Real retained words\""));
    assert!(!encoded.contains("Old words"));
    assert_eq!(scene.objects[0].svg_metadata[0].value, "Old words");
    scene.objects[0].svg_metadata.clear();
    scene.objects[0].visible = false;
    assert!(!encode_scene(&scene).unwrap().contains("aria-label"));
    scene.objects[0].visible = true;
    scene.objects[0].opacity = 0.;
    assert!(!encode_scene(&scene).unwrap().contains("aria-label"));
    scene.objects[0].opacity = 1.;
    scene.objects[0].text_path = None;
    scene.objects[0].name = "Name is not proof of text".into();
    assert!(!encode_scene(&scene).unwrap().contains("aria-label"));
    let mut scene = curved_text_scene("Words");
    for invalid in ["", "   "] {
        scene.objects[0].text_path.as_mut().unwrap().text = invalid.into();
        assert!(
            encode_scene(&scene).is_err(),
            "empty retained recipes must be rejected"
        );
    }
}

#[test]
fn transparent_text_paints_do_not_generate_names_and_authored_labels_are_preserved() {
    let mut scene = curved_text_scene("Visible retained words");
    let cancel = AtomicBool::new(false);
    scene.objects[0].fill = Some([190, 60, 30, 0]);
    assert!(scene.render(&cancel).unwrap().pixels().all(|p| p[3] == 0));
    assert!(!encode_scene(&scene).unwrap().contains("aria-label"));
    scene.objects[0].fill = None;
    scene.objects[0].stroke = Some(StrokeStyle {
        width: 1.,
        color: [190, 60, 30, 0],
    });
    assert!(scene.render(&cancel).unwrap().pixels().all(|p| p[3] == 0));
    assert!(!encode_scene(&scene).unwrap().contains("aria-label"));
    scene.objects[0].stroke.as_mut().unwrap().color[3] = 255;
    assert!(
        encode_scene(&scene)
            .unwrap()
            .contains("aria-label=\"Visible retained words\"")
    );
    scene.objects[0].stroke.as_mut().unwrap().width = 0.;
    assert!(
        encode_scene(&scene).is_err(),
        "zero-width strokes are invalid native artwork"
    );
    scene.objects[0].stroke = None;
    assert!(
        encode_scene(&scene).is_err(),
        "objects without any paint are invalid native artwork"
    );

    scene.objects[0].fill = Some([190, 60, 30, 255]);
    scene.objects[0].fill_gradient = Some(GradientFill {
        kind: GradientKind::Linear {
            start: Point { x: 20., y: 0. },
            end: Point { x: 2000., y: 0. },
        },
        stops: vec![
            GradientStop {
                offset: 0.,
                color: [190, 60, 30, 0],
            },
            GradientStop {
                offset: 1.,
                color: [30, 60, 190, 0],
            },
        ],
        spread: GradientSpread::Pad,
        transform: [1., 0., 0., 1., 0., 0.],
        method: GradientMethod::Classic,
        dither: false,
    });
    assert!(scene.render(&cancel).unwrap().pixels().all(|p| p[3] == 0));
    assert!(
        !encode_scene(&scene).unwrap().contains("aria-label"),
        "a gradient replaces the opaque solid fallback"
    );
    scene.objects[0].fill_gradient.as_mut().unwrap().stops[1].color[3] = 255;
    assert!(
        encode_scene(&scene)
            .unwrap()
            .contains("aria-label=\"Visible retained words\"")
    );
    scene.objects[0].fill_gradient.as_mut().unwrap().stops[1].color[3] = 0;
    scene.objects[0].stroke = Some(StrokeStyle {
        width: 1.,
        color: [190, 60, 30, 255],
    });
    assert!(
        encode_scene(&scene)
            .unwrap()
            .contains("aria-label=\"Visible retained words\"")
    );

    scene.objects[0].stroke = None;
    scene.version = omuse::vector_scene::VECTOR_SCENE_QUALITY_VERSION;
    scene.objects[0].svg_metadata = vec![
        svg_metadata::from_xml(None, None, "aria-label", "Author supplied description")
            .unwrap()
            .unwrap(),
    ];
    let encoded = encode_scene(&scene).unwrap();
    assert!(encoded.contains("aria-label=\"Author supplied description\""));
    assert!(!encoded.contains("aria-label=\"Visible retained words\""));
    assert_eq!(
        scene.objects[0].svg_metadata[0].value,
        "Author supplied description"
    );
}

#[test]
fn accessible_metadata_is_inert_bounded_and_export_enforces_combined_budgets() {
    let words = "🌈".repeat(512);
    let imported = decode_scene_with_report(
        svg(&format!(
            "<rect width='8' height='8' role='img' aria-label='{words}'/>"
        ))
        .as_bytes(),
    )
    .unwrap()
    .scene;
    assert_eq!(imported.objects[0].svg_metadata[1].value, words);
    assert!(
        decode_scene_with_report(
            svg(&format!(
                "<rect width='8' height='8' aria-label='{}'/> ",
                "🌈".repeat(513)
            ))
            .as_bytes()
        )
        .is_err()
    );
    for role in ["button", "link", "img button"] {
        assert!(
            decode_scene_with_report(
                svg(&format!("<rect width='8' height='8' role='{role}'/>")).as_bytes()
            )
            .is_err()
        );
    }
    let mut scene = curved_text_scene("Bounded words");
    scene.version = omuse::vector_scene::VECTOR_SCENE_QUALITY_VERSION;
    scene.objects[0].svg_metadata = (0..15)
        .map(|i| {
            svg_metadata::from_xml(None, None, &format!("data-tag-{i}"), "ok")
                .unwrap()
                .unwrap()
        })
        .collect();
    scene.validate().unwrap();
    assert!(
        encode_scene(&scene).is_err(),
        "generated labels count toward the 16-attribute admission budget"
    );
    scene.objects[0].svg_metadata.clear();
    scene.objects[0].text_path.as_mut().unwrap().text = "🌈".repeat(512);
    let encoded = encode_scene(&scene).unwrap();
    assert!(
        encoded.contains(&words),
        "complete Unicode source must not be truncated"
    );
    decode_scene_with_report(encoded.as_bytes()).unwrap();
    scene.objects = (0..33)
        .map(|_| {
            let mut object = scene.objects[0].clone();
            object.id = uuid::Uuid::new_v4().to_string();
            object
        })
        .collect();
    scene.validate().unwrap();
    assert!(
        encode_scene(&scene)
            .unwrap_err()
            .to_string()
            .contains("64 KiB")
    );
}
fn source() -> String {
    svg(
        r##"<rect id="source" x="2" y="3" width="12" height="10" fill="#c04020" i:label="Hero &amp; headline" s:docname="Studio.svg" data-tag="campaign-01"/>"##,
    )
}

#[test]
fn leaf_metadata_survives_svg_native_group_copy_and_undo_without_changing_pixels() {
    let imported = decode_scene_with_report(source().as_bytes()).unwrap();
    assert!(imported.warnings.is_empty(), "{:?}", imported.warnings);
    let scene = imported.scene;
    assert!(scene.has_extended_metadata());
    assert_eq!(scene.version, 6);
    assert_eq!(scene.objects[0].svg_metadata.len(), 3);
    let cancel = AtomicBool::new(false);
    let clean = decode_scene_with_report(
        svg(r##"<rect x="2" y="3" width="12" height="10" fill="#c04020"/>"##).as_bytes(),
    )
    .unwrap()
    .scene;
    assert_eq!(
        scene.render(&cancel).unwrap(),
        clean.render(&cancel).unwrap()
    );
    let encoded = encode_scene(&scene).unwrap();
    let reopened = decode_scene_with_report(encoded.as_bytes()).unwrap().scene;
    assert_eq!(
        reopened.objects[0].svg_metadata,
        scene.objects[0].svg_metadata
    );
    assert_eq!(
        reopened.render(&cancel).unwrap(),
        scene.render(&cancel).unwrap()
    );
    let repeated = vector_repeat::generate(
        &scene.objects,
        &RepeatSpec::Grid {
            columns: 2,
            rows: 1,
            column_step: Point { x: 14., y: 0. },
            row_step: Point { x: 0., y: 0. },
        },
        "cdce0494-0321-4f6d-9917-71e75b53b3b5",
        &cancel,
    )
    .unwrap();
    assert_eq!(repeated.objects.len(), 2);
    assert!(
        repeated
            .objects
            .iter()
            .all(|object| object.svg_metadata == scene.objects[0].svg_metadata)
    );
    let mut copied = scene.clone();
    copied.objects = repeated.objects;
    let (grouped, _) = vector_scene_ops::group(&copied, &[0, 1], "Campaign").unwrap();
    assert!(
        grouped
            .objects
            .iter()
            .all(|object| object.svg_metadata == scene.objects[0].svg_metadata)
    );
    let mut editor = Editor::new(Document::new(32, 24));
    let id = editor
        .insert_vector_scene(
            "Metadata",
            editor.revision(),
            scene.clone(),
            scene.render(&cancel).unwrap(),
        )
        .unwrap();
    editor
        .replace_vector_scene(
            &id,
            editor.revision(),
            grouped.clone(),
            grouped.render(&cancel).unwrap(),
        )
        .unwrap();
    assert!(editor.undo());
    assert_eq!(
        editor
            .document
            .find_layer(&id)
            .unwrap()
            .vector_scene
            .as_deref(),
        Some(&scene)
    );
    assert!(editor.redo());
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Metadata.omuse");
    document::save(&editor.document, &path).unwrap();
    let manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(path.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(manifest["version"], 18);
    let document = document::open(&path).unwrap();
    assert_eq!(
        document.find_layer(&id).unwrap().vector_scene.as_deref(),
        Some(&grouped)
    );
}

#[test]
fn root_and_group_metadata_has_explicit_conversion_notices() {
    let input = source()
        .replace(
            "width=\"32\"",
            "i:version=\"1.4\" s:docname=\"Original.svg\" width=\"32\"",
        )
        .replace("<rect", "<g i:groupmode=\"layer\" i:label=\"Layer\"><rect")
        .replace("</svg>", "</g></svg>");
    let imported = decode_scene_with_report(input.as_bytes()).unwrap();
    assert!(
        imported
            .warnings
            .iter()
            .any(|notice| notice.contains("root, groups"))
    );
    assert_eq!(imported.scene.objects[0].svg_metadata.len(), 3);
    assert_eq!(
        imported.scene.objects[0].svg_metadata[0].value,
        "Hero & headline"
    );
}

#[test]
fn metadata_never_admits_events_foreign_elements_resources_or_geometry_recipes() {
    for attributes in [
        "i:original-d=\"M0 0H2V2Z\"",
        "i:href=\"file:///tmp/a\"",
        "onclick=\"alert(1)\"",
        "data-onload=\"alert(1)\"",
        "data-href=\"https://example.org/a\"",
        "data-tag=\"url(https://example.org/a)\"",
        "data-tag=\"javascript:alert(1)\"",
        "data-tag=\"@import a\"",
        "xmlns:q=\"https://unknown.example/ns\" q:label=\"x\"",
    ] {
        let input = svg(&format!("<rect width=\"8\" height=\"8\" {attributes}/>"));
        assert!(
            decode_scene_with_report(input.as_bytes()).is_err(),
            "{attributes}"
        );
    }
    assert!(
        decode_scene_with_report(
            svg("<i:foreign><rect width='8' height='8'/></i:foreign>").as_bytes()
        )
        .is_err()
    );
    assert!(
        decode_scene_with_report(
            source()
                .replace("<svg ", "<!DOCTYPE svg [<!ENTITY x 'hidden'>]><svg ")
                .as_bytes()
        )
        .is_err()
    );
}

#[test]
fn metadata_budget_and_native_version_guards_hold_before_publication() {
    let too_long = svg(&format!(
        "<rect width='8' height='8' data-tag='{}'/>",
        "x".repeat(svg_metadata::MAX_VALUE_BYTES + 1)
    ));
    assert!(decode_scene_with_report(too_long.as_bytes()).is_err());
    let many = (0..17)
        .map(|i| format!(" data-key-{i}='value'"))
        .collect::<String>();
    assert!(
        decode_scene_with_report(svg(&format!("<rect width='8' height='8'{many}/>")).as_bytes())
            .is_err()
    );
    let bytes = (0..5)
        .map(|i| format!(" data-key-{i}='{}'", "v".repeat(900)))
        .collect::<String>();
    assert!(
        decode_scene_with_report(svg(&format!("<rect width='8' height='8'{bytes}/>")).as_bytes())
            .is_err()
    );
    let body = (0..74)
        .map(|_| {
            format!(
                "<rect width='8' height='8' data-tag='{}'/>",
                "v".repeat(900)
            )
        })
        .collect::<String>();
    let error = decode_scene_with_report(svg(&body).as_bytes())
        .err()
        .expect("document-wide metadata must be rejected");
    assert!(error.to_string().contains("64 KiB"), "{error:#}");
    let mut scene = decode_scene_with_report(source().as_bytes()).unwrap().scene;
    scene.version = 5;
    assert!(scene.validate().is_err());
    scene.objects[0].svg_metadata.clear();
    scene.version = 1;
    scene.validate().unwrap();
    let encoded = serde_json::to_string(&scene).unwrap();
    assert!(!encoded.contains("svg_metadata"));
}
