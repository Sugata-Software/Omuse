//! Refresh the built-in gallery after changing templates or their default layout.
//! Run cargo run --release --locked --example render_template_previews from rust/.
use omuse::{create, raster};
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let directory = Path::new("assets/template-previews");
    std::fs::create_dir_all(directory)?;
    for template in create::templates() {
        let document = create::instantiate_template(template.id, None)?;
        let pixels = raster::composite(&document);
        let preview = image::DynamicImage::ImageRgba8(pixels)
            .thumbnail(288, 232)
            .into_rgba8();
        preview.save(directory.join(format!("{}.png", template.id)))?;
    }
    Ok(())
}
