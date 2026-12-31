//! Illustrator-style jobs through the production document and export APIs.
use anyhow::Result;
use omuse::{
    boards::{self, Unit},
    create_project::Project,
    document, image_trace,
    model::Document,
    objects::{self, LiveShapeKind, LiveShapeStyle, LiveTextStyle, ObjectPoint},
    raster,
};
use std::sync::atomic::AtomicBool;
fn brand() -> Result<Document> {
    let mut d = Document::new(400, 240);
    d.layers.clear();
    d.background = [0; 4];
    d.metadata["resolution"] = serde_json::json!(144);
    d.layers.push(objects::live_shape_layer(
        "Mark",
        ObjectPoint { x: 28., y: 30. },
        92,
        92,
        LiveShapeStyle {
            kind: LiveShapeKind::Ellipse,
            red: 1.,
            green: 0.25,
            blue: 0.,
            corner_radius: 0.,
            line_width: None,
            start: None,
            end: None,
        },
    )?);
    d.layers.push(objects::live_text_layer(
        "Wordmark",
        ObjectPoint { x: 20., y: 130. },
        LiveTextStyle {
            content: "MUSE".into(),
            font_size: 42.,
            red: 0.1,
            green: 0.1,
            blue: 0.25,
            ..Default::default()
        },
    )?);
    Ok(d)
}
#[test]
fn logo_outlines_and_web_sizes() -> Result<()> {
    let mut d = brand()?;
    let png = boards::web_png(&d, 1)?;
    let rendered = image::load_from_memory(&png)?.into_rgba8();
    assert!(rendered.get_pixel(74, 76)[1] < 80);
    assert!(
        rendered
            .enumerate_pixels()
            .filter(|(_, y, c)| *y > 130 && c[0] < 100 && c[3] > 200)
            .count()
            > 100
    );
    for l in &mut d.layers {
        boards::outline_layer(l)?;
        assert!(l.vector_scene.is_some());
    }
    let svg = boards::page_svg(&d)?;
    assert!(!svg.contains("<image"));
    let mut p = Project::new("Logo", d);
    let dir = tempfile::tempdir()?;
    let prefix = dir.path().join("Brand");
    assert_eq!(boards::batch(&mut p, &prefix, true)?, 3);
    assert!(boards::batch(&mut p, &prefix, true).is_err());
    for i in 1..=3 {
        assert_eq!(
            image::image_dimensions(dir.path().join(format!("Brand-01-Page-1@{i}x.png")))?,
            (400 * i, 240 * i)
        );
    }
    Ok(())
}
#[test]
fn identity_card_flyer_label_and_print() -> Result<()> {
    let mut p = Project::new("Stationery", brand()?);
    let first = p.active_page_id().to_string();
    let back = p.duplicate_page(&first)?;
    let mm = |v: &str| Unit::Mm.pixels(v, 300.).unwrap();
    assert_eq!(mm("210"), 2480);
    assert_eq!(Unit::Inch.pixels("1", 300.)?, Unit::Pt.pixels("72", 300.)?);
    let a4 = p.add_blank_page("A4 flyer", mm("210"), mm("297"))?;
    let label = p.add_blank_page("Product label", mm("65"), mm("40"))?;
    for id in [&a4, &label] {
        let d = p.page_document_mut(id)?;
        d.metadata["resolution"] = serde_json::json!(300);
        d.layers.clear();
        d.background = [0; 4];
    }
    let layer = p.page_document(&first)?.layers[0].id.clone();
    for id in [&a4, &label] {
        boards::copy_to(&mut p, &first, id, &layer, Some((160., 160.)), false)?;
    }
    boards::change_swatch(&mut p, "Accent", [255, 64, 0, 255])?;
    let token = format!("{}/Accent", p.active_brand_id.as_ref().unwrap());
    for id in [&first, &back] {
        p.page_document_mut(id)?.layers[0].metadata["omuseSwatch"] = serde_json::json!(token)
    }
    assert_eq!(
        boards::change_swatch(&mut p, "Accent", [16, 128, 64, 255])?,
        2
    );
    p.metadata
        .artboard_positions
        .insert(back.clone(), [500, -10]);
    let temp = tempfile::tempdir()?;
    let dir = std::env::var_os("OMUSE_BOARD_EVIDENCE")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| temp.path().to_path_buf());
    let path = dir.join("Brand.omuse");
    p.save(&path)?;
    let mut p = Project::open(&path)?;
    assert_eq!(p.metadata.artboard_positions[&back], [500, -10]);
    let ids = p.page_ids();
    assert_eq!(ids.len(), 4);
    boards::export(&mut p, &ids, &dir.join("Stationery.pdf"))?;
    assert_eq!(boards::batch(&mut p, &dir.join("Brand"), false)?, 4);
    assert!(raster::composite(p.page_document(&first)?).get_pixel(74, 76)[1] > 100);
    Ok(())
}
#[test]
fn svg_icons_and_small_png_trace() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let path = tmp.path().join("icon.svg");
    std::fs::write(
        &path,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64"><rect x="8" y="8" width="48" height="48" fill="#161b29"/><circle cx="32" cy="32" r="14" fill="#ff7043"/></svg>"##,
    )?;
    let mut d = document::open(&path)?;
    assert_eq!(d.layers[0].vector_scene.as_ref().unwrap().objects.len(), 2);
    boards::apply_color(&mut d.layers[0], [15, 45, 117, 255])?;
    let path = tmp.path().join("icons.omuse");
    document::save(&d, &path)?;
    let d = document::open(&path)?;
    assert_eq!(
        d.layers[0].vector_scene.as_ref().unwrap().objects[0].fill,
        Some([15, 45, 117, 255])
    );
    let png = boards::web_png(&d, 1)?;
    let data = image::load_from_memory(&png)?.into_rgba8();
    let result = image_trace::trace(&data, &Default::default(), &AtomicBool::new(false))?;
    assert!(!result.scene.objects.is_empty());
    let mut p = Project::new("Icons", d);
    let first = p.active_page_id().to_owned();
    for x in [100, 200] {
        let id = p.duplicate_page(&first)?;
        p.metadata.artboard_positions.insert(id, [x, 0]);
    }
    assert_eq!(boards::snap(&p, &first, 299., 2., 4.).0, [300., 0.]);
    Ok(())
}

