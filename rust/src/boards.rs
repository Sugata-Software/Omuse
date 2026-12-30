//! Artboards share the Create project model and its guarded page transactions.
use crate::{
    create_project::Project,
    model::{Document, Layer},
    objects::{self, LiveShapeKind},
    raster,
    vector_scene::VectorScene,
    vector_svg_scene,
};
use anyhow::{Context, Result, bail, ensure};
use base64::Engine;
use std::{collections::HashMap, fmt::Write, path::Path};

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Unit {
    #[default]
    Px,
    Mm,
    Cm,
    Inch,
    Pt,
}
impl Unit {
    pub const ALL: [Self; 5] = [Self::Px, Self::Mm, Self::Cm, Self::Inch, Self::Pt];
    pub fn label(self) -> &'static str {
        match self {
            Self::Px => "px",
            Self::Mm => "mm",
            Self::Cm => "cm",
            Self::Inch => "in",
            Self::Pt => "pt",
        }
    }
    pub fn factor(self, dpi: f32) -> f32 {
        match self {
            Self::Px => 1.,
            Self::Mm => dpi / 25.4,
            Self::Cm => dpi / 2.54,
            Self::Inch => dpi,
            Self::Pt => dpi / 72.,
        }
    }
    pub fn pixels(self, value: &str, dpi: f32) -> Result<u32> {
        let n = (value.trim().parse::<f32>()? * self.factor(dpi)).round();
        ensure!(
            (1.0..=30000.).contains(&n),
            "Choose a size from 1 to 30,000 pixels"
        );
        Ok(n as u32)
    }
}

fn shape_svg(l: &Layer) -> Result<String> {
    let (w, h) = l.image.as_ref().context("Missing artwork")?.dimensions();
    if let Some(t) = objects::live_text(l)? {
        return objects::outlined_text_svg(&t, w, h);
    }
    let s = objects::live_shape(l)?.context("Select a text or shape layer")?;
    let rgb = format!(
        "rgb({},{},{})",
        (s.red * 255.).round(),
        (s.green * 255.).round(),
        (s.blue * 255.).round()
    );
    let (x, y) = (w as f32 / 2., h as f32 / 2.);
    Ok(match s.kind {
        LiveShapeKind::Rectangle => format!(
            "<rect width=\"{w}\" height=\"{h}\" rx=\"{}\" fill=\"{rgb}\"/>",
            s.corner_radius.min(x).min(y)
        ),
        LiveShapeKind::Ellipse => {
            format!("<ellipse cx=\"{x}\" cy=\"{y}\" rx=\"{x}\" ry=\"{y}\" fill=\"{rgb}\"/>")
        }
        LiveShapeKind::Line => {
            let d = s.line_width.unwrap_or(1.).max(1.);
            let (w, h) = (w as f32, h as f32);
            let (x1, y1) = s.start.map_or((d / 2., d / 2.), |p| (p.x * w, p.y * h));
            let (x2, y2) = s
                .end
                .map_or((w - d / 2., h - d / 2.), |p| (p.x * w, p.y * h));
            format!(
                "<line x1=\"{x1}\" y1=\"{y1}\" x2=\"{x2}\" y2=\"{y2}\" stroke=\"{rgb}\" stroke-width=\"{d}\" stroke-linecap=\"round\"/>"
            )
        }
    })
}

