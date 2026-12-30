//! A reproducible multi-artboard design job. Pass a new directory for the proof.
use anyhow::{Context, Result};
use omuse::{
    boards,
    create_project::{BrandKit, BrandTextStyle, Project},
    model::Document,
    objects::{self, LiveTextStyle, ObjectPoint, RichTextPatch},
    vector_svg_scene,
};
use std::{path::PathBuf, sync::atomic::AtomicBool};
const INK: &str = "172D29";
const PAPER: &str = "FFF5DC";
const RED: &str = "ED5232";
fn colour(hex: &str) -> [u8; 4] {
    let [_, r, g, b] = u32::from_str_radix(hex, 16).unwrap().to_be_bytes();
    [r, g, b, 255]
}
fn page(w: u32, h: u32, base: &str, art: &str) -> Result<Document> {
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}"><rect width="{w}" height="{h}" fill="#{base}"/>{art}</svg>"##
    );
    let scene = vector_svg_scene::decode_scene(svg.as_bytes())?;
    let mut d = Document::new(w, h);
    let l = &mut d.layers[0];
    l.name = "Artwork".into();
    l.image = Some(scene.render(&AtomicBool::new(false))?.into());
    l.vector_scene = Some(scene.into());
    d.metadata["resolution"] = serde_json::json!(127);
    Ok(d)
}
fn type_line(
    d: &mut Document,
    content: &str,
    x: f32,
    y: f32,
    size: f32,
    hex: &str,
    bold: bool,
) -> Result<()> {
    let [r, g, b, _] = colour(hex).map(|v| v as f32 / 255.);
    let mut s = LiveTextStyle {
        content: content.into(),
        font_name: "sans-serif".into(),
        font_size: size,
        red: r,
        green: g,
        blue: b,
        ..Default::default()
    };
    if bold {
        objects::apply_rich_text_patch(
            &mut s,
            0..content.len(),
            RichTextPatch {
                weight: Some(700),
                ..Default::default()
            },
        )?;
    }
    d.layers.push(objects::live_text_layer(
        content,
        ObjectPoint {
            x: x - 12.,
            y: y - 12.,
        },
        s,
    )?);
    Ok(())
}
fn mark(x: i32, y: i32, scale: f32, c: &str) -> String {
    let petals=(0..8).map(|i|format!(r##"<ellipse cx="100" cy="48" rx="20" ry="47" transform="rotate({} 100 100)" fill="#{c}"/>"##,i*45)).collect::<String>();
    format!(r#"<g transform="translate({x} {y}) scale({scale})">{petals}</g>"#)
}
fn main() -> Result<()> {
    let dir = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .context("Pass a new proof folder")?,
    );
    std::fs::create_dir(&dir)?;
    let mut logo = page(640, 320, PAPER, &mark(34, 60, 1., RED))?;
    type_line(&mut logo, "Bloom", 252., 94., 90., INK, true)?;
    type_line(
        &mut logo,
        "F L O W E R    S T U D I O",
        260.,
        206.,
        20.,
        INK,
        false,
    )?;
    let mut p = Project::new("Bloom", logo);
    let id = p.active_page_id().to_string();
    p.set_page_name(&id, "Logo")?;
    let mut front = page(450, 275, INK, &mark(169, 42, 0.56, RED))?;
    type_line(&mut front, "Bloom", 137., 163., 48., PAPER, true)?;
    p.add_page("Card front", front)?;
    let mut back = page(450, 275, PAPER, &mark(345, 26, 0.38, RED))?;
    type_line(&mut back, "Ivy Reed", 26., 26., 36., INK, true)?;
    type_line(&mut back, "Floral designer", 28., 76., 19., INK, false)?;
    type_line(&mut back, "hello@bloom.example", 28., 193., 18., INK, false)?;
    type_line(
        &mut back,
        "Perth, Western Australia",
        28.,
        219.,
        18.,
        INK,
        false,
    )?;
    p.add_page("Card back", back)?;
    let mut label = page(340, 450, RED, &mark(60, 50, 1.1, PAPER))?;
    type_line(&mut label, "Bloom", 68., 288., 56., INK, true)?;
    type_line(&mut label, "SEASONAL BUNCH", 74., 378., 20., INK, false)?;
    p.add_page("Label", label)?;
    let mut flyer = page(1050, 1485, PAPER, &mark(132, 334, 3.92, RED))?;
    type_line(&mut flyer, "Bloom", 64., 36., 148., INK, true)?;
    type_line(
        &mut flyer,
        "FLOWER STUDIO    /    PERTH",
        74.,
        235.,
        28.,
        INK,
        false,
    )?;
    type_line(&mut flyer, "Flowers in season", 67., 1170., 90., INK, true)?;
    type_line(
        &mut flyer,
        "Fresh bunches every Saturday   ·   8 am to noon",
        73.,
        1335.,
        33.,
        INK,
        false,
    )?;
    p.add_page("A4 flyer", flyer)?;
    let mut kit = BrandKit::new("Bloom");
    kit.colors.insert("Poppy".into(), colour(RED));
    kit.text_styles.insert(
        "Heading".into(),
        BrandTextStyle {
            font: "sans-serif".into(),
            size: 48.,
            tracking: 0.,
            leading: 0.,
        },
    );
    let token = format!("{}/Poppy", p.add_brand(kit)?);
    let ids = p.page_ids();
    for (id, at) in ids
        .iter()
        .zip([[0, 0], [0, 425], [0, 805], [545, 425], [1000, 0]])
    {
        p.metadata.artboard_positions.insert(id.clone(), at);
        let l = &mut p.page_document_mut(id)?.layers[0];
        boards::link_color(l, Some(colour(RED)), colour(RED), &token)?;
    }
    let path = dir.join("Bloom.omuse");
    p.save(&path)?;
    let mut p = Project::open(&path)?;
    assert_eq!(p.page_ids(), ids);
    boards::export(&mut p, &ids, &dir.join("Bloom.pdf"))?;
    boards::batch(&mut p, &dir.join("Bloom"), false)?;
    assert_eq!(
        boards::change_swatch(&mut p, "Poppy", [55, 115, 89, 255])?,
        5
    );
    Ok(())
}