#[test]
fn swatch_changes_only_linked_svg_fills() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let path = temp.path().join("badge.svg");
    std::fs::write(
        &path,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100"><rect width="100" height="100" fill="#222222"/><circle cx="50" cy="50" r="24" fill="#ff0000"/></svg>"##,
    )?;
    let mut p = Project::new("Logo", boards::open_svg(&path)?);
    boards::change_swatch(&mut p, "Accent", [22, 11, 88, 255])?;
    let token = format!("{}/Accent", p.active_brand_id.as_ref().unwrap());
    let layer = &mut p.active_document_mut()?.layers[0];
    assert!(boards::link_color(layer, None, [22, 11, 88, 255], &token).is_err());
    boards::link_color(layer, Some([255, 0, 0, 255]), [22, 11, 88, 255], &token)?;
    let package = temp.path().join("Identity.omuse");
    p.save(&package)?;
    let mut p = Project::open(&package)?;
    assert_eq!(
        boards::change_swatch(&mut p, "Accent", [11, 22, 33, 255])?,
        1
    );
    let artwork = p.active_document()?.layers[0]
        .vector_scene
        .as_ref()
        .unwrap();
    assert_eq!(artwork.objects[0].fill, Some([34, 34, 34, 255]));
    assert_eq!(artwork.objects[1].fill, Some([11, 22, 33, 255]));
    Ok(())
}
#[test]
fn mixed_type_and_kerning_survive_save_and_outline() -> Result<()> {
    let mut d = brand()?;
    let l = &mut d.layers[1];
    let mut t = objects::live_text(l)?.unwrap();
    objects::apply_rich_text_patch(
        &mut t,
        0..1,
        objects::RichTextPatch {
            font_size: Some(48.),
            weight: Some(700),
            italic: Some(true),
            tracking: Some(-1.5),
            color: Some([1., 0., 0., 1.]),
            ..Default::default()
        },
    )?;
    objects::set_live_text(l, t.clone())?;
    let temp = tempfile::tempdir()?;
    let path = temp.path().join("Type.omuse");
    document::save(&d, &path)?;
    let d = document::open(&path)?;
    assert_eq!(objects::live_text(&d.layers[1])?, Some(t));
    assert!(boards::page_svg(&d)?.contains("#ff0000"));
    assert!(!boards::outlines(&d.layers[1])?.objects.is_empty());
    Ok(())
}
#[test]
#[ignore = "Local Poppler investigation using only generated PDF artwork"]
fn investigate_editable_pdf_import() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let pdf = temp.path().join("source.pdf");
    let mut p = Project::new("Proof", brand()?);
    let first = p.active_page_id().to_string();
    p.duplicate_page(&first)?;
    let ids = p.page_ids();
    boards::export(&mut p, &ids, &pdf)?;
    let before = std::fs::read(&pdf)?;
    let ai = temp.path().join("Artwork.AI");
    std::fs::write(&ai, &before)?;
    let (first, boards) = omuse::pdf_import::open(&ai, &AtomicBool::new(false))?;
    assert!(first.layers[0].name.contains("Illustrator"));
    assert!(first.layers[0].vector_scene.is_some());
    assert_eq!(boards.unwrap().page_ids().len(), 2);
    assert!(
        document::open(&ai)
            .err()
            .unwrap()
            .to_string()
            .contains("full project")
    );
    let single = temp.path().join("one.pdf");
    boards::export(&mut p, &ids[..1], &single)?;
    assert!(document::open(&single)?.layers[0].vector_scene.is_some());
    assert_eq!(before, std::fs::read(&ai)?);
    let (doc, mut project) = omuse::pdf_import::open(&pdf, &AtomicBool::new(false))?;
    assert_eq!(doc.width, 400);
    assert_eq!(project.as_ref().unwrap().page_ids().len(), 2);
    assert!(doc.layers[0].vector_scene.as_ref().unwrap().objects.len() >= 2);
    let package = temp.path().join("PDF.omuse");
    project.as_mut().unwrap().save(&package)?;
    assert_eq!(Project::open(&package)?.page_ids().len(), 2);
    assert_eq!(before, std::fs::read(&pdf)?);
    assert!(omuse::pdf_import::open(&pdf, &AtomicBool::new(true)).is_err());
    Ok(())
}

