//! Offline acceptance check for a local PDF-compatible Illustrator file.
//! Supply an input file and a new output directory. Source artwork stays local.
use anyhow::{Context, Result, ensure};
use omuse::{boards, create_project::Project, pdf_import, raster};
use std::{fs, path::PathBuf, sync::atomic::AtomicBool};

fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let source = PathBuf::from(args.next().context("Supply a PDF-compatible .ai file")?);
    let dest = PathBuf::from(args.next().context("Supply a new output folder")?);
    ensure!(
        pdf_import::illustrator(&source),
        "Choose an Illustrator file"
    );
    let (first, project) = pdf_import::open(&source, &AtomicBool::new(false))?;
    let mut original = project.unwrap_or_else(|| Project::new("Proof", first));
    fs::create_dir(&dest)?;
    let master = dest.join("Proof.omuse");
    original.save(&master)?;
    let mut reopened = Project::open(&master)?;
    let ids = original.page_ids();
    ensure!(ids == reopened.page_ids(), "Page order changed");
    for (i, id) in ids.iter().enumerate() {
        let before = original.page_document(id)?;
        let after = reopened.page_document(id)?;
        let pixels = raster::composite(after);
        ensure!(
            pixels == raster::composite(before),
            "Reopened pixels changed"
        );
        ensure!(
            boards::page_points(before) == boards::page_points(after),
            "Physical size changed"
        );
        let count = |doc: &omuse::model::Document| {
            doc.layers
                .iter()
                .map(|l| l.vector_scene.as_ref().map(|v| v.objects.len()))
                .collect::<Vec<_>>()
        };
        ensure!(count(before) == count(after), "Editability changed");
        if i == 0 || i + 1 == ids.len() || after.layers.len() > 1 {
            let placed =
                omuse::document::import_image_page(&source, i + 1, &AtomicBool::new(false))?;
            let mut placed_doc = omuse::model::Document::new(after.width, after.height);
            placed_doc.background = [0; 4];
            placed_doc.layers = vec![placed];
            ensure!(
                raster::composite(&placed_doc) == pixels,
                "Placed artwork changed"
            );
        }
        pixels.save(dest.join(format!("{}.png", i + 1)))?;
        println!(
            "Page {} · {} × {} · {:?} paths by layer",
            i + 1,
            after.width,
            after.height,
            count(after)
        );
    }
    boards::export(&mut reopened, &ids, &dest.join("Proof.pdf"))?;
    Ok(())
}
