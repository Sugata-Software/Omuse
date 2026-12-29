//! Local-only previews. The worker receives one flattened PNG or a local audio
//! file. Only the editor can commit a result to a document.
use super::*;
use anyhow::{Context as _, ensure};
use gpui_kit::Div;
use omuse::motion::{MotionMedia, SubtitleTrack};
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Default)]
pub(super) struct Lab {
    cancel: Option<Arc<AtomicBool>>,
    identity: (u64, u64, u64, u64),
    preview: Option<Preview>,
    message: String,
    speech: bool,
}
impl Drop for Lab {
    fn drop(&mut self) {
        if let Some(flag) = &self.cancel {
            flag.store(true, Ordering::Release);
        }
    }
}
enum Preview {
    Image(Layer, Arc<RenderImage>, (u32, u32)),
    Speech(Box<MotionMedia>, SubtitleTrack),
}
fn audio(media: &MotionMedia) -> anyhow::Result<(&Path, u64, u64, u64)> {
    if let Some(a) = &media.audio {
        Ok((
            &a.path,
            a.source_start_ms,
            a.timeline_start_ms,
            a.duration_ms,
        ))
    } else {
        let c = media
            .clip
            .as_ref()
            .context("Choose an audio file or video clip first")?;
        Ok((
            &c.path,
            c.source_start_ms,
            0,
            c.source_end_ms.saturating_sub(c.source_start_ms),
        ))
    }
}
fn retime(mut track: SubtitleTrack, media: &MotionMedia) -> anyhow::Result<SubtitleTrack> {
    let (_, start, offset, length) = audio(media)?;
    let end = if length == 0 {
        u64::MAX
    } else {
        start.saturating_add(length)
    };
    track.cues.retain_mut(|c| {
        c.start_ms = c
            .start_ms
            .max(start)
            .saturating_sub(start)
            .saturating_add(offset);
        c.end_ms = c
            .end_ms
            .min(end)
            .saturating_sub(start)
            .saturating_add(offset);
        c.end_ms > c.start_ms
    });
    ensure!(!track.cues.is_empty(), "No speech in the selected trim");
    track.validate(None)?;
    Ok(track)
}