#[test]
fn web_export_matches_visible_layer_order_and_prevents_overwrite() -> Result<()> {
    let mut doc = brand()?;
    let mut top = doc.layers[0].clone();
    top.id = uuid::Uuid::new_v4().to_string().to_uppercase();
    top.offset_x += 12.;
    top.opacity = 0.5;
    boards::apply_color(&mut top, [0, 0, 255, 255])?;
    doc.layers.push(top);
    let expected = raster::composite(&doc);
    let actual = image::load_from_memory(&boards::web_png(&doc, 1)?)?.into_rgba8();
    for (a, b) in actual
        .get_pixel(78, 72)
        .0
        .into_iter()
        .zip(expected.get_pixel(78, 72).0)
    {
        assert!(a.abs_diff(b) < 3, "{a} vs {b}")
    }
    let mut p = Project::new("Layered", doc);
    let ids = p.page_ids();
    let temp = tempfile::tempdir()?;
    let file = temp.path().join("old.pdf");
    std::fs::write(&file, b"keep")?;
    assert!(boards::export(&mut p, &ids, &file).is_err());
    assert_eq!(std::fs::read(file)?, b"keep");
    Ok(())
}
#[test]
fn smart_spacing_and_transfer_between_boards() -> Result<()> {
    let (xy, _, gaps) = boards::align_bounds(
        [199., 12., 80., 80.],
        &[[0., 10., 80., 80.], [100., 10., 80., 80.]],
        4.,
    );
    assert_eq!(xy, [200., 10.]);
    assert_eq!(gaps[0], Some(20.));
    let mut p = Project::new("Copy", brand()?);
    let a = p.active_page_id().to_string();
    let b = p.add_blank_page("Another", 400, 240)?;
    let l = p.page_document(&a)?.layers[0].id.clone();
    let id = boards::copy_to(&mut p, &a, &b, &l, Some((90., 90.)), true)?;
    assert!(p.page_document(&a)?.find_layer(&l).is_none());
    assert!(objects::live_shape(p.page_document(&b)?.find_layer(&id).unwrap())?.is_some());
    Ok(())
}