pub fn outlines(layer: &Layer) -> Result<VectorScene> {
    let (w, h) = layer
        .image
        .as_ref()
        .context("Select text or a shape")?
        .dimensions();
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\">{}</svg>",
        shape_svg(layer)?
    );
    vector_svg_scene::decode_scene(svg.as_bytes())
}
fn compatible(l: &Layer) -> bool {
    if !l.visible || l.opacity == 0. {
        return true;
    }
    l.mask.is_none()
        && l.advanced.is_none()
        && l.blend_mode.eq_ignore_ascii_case("normal")
        && [
            "adjustment",
            "maskSourceID",
            "liveMaskSourceID",
            "psdTextCachedAppearance",
        ]
        .iter()
        .all(|k| l.metadata.get(k).is_none_or(|v| v.is_null()))
        && l.children.iter().all(compatible)
}
fn bitmap(out: &mut String, img: &image::RgbaImage) -> Result<()> {
    if img.pixels().all(|p| p.0[3] == 0) {
        return Ok(());
    }
    let mut b = std::io::Cursor::new(vec![]);
    img.write_to(&mut b, image::ImageFormat::Png)?;
    write!(
        out,
        "<image width=\"{}\" height=\"{}\" xlink:href=\"data:image/png;base64,",
        img.width(),
        img.height()
    )?;
    base64::engine::general_purpose::STANDARD.encode_string(b.get_ref(), out);
    out.push_str("\"/>");
    Ok(())
}
fn paint(
    out: &mut String,
    layers: &[Layer],
    alpha: f32,
    idx: &mut usize,
    canvas: (u32, u32),
) -> Result<()> {
    for l in layers.iter().filter(|l| l.visible && l.opacity > 0.) {
        let opacity = alpha * l.opacity;
        if l.is_group() {
            paint(out, &l.children, opacity, idx, canvas)?;
            continue;
        }
        let image = l.image.as_ref().context("Missing layer image")?;
        let (w, h) = image.dimensions();
        let (x, y) = (w as f32 / 2., h as f32 / 2.);
        *idx += 1;
        let id = *idx;
        // The viewport already clips an untransformed full-page layer. A
        // redundant clip on each pass eventually creates nested masks.
        let full = (w, h) == canvas
            && l.rotation == 0.
            && l.scale_x == 1.
            && l.scale_y == 1.
            && l.offset_x == 0.
            && l.offset_y == 0.;
        if full {
            write!(out, r#"<g opacity="{opacity}">"#)?;
        } else {
            write!(
                out,
                "<g opacity=\"{opacity}\" transform=\"translate({} {}) rotate({}) scale({} {}) translate({} {})\"><clipPath id=\"bounds{id}\"><rect width=\"{w}\" height=\"{h}\"/></clipPath><g clip-path=\"url(#bounds{id})\">",
                l.offset_x + x * l.scale_x.abs(),
                l.offset_y + y * l.scale_y.abs(),
                l.rotation,
                l.scale_x,
                l.scale_y,
                -x,
                -y
            )?;
        }
        if let Some(scene) = &l.vector_scene {
            let svg = vector_svg_scene::encode_scene(scene)?;
            let inner = svg
                .split_once("<svg ")
                .and_then(|(_, s)| s.split_once('>'))
                .and_then(|(_, s)| s.rsplit_once("</svg>"))
                .context("Invalid artwork")?
                .0;
            ensure!(
                !inner.contains("spreadMethod=\"reflect\"")
                    && !inner.contains("spreadMethod=\"repeat\""),
                "Use Pad gradients for PDF export"
            );
            out.push_str(
                &inner
                    .replace("id=\"", &format!("id=\"b{id}_"))
                    .replace("url(#", &format!("url(#b{id}_")),
            );
        } else if objects::live_text(l)?.is_some() || objects::live_shape(l)?.is_some() {
            out.push_str(&shape_svg(l)?)
        } else {
            bitmap(out, image)?
        }
        out.push_str(if full { "</g>" } else { "</g></g>" });
        ensure!(out.len() < 96 * 1024 * 1024, "Page exceeds 96 MiB");
    }
    Ok(())
}
/// Preserve subpixel page dimensions while the original grid is intact.
pub fn page_points(doc: &Document) -> [f64; 2] {
    let dpi = raster::export_resolution(doc);
    let grid = [doc.width, doc.height];
    let fallback = grid.map(|n| n as f64 * 72. / dpi);
    if let Some(v) = doc.metadata.get("physicalViewport")
        && v["grid"] == serde_json::json!(grid)
        && v["dpi"].as_f64() == Some(dpi)
        && let Ok(points) = serde_json::from_value::<[f64; 2]>(v["points"].clone())
        && points
            .iter()
            .zip(grid)
            .all(|(p, n)| *p > 0. && (*p * dpi / 72. - n as f64).abs() <= 0.501)
    {
        return points;
    }
    fallback
}

pub fn page_svg(doc: &Document) -> Result<String> {
    render_svg(doc, true)
}
fn render_svg(doc: &Document, external: bool) -> Result<String> {
    ensure!(raster::validate(doc).is_empty(), "Invalid document");
    ensure!(
        doc.layers.iter().all(compatible),
        "Masks, adjustments, advanced layers or blending on {} require the flattened export",
        doc.name
    );
    let (w, h) = (doc.width, doc.height);
    let bounds = if external
        && doc
            .metadata
            .get("resolution")
            .and_then(|v| v.as_f64())
            .is_some()
    {
        let [x, y] = page_points(doc).map(|n| n * 25.4 / 72.);
        let dpi = raster::export_resolution(doc);
        format!(
            r#"width="{x:.8}mm" height="{y:.8}mm" viewBox="0 0 {w} {h}" data-omuse-dpi="{dpi}""#
        )
    } else {
        format!(r#"width="{w}" height="{h}""#)
    };
    let mut out = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" {bounds}>"#
    );
    let [r, g, b, a] = doc.background;
    if a != 0 {
        write!(
            out,
            "<rect width=\"{w}\" height=\"{h}\" fill=\"rgb({r},{g},{b})\" fill-opacity=\"{}\"/>",
            a as f32 / 255.
        )?
    }
    paint(&mut out, &doc.layers, 1., &mut 0, (w, h))?;
    out.push_str("</svg>");
    Ok(out)
}

pub fn pdf(project: &mut Project, ids: &[String]) -> Result<Vec<u8>> {
    use pdf_writer::{Content, Name, Pdf, Rect, Ref};
    ensure!(
        !ids.is_empty() && ids.len() <= crate::create_project::MAX_PAGES,
        "Select artboards"
    );
    let mut next = Ref::new(1);
    let mut pdf = Pdf::new();
    let catalog = next.bump();
    let pages = next.bump();
    let mut kids = vec![];
    pdf.catalog(catalog).pages(pages);
    for id in ids {
        let doc = project.page_document(id)?;
        let [w, h] = page_points(doc).map(|v| v as f32);
        ensure!(w.max(h) <= 14400., "Artboard exceeds 200 inches");
        let svg = render_svg(doc, false).with_context(|| format!("Cannot export {}", doc.name))?;
        let tree = svg2pdf::usvg::Tree::from_str(&svg, &Default::default())?;
        let (chunk, root) = svg2pdf::to_chunk(
            &tree,
            svg2pdf::ConversionOptions {
                embed_text: false,
                ..Default::default()
            },
        )
        .map_err(|e| anyhow::anyhow!("{e}"))?;
        let mut map = HashMap::new();
        let chunk = chunk.renumber(|key| *map.entry(key).or_insert_with(|| next.bump()));
        let page = next.bump();
        let stream = next.bump();
        kids.push(page);
        let name = Name(b"Board");
        pdf.page(page)
            .parent(pages)
            .media_box(Rect::new(0., 0., w, h))
            .contents(stream)
            .resources()
            .x_objects()
            .pair(name, map[&root]);
        let mut c = Content::new();
        c.transform([w, 0., 0., h, 0., 0.]).x_object(name);
        pdf.stream(stream, &c.finish());
        pdf.extend(&chunk);
        ensure!(pdf.len() <= 256 * 1024 * 1024, "PDF exceeds 256 MiB");
    }
    pdf.pages(pages)
        .kids(kids.iter().copied())
        .count(kids.len() as i32);
    Ok(pdf.finish())
}
pub fn export(project: &mut Project, ids: &[String], path: &Path) -> Result<()> {
    let ext = path
        .extension()
        .and_then(|x| x.to_str())
        .unwrap_or("")
        .to_lowercase();
    let bytes = match ext.as_str() {
        "pdf" => pdf(project, ids)?,
        "svg" if ids.len() == 1 => page_svg(project.page_document(&ids[0])?)?.into_bytes(),
        _ => bail!("Choose PDF for multiple artboards or SVG for one"),
    };
    crate::vector_svg::prepare_bytes_export_bounded(path, &bytes, 256 * 1024 * 1024)?
        .publish()?
        .finish()?;
    Ok(())
}

pub fn open_svg(path: &Path) -> Result<Document> {
    let bytes = crate::vector_svg::read_bounded(path)?;
    let (imported, viewport) = vector_svg_scene::decode_with_viewport(&bytes, true)?;
    let mut doc = scene_document(path, imported, &std::sync::atomic::AtomicBool::new(false))?;
    if let Some([w, h, dpi]) = viewport {
        doc.metadata["resolution"] = serde_json::json!(dpi);
        doc.metadata["physicalViewport"] =
            serde_json::json!({"grid":[doc.width,doc.height],"dpi":dpi,"points":[w,h]});
    }
    Ok(doc)
}
pub(crate) fn scene_document(
    path: &Path,
    imported: vector_svg_scene::ImportedScene,
    cancel: &std::sync::atomic::AtomicBool,
) -> Result<Document> {
    let scene = imported.scene;
    ensure!(
        scene.width as u64 * scene.height as u64 <= 32_000_000,
        "Artwork exceeds 32 MP"
    );
    let mut report = crate::compatibility_report::CompatibilityReport::svg_import(
        path,
        Some(&scene),
        &imported.warnings,
    );
    if crate::pdf_import::matches(path) {
        report.operation = if crate::pdf_import::illustrator(path) {
            "Illustrator PDF content import"
        } else {
            "Editable PDF import"
        }
        .into();
        report.converted[0] =
            "Each PDF page becomes an artboard at 144 DPI. Outlined text remains paths.".into();
        report.not_included = vec!["Live PDF text, links, annotations, embedded profiles and print-specific inks. Keep the original PDF.".into()];
    } else {
        report.converted[0] = "Opened the SVG viewport as a new editable document.".into();
    }
    report.validate()?;
    let mut layer = Layer::group("SVG artwork");
    layer.metadata = serde_json::json!({"psdConversions":imported.warnings});
    layer.metadata[crate::compatibility_report::METADATA_KEY] = serde_json::to_value(report)?;
    layer.image = Some(scene.render(cancel)?.into());
    let (width, height) = (scene.width, scene.height);
    layer.vector_scene = Some(std::sync::Arc::new(scene));
    Ok(Document {
        width,
        height,
        name: path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Artwork")
            .into(),
        layers: vec![layer],
        background: [0; 4],
        metadata: serde_json::json!({}),
    })
}

pub fn positions(project: &Project) -> Vec<(crate::create_project::PageSummary, f32, f32)> {
    let pages = project.page_summaries();
    let cols = (pages.len() as f32).sqrt().ceil() as usize;
    let step_x = pages.iter().map(|p| p.width).max().unwrap_or(1) + 180;
    let step_y = pages.iter().map(|p| p.height).max().unwrap_or(1) + 240;
    pages
        .into_iter()
        .enumerate()
        .map(|(i, p)| {
            let [x, y] = project
                .metadata
                .artboard_positions
                .get(&p.id)
                .copied()
                .unwrap_or([
                    (i % cols) as i32 * step_x as i32,
                    (i / cols) as i32 * step_y as i32,
                ]);
            (p, x as f32, y as f32)
        })
        .collect()
}
/// Snap edges, centres and repeated horizontal or vertical gaps in pasteboard space.
pub fn snap(
    project: &Project,
    id: &str,
    x: f32,
    y: f32,
    tolerance: f32,
) -> ([f32; 2], [Option<f32>; 2]) {
    let all = positions(project);
    let Some((p, _, _)) = all.iter().find(|(p, _, _)| p.id == id) else {
        return ([x, y], [None; 2]);
    };
    let others = all
        .iter()
        .filter(|(q, _, _)| q.id != id)
        .map(|(q, u, v)| [*u, *v, q.width as f32, q.height as f32])
        .collect::<Vec<_>>();
    let (pos, lines, _) = align_bounds([x, y, p.width as f32, p.height as f32], &others, tolerance);
    (pos, lines)
}
pub type SnapOutcome = ([f32; 2], [Option<f32>; 2], [Option<f32>; 2]);
pub fn align_bounds(rect: [f32; 4], neighbours: &[[f32; 4]], tolerance: f32) -> SnapOutcome {
    let mut result = [rect[0], rect[1]];
    let mut guides = [None; 2];
    let mut gaps = [None; 2];
    for axis in 0..2 {
        let start = result[axis];
        let len = rect[axis + 2];
        let mut best = tolerance;
        let mut others = vec![];
        for q in neighbours {
            others.push((q[axis], q[axis + 2]));
        }
        others.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut try_snap = |target: f32, offset: f32, gap: Option<f32>| {
            let delta = target - offset - start;
            if delta.abs() < best {
                best = delta.abs();
                result[axis] = start + delta;
                guides[axis] = Some(target);
                gaps[axis] = gap
            }
        };
        for &(pos, size) in &others {
            for k in [0., 0.5, 1.] {
                try_snap(pos + k * size, k * len, None)
            }
            try_snap(pos + size, 0., None);
            try_snap(pos, len, None)
        }
        for pair in others.windows(2) {
            let [(a, w), (b, h)] = [pair[0], pair[1]];
            let gap = b - a - w;
            if gap > 0. {
                try_snap(b + h + gap, 0., Some(gap));
                try_snap(a - gap, len, Some(gap));
                if gap >= len {
                    try_snap(a + w + (gap - len) / 2., 0., Some((gap - len) / 2.))
                }
            }
        }
    }
    (result, guides, gaps)
}

pub fn copy_to(
    project: &mut Project,
    source: &str,
    target: &str,
    layer_id: &str,
    at: Option<(f32, f32)>,
    move_layer: bool,
) -> Result<String> {
    ensure!(source != target || !move_layer, "Choose another artboard");
    let mut draft = project.clone();
    let src = draft.page_document(source)?.clone();
    let mut l = src
        .find_layer(layer_id)
        .context("Select a layer first")?
        .clone();
    ensure!(
        !l.is_group() && !l.locked && l.image.is_some(),
        "Choose an unlocked artwork, image, shape or text layer"
    );
    ensure!(
        [
            "maskSourceID",
            "liveMaskSourceID",
            "componentInstance",
            "adjustment"
        ]
        .iter()
        .all(|k| l.metadata.get(k).is_none_or(|v| v.is_null())),
        "Detach linked artwork first"
    );
    if move_layer {
        let mut e = crate::editor::Editor::new(src);
        ensure!(
            e.delete_layers_with_unlink(&[layer_id.into()], false),
            "Cannot remove the last layer or a linked layer. Copy instead."
        );
        draft.replace_page_document(source, e.document)?;
    }
    l.id = uuid::Uuid::new_v4().to_string().to_uppercase();
    if let Some((x, y)) = at {
        let image = l.image.as_ref().unwrap();
        l.offset_x = x - image.width() as f32 * l.scale_x.abs() / 2.;
        l.offset_y = y - image.height() as f32 * l.scale_y.abs() / 2.;
    }
    let mut editor = crate::editor::Editor::new(draft.page_document(target)?.clone());
    let id = editor.import_layer(l);
    ensure!(!id.is_empty(), "Cannot place this layer here");
    draft.replace_page_document(target, editor.document)?;
    draft.validate()?;
    *project = draft;
    Ok(id)
}

pub fn outline_layer(l: &mut Layer) -> Result<()> {
    ensure!(
        !l.locked && l.advanced.is_none(),
        "Unlock or simplify the selected layer first"
    );
    let scene = outlines(l)?;
    let cache = scene.render(&std::sync::atomic::AtomicBool::new(false))?;
    objects::detach_live_object(l);
    l.vector_scene = Some(std::sync::Arc::new(scene));
    l.image = Some(cache.into());
    if let Some(m) = l.metadata.as_object_mut() {
        m.remove("omuseTypeRole");
    }
    Ok(())
}
pub fn apply_color(l: &mut Layer, c: [u8; 4]) -> Result<()> {
    ensure!(!l.locked, "Unlock the layer before changing its colour");
    let [r, g, b, _] = c.map(|v| v as f32 / 255.);
    if let Some(mut t) = objects::live_text(l)? {
        t.red = r;
        t.green = g;
        t.blue = b;
        for run in &mut t.runs {
            if let Some(a) = &mut run.color {
                a[..3].copy_from_slice(&[r, g, b])
            }
        }
        objects::set_live_text(l, t)?;
    } else if let Some(mut s) = objects::live_shape(l)? {
        s.red = r;
        s.green = g;
        s.blue = b;
        let (w, h) = l
            .image
            .as_ref()
            .context("Missing shape image")?
            .dimensions();
        objects::set_live_shape(l, s, w, h)?;
    } else if let Some(scene) = &mut l.vector_scene {
        let scene = std::sync::Arc::make_mut(scene);
        let mut count = 0;
        for o in &mut scene.objects {
            if !o.is_clip && o.fill_gradient.is_none() && o.fill.is_some() {
                o.fill = Some(c);
                count += 1
            }
        }
        ensure!(count > 0, "Select artwork with solid fills");
        l.image = Some(
            scene
                .render(&std::sync::atomic::AtomicBool::new(false))?
                .into(),
        );
    } else {
        bail!("Select text, a shape or vector artwork")
    }
    Ok(())
}
pub fn change_swatch(project: &mut Project, name: &str, color: [u8; 4]) -> Result<usize> {
    fn update(layers: &mut [Layer], token: &str, c: [u8; 4]) -> Result<usize> {
        let mut n = 0;
        for l in layers {
            if l.metadata["omuseSwatch"].as_str() == Some(token) {
                apply_color(l, c)?;
                n += 1;
            } else if let Some(map) = l.metadata["omuseObjectSwatches"].as_object()
                && let Some(scene) = &mut l.vector_scene
            {
                let scene = std::sync::Arc::make_mut(scene);
                let mut changed = false;
                for o in &mut scene.objects {
                    if map.get(&o.id).and_then(|v| v.as_str()) == Some(token)
                        && o.fill_gradient.is_none()
                        && o.fill.is_some()
                        && !o.is_clip
                    {
                        ensure!(
                            !l.locked,
                            "Unlock linked artwork before editing this swatch"
                        );
                        o.fill = Some(c);
                        changed = true;
                    }
                }
                if changed {
                    l.image = Some(
                        scene
                            .render(&std::sync::atomic::AtomicBool::new(false))?
                            .into(),
                    );
                    n += 1;
                }
            }
            n += update(&mut l.children, token, c)?;
        }
        Ok(n)
    }
    let mut draft = project.clone();
    if draft.active_brand().is_none() {
        draft.add_brand(crate::create_project::BrandKit::new("Studio"))?;
    }
    let brand = draft.active_brand_id.clone().context("Choose a brand")?;
    let key = format!("{brand}/{name}");
    let kit = draft
        .brand_kits
        .iter_mut()
        .find(|b| b.id == brand)
        .context("Missing brand")?;
    kit.colors.insert(name.into(), color);
    kit.validate()?;
    let mut n = 0;
    for id in draft.page_ids() {
        let mut d = draft.page_document(&id)?.clone();
        let count = update(&mut d.layers, &key, color)?;
        if count > 0 {
            draft.replace_page_document(&id, d)?;
            n += count
        }
    }
    draft.validate()?;
    *project = draft;
    Ok(n)
}

/// Render at delivery resolution so curves and type stay crisp on high DPI displays.
pub fn web_png(doc: &Document, scale: u32) -> Result<Vec<u8>> {
    ensure!((1..=3).contains(&scale), "Choose a scale from 1 to 3");
    let (w, h) = (
        doc.width.checked_mul(scale).context("Width overflow")?,
        doc.height.checked_mul(scale).context("Height overflow")?,
    );
    ensure!(
        u64::from(w) * u64::from(h) <= 48_000_000,
        "Web export exceeds 48 megapixels"
    );
    let svg = render_svg(doc, false)?;
    let tree = resvg::usvg::Tree::from_str(&svg, &Default::default())?;
    let mut pixels = resvg::tiny_skia::Pixmap::new(w, h).context("Invalid export dimensions")?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale as f32, scale as f32),
        &mut pixels.as_mut(),
    );
    Ok(pixels.encode_png()?)
}

