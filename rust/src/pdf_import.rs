//! Optional PDF and PDF-compatible Illustrator opening through local Poppler.
use crate::{boards, create_project::Project, model::Document, vector_svg_scene};
use anyhow::{Context, Result, bail, ensure};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

pub fn illustrator(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("ai"))
}

pub fn matches(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("pdf") || illustrator(path))
        && !path.is_dir()
}

fn tool(name: &str) -> Result<PathBuf> {
    let file = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .filter(|p| p.is_absolute())
        .map(|dir| dir.join(&file))
        .find(|p| p.is_file())
        .with_context(|| format!("Install Poppler ({file}) to open PDF and Illustrator files"))
}

fn run(
    mut command: Command,
    out: &Path,
    limit: u64,
    cancel: &AtomicBool,
    deadline: Instant,
) -> Result<()> {
    ensure!(!cancel.load(Ordering::Relaxed), "PDF import cancelled");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let mut child = command
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .env("LC_ALL", "C")
        .spawn()?;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                ensure!(
                    status.success(),
                    "Poppler could not read the PDF. Check that it is valid and unlocked"
                );
                break;
            }
            Ok(None) => {}
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(e.into());
            }
        }
        if cancel.load(Ordering::Relaxed)
            || Instant::now() >= deadline
            || out.metadata().is_ok_and(|m| m.len() > limit)
        {
            let _ = child.kill();
            let _ = child.wait();
            bail!("PDF import cancelled or exceeded the time or size limit");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    ensure!(
        out.metadata()?.len() <= limit,
        "Converted PDF page is too complex"
    );
    Ok(())
}

// Preserve the PDF's point dimensions to within half a working pixel at 144 DPI.
// Cairo uses fractional point lengths, while Omuse requires whole pixel canvases.
fn normalise(mut svg: String) -> Result<(String, [f64; 2])> {
    let mut pt = [0.; 2];
    let start = svg.find("<svg ").context("Missing PDF artwork")?;
    for (i, name) in ["width", "height"].into_iter().enumerate() {
        let end = start + svg[start..].find('>').context("Invalid SVG root")?;
        let key = format!(" {name}=\"");
        let a = start
            + svg[start..end]
                .find(&key)
                .context("Missing PDF page dimensions")?
            + key.len();
        let b = a + svg[a..end].find('"').context("Invalid PDF dimension")?;
        let points = svg[a..b]
            .strip_suffix("pt")
            .context("Expected PDF points")?
            .parse::<f64>()?;
        pt[i] = points;
        let px = (points * 2.).round();
        ensure!((1.0..=30000.).contains(&px), "Unsupported PDF page size");
        svg.replace_range(a..b, &(px as u32).to_string());
    }
    Ok((svg, pt))
}