fn run(task: &str, source: &Path, out: &Path, cancel: &AtomicBool) -> anyhow::Result<()> {
    let root = std::env::var_os("OMUSE_STUDIO_MODELS")
        .map(PathBuf::from)
        .or_else(|| {
            omuse::identity::home_dir().map(|p| p.join(".local/share/omuse/studio-models-v1"))
        })
        .context("Set OMUSE_STUDIO_MODELS to a local model installation")?;
    let python = root.join(if cfg!(windows) {
        "runtime/Scripts/python.exe"
    } else {
        "runtime/bin/python"
    });
    ensure!(
        python.is_file(),
        "Run scripts/install-studio-models.sh in Bash (Git Bash on Windows) to install offline models"
    );
    ensure!(source.is_file(), "Choose an existing local media file");
    ensure!(!cancel.load(Ordering::Acquire), "Preview cancelled");
    let error = tempfile::tempfile()?;
    let mut command = Command::new(python);
    // Do not forward provider credentials, tokens or project configuration.
    command.env_clear();
    for key in [
        "PATH",
        "SystemRoot",
        "WINDIR",
        "TEMP",
        "TMP",
        "TMPDIR",
        "LANG",
        "LC_ALL",
        "HOME",
        "USERPROFILE",
    ] {
        if let Some(value) = std::env::var_os(key) {
            command.env(key, value);
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let mut child = command
        .args(["-I", "-c", include_str!("../assets/studio/worker.py")])
        .arg(&root)
        .arg(task)
        .arg(source)
        .arg(out)
        .stdin(std::process::Stdio::null())
        .stderr(error.try_clone()?)
        .spawn()?;
    let start = std::time::Instant::now();
    loop {
        if cancel.load(Ordering::Acquire) || start.elapsed().as_secs() > 1800 {
            let _ = child.kill();
            let _ = child.wait();
            anyhow::bail!("Local processing cancelled or timed out")
        }
        if let Some(status) = child.try_wait()? {
            if !status.success() {
                use std::io::{Read, Seek};
                let mut error = error;
                error.rewind()?;
                let mut bytes = Vec::new();
                error.take(8192).read_to_end(&mut bytes)?;
                let detail = String::from_utf8_lossy(&bytes);
                anyhow::bail!(
                    "Local model failed · {}",
                    detail
                        .lines()
                        .last()
                        .unwrap_or("Check model installation")
                        .chars()
                        .take(185)
                        .collect::<String>()
                )
            }
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(80));
    }
}
fn process(
    task: &str,
    label: &str,
    doc: Option<Document>,
    media: Option<MotionMedia>,
    selection: Option<omuse::editor::Selection>,
    cancel: &AtomicBool,
) -> anyhow::Result<Preview> {
    ensure!(!cancel.load(Ordering::Acquire), "Preview cancelled");
    let mut staging = tempfile::Builder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        staging.permissions(std::fs::Permissions::from_mode(0o700));
    }
    let temp = staging.tempdir()?;
    if let Some(media) = media {
        let out = temp.path().join("cues.srt");
        run(task, audio(&media)?.0, &out, cancel)?;
        let track = retime(SubtitleTrack::load(&out)?, &media)?;
        return Ok(Preview::Speech(Box::new(media), track));
    }
    let doc = doc.context("Missing source")?;
    let source = temp.path().join("source.png");
    let out = temp.path().join("preview.png");
    let mut original = raster::composite(&doc);
    original.save(&source)?;
    if task == "erase" {
        let selected = selection.context("Select an object first")?;
        ensure!(
            (selected.width, selected.height) == (doc.width, doc.height),
            "Selection size changed"
        );
        image::GrayImage::from_raw(doc.width, doc.height, selected.mask)
            .context("Invalid selection")?
            .save(temp.path().join("mask.png"))?;
    }
    run(task, &source, &out, cancel)?;
    let scale = if task == "enlarge" { 2 } else { 1 };
    let size = (doc.width * scale, doc.height * scale);
    ensure!(
        image::image_dimensions(&out)? == size,
        "Incorrect preview dimensions"
    );
    ensure!(!cancel.load(Ordering::Acquire), "Preview cancelled");
    let pixels = image::open(out)?.into_rgba8();
    let thumbnail = |pixels: &image::RgbaImage| {
        let scale = (560.0 / pixels.width() as f64)
            .min(480.0 / pixels.height() as f64)
            .min(1.);
        image::imageops::thumbnail(
            pixels,
            (pixels.width() as f64 * scale).round().max(1.) as u32,
            (pixels.height() as f64 * scale).round().max(1.) as u32,
        )
    };
    let (layer, thumb) = if matches!(task, "person" | "hair" | "face" | "clothes") {
        ensure!(pixels.pixels().any(|v| v[0] > 0), "Empty mask");
        let mut cutout = thumbnail(&original);
        let matte = thumbnail(&pixels);
        for (p, m) in cutout.pixels_mut().zip(matte.pixels()) {
            p[3] = ((u16::from(p[3]) * u16::from(m[0]) + 127) / 255) as u8;
        }
        let mut layer = workflow_ui::layer_from_pixels(label, original)?;
        layer.mask = Some(pixels.into());
        // Bake the transparency grid only into the inspection thumbnail.
        // It must never reach the editable pixels or the saved matte.
        for (x, y, p) in cutout.enumerate_pixels_mut() {
            let base = if (x / 16 + y / 16) % 2 == 0 {
                184u32
            } else {
                224
            };
            let alpha = u32::from(p[3]);
            for channel in &mut p.0[..3] {
                *channel = ((u32::from(*channel) * alpha + base * (255 - alpha) + 127) / 255) as u8;
            }
            p[3] = 255;
        }
        (layer, cutout)
    } else {
        let thumb = if task == "erase" {
            ensure!(
                pixels.pixels().any(|p| p[3] > 0),
                "Selection contains no visible pixels"
            );
            // Preview in context but only keep the selected repair.
            image::imageops::overlay(&mut original, &pixels, 0, 0);
            thumbnail(&original)
        } else {
            thumbnail(&pixels)
        };
        drop(original);
        (workflow_ui::layer_from_pixels(label, pixels)?, thumb)
    };
    Ok(Preview::Image(layer, render_image(&thumb), size))
}
impl EditorView {
    pub(super) fn discard_obsolete_lab(&mut self, cx: &mut App) {
        if (self.lab.cancel.is_some() || self.lab.preview.is_some())
            && self.lab.identity != self.lab_identity()
        {
            let speech = self.lab.speech;
            self.clear_lab(cx);
            self.lab.speech = speech;
            self.lab.message = "Source changed · preview discarded".into();
        }
    }
    pub(super) fn clear_lab(&mut self, cx: &mut App) {
        if let Some(Preview::Image(_, image, _)) = self.lab.preview.take() {
            cx.drop_image(image, None)
        }
        self.lab = Lab::default();
    }
    fn lab_identity(&self) -> (u64, u64, u64, u64) {
        (
            self.editor.instance_id(),
            self.editor.revision(),
            self.create.epoch,
            self.editor.selection_revision(),
        )
    }
    fn lab_start(
        &mut self,
        task: &'static str,
        label: &'static str,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<()> {
        ensure!(
            !self.busy && self.create.job.is_none() && self.lab.cancel.is_none(),
            "Finish the current job first"
        );
        if task == "erase" {
            let selected = self
                .editor
                .selection
                .as_ref()
                .context("Select an object to remove first")?;
            ensure!(
                selected.mask.contains(&0) && selected.mask.iter().any(|&v| v > 0),
                "Select an object and leave some background"
            );
        }
        let selection = if task == "erase" {
            self.editor.selection.clone()
        } else {
            None
        };
        let mut doc = None;
        let mut media = None;
        if task == "transcribe" {
            let m = self.motion_media_from_controls(cx)?;
            audio(&m)?;
            media = Some(m);
        } else {
            let d = &self.editor.document;
            let limit = if matches!(task, "restore" | "enlarge") {
                4
            } else {
                16
            };
            ensure!(
                u64::from(d.width) * u64::from(d.height) <= limit * 1000000,
                "Use an image up to {limit} MP"
            );
            if task == "enlarge" {
                ensure!(
                    omuse::model::valid_dimensions(d.width * 2, d.height * 2),
                    "2× exceeds canvas limits"
                )
            }
            doc = Some(d.clone());
        }
        let flag = Arc::new(AtomicBool::new(false));
        self.lab = Lab {
            speech: task == "transcribe",
            cancel: Some(flag.clone()),
            identity: self.lab_identity(),
            message: format!("{label} · processing locally…"),
            preview: None,
        };
        let guard = flag.clone();
        let job = cx
            .background_executor()
            .spawn(async move { process(task, label, doc, media, selection, &guard) });
        cx.spawn(async move |view, cx| {
            let result = job.await;
            let _ = view.update(cx, |this, cx| {
                if flag.load(Ordering::Acquire) {
                    return;
                }
                this.lab.cancel = None;
                this.lab.message = if this.lab.identity != this.lab_identity() {
                    "Source changed · preview discarded".into()
                } else {
                    match result {
                        Ok(preview) => {
                            this.lab.preview = Some(preview);
                            label.into()
                        }
                        Err(e) => format!("{e:#}"),
                    }
                };
                cx.notify()
            });
        })
        .detach();
        Ok(())
    }
    fn use_lab_selection(&mut self, cx: &mut Context<Self>) -> anyhow::Result<()> {
        ensure!(
            !self.busy && self.create.job.is_none() && self.lab.identity == self.lab_identity(),
            "Source changed · preview again"
        );
        ensure!(
            self.editor.floating_selection_layer().is_none(),
            "Finish moving the selection first"
        );
        let Some(Preview::Image(layer, _, (w, h))) = &self.lab.preview else {
            anyhow::bail!("Preview a mask first")
        };
        let mask = layer.mask.as_ref().context("Missing mask")?;
        let incoming = omuse::editor::Selection {
            width: *w,
            height: *h,
            mask: mask.pixels().map(|p| p[0]).collect(),
        };
        self.editor.finish_stroke();
        let next = omuse::selection_tools::combine(
            self.editor.selection.as_ref(),
            &incoming,
            self.selection_mode,
        );
        let previous = self.editor.selection.replace(next);
        self.editor.record_selection_change(previous);
        self.selection_box = None;
        self.clear_lab(cx);
        cx.notify();
        self.status = "Portrait selection ready · refine or save as a mask".into();
        Ok(())
    }
    fn lab_keep(&mut self, window: &mut Window, cx: &mut Context<Self>) -> anyhow::Result<()> {
        ensure!(
            !self.busy && self.create.job.is_none(),
            "Finish the current job first"
        );
        ensure!(
            self.lab.identity == self.lab_identity(),
            "Source changed · discard and preview again"
        );
        match self.lab.preview.as_ref().context("Preview first")? {
            Preview::Image(layer, _, size) => {
                self.editor
                    .insert_prepared_layers_sized(vec![layer.clone()], Some(*size))?;
                self.changed(cx);
                self.status = "Local result added as an editable layer".into();
            }
            Preview::Speech(source, track) => {
                let mut media = self.motion_media_from_controls(cx)?;
                ensure!(
                    &media == source.as_ref(),
                    "Media changed · transcribe again"
                );
                media.subtitles = Some(track.clone());
                media.subtitle_source_path = None;
                let mut document = self.editor.document.clone();
                omuse::motion::set_motion_media(&mut document, &media)?;
                self.editor.replace_document_transaction(document)?;
                self.changed(cx);
                self.sync_motion_fields(window, cx);
                self.status =
                    "Editable subtitles added · review timing and wording before export".into();
            }
        }
        self.clear_lab(cx);
        Ok(())
    }
    pub(super) fn lab_panel(&self, speech: bool, cx: &mut Context<Self>) -> Div {
        use inspector_ui::{panel_note, panel_section};
        let mut body = panel_section(
            if speech {
                "Automatic subtitles"
            } else {
                "Local AI · visible canvas"
            },
            cx,
        );
        if self.lab.speech != speech && (self.lab.preview.is_some() || self.lab.cancel.is_some()) {
            return body.child(panel_note(
                if speech {
                    "Finish or discard the local preview in Develop first."
                } else {
                    "Finish or discard the transcription in Motion first."
                },
                cx,
            ));
        }
        let actions: &[(&str, &str)] = if speech {
            &[("transcribe", "Transcribe speech")]
        } else {
            &[
                ("person", "Person"),
                ("hair", "Hair"),
                ("face", "Face skin"),
                ("clothes", "Clothing"),
                ("erase", "Remove selection · beta"),
                ("restore", "Restore"),
                ("enlarge", "Enlarge 2×"),
                ("left", "Light from left"),
                ("right", "Light from right"),
                ("depth", "Depth map"),
            ]
        };
        if self.lab.preview.is_none() && self.lab.cancel.is_none() {
            let mut row = div().flex().flex_wrap().gap_1();
            for &(task, label) in actions {
                row = row.child(button(task, label, ButtonVariant::Secondary, cx).on_click(
                    cx.listener(move |this, _, _, cx| {
                        if let Err(e) = this.lab_start(task, label, cx) {
                            this.lab.speech = speech;
                            this.lab.message = format!("{e:#}")
                        }
                        cx.notify()
                    }),
                ));
            }
            body=body.child(row).child(panel_note(if speech{"Uses audio first, then video. Up to 30 minutes. Review before replacing cues."}else{"Keep a portrait mask or use it as a selection. Removal adds a repair layer. Restore and enlarge up to 4 MP, other tools 16 MP."},cx));
        }
        if self.lab.speech == speech && !self.lab.message.is_empty() {
            body = body.child(panel_note(self.lab.message.clone(), cx))
        }
        let mut row = div().flex().flex_wrap().gap_1();
        if let Some(preview) = &self.lab.preview {
            let label = match preview {
                Preview::Image(layer, img, (w, h)) => {
                    body = body
                        .child(
                            gpui_kit::img(img.clone())
                                .w_full()
                                .h(if self.viewport.get().size.height >= px(780.) {
                                    px(264.)
                                } else {
                                    px(156.)
                                })
                                .object_fit(gpui_kit::ObjectFit::Contain),
                        )
                        .child(panel_note(format!("{w} × {h} · canvas fits output"), cx));
                    if layer.mask.is_some() {
                        row = row.child(
                            button("lab-select", "Use selection", ButtonVariant::Outline, cx)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let Err(e) = this.use_lab_selection(cx) {
                                        this.lab.message = format!("{e:#}");
                                    }
                                    cx.notify()
                                })),
                        );
                        "Add masked layer"
                    } else {
                        "Add layer"
                    }
                }
                Preview::Speech(_, track) => {
                    body = body.child(panel_note(
                        format!(
                            "{} cues · {}",
                            track.cues.len(),
                            track.cues[0].text.chars().take(100).collect::<String>()
                        ),
                        cx,
                    ));
                    "Replace cues"
                }
            };
            row = row.child(
                button("lab-keep", label, ButtonVariant::Primary, cx).on_click(cx.listener(
                    |this, _, window, cx| {
                        if let Err(e) = this.lab_keep(window, cx) {
                            this.lab.message = format!("{e:#}")
                        }
                        cx.notify()
                    },
                )),
            );
        }
        if self.lab.preview.is_some() || self.lab.cancel.is_some() {
            body = body.child(
                row.child(
                    button(
                        "lab-discard",
                        if self.lab.cancel.is_some() {
                            "Cancel"
                        } else {
                            "Discard"
                        },
                        ButtonVariant::Outline,
                        cx,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.clear_lab(cx);
                        cx.notify()
                    })),
                ),
            );
        }
        body
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(feature = "ui-test")]
    #[gpui_kit::test]
    fn preview_commit_checks_revision_and_undo_restores_dimensions(
        cx: &mut gpui_kit::TestAppContext,
    ) {
        cx.update(crate::init_test_theme);
        let (view, cx) = cx.add_window_view(|w, cx| EditorView::new(None, w, cx));
        cx.update(|w, cx| {
            view.update(cx, |this, cx| {
                this.editor = Editor::new(Document::new(8, 6));
                let image = image::RgbaImage::from_pixel(16, 12, image::Rgba([75, 120, 98, 255]));
                let layer = workflow_ui::layer_from_pixels("Enlarge", image.clone()).unwrap();
                this.lab.identity = this.lab_identity();
                this.lab.preview = Some(Preview::Image(layer, render_image(&image), (16, 12)));
                this.editor.add_layer("new work");
                assert!(this.lab_keep(w, cx).is_err());
                this.lab.identity = this.lab_identity();
                this.lab_keep(w, cx).unwrap();
                assert_eq!(this.editor.document.width, 16);
                assert!(this.editor.undo());
                assert_eq!(this.editor.document.width, 8);
                assert_eq!(this.editor.document.layers.len(), 2);
            })
        });
    }
    #[cfg(feature = "ui-test")]
    #[gpui_kit::test]
    fn portrait_mask_can_be_reused_or_saved_and_rejects_stale_selection(
        cx: &mut gpui_kit::TestAppContext,
    ) {
        cx.update(crate::init_test_theme);
        let (view, cx) = cx.add_window_view(|w, cx| EditorView::new(None, w, cx));
        view.update_in(cx, |v, w, cx| {
            v.editor = Editor::new(Document::new(8, 6));
            let image = image::RgbaImage::from_pixel(8, 6, image::Rgba([88, 80, 12, 255]));
            let mut layer = workflow_ui::layer_from_pixels("Hair", image.clone()).unwrap();
            let mask = image::RgbaImage::from_fn(8, 6, |x, _| {
                let m = (x * 30) as u8;
                image::Rgba([m, m, m, 255])
            });
            layer.mask = Some(mask.clone().into());
            let preview = || Preview::Image(layer.clone(), render_image(&image), (8, 6));
            v.lab.preview = Some(preview());
            v.lab.identity = v.lab_identity();
            v.editor.select_all();
            assert!(v.use_lab_selection(cx).is_err());
            v.editor.clear_selection();
            v.lab.identity = v.lab_identity();
            v.use_lab_selection(cx).unwrap();
            assert_eq!(v.editor.selection.as_ref().unwrap().mask[3], 90);
            assert!(v.editor.undo());
            assert!(v.editor.selection.is_none());
            v.lab.preview = Some(preview());
            v.lab.identity = v.lab_identity();
            v.lab_keep(w, cx).unwrap();
            let dir = tempfile::tempdir().unwrap();
            // Prepared layer insertion assigns a fresh document id.
            let id = v.editor.active_layer.clone();
            let path = dir.path().join("Hair.omuse");
            document::save(&v.editor.document, &path).unwrap();
            let loaded = document::open(&path).unwrap();
            assert_eq!(
                loaded
                    .find_layer(&id)
                    .unwrap()
                    .mask
                    .as_ref()
                    .unwrap()
                    .as_raw(),
                mask.as_raw()
            );
            assert!(v.editor.undo());
            assert!(v.editor.document.find_layer(&id).is_none());
        });
    }
    #[test]
    #[ignore = "requires portrait tools and OMUSE_STUDIO_TESTS/test.png (NASA astronaut)"]
    fn offline_portrait_and_repair() {
        let root = PathBuf::from(std::env::var_os("OMUSE_STUDIO_TESTS").unwrap());
        let source = image::open(root.join("test.png")).unwrap().into_rgba8();
        let (w, h) = source.dimensions();
        let mut doc = Document::new(w, h);
        doc.layers[0].image = Some(source.clone().into());
        for task in ["person", "face", "hair", "clothes", "erase"] {
            let sel = omuse::editor::Selection {
                width: w,
                height: h,
                mask: (0..w * h)
                    .map(|i| {
                        if (200..240).contains(&(i % w)) && (140..180).contains(&(i / w)) {
                            255
                        } else {
                            0
                        }
                    })
                    .collect(),
            };
            let Preview::Image(layer, _, size) = process(
                task,
                task,
                Some(doc.clone()),
                None,
                Some(sel.clone()),
                &AtomicBool::new(false),
            )
            .unwrap() else {
                panic!()
            };
            assert_eq!(size, (w, h));
            let pixels = layer.image.unwrap();
            if task == "erase" {
                assert!(pixels.pixels().zip(sel.mask).all(|(p, a)| p[3] == a));
                assert_ne!(pixels.get_pixel(220, 150), source.get_pixel(220, 150));
            } else {
                let mask = layer.mask.unwrap();
                let (x, y) = match task {
                    "clothes" => (140, 375),
                    "hair" => (199, 76),
                    _ => (222, 135),
                };
                assert!(mask.get_pixel(x, y)[0] > 128, "{task}");
                assert_eq!(mask.get_pixel(451, 140)[0], 0);
                if task == "person" {
                    assert!(mask.get_pixel(140, 375)[0] > 128);
                }
                assert_eq!(pixels.as_raw(), source.as_raw());
            }
        }
    }
    #[test]
    fn transcribed_cues_follow_the_source_trim_and_timeline_offset() {
        let track = SubtitleTrack::parse_srt(
            "1\n00:00:00,100 --> 00:00:01,200\nHello\n\n2\n00:00:03,000 --> 00:00:04,000\nLater\n",
        )
        .unwrap();
        let media = MotionMedia {
            audio: Some(omuse::motion::MotionAudioMedia {
                path: "speech.wav".into(),
                source_start_ms: 500,
                timeline_start_ms: 300,
                duration_ms: 600,
                volume: 1.,
            }),
            ..Default::default()
        };
        let clipped = retime(track, &media).unwrap();
        assert_eq!(clipped.cues.len(), 1);
        assert_eq!(
            (clipped.cues[0].start_ms, clipped.cues[0].end_ms),
            (300, 900)
        );
    }
    #[test]
    #[ignore = "requires local models, FFmpeg and OMUSE_STUDIO_TESTS fixture directory"]
    fn offline_studio_worker_smoke() {
        let root = PathBuf::from(std::env::var_os("OMUSE_STUDIO_TESTS").unwrap());
        let source = image::open(root.join("test.png")).unwrap().into_rgba8();
        let (w, h) = source.dimensions();
        let mut doc = Document::new(w, h);
        doc.layers[0].image = Some(source.clone().into());
        let flag = AtomicBool::new(false);
        let cancelled = AtomicBool::new(true);
        assert!(
            process(
                "restore",
                "Restore",
                Some(doc.clone()),
                None,
                None,
                &cancelled
            )
            .is_err()
        );
        let mut left = None;
        for task in ["restore", "enlarge", "depth", "left", "right"] {
            let Preview::Image(layer, _, size) =
                process(task, task, Some(doc.clone()), None, None, &flag).unwrap()
            else {
                panic!()
            };
            assert_eq!(
                size,
                if task == "enlarge" {
                    (w * 2, h * 2)
                } else {
                    (w, h)
                }
            );
            let out = layer.image.unwrap();
            assert!(out != source);
            if task == "left" {
                left = Some(out.clone())
            }
            if task == "right" {
                assert_ne!(left.as_ref(), Some(&out))
            }
        }
        // A smooth patch spanning both tile boundaries should keep its
        // brightness, including the partial tiles on the right and bottom.
        let flat = image::RgbaImage::from_pixel(207, 203, image::Rgba([144, 144, 144, 255]));
        let mut flat_doc = Document::new(207, 203);
        flat_doc.layers[0].image = Some(flat.into());
        for task in ["restore", "enlarge"] {
            let Preview::Image(layer, _, _) =
                process(task, task, Some(flat_doc.clone()), None, None, &flag).unwrap()
            else {
                panic!()
            };
            assert!(
                layer
                    .image
                    .unwrap()
                    .pixels()
                    .all(|p| p.0 == [144, 144, 144, 255])
            );
        }
        let media = MotionMedia {
            audio: Some(omuse::motion::MotionAudioMedia {
                path: root.join("test.wav"),
                source_start_ms: 0,
                timeline_start_ms: 0,
                duration_ms: 0,
                volume: 1.,
            }),
            ..Default::default()
        };
        let Preview::Speech(_, track) =
            process("transcribe", "Speech", None, Some(media), None, &flag).unwrap()
        else {
            panic!()
        };
        assert!(track.to_srt().unwrap().to_lowercase().contains("studio"));

        // A video can start well before its audio stream. Keep the same
        // recording, but move its packet timestamps forward three seconds.
        let tmp = tempfile::tempdir().unwrap();
        let clip = tmp.path().join("delayed.mkv");
        let ffmpeg = omuse::motion::Ffmpeg::discover().unwrap();
        let status = Command::new(ffmpeg.executable())
            .args([
                "-nostdin",
                "-v",
                "error",
                "-f",
                "lavfi",
                "-i",
                "color=black:size=96x64:rate=5:duration=12",
                "-itsoffset",
                "3",
                "-i",
            ])
            .arg(root.join("test.wav"))
            .args([
                "-map",
                "0:v",
                "-map",
                "1:a",
                "-c:v",
                "ffv1",
                "-c:a",
                "pcm_s16le",
            ])
            .arg(&clip)
            .status()
            .unwrap();
        assert!(status.success());
        let srt = tmp.path().join("delayed.srt");
        run("transcribe", &clip, &srt, &flag).unwrap();
        let shifted = SubtitleTrack::load(&srt).unwrap();
        assert_eq!(shifted.cues.len(), track.cues.len());
        for (later, original) in shifted.cues.iter().zip(&track.cues) {
            assert!(later.start_ms.abs_diff(original.start_ms + 3000) <= 2);
            assert!(later.end_ms.abs_diff(original.end_ms + 3000) <= 2);
        }
    }
}