/// Prepare all destinations before publishing. Existing files are never replaced.
pub fn batch(project: &mut Project, base: &Path, web: bool) -> Result<usize> {
    let stem = base
        .file_stem()
        .context("Choose a filename prefix")?
        .to_string_lossy();
    let mut plan = Vec::new();
    for (i, page) in project.page_summaries().into_iter().enumerate() {
        let label: String = page
            .name
            .chars()
            .take(40)
            .map(|c| if c.is_alphanumeric() { c } else { '-' })
            .collect();
        let mut outputs = Vec::new();
        for scale in 1..=if web { 3 } else { 1 } {
            let ext = if web {
                format!("@{scale}x.png")
            } else {
                ".svg".to_owned()
            };
            let path = base.with_file_name(format!("{stem}-{:02}-{label}{ext}", i + 1));
            // Check every name before rendering. Even a dangling symlink
            // occupies a name. Publication still uses atomic no-clobber links.
            match std::fs::symlink_metadata(&path) {
                Ok(_) => bail!(
                    "{} already exists. Choose a new prefix or folder. No files exported.",
                    path.file_name().unwrap_or_default().to_string_lossy()
                ),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => {
                    return Err(e).with_context(|| format!("Cannot check {}", path.display()));
                }
            }
            outputs.push((scale, path));
        }
        plan.push((page.id, outputs));
    }
    let mut pending = Vec::new();
    let mut bytes = 0;
    for (id, outputs) in plan {
        let doc = project.page_document(&id)?;
        for (scale, path) in outputs {
            let data = if web {
                web_png(doc, scale)?
            } else {
                page_svg(doc)?.into_bytes()
            };
            bytes += data.len();
            ensure!(bytes <= 512 * 1024 * 1024, "Batch exceeds 512 MiB");
            pending.push(crate::vector_svg::prepare_bytes_export_bounded(
                &path,
                &data,
                256 * 1024 * 1024,
            )?);
        }
    }
    let n = pending.len();
    for (i, file) in pending.into_iter().enumerate() {
        file.publish()
            .with_context(|| format!("{i} of {n} files published"))?
            .finish()?;
    }
    Ok(n)
}

