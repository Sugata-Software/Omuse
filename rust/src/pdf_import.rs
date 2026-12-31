//! Optional PDF and PDF-compatible Illustrator opening through local Poppler.
use crate::{
    boards,
    create_project::{MAX_PAGES, Project},
    model::{Document, Layer},
};
use anyhow::{Context, Result, bail, ensure};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

mod artwork;

pub fn illustrator(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("ai"))
}

pub fn matches(path: &Path) -> bool {
    supported_extension(path) && !path.is_dir()
}

pub fn supported_extension(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("pdf") || illustrator(path))
}

// The app may have been started before WinGet updated the user's PATH.
// Only search absolute paths, never the document or working directory.
fn find_tool(file: &str, paths: &std::ffi::OsStr, local: Option<&Path>) -> Option<PathBuf> {
    let from_path = std::env::split_paths(paths)
        .filter(|p| p.is_absolute())
        .map(|dir| dir.join(file))
        .find(|p| p.is_file());
    if from_path.is_some() {
        return from_path;
    }
    let winget = local.filter(|p| p.is_absolute())?.join("Microsoft/WinGet");
    let link = winget.join("Links").join(file);
    if link.is_file() {
        return Some(link);
    }
    // Portable archives can be registered by bin directory instead of aliases.
    let package =
        winget.join("Packages/oschwartz10612.Poppler_Microsoft.Winget.Source_8wekyb3d8bbwe");
    fs::read_dir(package).ok()?.flatten().find_map(|entry| {
        let name = entry.file_name();
        let version = name.to_str()?.strip_prefix("poppler-")?;
        if version.is_empty()
            || !version
                .bytes()
                .all(|b| b.is_ascii_digit() || b == b'.' || b == b'-')
        {
            return None;
        }
        let candidate = entry.path().join("Library/bin").join(file);
        candidate.is_file().then_some(candidate)
    })
}

// The installer keeps Poppler and its DLLs separate from Omuse's own
// libraries. Never mix a damaged installation with unrelated tools on PATH.
#[cfg(any(windows, test))]
fn bundled_tool(exe: &Path, file: &str) -> Result<Option<PathBuf>> {
    let root = exe
        .parent()
        .context("Missing application folder")?
        .join("tools/poppler");
    if !root.try_exists()? {
        return Ok(None); // portable Omuse may still use a system Poppler
    }
    let path = root.join("bin").join(file);
    ensure!(
        path.is_file(),
        "Omuse is missing {file}. Run Windows Setup again to repair PDF and Illustrator support."
    );
    Ok(Some(path))
}

fn tool(name: &str) -> Result<PathBuf> {
    let file = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    #[cfg(windows)]
    if let Some(path) = bundled_tool(&std::env::current_exe()?, &file)? {
        return Ok(path);
    }
    let paths = std::env::var_os("PATH").unwrap_or_default();
    #[cfg(windows)]
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    #[cfg(not(windows))]
    let local: Option<PathBuf> = None;
    find_tool(&file, &paths, local.as_deref()).with_context(|| {
        if cfg!(windows) {
            format!("Missing {file}. Install Omuse with Windows Setup or add Poppler to PATH for the portable ZIP.")
        } else {
            format!("Install Poppler ({file}) to open PDF and Illustrator files")
        }
    })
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
    read_pages(path, None, cancel)
}

/// Import one chosen board into an existing document without decoding or
/// discarding unrelated boards. Open uses the same reader for the full set.
pub fn import_artboard(path: &Path, page: usize, cancel: &AtomicBool) -> Result<Layer> {
    let (mut doc, _) = read_pages(path, Some(page), cancel)?;
    let name = path
        .file_stem()
        .and_then(|v| v.to_str())
        .unwrap_or("Artwork");
    if doc.layers.len() == 1 {
        let mut layer = doc.layers.remove(0);
        layer.name = format!("{name} · {}", layer.name);
        return Ok(layer);
    }
    let mut group = Layer::group(format!("{name} · Artboard {page}"));
    group.children = doc.layers;
    Ok(group)
}

fn page_range(count: usize, selected: Option<usize>) -> Result<std::ops::RangeInclusive<usize>> {
    ensure!(count > 0, "The file contains no artboards");
    if let Some(page) = selected {
        ensure!(
            (1..=count).contains(&page),
            "Choose an artboard between 1 and {count}"
        );
        return Ok(page..=page);
    }
    ensure!(
        count <= MAX_PAGES,
        "This file has {count} artboards. Omuse projects hold up to {MAX_PAGES}. Use Import to place one artboard."
    );
    Ok(1..=count)
}