#[cfg(all(test, feature = "ui-test"))]
#[gpui_kit::test]
fn studio_transcript_rechecks_media_and_keeps_embedded_editable_cues(
    cx: &mut gpui_kit::TestAppContext,
) {
    cx.update(crate::init_test_theme);
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("speech.omuse");
    let (view, cx) = cx.add_window_view(|w, cx| EditorView::new(None, w, cx));
    cx.update(|w, cx| {
        view.update(cx, |v, cx| {
            v.dialog = Dialog::None;
            v.editor = Editor::new(Document::new(32, 24));
            v.recovery = Recovery::at(dir.path().join("recovery"));
            v.sync_motion_fields(w, cx);
            let path = v.create.motion.audio_path.clone();
            path.update(cx, |f, cx| f.set_value("speech.wav", w, cx));
            let media = v.motion_media_from_controls(cx).unwrap();
            let cues = SubtitleTrack::parse_srt("1\n00:00:00,100 --> 00:00:01,200\nHello studio\n")
                .unwrap();
            v.lab.identity = v.lab_identity();
            v.lab.preview = Some(Preview::Speech(Box::new(media), cues.clone()));
            path.update(cx, |f, cx| f.set_value("different.wav", w, cx));
            assert!(v.lab_keep(w, cx).is_err());
            assert_eq!(v.editor.undo_depth(), 0);
            path.update(cx, |f, cx| f.set_value("speech.wav", w, cx));
            v.lab_keep(w, cx).unwrap();
            assert_eq!(v.create.motion.subtitles.as_ref(), Some(&cues));
            document::save(&v.editor.document, &project).unwrap();
            let doc = document::open(&project).unwrap();
            assert_eq!(
                omuse::motion::motion_media(&doc).unwrap().subtitles,
                Some(cues)
            );
            assert!(v.editor.undo());
            assert!(
                omuse::motion::motion_media(&v.editor.document)
                    .unwrap()
                    .subtitles
                    .is_none()
            );
        })
    });
}
