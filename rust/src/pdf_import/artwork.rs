//! Only for SVG emitted by pdftocairo. Ordinary SVG import retains its own
//! preflight, including its prohibition on arbitrary references.
use crate::{
    boards,
    model::{Document, Layer},
    raster, svg_import, vector_svg_scene,
};
use anyhow::{Context, Result, ensure};
use image::RgbaImage;
use std::{
    collections::HashMap,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

fn parse(svg: &str) -> Result<roxmltree::Document<'_>> {
    Ok(roxmltree::Document::parse_with_options(
        svg,
        roxmltree::ParsingOptions {
            nodes_limit: 12_000,
            allow_dtd: false,
            ..Default::default()
        },
    )?)
}

// Cairo emits outlined text as a dictionary of paths and positioned uses.
// Expand only literal local glyphs, never nested use trees or external links.
pub(super) fn paths(svg: &str) -> Result<vector_svg_scene::ImportedScene> {
    if !svg.contains("<use ") || svg.contains("<image ") {
        return vector_svg_scene::decode_scene_with_report(svg.as_bytes());
    }
    const LIMIT: usize = 4 * 1024 * 1024;
    ensure!(svg.len() <= LIMIT, "Oversized glyph page");
    let xml = parse(svg)?;
    let mut glyphs = HashMap::new();
    for g in xml.descendants().filter(|n| n.has_tag_name("g")) {
        let Some(id) = g.attribute("id").filter(|id| id.starts_with("glyph")) else {
            continue;
        };
        let mut elements = g.children().filter(|n| n.is_element());
        let shape = elements.next().context("Empty glyph")?;
        ensure!(
            g.attributes().len() == 1
                && shape.has_tag_name("path")
                && shape.attributes().len() == 1
                && shape.has_attribute("d")
                && !shape.has_children()
                && elements.next().is_none()
                && glyphs.insert(id, &svg[shape.range()]).is_none(),
            "Unsupported glyph definition"
        );
    }
    let mut result = String::with_capacity(svg.len());
    let mut pos = 0;
    for node in xml.descendants().filter(|n| n.has_tag_name("use")) {
        ensure!(
            !node.has_children()
                && node
                    .attributes()
                    .all(|a| matches!(a.name(), "href" | "x" | "y")),
            "Unsupported glyph placement"
        );
        let id = node
            .attribute(("http://www.w3.org/1999/xlink", "href"))
            .or_else(|| node.attribute("href"))
            .and_then(|s| s.strip_prefix('#'))
            .context("Expected local glyph")?;
        let shape = glyphs.get(id).context("Unknown glyph")?;
        let offset = |name| node.attribute(name).unwrap_or("0").parse::<f64>();
        let (x, y) = (offset("x")?, offset("y")?);
        ensure!(
            x.is_finite()
                && y.is_finite()
                && result.len() + shape.len() + node.range().start - pos + 128 <= LIMIT,
            "Excessive glyph expansion"
        );
        result.push_str(&svg[pos..node.range().start]);
        result.push_str(&format!(r#"<g transform="translate({x} {y})">{shape}</g>"#));
        pos = node.range().end;
    }
    result.push_str(&svg[pos..]);
    vector_svg_scene::decode_scene_with_report(result.as_bytes())
}

// Preserve the paint order of simple Cairo pages where masked images (e.g.
// shadows) alternate with paths. Never split an opacity group or clipping
// stack. If anything cannot be reconstructed, retain the full Poppler render.
pub(super) fn mixed(
    path: &Path,
    svg: &str,
    preview: &RgbaImage,
    budget: u64,
    cancel: &AtomicBool,
) -> Option<Document> {
    if !svg.contains("<image ") || svg.len() > 4 * 1024 * 1024 {
        return None;
    }
    let xml = parse(svg).ok()?;
    let root = xml.root_element();
    let mut nodes = root.children().filter(|n| n.is_element());
    let defs = nodes.next().filter(|n| n.has_tag_name("defs"))?;
    let prefix = &svg[..defs.range().start];
    let (w, h) = preview.dimensions();
    let area = u64::from(w) * u64::from(h);
    // Allocate at most eight full-size surfaces, even on tiny artboards.
    let mut runs: Vec<(bool, std::ops::Range<usize>)> = vec![];
    for node in nodes {
        let pixels = match node.tag_name().name() {
            "path" | "rect" => false,
            "g" if node.has_attribute("mask") => true,
            "use" | "image" => true,
            _ => return None,
        };
        if let Some((kind, range)) = runs.last_mut()
            && *kind == pixels
        {
            range.end = node.range().end;
        } else {
            runs.push((pixels, node.range()));
        }
        if runs.len() > 8 || runs.len() as u64 * area > budget {
            return None;
        }
    }
    if runs.len() < 2 {
        return None;
    }
    let mut layers = Vec::new();
    for (pixels, range) in runs {
        if cancel.load(Ordering::Relaxed) {
            return None;
        }
        let content = &svg[range];
        let mut layer = if pixels {
            let part = format!("{prefix}{}{content}</svg>", &svg[defs.range()]);
            let image = svg_import::rasterize_with_size(part.as_bytes(), Some((w, h))).ok()?;
            let mut layer = Layer::group("Embedded artwork");
            layer.metadata = serde_json::json!({"psdConversions":[]});
            layer.image = Some(image.into());
            layer
        } else {
            if content.contains("url(") {
                return None;
            }
            let part = format!("{prefix}{content}</svg>");
            let imported = paths(&part).ok()?;
            let mut doc = boards::scene_document(path, imported, cancel).ok()?;
            doc.layers.pop()?
        };
        layer.name = format!(
            "{} {}",
            if pixels { "Pixels" } else { "Paths" },
            layers.len() + 1
        );
        layers.push(layer);
    }
    // Give the board one compatibility report instead of repeating the same
    // limitations for every run. Each layer keeps its own conversion warnings.
    let key = crate::compatibility_report::METADATA_KEY;
    let mut report = layers
        .iter()
        .find_map(|l| crate::compatibility_report::from_metadata(&l.metadata))?;
    let paths = layers.iter().filter(|l| l.vector_scene.is_some()).count();
    report.preserved = vec![format!(
        "{paths} editable path layers and {} pixel layers in paint order.",
        layers.len() - paths
    )];
    report.converted =
        vec!["Embedded artwork rendered at 144 DPI. Text in path layers is outlined.".into()];
    for l in &mut layers {
        l.metadata.as_object_mut()?.remove(key);
    }
    layers[0].metadata[key] = serde_json::to_value(report).ok()?;
    let doc = Document {
        width: w,
        height: h,
        background: [0; 4],
        name: path.file_stem()?.to_string_lossy().into_owned(),
        layers,
        metadata: serde_json::json!({}),
    };
    // Compare premultiplied colour and alpha so transparent RGB is irrelevant.
    let rendered = raster::composite(&doc);
    let mut error = 0u64;
    for (a, b) in rendered.pixels().zip(preview.pixels()) {
        error += a[3].abs_diff(b[3]) as u64;
        for c in 0..3 {
            let channel = |p: &image::Rgba<u8>| u16::from(p[c]) * u16::from(p[3]);
            error += u64::from(channel(a).abs_diff(channel(b))) / 255;
        }
    }
    (error <= area * 12).then_some(doc)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::{Editor, ImagePlacement};
    use base64::Engine;

    #[test]
    fn expands_local_cairo_glyphs_only() -> Result<()> {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="16"><defs><g id="glyph-0-1"><path d="M0 0L8 0L8 8Z"/></g></defs><use href="#glyph-0-1" x="1" y="2"/><use href="#glyph-0-1" x="16" y="2"/></svg>"##;
        let scene = paths(svg)?.scene;
        assert_eq!(scene.objects.len(), 2);
        let image = scene.render(&AtomicBool::new(false))?;
        assert!(image.get_pixel(6, 4)[3] > 0 && image.get_pixel(21, 4)[3] > 0);
        assert!(paths(&svg.replace("#glyph-0-1", "file.svg#glyph-0-1")).is_err());
        assert!(
            paths(&svg.replace(
                r#"<path d="M0 0L8 0L8 8Z"/>"#,
                r##"<use href="#glyph-0-1"/>"##
            ))
            .is_err()
        );
        assert!(paths(&svg.replace("x=\"16\"", "x=\"NaN\"")).is_err());
        Ok(())
    }

    #[test]
    fn mixed_artwork_requires_a_matching_preview_and_places_as_one_step() -> Result<()> {
        let mut png = std::io::Cursor::new(Vec::new());
        RgbaImage::from_pixel(2, 2, image::Rgba([0, 0, 255, 255]))
            .write_to(&mut png, image::ImageFormat::Png)?;
        let data = base64::engine::general_purpose::STANDARD.encode(png.into_inner());
        let svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="32" height="16"><defs><image id="img" width="8" height="8" xlink:href="data:image/png;base64,{data}"/></defs><rect width="32" height="16" fill="#ff0000"/><use xlink:href="#img"/></svg>"##
        );
        let preview = svg_import::rasterize_with_size(svg.as_bytes(), None)?;
        let split = |image: &RgbaImage, budget, cancel| {
            mixed(
                Path::new("art.ai"),
                &svg,
                image,
                budget,
                &AtomicBool::new(cancel),
            )
        };
        assert!(split(&preview, 1023, false).is_none());
        assert!(split(&preview, 1024, true).is_none());
        assert!(split(&RgbaImage::new(32, 16), 1024, false).is_none());
        let doc = split(&preview, 1024, false).context("Expected separated artwork")?;
        assert_eq!(doc.layers.len(), 2);
        assert!(doc.layers[0].vector_scene.is_some() && doc.layers[1].vector_scene.is_none());
        assert_eq!(raster::composite(&doc), preview);
        let mut group = Layer::group("Artwork");
        group.children = doc.layers;
        let mut editor = Editor::new(Document::new(16, 16));
        editor.place_image(group, ImagePlacement::Fit)?;
        let placed = &editor.document.layers[1];
        assert!(
            placed.children.iter().all(|l| l.scale_x == 0.5
                && l.scale_y == 0.5
                && l.offset_x == 0.
                && l.offset_y == 4.)
        );
        assert!(editor.undo());
        assert_eq!(editor.document.layers.len(), 1);
        Ok(())
    }
}
