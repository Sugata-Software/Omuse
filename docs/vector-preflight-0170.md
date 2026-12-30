# Omuse 0.17.0 • Everyday vector design review

> **Historical RC1 report.** The [RC2 retest](release-0170-rc2-qualification.md)
> covers the sizing and text fixes, batch exports and PDF-compatible
> Illustrator opening. The findings below apply to RC1.

**30 December 2026 — Hold publication of RC1.** The packaged editor is
worth trying for logos, layouts and screen graphics on copies of projects.
Retain Illustrator for native AI files, live type exchange and print
handoff. A silent change in physical page size blocks publication for the
intended workflow. Text editing also needs a more reliable first click.

## What worked on CMachine

The Linux executable matched the [qualified build](release-0170-rc1-qualification.md)
from commit `8b00c5083a78a9f917304d4474a707bd4571a3d3`. All seven staged
file hashes matched the qualification record. These additional checks used
isolated 1920 × 1080 Wayland desktops and copies of the test designs.

- **Logo work.** Opened two overlapping SVG circles, selected both,
  subtracted one with Pathfinder, applied the result, undid and redid it.
  The exported crescent reopened with the intended transparent cutout.
- **Client revision.** Renamed the Bloom logo to Flora, duplicated the logo
  board, named the duplicate Alternate and moved it to third in page order.
  The linked Poppy colour changed across the six boards. Undo and redo
  restored the sampled colours. Save, close and reopen retained the names,
  order, colour and editable wording. Text layer names can still show the
  old wording in Layers.
- **Delivery.** Exported six numbered SVGs, 18 PNGs at 1×, 2× and 3× and
  an ordered six-page PDF. Checked all PNG dimensions. Reopened every SVG.
  The largest per-page mean absolute RGB difference from the native render
  was below 0.6% for both reopened SVG and 1× PNG on white. The PDF contained
  no bitmap objects. Neither measurement guarantees type or print fidelity.
- **Interchange.** Tried curves, dashed strokes, a linear gradient, a
  translucent group and an SVG text label. Omuse and librsvg chose visibly
  different fonts for text without a family. Keep editable text in the
  native project and outline final lettering for exchange.

## Release blocker • Physical size changes across SVG exchange

Measurements in millimetres use PDF page boxes reported by pdfinfo.
Independent SVG rendering used librsvg at 96 DPI. All three examples
involved digital files. No physical printer was used.

| Job | Intended | Measured |
| --- | --- | --- |
| Open external card SVG in Omuse and export PDF | 90 × 55 | 120.30 × 73.38 |
| Native card to PDF | 90 × 55 | 90 × 55 |
| Native card to SVG through external renderer | 90 × 55 | 119.06 × 72.76 |
| Native A4 to PDF | 210 × 297 | 210 × 297 |
| Native A4 to SVG through external renderer | 210 × 297 | 277.81 × 392.91 |

Reproduce by opening an SVG with root attributes `width="90mm"`,
`height="55mm"` and `viewBox="0 0 540 280"`. Open Artboards and select
mm. RC1 treats the imported 341 × 208 working pixels as 72 DPI. Export
a PDF and inspect the 341 × 208 point page. The independent reference
for the same SVG measured 255.118 × 155.906 points.

In the opposite direction, export the sample's 127 DPI card and flyer
as separate SVGs. The card declares unitless 450 × 275 dimensions. The
flyer declares 1050 × 1485. In a disposable test, declaring the physical
sizes in mm and keeping the original pixel bounds as the viewBox restored
both dimensions in the independent renderer. This was a file-level
experiment. The app and RC1 packages remain unchanged.

## Release plan

1. **Preserve page geometry.** Carry explicit physical bounds through SVG
   import, native save, reopen and export. Account for fractional CSS pixels
   before rounding. Simply changing the default DPI leaves rounding errors.
   Separate physical SVG output from the pixel viewport used internally for
   web PNGs and PDF generation. Preserve pixel-only SVGs and existing projects.
   Exercise both single and batch export on mm, cm, inches, points, pixels,
   viewBox-only inputs and mixed-DPI projects. Require physical dimensions
   within 0.1 mm after two round trips and exact web pixel dimensions.
2. **Fix direct text entry.** With Move, double-click a visible letter,
   press Ctrl+A and type. In repeated tests the editor appeared but the
   wording remained unchanged until the input field itself was clicked.
   Verify focus on the first keystroke, paste, Escape, Ctrl+Enter and Undo.
   A click inside the counter of an O selected underlying vector artwork.
   Prefer the text run for double-clicks within letters while retaining
   access to artwork through empty frame margins. Check layer naming after
   editing while respecting custom names.
3. **Retest on the final binaries.** Repeat the six-board job including the
   SVG measurements, Pathfinder, text entry and duplicate-name collision
   checks. Include the same hands-on flow on Windows. Rebuild from a fresh
   source revision, repeat regression and installer checks and verify new
   checksums. Keep 0.16.0 public until these checks pass and publication
   is approved.

Physical Windows hardware, the user's own Illustrator files, commercial
font availability, calibrated printing, CMYK, spot inks, bleed, PDF/X
and native Illustrator import remain outside this review. The last group
requires a separate product decision if a printer or client needs it.