#[test]
fn cairo_clip_retains_geometry_and_ignores_trailing_move() -> Result<()> {
    let svg=br##"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="50"><defs><clipPath id="a"><path clip-rule="nonzero" d="M 0 0 L 40 0 L 40 50 L 0 50 Z M 0 0"/></clipPath></defs><g clip-path="url(#a)"><rect width="80" height="50" fill="#ed5232"/></g></svg>"##;
    let scene = omuse::vector_svg_scene::decode_scene(svg)?;
    let pixels = scene.render(&AtomicBool::new(false))?;
    assert_eq!(pixels.get_pixel(10, 15)[3], 255);
    assert_eq!(pixels.get_pixel(65, 15)[3], 0);
    Ok(())
}

#[test]
fn svg_size_survives_native_save_and_two_vector_round_trips() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let file = dir.path().join("label.svg");
    for (i, (width, height, mm)) in [
        ("90mm", "55mm", [90., 55.]),
        ("21cm", "29.7cm", [210., 297.]),
        ("2in", "1in", [50.8, 25.4]),
        ("144pt", "72pt", [50.8, 25.4]),
    ]
    .into_iter()
    .enumerate()
    {
        std::fs::write(
            &file,
            format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 540 280"><circle cx="270" cy="140" r="100" fill="#aa22dd"/></svg>"##
            ),
        )?;
        let mut doc = boards::open_svg(&file)?;
        let grid = (doc.width, doc.height);
        let master = dir.path().join(format!("file{i}.omuse"));
        document::save(&doc, &master)?;
        doc = document::open(&master)?;
        for _ in 0..2 {
            assert!(doc.layers[0].vector_scene.is_some());
            assert_eq!(grid, (doc.width, doc.height));
            for (points, expected) in boards::page_points(&doc).into_iter().zip(mm) {
                assert!((points * 25.4 / 72. - expected).abs() < 0.001);
            }
            let svg = boards::page_svg(&doc)?;
            assert!(svg.contains("mm\"") && svg.contains("viewBox"));
            std::fs::write(&file, svg)?;
            doc = boards::open_svg(&file)?;
        }
        doc.width += 7;
        assert_eq!(boards::page_points(&doc)[0], doc.width as f64 * 72. / 96.);
    }
    Ok(())
}

#[test]
fn external_svg_preserves_pixel_only_and_high_resolution_views() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("screen.svg");
    for attrs in [r#"width="72px" height="48px""#, r#"viewBox="0 0 72 48""#] {
        std::fs::write(
            &path,
            format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" {attrs}><rect width="60" height="40"/></svg>"#
            ),
        )?;
        let mut doc = boards::open_svg(&path)?;
        assert_eq!((doc.width, doc.height), (72, 48));
        assert!(!boards::page_svg(&doc)?.contains("mm\""));
        doc.metadata["resolution"] = serde_json::json!(300);
        let mut project = Project::new("Test", doc);
        let base = dir.path().join(if attrs.starts_with('v') {
            "view"
        } else {
            "pixels"
        });
        boards::batch(&mut project, &base, false)?;
        let exported = base.with_file_name(format!(
            "{}-01-Page-1.svg",
            base.file_name().unwrap().to_str().unwrap()
        ));
        let again = boards::open_svg(&exported)?;
        assert_eq!((again.width, again.height), (72, 48));
        assert_eq!(raster::export_resolution(&again), 300.);
        assert_eq!(
            image::load_from_memory(&boards::web_png(&again, 3)?)?.width(),
            216
        );
    }
    Ok(())
}

