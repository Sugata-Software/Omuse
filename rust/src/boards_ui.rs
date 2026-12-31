//! Shared pasteboard for the project's pages. A single document stays single
//! until the user adds a board or saves a shared resource.
use super::inspector_ui::{panel_button as button, panel_input as input};
use super::*;
use anyhow::{Context as _, Result, ensure};
use gpui_kit::Div;
use omuse::{
    boards::{self, Unit},
    create_project::{BrandKit, BrandTextStyle, Project},
    objects,
};
use std::collections::HashMap;

#[derive(Default)]
pub(super) struct BoardState {
    pub(super) project: Option<Project>,
    fields: Vec<Entity<InputState>>,
    unit: Unit,
    zoom: f32,
    origin: [f32; 2],
    drag: Option<Drag>,
    guides: [Option<f32>; 2],
    fill: Option<[u8; 4]>,
    thumbs: HashMap<String, Arc<RenderImage>>,
    epoch: u64,
    tab: usize,
}
#[derive(Clone)]
enum Drag {
    Pan([f32; 2]),
    Board(String, [f32; 2], [f32; 2]),
    Transfer(bool, [f32; 2], Option<[f32; 2]>),
}
fn xy(pt: Point<Pixels>) -> [f32; 2] {
    [pt.x.into(), f32::from(pt.y) - 56.]
}
impl BoardState {
    fn fit(&mut self, w: &Window) {
        let Some(p) = self.project.as_ref() else {
            return;
        };
        let (mut a, mut b, mut c, mut d) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for (page, x, y) in boards::positions(p) {
            a = a.min(x);
            b = b.min(y);
            c = c.max(x + page.width as f32);
            d = d.max(y + page.height as f32)
        }
        let width = f32::from(w.viewport_size().width) - 290.;
        let height = f32::from(w.viewport_size().height) - 90.;
        self.zoom = ((width - 135.) / (c - a))
            .min((height - 155.) / (d - b))
            .clamp(0.0001, 4.);
        self.origin = [
            (width - (a + c) * self.zoom) / 2.,
            (height - (b + d) * self.zoom) / 2. + 12.,
        ];
    }
    fn zoom_at(&mut self, pt: [f32; 2], scale: f32) {
        let next = (self.zoom * scale).clamp(0.0001, 32.);
        for (i, x) in pt.into_iter().enumerate() {
            self.origin[i] = x - (x - self.origin[i]) * next / self.zoom
        }
        self.zoom = next;
    }
    fn value(&self, i: usize, cx: &App) -> String {
        self.fields[i].read(cx).value().trim().to_owned()
    }
}
impl EditorView {
    fn board_snapshot(&mut self) -> Result<Project> {
        self.sync_create()?;
        Ok(self
            .create
            .session
            .as_ref()
            .map(|s| s.project.clone())
            .unwrap_or_else(|| {
                Project::new(
                    self.editor.document.name.clone(),
                    self.editor.document.clone(),
                )
            }))
    }
    fn board_fields(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Result<()> {
        let b = &mut self.boards;
        let p = b.project.as_mut().context("No open boards")?;
        let name = p
            .page_summaries()
            .into_iter()
            .find(|v| v.id == p.active_page_id())
            .context("Missing page")?
            .name;
        let doc = p.active_document()?;
        let dpi = omuse::raster::export_resolution(doc) as f32;
        let points = boards::page_points(doc);
        let size = |axis: usize| {
            let n = if b.unit == Unit::Px {
                [doc.width, doc.height][axis] as f32
            } else {
                points[axis] as f32 * dpi / 72.
            };
            format!("{:.4}", n / b.unit.factor(dpi))
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_string()
        };
        let mut values = vec![name, size(0), size(1), dpi.to_string()];
        if b.fields.is_empty() {
            values.extend([
                "Accent".to_string(),
                "6857FF".to_string(),
                "Heading".to_string(),
            ])
        }
        b.fields.splice(
            0..b.fields.len().min(4),
            values
                .into_iter()
                .map(|v| cx.new(|cx| InputState::new(window, cx).default_value(v))),
        );
        Ok(())
    }
    fn reload_boards(
        &mut self,
        p: Project,
        fit: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        let b = &mut self.boards;
        b.epoch = b.epoch.wrapping_add(1);
        let epoch = b.epoch;
        b.project = Some(p.clone());
        for (_, im) in b.thumbs.drain() {
            cx.drop_image(im, Some(window));
        }
        if fit {
            b.fit(window)
        }
        self.board_fields(window, cx)?;
        cx.spawn_in(window, async move |view, cx| {
            let mut p = p;
            let mut ids = p.page_ids();
            ids.sort_by_key(|id| id != p.active_page_id());
            for id in ids {
                let (project, result) = cx
                    .background_executor()
                    .spawn(async move {
                        let result = p.page_document(&id).map(|d| {
                            let pixels = omuse::raster::composite(d);
                            let small = image::DynamicImage::ImageRgba8(pixels)
                                .thumbnail(600, 600)
                                .into_rgba8();
                            (id, render_image(&small))
                        });
                        (p, result)
                    })
                    .await;
                p = project;
                if !view
                    .update_in(cx, |this, _, cx| {
                        if this.boards.project.is_none() || this.boards.epoch != epoch {
                            return false;
                        }
                        match result {
                            Ok((id, t)) => {
                                this.boards.thumbs.insert(id, t);
                            }
                            Err(e) => this.status = format!("Preview unavailable · {e}"),
                        }
                        cx.notify();
                        true
                    })
                    .unwrap_or(false)
                {
                    break;
                }
            }
        })
        .detach();
        Ok(())
    }
    pub(super) fn board_command(
        &mut self,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.busy || self.inline_text.is_some() {
            return;
        }
        if self.crop.is_some() || self.editor.floating_selection_layer().is_some() {
            self.status = "Finish the crop or floating selection first".into();
            cx.notify();
            return;
        }
        self.finish_interaction(cx);
        let result = (|| -> Result<()> {
            if name == "outline-type" {
                let mut doc = self.editor.document.clone();
                let layer = doc
                    .find_layer_mut(&self.editor.active_layer)
                    .context("Select text or a shape")?;
                boards::outline_layer(layer)?;
                self.editor.replace_document_transaction(doc)?;
                self.changed(cx);
                self.status = "Created editable outlines · Undo restores live type".into();
                return Ok(());
            }
            let p = self.board_snapshot()?;
            if name == "export-artboard-pdf" {
                self.export_boards(p, "all-pdf", window, cx);
                return Ok(());
            }
            self.reload_boards(p, true, window, cx)?;
            self.status="Double-click to edit  ·  Drag boards to arrange  ·  Ctrl-drag artwork to move  ·  Ctrl+Alt-drag to copy  ·  Scroll to zoom  ·  Esc to return".into();
            self.focus.focus(window, cx);
            Ok(())
        })();
        if let Err(e) = result {
            self.boards.project = None;
            self.status = e.to_string()
        }
        cx.notify();
    }
    fn export_boards(
        &mut self,
        mut p: Project,
        mode: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let dir = omuse::identity::media_dir(
            omuse::identity::home_dir().unwrap_or_else(|| PathBuf::from("/tmp")),
            omuse::identity::MediaFolder::Pictures,
        );
        let file = match mode {
            "one-svg" => "Artwork.svg",
            "batch" | "web" => "Artwork",
            _ => "Artwork.pdf",
        };
        let task = cx.prompt_for_new_path(&dir, Some(file));
        self.busy = true;
        self.status = "Choose a new filename or a batch prefix".into();
        cx.spawn_in(window, async move |view, cx| {
            let result = match task.await {
                Ok(Ok(Some(mut path))) => {
                    cx.background_executor()
                        .spawn(async move {
                            let count = if matches!(mode, "batch" | "web") {
                                boards::batch(&mut p, &path, mode == "web")?
                            } else {
                                let ext = if mode == "one-svg" { "svg" } else { "pdf" };
                                if path.extension().is_none() {
                                    path.set_extension(ext);
                                }
                                ensure!(
                                    path.extension()
                                        .is_some_and(|v| v.eq_ignore_ascii_case(ext)),
                                    "Choose a .{ext} filename"
                                );
                                let ids = if mode == "all-pdf" {
                                    p.page_ids()
                                } else {
                                    vec![p.active_page_id().to_string()]
                                };
                                boards::export(&mut p, &ids, &path)?;
                                1
                            };
                            Ok::<_, anyhow::Error>(format!(
                                "Exported {count} file(s) to {}",
                                path.parent().unwrap_or(&path).display()
                            ))
                        })
                        .await
                }
                Ok(Ok(None)) => Ok("Export cancelled".into()),
                _ => Ok("Unable to open the export dialog".into()),
            };
            let _ = view.update_in(cx, |this, window, cx| {
                this.busy = false;
                this.status = result.unwrap_or_else(|e| format!("Export failed · {e:#}"));
                this.focus.focus(window, cx);
                cx.notify()
            });
        })
        .detach()
    }
    fn board_action(&mut self, action: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        if let Err(e) = self.try_board_action(action, window, cx) {
            self.status = format!("{e:#}")
        }
        cx.notify()
    }
    fn try_board_action(
        &mut self,
        action: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        let mut p = self.boards.project.clone().context("No artboards")?;
        let id = p.active_page_id().to_string();
        let active = self.editor.active_layer.clone();
        let b = &mut self.boards;
        if let Some(unit) = Unit::ALL.into_iter().find(|u| u.label() == action) {
            b.unit = unit;
            return self.board_fields(window, cx);
        }
        let mut structure = false;
        match action {
            "edit" | "save" | "outline-type" | "close" | "quit" => {
                b.project = None;
                for (_, im) in b.thumbs.drain() {
                    cx.drop_image(im, Some(window));
                }
                b.drag = None;
                b.guides = [None; 2];
                b.epoch = b.epoch.wrapping_add(1);
                self.focus.focus(window, cx);
                self.status = "Editing artboard · Shift+O for overview".into();
                if action != "edit" {
                    self.command(action, window, cx)
                }
                return Ok(());
            }
            "fit" => {
                b.fit(window);
                return Ok(());
            }
            "layout" | "styles" | "export" => {
                b.tab = match action {
                    "layout" => 0,
                    "styles" => 1,
                    _ => 2,
                };
                return Ok(());
            }
            "undo" | "redo" => {
                if self.create.session.is_none() {
                    if action == "redo" {
                        self.redo_or_collection(cx)?;
                    } else {
                        self.undo_or_collection(cx)?;
                    }
                    let project = self.board_snapshot()?;
                    return self.reload_boards(project, true, window, cx);
                }
                self.undo_create_change(action == "redo", cx)?;
                let project = self.board_snapshot()?;
                return self.reload_boards(project, true, window, cx);
            }
            "one-pdf" | "all-pdf" | "one-svg" | "batch" | "web" => {
                self.export_boards(p, action, window, cx);
                return Ok(());
            }
            "add" | "duplicate" | "resize" => {
                let name = b.value(0, cx);
                let dpi = b.value(3, cx).parse::<f32>().context("Enter DPI")?;
                ensure!((1.0..=9600.).contains(&dpi), "DPI must be 1–9600");
                let (w, h) = (
                    b.unit.pixels(&b.value(1, cx), dpi)?,
                    b.unit.pixels(&b.value(2, cx), dpi)?,
                );
                let next = match action {
                    "add" => {
                        let n =
                            p.add_blank_page(format!("Artboard {}", p.page_ids().len() + 1), w, h)?;
                        p.page_document_mut(&n)?.metadata["resolution"] = serde_json::json!(dpi);
                        n
                    }
                    "duplicate" => p.duplicate_page(&id)?,
                    _ => {
                        p.set_page_name(&id, name)?;
                        let mut d = p.page_document(&id)?.clone();
                        d.width = w;
                        d.height = h;
                        d.metadata["resolution"] = serde_json::json!(dpi);
                        p.replace_page_document(&id, d)?;
                        id.clone()
                    }
                };
                if action != "resize" {
                    if p.metadata.shared_background_component_id.is_some() {
                        omuse::create::apply_shared_background_to_page(&mut p, &next)?;
                    }
                    if !p.metadata.artboard_positions.is_empty() {
                        let all = boards::positions(&p);
                        let right = all
                            .iter()
                            .filter(|(q, _, _)| q.id != next)
                            .map(|(q, x, _)| *x as i32 + q.width as i32)
                            .max()
                            .unwrap_or(0);
                        p.metadata
                            .artboard_positions
                            .insert(next.clone(), [right + 180, 0]);
                    }
                    p.validate()?;
                    self.adopt_board_source()?;
                    let session = self.create.session.as_mut().unwrap();
                    session.checkpoint_structure();
                    session.project = p;
                    self.activate_page(&next, cx)?;
                    self.schedule_content_recovery();
                    let snapshot = self.board_snapshot()?;
                    return self.reload_boards(snapshot, true, window, cx);
                }
                p.set_active_page(&next)?;
                if action == "resize" && self.create.session.is_none() {
                    self.editor
                        .replace_document_transaction(p.active_document()?.clone())?;
                    self.changed(cx);
                    return self.reload_boards(p, true, window, cx);
                }
            }
            "grid" => {
                p.metadata.artboard_positions.clear();
                structure = true;
            }
            "earlier" | "later" => {
                let ids = p.page_ids();
                let i = ids.iter().position(|v| v == &id).unwrap();
                let to = if action == "later" {
                    (i + 1).min(ids.len() - 1)
                } else {
                    i.saturating_sub(1)
                };
                if i == to {
                    return Ok(());
                }
                p.reorder_page(&id, to)?;
                structure = true;
            }
            "remove" => {
                ensure!(p.page_ids().len() > 1, "Keep at least one artboard");
                self.remove_create_page(cx)?;
                self.schedule_content_recovery();
                let snapshot = self.board_snapshot()?;
                return self.reload_boards(snapshot, true, window, cx);
            }
            "swatch" | "link" | "unlink" => {
                let name = b.value(4, cx);
                if action == "swatch" {
                    let hex = b.value(5, cx);
                    let hex = hex.trim_start_matches('#');
                    ensure!(
                        hex.len() == 6 && hex.bytes().all(|v| v.is_ascii_hexdigit()),
                        "Use a six-digit hex colour"
                    );
                    let c = u32::from_str_radix(hex, 16)?.to_be_bytes();
                    let n = boards::change_swatch(&mut p, &name, [c[1], c[2], c[3], 255])?;
                    self.status = format!("Saved {name} · updated {n} linked layers");
                } else {
                    let brand = p.active_brand();
                    let color = brand.and_then(|kit| kit.colors.get(&name).copied());
                    let key = brand.map(|kit| format!("{}/{name}", kit.id));
                    let l = p
                        .active_document_mut()?
                        .find_layer_mut(&active)
                        .context("Select an object first")?;
                    if action == "link" {
                        let c = color.context("Save or choose a swatch first")?;
                        boards::link_color(l, b.fill, c, key.as_deref().unwrap())?;
                        b.fill = Some(c);
                        self.status = format!("Linked to {name}");
                    } else {
                        ensure!(!l.locked, "Unlock layer first");
                        if let Some(m) = l.metadata.as_object_mut() {
                            m.remove("omuseSwatch");
                            m.remove("omuseObjectSwatches");
                        }
                    }
                }
            }
            "save-style" | "apply-style" => {
                let name = b.value(6, cx);
                let l = p
                    .active_document()?
                    .find_layer(&active)
                    .context("Select live text first")?;
                let mut t = objects::live_text(l)?.context("Select live text first")?;
                if action == "save-style" {
                    if p.active_brand().is_none() {
                        p.add_brand(BrandKit::new("Studio"))?;
                    }
                    let kit = p
                        .brand_kits
                        .iter_mut()
                        .find(|k| Some(&k.id) == p.active_brand_id.as_ref())
                        .context("No brand")?;
                    kit.text_styles.insert(
                        name,
                        BrandTextStyle {
                            font: t.font_name,
                            size: t.font_size,
                            tracking: t.tracking,
                            leading: t.leading,
                        },
                    );
                    kit.validate()?;
                    structure = true;
                } else {
                    let style = p
                        .active_brand()
                        .and_then(|k| k.text_styles.get(&name))
                        .context("Choose a saved text style")?;
                    t.font_name = style.font.clone();
                    t.font_size = style.size;
                    t.tracking = style.tracking;
                    t.leading = style.leading;
                    let l = p.active_document_mut()?.find_layer_mut(&active).unwrap();
                    ensure!(!l.locked, "Unlock text first");
                    objects::set_live_text(l, t)?;
                }
            }
            _ => return Ok(()),
        }
        let fit = b.tab == 0;
        self.commit_boards(p, structure, fit, window, cx)
    }
    fn adopt_board_source(&mut self) -> Result<()> {
        let single = self.create.session.is_none();
        self.ensure_create()?;
        if single {
            self.create.session.as_mut().unwrap().project =
                self.boards.project.as_ref().unwrap().clone();
        }
        Ok(())
    }
    fn commit_boards(
        &mut self,
        p: Project,
        structure: bool,
        fit: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        p.validate()?;
        self.adopt_board_source()?;
        if structure {
            let session = self.create.session.as_mut().unwrap();
            session.checkpoint_structure();
            session.project = p.clone();
            self.schedule_content_recovery();
            self.boards.project = Some(p);
            if fit {
                self.boards.fit(window)
            }
            return Ok(());
        } else {
            let layer = self.editor.active_layer.clone();
            self.apply_creative_project(p.clone(), cx)?;
            if self.editor.document.find_layer(&layer).is_some() {
                self.editor.active_layer = layer;
            }
        }
        self.reload_boards(p, fit, window, cx)
    }
}
fn row() -> Div {
    div().flex().items_center().gap(px(6.))
}
impl EditorView {
    fn board_button(
        &self,
        id: &'static str,
        label: &'static str,
        highlight: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        button(
            id,
            label,
            if highlight {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            },
            cx,
        )
        .px(px(9.))
        .on_click(cx.listener(move |this, _, window, cx| this.board_action(id, window, cx)))
    }
    fn board_side(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let t = cx.omarchy().clone();
        let b = &self.boards;
        let mut side = div()
            .flex()
            .flex_col()
            .w(px(290.))
            .flex_shrink_0()
            .h_full()
            .p(px(16.))
            .bg(t.surface)
            .gap(px(12.));
        let mut tabs = row();
        for (i, (k, l)) in [
            ("layout", "Layout"),
            ("styles", "Styles"),
            ("export", "Export"),
        ]
        .into_iter()
        .enumerate()
        {
            tabs = tabs.child(self.board_button(k, l, i == b.tab, cx))
        }
        side = side.child(tabs);
        let label = |s: &'static str| div().text_size(px(12.)).text_color(t.secondary).child(s);
        let field = |i: usize, w: f32, cx: &mut Context<Self>| {
            div()
                .w(px(w))
                .child(input(("board-input", i), &b.fields[i], window, cx))
        };
        match b.tab {
            0 => {
                let mut units = row();
                for u in Unit::ALL {
                    units = units.child(self.board_button(u.label(), u.label(), u == b.unit, cx))
                }
                side = side
                    .child(label("Artboard name"))
                    .child(field(0, 258., cx))
                    .child(units)
                    .child(
                        row()
                            .child(div().w(px(80.)).child(label("Width")))
                            .child(div().w(px(80.)).child(label("Height")))
                            .child(label("DPI")),
                    )
                    .child(
                        row()
                            .child(field(1, 80., cx))
                            .child(field(2, 80., cx))
                            .child(field(3, 80., cx)),
                    )
                    .child(
                        row()
                            .child(self.board_button("resize", "Apply size & name", true, cx))
                            .child(self.board_button("add", "+ New", false, cx)),
                    )
                    .child(
                        row()
                            .child(self.board_button("duplicate", "Duplicate", false, cx))
                            .child(self.board_button("remove", "Remove", false, cx)),
                    )
                    .child(label("Page order"))
                    .child(
                        row()
                            .child(self.board_button("earlier", "Earlier", false, cx))
                            .child(self.board_button("later", "Later", false, cx))
                            .child(self.board_button("grid", "Grid", false, cx)),
                    )
                    .child(label("Drag the selected layer to another board"));
                let mut transfer = row();
                for (id, title, mv) in [
                    ("board-copy", "Drag to copy", false),
                    ("board-move", "Drag to move", true),
                ] {
                    transfer = transfer.child(
                        button(id, title, ButtonVariant::Secondary, cx).on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                                if !this.busy {
                                    this.boards.drag =
                                        Some(Drag::Transfer(mv, xy(e.position), None));
                                    cx.stop_propagation();
                                    cx.notify()
                                }
                            }),
                        ),
                    )
                }
                side = side.child(transfer);
            }
            1 => {
                let kit = b.project.as_ref().unwrap().active_brand();
                if let Some(scene) = self
                    .editor
                    .document
                    .find_layer(&self.editor.active_layer)
                    .and_then(|l| l.vector_scene.as_ref())
                {
                    let mut fills = row().flex_wrap();
                    let mut seen = std::collections::BTreeSet::new();
                    for (i, c) in scene
                        .objects
                        .iter()
                        .filter(|o| !o.is_clip && o.fill_gradient.is_none())
                        .filter_map(|o| o.fill)
                        .filter(|c| seen.insert(*c))
                        .take(36)
                        .enumerate()
                    {
                        let [r, g, blue, _] = c;
                        fills = fills.child(
                            button(
                                ("board-fill", i),
                                "",
                                if b.fill == Some(c) {
                                    ButtonVariant::Primary
                                } else {
                                    ButtonVariant::Secondary
                                },
                                cx,
                            )
                            .size(px(28.))
                            .px_0()
                            .child(
                                div()
                                    .size(px(20.))
                                    .bg(rgb(u32::from_be_bytes([0, r, g, blue]))),
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.boards.fill = Some(c);
                                    cx.notify()
                                },
                            )),
                        );
                    }
                    side = side
                        .child(label("Choose the artwork colour to replace"))
                        .child(fills);
                }
                side = side
                    .child(label("Global colour · name and hex"))
                    .child(row().child(field(4, 139., cx)).child(field(5, 107., cx)))
                    .child(
                        row()
                            .child(self.board_button("swatch", "Save / update", true, cx))
                            .child(self.board_button("link", "Link", false, cx))
                            .child(self.board_button("unlink", "Unlink", false, cx)),
                    );
                let mut colors = row().flex_wrap();
                if let Some(kit) = kit {
                    for (i, (name, c)) in kit.colors.iter().enumerate() {
                        let [r, g, b, _] = *c;
                        let hex = format!("{r:02X}{g:02X}{b:02X}");
                        let name = name.clone();
                        colors = colors.child(
                            button(("board-color", i), "", ButtonVariant::Secondary, cx)
                                .size(px(30.))
                                .px_0()
                                .child(
                                    div()
                                        .size(px(22.))
                                        .bg(rgb(u32::from_be_bytes([0, r, g, b]))),
                                )
                                .on_click(cx.listener(move |this, _, w, cx| {
                                    for (i, v) in [(4, name.clone()), (5, hex.clone())] {
                                        this.boards.fields[i] =
                                            cx.new(|cx| InputState::new(w, cx).default_value(v))
                                    }
                                    cx.notify()
                                })),
                        )
                    }
                }
                side = side
                    .child(colors)
                    .child(label("Text style · font, size, tracking, leading"))
                    .child(field(6, 258., cx))
                    .child(
                        row()
                            .child(self.board_button("save-style", "Save style", false, cx))
                            .child(self.board_button("apply-style", "Apply style", false, cx)),
                    );
                if let Some(kit) = kit {
                    let mut styles = row().flex_wrap();
                    for (i, name) in kit.text_styles.keys().enumerate() {
                        let name = name.clone();
                        styles = styles.child(
                            button(
                                ("board-style", i),
                                name.clone(),
                                ButtonVariant::Secondary,
                                cx,
                            )
                            .on_click(cx.listener(
                                move |this, _, w, cx| {
                                    this.boards.fields[6] = cx.new(|cx| {
                                        InputState::new(w, cx).default_value(name.clone())
                                    });
                                    cx.notify()
                                },
                            )),
                        )
                    }
                    side = side.child(styles)
                }
                side = side.child(self.board_button(
                    "outline-type",
                    "Convert type or shape to paths",
                    false,
                    cx,
                ));
            }
            _ => {
                side=side.child(label("Selected artboard")).child(row().child(self.board_button("one-pdf","Vector PDF",false,cx)).child(self.board_button("one-svg","SVG",false,cx)))
 .child(label("All artboards · in page order")).child(self.board_button("all-pdf","Multi-page vector PDF",true,cx)).child(self.board_button("batch","Separate SVGs",false,cx))
 .child(self.board_button("web","Web PNGs · 1×  2×  3×",false,cx))
 .child(label("Type exports as outlines. Photos remain images. Use standard export for masks and effects."))
 .child(label("For batches, choose a filename prefix. Existing files are protected."));
            }
        }
        side.child(div().flex_1())
            .child(label("Selected layer"))
            .child(
                div().truncate().child(
                    self.editor
                        .document
                        .find_layer(&self.editor.active_layer)
                        .map(|l| l.name.clone())
                        .unwrap_or_else(|| "None".into()),
                ),
            )
    }
    fn board_select(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<()> {
        if self.boards.project.as_ref().unwrap().active_page_id() != id {
            self.boards.fill = None;
            self.activate_page(id, cx)?;
            self.boards.project.as_mut().unwrap().set_active_page(id)?;
            self.board_fields(window, cx)?;
        }
        Ok(())
    }
    fn board_move(&mut self, e: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        let b = &mut self.boards;
        let pt = xy(e.position);
        match b.drag.as_mut() {
            Some(Drag::Pan(d)) => b.origin = [pt[0] - d[0], pt[1] - d[1]],
            Some(Drag::Board(id, offset, pos)) => {
                let x = (pt[0] - b.origin[0] - offset[0]) / b.zoom;
                let y = (pt[1] - b.origin[1] - offset[1]) / b.zoom;
                (*pos, b.guides) = boards::snap(
                    b.project.as_ref().unwrap(),
                    id,
                    x,
                    y,
                    if e.modifiers.alt { 0. } else { 6. / b.zoom },
                );
            }
            Some(Drag::Transfer(_, pos, _)) => *pos = pt,
            _ => return,
        }
        cx.notify();
    }
    fn board_drop(&mut self, e: &MouseUpEvent, window: &mut Window, cx: &mut Context<Self>) {
        let b = &mut self.boards;
        b.guides = [None; 2];
        let Some(drag) = b.drag.take() else { return };
        cx.notify();
        if matches!(drag, Drag::Pan(_)) {
            return;
        }
        let Some(mut p) = b.project.clone() else {
            return;
        };
        let (zoom, origin) = (b.zoom, b.origin);
        let result = (|| -> Result<()> {
            match drag {
                Drag::Board(id, _, pos) => {
                    if boards::positions(&p).iter().any(|(q, x, y)| {
                        q.id == id
                            && (x - pos[0]).abs() * zoom < 3.
                            && (y - pos[1]).abs() * zoom < 3.
                    }) {
                        return Ok(());
                    }
                    p.metadata
                        .artboard_positions
                        .insert(id, pos.map(|v| v.round() as i32));
                    self.commit_boards(p, true, false, window, cx)
                }
                Drag::Transfer(mv, _, start) => {
                    let pt = xy(e.position);
                    let (x, y) = ((pt[0] - origin[0]) / zoom, (pt[1] - origin[1]) / zoom);
                    let (page, l, t) = boards::positions(&p)
                        .into_iter()
                        .rev()
                        .find(|(q, l, t)| {
                            x >= *l
                                && x < *l + q.width as f32
                                && y >= *t
                                && y < *t + q.height as f32
                        })
                        .context("Drop inside another artboard")?;
                    let src = p.active_page_id().to_string();
                    let mut target = (x - l, y - t);
                    if let Some([sx, sy]) = start {
                        let id = self.editor.active_layer.clone();
                        let frame = self
                            .editor
                            .layer_placement(&id)
                            .context("Choose an editable object")?;
                        let (dx, dy) = (target.0 - sx, target.1 - sy);
                        if page.id == src && mv {
                            if dx.hypot(dy) * zoom < 3. {
                                return Ok(());
                            }
                            ensure!(
                                self.editor.move_layers(&[id], dx.round(), dy.round()),
                                "Unlock the layer first"
                            );
                            self.changed(cx);
                            let next = self.board_snapshot()?;
                            return self.reload_boards(next, false, window, cx);
                        }
                        target = (
                            frame.x + frame.width / 2. + dx,
                            frame.y + frame.height / 2. + dy,
                        );
                    }
                    let placed = boards::copy_to(
                        &mut p,
                        &src,
                        &page.id,
                        &self.editor.active_layer,
                        Some(target),
                        mv,
                    )?;
                    p.set_active_page(&page.id)?;
                    self.commit_boards(p, false, false, window, cx)?;
                    self.editor.active_layer = placed;
                    Ok(())
                }
                _ => Ok(()),
            }
        })();
        if let Err(e) = result {
            self.status = e.to_string()
        }
    }
    pub(super) fn board_view(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let t = cx.omarchy().clone();
        let b = &self.boards;
        let p = b.project.as_ref().unwrap();
        let pages = boards::positions(p);
        let header = row()
            .h(px(56.))
            .flex_shrink_0()
            .px(px(16.))
            .bg(t.surface)
            .child(
                div()
                    .text_color(t.accent)
                    .child(format!("ARTBOARDS   /   {}", pages.len())),
            )
            .child(div().w(px(24.)))
            .child(self.board_button("fit", "Fit all", false, cx))
            .child(format!("{:.1}%", b.zoom * 100.))
            .child(div().flex_1())
            .child(self.board_button("undo", "Undo board edit", false, cx))
            .child(self.board_button("redo", "Redo", false, cx))
            .child(self.board_button("save", "Save", false, cx))
            .child(self.board_button("edit", "Edit artboard  →", true, cx));
        let mut stage = div()
            .relative()
            .overflow_hidden()
            .flex_1()
            .h_full()
            .bg(t.inset)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, e: &MouseDownEvent, w, cx| {
                    let pt = xy(e.position);
                    let b = &mut this.boards;
                    b.drag = Some(Drag::Pan([pt[0] - b.origin[0], pt[1] - b.origin[1]]));
                    this.focus.focus(w, cx)
                }),
            )
            .on_scroll_wheel(cx.listener(|this, e: &ScrollWheelEvent, _, cx| {
                if this.boards.drag.is_none() {
                    let d = f32::from(e.delta.pixel_delta(px(24.)).y);
                    this.boards
                        .zoom_at(xy(e.position), (d * 0.004).clamp(-0.6, 0.6).exp());
                    cx.notify()
                }
            }));
        let mut ruler = (0., 0.);
        for (i, (page, mut x, mut y)) in pages.into_iter().enumerate() {
            let active = page.id == p.active_page_id();
            if let Some(Drag::Board(id, _, pos)) = &b.drag
                && id == &page.id
            {
                x = pos[0];
                y = pos[1];
            }
            let (left, top) = (b.origin[0] + x * b.zoom, b.origin[1] + y * b.zoom);
            if active {
                ruler = (left, top)
            }
            let (w, h) = (page.width as f32 * b.zoom, page.height as f32 * b.zoom);
            if left + w < 0.
                || top + h < 0.
                || left > f32::from(window.viewport_size().width)
                || top > f32::from(window.viewport_size().height)
            {
                continue;
            }
            let id = page.id.clone();
            let name = format!("{:02}   {}", i + 1, page.name);
            let item = div()
                .id(("board", i))
                .absolute()
                .left(px(left))
                .top(px(top))
                .w(px(w))
                .h(px(h))
                .bg(rgb(0xffffff))
                .when(!b.thumbs.contains_key(&id), |d| {
                    d.child(
                        div()
                            .absolute()
                            .left(px(10.))
                            .top(px(8.))
                            .text_color(rgb(0x58627c))
                            .child("Rendering…"),
                    )
                })
                .when_some(b.thumbs.get(&id), |d, im| {
                    d.child(gpui_kit::img(im.clone()).size_full())
                })
                .child(
                    div()
                        .absolute()
                        .top(px(-25.))
                        .left_0()
                        .max_w(px(w.max(60.)))
                        .truncate()
                        .text_color(if active { t.accent } else { t.secondary })
                        .child(name),
                )
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .border_2()
                        .border_color(if active { t.accent } else { t.divider() }),
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, e: &MouseDownEvent, w, cx| {
                        cx.stop_propagation();
                        if this.busy {
                            return;
                        }
                        this.focus.focus(w, cx);
                        if let Err(err) = this.board_select(&id, w, cx) {
                            this.status = err.to_string();
                            cx.notify();
                            return;
                        }
                        if e.click_count >= 2 {
                            this.board_action("edit", w, cx);
                            return;
                        }
                        let pt = xy(e.position);
                        if e.modifiers.control {
                            let at = [
                                (pt[0] - left) / this.boards.zoom,
                                (pt[1] - top) / this.boards.zoom,
                            ];
                            if let Some(hit) = hit_layer_at(&this.editor, at[0], at[1]) {
                                this.layer_selection
                                    .click(hit.clone(), SelectionAction::Replace);
                                this.editor.active_layer = hit;
                                this.boards.fill = None;
                                this.boards.drag =
                                    Some(Drag::Transfer(!e.modifiers.alt, pt, Some(at)));
                            }
                            cx.notify();
                            return;
                        }
                        this.boards.drag =
                            Some(Drag::Board(id.clone(), [pt[0] - left, pt[1] - top], [x, y]));
                        cx.notify()
                    }),
                );
            stage = stage.child(item);
        }
        let dpi = omuse::raster::export_resolution(&self.editor.document) as f32;
        let factor = b.zoom * b.unit.factor(dpi);
        let base = 10f32.powf((58. / factor).log10().floor());
        let step = [base, 2. * base, 5. * base, 10. * base]
            .into_iter()
            .find(|s| s * factor >= 57.)
            .unwrap_or(base * 10.);
        for (axis, offset, extent) in [
            (0, ruler.0, f32::from(window.viewport_size().width) - 290.),
            (1, ruler.1, f32::from(window.viewport_size().height)),
        ] {
            let mut strip = div()
                .absolute()
                .left_0()
                .top_0()
                .bg(t.background)
                .text_color(t.secondary)
                .text_size(px(10.));
            strip = if axis == 0 {
                strip.w_full().h(px(20.))
            } else {
                strip.w(px(40.)).h_full()
            };
            let first = (-offset / (step * factor)).ceil() as i64;
            for i in first..first + 100 {
                let pos = offset + i as f32 * step * factor;
                if pos > extent {
                    break;
                }
                let n = i as f32 * step;
                let text = if step < 1. {
                    format!("{n:.2}")
                } else {
                    format!("{n:.0}")
                };
                let mark = div().absolute().border_color(t.divider()).child(text);
                strip = strip.child(if axis == 0 {
                    mark.left(px(pos)).pl(px(4.)).border_l_1()
                } else {
                    mark.top(px(pos)).pl(px(3.)).border_t_1()
                });
            }
            stage = stage.child(strip);
            if let Some(n) = b.guides[axis] {
                let line = div().absolute().bg(rgb(0xea63bd));
                let pos = b.origin[axis] + n * b.zoom;
                stage = stage.child(if axis == 0 {
                    line.left(px(pos)).w(px(1.)).h_full()
                } else {
                    line.top(px(pos)).h(px(1.)).w_full()
                });
            }
        }
        stage = stage.child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .w(px(40.))
                .h(px(20.))
                .bg(t.surface)
                .text_color(t.accent)
                .text_center()
                .child(b.unit.label()),
        );
        if let Some(Drag::Transfer(mv, pt, _)) = &b.drag {
            stage = stage.child(
                div()
                    .absolute()
                    .left(px(pt[0] + 10.))
                    .top(px(pt[1]))
                    .bg(t.accent)
                    .text_color(t.on_accent)
                    .p_2()
                    .child(if *mv { "Move" } else { "Copy" }),
            )
        }
        focus_scope("editor-root")
            .track_focus(&self.focus)
            .key_context("OmuseInput")
            .size_full()
            .flex()
            .flex_col()
            .bg(t.background)
            .text_color(t.foreground)
            .font_family(t.font)
            .text_size(px(13.))
            .on_mouse_move(cx.listener(Self::board_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::board_drop))
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.boards.drag = None;
                    this.boards.guides = [None; 2];
                    cx.notify()
                }),
            )
            .on_key_down(cx.listener(|this, e: &KeyDownEvent, w, cx| {
                if e.keystroke.key == "escape" {
                    this.board_action("edit", w, cx)
                } else if let Some(action) = ["save", "close", "quit"]
                    .into_iter()
                    .find(|action| this.shortcuts.chord(action) == e.keystroke.unparse())
                {
                    this.board_action(action, w, cx)
                }
            }))
            .child(header)
            .children(self.tab_strip(cx))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(stage)
                    .child(self.board_side(window, cx)),
            )
            .child(
                div()
                    .h(px(34.))
                    .flex_shrink_0()
                    .px_3()
                    .py_2()
                    .truncate()
                    .child(self.status.clone()),
            )
            .into_any_element()
    }
}