fn read_pages(
    path: &Path,
    selected: Option<usize>,
    cancel: &AtomicBool,
) -> Result<(Document, Option<Project>)> {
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
        .find_map(|l| l.strip_prefix("Pages:")?.trim().parse::<usize>().ok())
        .context("Missing PDF page count")?;
    let range = page_range(n, selected)?;
    let cairo = tool("pdftocairo")?;
    let name = path.file_stem().and_then(|v| v.to_str()).unwrap_or("PDF");
    let mut pages = Vec::new();
    let mut pixels = 0u64;
    // Pay for process startup per page on Windows. Keep a hard overall
    // deadline, a per-page ceiling and only one page of scratch files on disk.
    let total_deadline = deadline + Duration::from_secs(2 * (*range.end() - *range.start()) as u64);
    let mut layer_pixels = 0u64;
    for i in range {
        ensure!(!cancel.load(Ordering::Relaxed), "PDF import cancelled");
        let deadline = total_deadline.min(Instant::now() + Duration::from_secs(45));
        let work = tempfile::tempdir_in(scratch.path())?;
        let out = work.path().join("page.svg");
        let mut cmd = Command::new(&cairo);
        let page = i.to_string();
        cmd.args(["-svg", "-f", &page, "-l", &page])
            .arg(&input)
            .arg(&out)
            .stdout(Stdio::null());
        // An Illustrator board with embedded images may need a larger intermediate
        // before we can recover its size for a bounded pixel rendering.
        let limit = if ai { 32 } else { 4 };
        run(cmd, &out, limit * 1024 * 1024, cancel, deadline)
            .with_context(|| format!("Cannot convert page {i} of {n}"))?;
        let (svg, pt) = normalise(fs::read_to_string(&out)?)?;
        let [w, h] = pt.map(|n| (n * 2.).round() as u32);
        let area = u64::from(w) * u64::from(h);
        pixels += area;
        ensure!(
            area <= 16_000_000 && pixels <= 48_000_000,
            "Use pages up to 16 MP and 48 MP combined"
        );
        let mut doc = match artwork::paths(&svg) {
            Ok(imported) => boards::scene_document(path, imported, cancel)?,
            Err(_) if ai => {
                // Render only the unsupported board. Bound dimensions before
                // decoding and keep the fallback visibly distinct from paths.
                let base = work.path().join("preview");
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
                let preview = image::open(png)?.into_rgba8();
                // Keep room for one flattened layer on every remaining page.
                let remaining = 48_000_000 - pixels;
                let available = 96_000_000 - layer_pixels - remaining;
                if let Some(doc) = artwork::mixed(path, &svg, &preview, available, cancel) {
                    doc
                } else {
                    let mut doc = Document::new(w, h);
                    doc.background = [0; 4];
                    doc.layers[0].image = Some(preview.into());
                    doc.layers[0].metadata["psdConversions"] = serde_json::json!([]);
                    doc
                }
            }
            Err(e) => {
                return Err(e).with_context(|| format!(
                    "Page {i} cannot be preserved as editable paths. Export outlined vector artwork without embedded images or effects"
                ));
            }
        };
        ensure!(!cancel.load(Ordering::Relaxed), "PDF import cancelled");
        layer_pixels += area * doc.layers.len() as u64;
        doc.metadata["resolution"] = serde_json::json!(144);
        doc.metadata["physicalViewport"] = serde_json::json!({"grid":[w,h],"dpi":144,"points":pt});
        let mixed = doc.layers.len() > 1;
        let layer = &mut doc.layers[0];
        let (label, note) = if !ai {
            (
                format!("PDF page {i}"),
                format!(
                    "PDF page {i} of {n} imported as paths at 144 DPI. Text is outlined. Check colours and layout before printing."
                ),
            )
        } else if mixed {
            (
                format!("Illustrator {i} · paths + pixels"),
                format!(
                    "Illustrator artboard {i} of {n} keeps editable paths and separate pixel layers for embedded artwork. Keep the original for live effects."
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
    if selected.is_some() || n == 1 {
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
    fn project_limit_only_applies_to_whole_documents() {
        assert_eq!(page_range(52, None).unwrap(), 1..=52);
        assert_eq!(page_range(MAX_PAGES, None).unwrap().count(), MAX_PAGES);
        let last = MAX_PAGES + 1;
        assert!(page_range(last, None).is_err());
        assert_eq!(page_range(last, Some(last)).unwrap(), last..=last);
        assert!(page_range(0, None).is_err());
        assert!(page_range(52, Some(0)).is_err());
        assert!(page_range(52, Some(53)).is_err());
    }

    #[test]
    fn installer_uses_its_own_poppler_or_requests_repair() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let app = tmp.path().join("Installed Omuse – café");
        let exe = app.join("omuse.exe");
        let bin = app.join("tools/poppler/bin");
        assert_eq!(bundled_tool(&exe, "pdfinfo.exe")?, None);
        fs::create_dir_all(&bin)?;
        for name in ["pdftotext.exe", "pdfinfo.exe", "pdftocairo.exe"] {
            assert!(
                bundled_tool(&exe, name)
                    .unwrap_err()
                    .to_string()
                    .contains("repair")
            );
            fs::write(bin.join(name), [])?;
            assert_eq!(bundled_tool(&exe, name)?, Some(bin.join(name)));
        }
        Ok(())
    }

    #[test]
    fn poppler_lookup_handles_a_stale_windows_path() -> Result<()> {
        let root = tempfile::tempdir()?;
        let local = root.path().join("User Name/AppData/Local");
        let winget = local.join("Microsoft/WinGet");
        let package =
            winget.join("Packages/oschwartz10612.Poppler_Microsoft.Winget.Source_8wekyb3d8bbwe");
        let links = winget.join("Links");
        let bin = package.join("poppler-26.09.0/Library/bin");
        let manual = root.path().join("Portable tools");
        let stale = std::ffi::OsStr::new("relative");
        let paths = std::env::join_paths([&manual])?;
        let other = package.join("poppler-backup/Library/bin");
        for dir in [&bin, &links, &manual, &other] {
            fs::create_dir_all(dir)?;
        }
        for file in ["pdftotext.exe", "pdfinfo.exe", "pdftocairo.exe"] {
            fs::write(other.join(file), [])?;
            assert_eq!(find_tool(file, stale, Some(&local)), None);
            fs::write(bin.join(file), [])?;
            assert_eq!(find_tool(file, stale, None), None);
            assert_eq!(find_tool(file, stale, Some(&local)), Some(bin.join(file)));
            fs::write(links.join(file), [])?;
            assert_eq!(find_tool(file, stale, Some(&local)), Some(links.join(file)));
            fs::write(manual.join(file), [])?;
            assert_eq!(
                find_tool(file, &paths, Some(&local)),
                Some(manual.join(file))
            );
        }
        Ok(())
    }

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