pub fn link_color(
    l: &mut Layer,
    source: Option<[u8; 4]>,
    color: [u8; 4],
    token: &str,
) -> Result<()> {
    ensure!(!l.locked, "Unlock layer first");
    if let Some(scene) = &mut l.vector_scene {
        let scene = std::sync::Arc::make_mut(scene);
        let fills: std::collections::BTreeSet<_> = scene
            .objects
            .iter()
            .filter(|o| !o.is_clip && o.fill_gradient.is_none())
            .filter_map(|o| o.fill)
            .collect();
        let source = if fills.len() == 1 {
            *fills.first().unwrap()
        } else {
            source
                .filter(|c| fills.contains(c))
                .context("Choose an artwork colour first")?
        };
        let mut links = l.metadata["omuseObjectSwatches"]
            .as_object()
            .cloned()
            .unwrap_or_default();
        for o in &mut scene.objects {
            if o.fill == Some(source) && o.fill_gradient.is_none() && !o.is_clip {
                o.fill = Some(color);
                links.insert(o.id.clone(), serde_json::json!(token));
            }
        }
        l.image = Some(
            scene
                .render(&std::sync::atomic::AtomicBool::new(false))?
                .into(),
        );
        l.metadata["omuseObjectSwatches"] = serde_json::Value::Object(links);
    } else {
        apply_color(l, color)?;
        l.metadata["omuseSwatch"] = serde_json::json!(token);
    }
    Ok(())
}