pub fn open(path: &Path, cancel: &AtomicBool) -> Result<(Document, Option<Project>)> {
    ensure!(!cancel.load(Ordering::Relaxed), "PDF import cancelled");
    let ai = illustrator(path);
    let scratch = tempfile::tempdir()?;
    let input = scratch.path().join("input.pdf");
    let mut src = fs::File::open(path)?;
    let meta = src.metadata()?;
    ensure!(
        meta.is_file() && meta.len() <= 64 * 1024 * 1024,
        "Choose a PDF up to 64 MiB"
    );
    let mut signature = [0; 5];
    src.read_exact(&mut signature)?;
    ensure!(
        !ai || &signature == b"%PDF-",
        "Legacy or non-PDF Illustrator file. In Illustrator, save a copy with Create PDF Compatible File enabled, or export SVG."
    );
    ensure!(&signature == b"%PDF-", "Invalid PDF signature");
    let mut file = fs::File::create(&input)?;
    file.write_all(&signature)?;
    let copied = std::io::copy(&mut src.take(meta.len()), &mut file)?;
    drop(file);
    ensure!(copied + 5 == meta.len(), "PDF changed during import");
    let deadline = Instant::now() + Duration::from_secs(45);
    if ai {
        // Private-only Illustrator files can contain a valid one-page PDF
        // explaining the missing artwork. Never import the notice as a logo.
        let out = scratch.path().join("notice.txt");
        let mut cmd = Command::new(tool("pdftotext")?);
        cmd.args(["-f", "1", "-l", "1", "-enc", "UTF-8"])
            .arg(&input)
            .arg(&out)
            .stdout(Stdio::null());
        run(cmd, &out, 1024 * 1024, cancel, deadline)?;
        let words = fs::read_to_string(out)?
            .to_ascii_lowercase()
            .split_whitespace()
            .collect::<String>();
        ensure!(
            !(words.contains("illustrator")
                && (words.contains("withoutpdfcontent")
                    || words.contains("withoutpdfcompatibility"))),
            "Illustrator artwork is private. Save a copy with Create PDF Compatible File enabled, or export SVG."
        );
    }
    let info = scratch.path().join("info");
    let mut cmd = Command::new(tool("pdfinfo")?);
    cmd.arg(&input).stdout(fs::File::create(&info)?);
    run(cmd, &info, 256 * 1024, cancel, deadline)?;
    let n = String::from_utf8_lossy(&fs::read(info)?)
        .lines()
        .rev()
        .find_map(|l| l.strip_prefix("Pages:")?.trim().parse::<u32>().ok())
        .context("Missing PDF page count")?;
    ensure!((1..=32).contains(&n), "Open a PDF of 1–32 pages");
    let cairo = tool("pdftocairo")?;
    let name = path.file_stem().and_then(|v| v.to_str()).unwrap_or("PDF");
    let mut pages = Vec::new();
    let mut pixels = 0u64;
    for i in 1..=n {
        let out = scratch.path().join(format!("page-{i}.svg"));
        let mut cmd = Command::new(&cairo);
        let page = i.to_string();
        cmd.args(["-svg", "-f", &page, "-l", &page])
            .arg(&input)
            .arg(&out)
            .stdout(Stdio::null());
        // An Illustrator board with embedded images may need a larger intermediate
        // before we can recover its size for a bounded pixel rendering.
        let limit = if ai { 32 } else { 4 };
        run(cmd, &out, limit * 1024 * 1024, cancel, deadline)?;
        let (svg, pt) = normalise(fs::read_to_string(&out)?)?;
        let [w, h] = pt.map(|n| (n * 2.).round() as u32);
        let area = u64::from(w) * u64::from(h);
        pixels += area;
        ensure!(
            area <= 16_000_000 && pixels <= 48_000_000,
            "Use pages up to 16 MP and 48 MP combined"
        );
        let mut doc = match vector_svg_scene::decode_scene_with_report(svg.as_bytes()) {
            Ok(imported) => boards::scene_document(path, imported, cancel)?,
            Err(_) if ai => {
                // Render only the unsupported board. Bound dimensions before
                // decoding and keep the fallback visibly distinct from paths.
                let base = scratch.path().join(format!("preview-{i}"));
                let png = base.with_extension("png");
                let mut cmd = Command::new(&cairo);
                cmd.args(["-png", "-singlefile", "-transp", "-f", &page, "-l", &page])
                    .arg("-scale-to-x")
                    .arg(w.to_string())
                    .arg("-scale-to-y")
                    .arg(h.to_string())
                    .arg(&input)
                    .arg(base)
                    .stdout(Stdio::null());
                run(cmd, &png, 72 * 1024 * 1024, cancel, deadline)?;
                ensure!(
                    image::image_dimensions(&png)? == (w, h),
                    "Unexpected Illustrator render size"
                );
                let mut doc = Document::new(w, h);
                doc.background = [0; 4];
                doc.layers[0].image = Some(image::open(png)?.into_rgba8().into());
                doc.layers[0].metadata["psdConversions"] = serde_json::json!([]);
                doc
            }
            Err(e) => {
                return Err(e).with_context(|| format!(
                    "Page {i} cannot be preserved as editable paths. Export outlined vector artwork without embedded images or effects"
                ));
            }
        };
        doc.metadata["resolution"] = serde_json::json!(144);
        doc.metadata["physicalViewport"] = serde_json::json!({"grid":[w,h],"dpi":144,"points":pt});
        let layer = &mut doc.layers[0];
        let (label, note) = if !ai {
            (
                format!("PDF page {i}"),
                format!(
                    "PDF page {i} of {n} imported as paths at 144 DPI. Text is outlined. Check colours and layout before printing."
                ),
            )
        } else if layer.vector_scene.is_some() {
            (
                format!("Illustrator {i} · paths"),
                format!(
                    "Illustrator artboard {i} of {n} imported from PDF content as paths. Type is outlined. Keep the .ai source for native layers and effects."
                ),
            )
        } else {
            (
                format!("Illustrator {i} · pixels"),
                format!(
                    "Illustrator artboard {i} of {n} contains unsupported artwork. Rendered as pixels at 144 DPI. Keep the original .ai file."
                ),
            )
        };
        layer.name = label;
        layer.metadata["psdConversions"]
            .as_array_mut()
            .context("Missing import notes")?
            .push(serde_json::json!(note));
        pages.push(doc);
    }
    let mut pages = pages.into_iter();
    let first = pages.next().context("PDF contains no pages")?;
    if n == 1 {
        return Ok((first, None));
    }
    let mut project = Project::new(name, first);
    for (i, d) in pages.enumerate() {
        let title = if ai {
            d.layers[0].name.clone()
        } else {
            format!("Page {}", i + 2)
        };
        project.add_page(title, d)?;
    }
    project.validate()?;
    Ok((project.active_document()?.clone(), Some(project)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normalises_only_canvas_units() {
        let s = normalise(
            r#"<svg width="255.118pt" height="155.906pt"><rect width="10pt"/></svg>"#.into(),
        )
        .unwrap();
        assert_eq!(
            s.0,
            r#"<svg width="510" height="312"><rect width="10pt"/></svg>"#
        );
        assert!(normalise(r#"<svg width="nanpt" height="10pt"/>"#.into()).is_err());
    }
}
