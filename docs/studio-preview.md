# Omuse 0.13.0 development preview

**0.13.0-dev** brings editing, page design and the optional assistant together.
The [published Linux and Windows downloads](https://github.com/Sugata-Software/Omuse/releases/tag/v0.12.0)
still install 0.12.0. The Windows preview installer is a private test build.

![The Linux editor showing a striped sunset and eight sampled colours](media/omuse-0.13-studio.png)

## Try the preview on Linux

With the [development prerequisites](../README.md) installed, run

```sh
git clone --branch feature/0.13-studio --single-branch https://github.com/Sugata-Software/Omuse.git Omuse-preview
cd Omuse-preview
cargo build --locked --manifest-path rust/Cargo.toml
./scripts/preview-studio.sh
```

The launcher accepts an optional image or project path. It uses a separate
configuration, history, cache and recovery directory under
`$XDG_STATE_HOME/omuse-studio-013-preview` (by default under `~/.local/state`).
It can read the existing local RAW and subject-selection runtime assets.
It does not install an app or isolate access to documents and provider accounts.

**Work on copies.** If a project retains edge-connected trace settings or SVG
accessibility labels and roles, it requires [project format 20](project-format.md).
Omuse 0.12.0 cannot reopen that project. Copy the whole project directory first.

## A quick tour

![New document showing Square, Portrait, Story and Widescreen presets](media/omuse-0.13-new-document.png)

1. Try **Ctrl+N**. Select an illustrated canvas size, then adjust the pixel
   dimensions. Only **Create** replaces the current canvas. The illustration
   stays in the dialog.
2. Open an image. In **Edit → Layers**, try an **Artwork** swatch or switch to
   **Sugata**. A click sets the foreground colour. It leaves existing pixels
   and the undo history alone. When there are too few distinct sampled
   colours, the Sugata palette is shown automatically.
3. See **Develop** for a quick RGB histogram. Both previews sample up to
   48 × 48 positions on the composite, weighted by opacity. Fine details may
   be missed. Use the colour picker for a specific pixel.
4. In **Create → Design**, filter by orientation. Clicking a design adds an
   editable page. The gallery prepares thumbnails in the background.
   **Create → Brand** has a separate Sugata starter that applies the existing
   brand kit to live page objects.
5. **Ask Omuse** keeps tasks, references and review in the editor. Check
   **Connections** for availability. Choosing a task does not send a request.

Both images show the running Linux preview. The [Aurora sample](media/aurora.svg)
is original artwork provided under the repository licence. To try the same
palette, export the SVG as a PNG, then open it in Omuse.

The illustration and palette take their cues from [Sugata Software](https://sugata.com.au/).
They ship with the editor. The desktop theme still controls the tools and panels.

## Local checks · 27 December 2026

On Linux with Rust 1.100.1, the debug build passed 73 focused interface tests,
28 trace and colour tests, and 11 ICC export and SVG metadata tests. The
editing journey covered paint, undo, redo, saving, reopening, gradients,
adjustments and PNG, JPEG, WebP and TIFF export. A headless Wayland session
covered the native editor at 1440 × 900 and the New dialog at 800 × 600.
The November full-suite result predates this preview.

## Before a release

Repeat the full optimized test and export runs on a frozen commit. Check startup
and thumbnail latency, keyboard navigation, desktop scaling and memory use on real
projects. Verify format 20 round trips and older-reader refusal on copies. Run
the Linux and Windows packaging and upgrade checks under the
[release policy](releases/README.md). Provider capability and billing require
separate verification.