#[test]
fn illustrator_legacy_input_explains_conversion_and_stays_intact() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("Legacy.AI");
    let input = b"%!PS-Adobe-3.0 EPSF-3.0";
    std::fs::write(&path, input)?;
    assert!(omuse::pdf_import::matches(&path));
    let error = omuse::pdf_import::open(&path, &AtomicBool::new(false))
        .err()
        .unwrap();
    assert!(error.to_string().contains("PDF Compatible"));
    assert_eq!(std::fs::read(&path)?, input);
    Ok(())
}

#[test]
fn auto_named_text_tracks_wording_and_custom_names_survive() -> Result<()> {
    for name in ["MUSE", "Wordmark"] {
        let mut doc = brand()?;
        doc.layers[1].name = name.to_string();
        let id = doc.layers[1].id.clone();
        let mut style = objects::live_text(&doc.layers[1])?.unwrap();
        objects::set_text_content(&mut style, "New   wording");
        let mut editor = omuse::editor::Editor::new(doc);
        assert!(editor.set_live_text(&id, style)?);
        assert_eq!(
            editor.document.layers[1].name,
            if name == "MUSE" { "New wording" } else { name }
        );
        assert!(editor.undo());
        assert_eq!(editor.document.layers[1].name, name);
    }
    Ok(())
}

#[test]
fn last_batch_name_conflict_leaves_no_earlier_exports() -> Result<()> {
    let mut p = Project::new("Campaign", brand()?);
    let first = p.active_page_id().to_string();
    p.duplicate_page(&first)?;
    for web in [false, true] {
        let dir = tempfile::tempdir()?;
        let base = dir.path().join("Launch");
        let mut files = Vec::new();
        boards::batch(&mut p, &base, web)?;
        for entry in std::fs::read_dir(dir.path())? {
            let path = entry?.path();
            std::fs::remove_file(&path)?;
            files.push(path);
        }
        assert_eq!(files.len(), if web { 6 } else { 2 });
        files.sort();
        let last = files.last().unwrap();
        std::fs::write(last, b"keep")?;
        let error = boards::batch(&mut p, &base, web).unwrap_err().to_string();
        assert!(
            error.contains(last.file_name().unwrap().to_str().unwrap()),
            "{error}"
        );
        assert_eq!(std::fs::read_dir(dir.path())?.count(), 1);
        assert_eq!(std::fs::read(last)?, b"keep");
    }
    Ok(())
}

#[test]
#[ignore = "Requires local Poppler and uses only generated artwork"]
fn illustrator_open_all_and_place_beyond_board_32() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut project = Project::new("Artwork", brand()?);
    let first = project.active_page_id().to_owned();
    for _ in 1..52 {
        project.duplicate_page(&first)?;
    }
    let ids = project.page_ids();
    let pdf = dir.path().join("collection.pdf");
    boards::export(&mut project, &ids, &pdf)?;
    let ai = pdf.with_extension("AI");
    std::fs::rename(&pdf, &ai)?;
    let before = std::fs::read(&ai)?;
    let cancel = AtomicBool::new(false);
    let (_, all) = omuse::pdf_import::open(&ai, &cancel)?;
    assert_eq!(all.unwrap().page_ids().len(), 52);
    assert!(
        document::import_image(&ai)?
            .name
            .contains("Illustrator 1 · paths")
    );
    let last = document::import_image_page(&ai, 52, &cancel)?;
    assert!(last.name.contains("Illustrator 52 · paths") && last.vector_scene.is_some());
    assert!(document::import_image_page(&ai, 53, &cancel).is_err());
    assert!(document::import_image_page(&ai, 52, &AtomicBool::new(true)).is_err());
    assert_eq!(before, std::fs::read(ai)?);
    Ok(())
}
