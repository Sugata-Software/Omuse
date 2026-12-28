# Omuse 0.13.0 Studio

[Install on Linux](install.md) · [Windows Setup](windows-installer.md) ·
[Release notes](releases/v0.13.0.md)

Switch between **Edit**, **Create** and **Ask Omuse** with your document open.

![The Linux editor showing a striped sunset and eight sampled colours](media/omuse-0.13-studio.png)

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
   editable page. Use **Alt+Page Up** and **Alt+Page Down** to switch pages.
   **Create → Brand** has a separate Sugata starter that applies the existing
   brand kit to live page objects.
5. **Ask Omuse** keeps tasks, references and review in the editor. Check
   **Connections** for availability. Choosing a task does not send a request.

Both images show the Linux development build. The [Aurora sample](media/aurora.svg)
is original artwork provided under the repository licence. To try the same
palette, export the SVG as a PNG, then open it in Omuse.

The illustration and palette take their cues from [Sugata Software](https://sugata.com.au/).
They ship with the editor. The desktop theme still controls the tools and panels.

## Tested builds

See the [Studio qualification record](release-0130-rc2-qualification.md) for
desktop, project compatibility and installation results. The Windows x64
build remains experimental and unsigned.