#[cfg(all(test, feature = "ui-test"))]
mod tests {
    use super::*;
    use gpui_kit::TestAppContext;
    #[gpui_kit::test]
    fn board_overview_edit_and_undo_preserve_original(cx: &mut TestAppContext) {
        cx.update(crate::init_test_theme);
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("Open.omuse");
        let (view, cx) = cx.add_window_view(|window, cx| {
            let mut v = EditorView::new(None, window, cx);
            v.dialog = Dialog::None;
            v.recovery = Recovery::at(tmp.path().join("recovery"));
            v.editor = Editor::new(omuse::model::Document::new(240, 160));
            v.path = Some(path.clone());
            v
        });
        view.update_in(cx, |v, w, cx| {
            v.command("artboards", w, cx);
            assert!(v.boards.project.is_some(), "{}", v.status);
            assert_eq!(v.path.as_ref(), Some(&path));
            assert!(v.create.session.is_none());
            v.try_board_action("mm", w, cx).unwrap();
            v.try_board_action("duplicate", w, cx).unwrap();
            assert_eq!(v.boards.project.as_ref().unwrap().page_ids().len(), 2);
            assert!(v.path.is_none());
            v.try_board_action("undo", w, cx).unwrap();
            assert_eq!(v.boards.project.as_ref().unwrap().page_ids().len(), 1);
            v.try_board_action("redo", w, cx).unwrap();
            assert_eq!(v.boards.project.as_ref().unwrap().page_ids().len(), 2);
            v.try_board_action("edit", w, cx).unwrap();
            assert!(v.boards.project.is_none());
        });
        cx.run_until_parked();
    }
}
