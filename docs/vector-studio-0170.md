# Omuse 0.17.3 vector design guide

Design a logo, apply it to several artboards and export a matching set. Keep a separate copy of older projects before saving new layouts and styles.

## Open Illustrator artwork

Choose **Open** and select the original `.ai` file. Windows Setup 0.17.3 includes `pdfinfo`, `pdftotext` and `pdftocairo`. Linux and the portable ZIP use separate Poppler tools. For Windows 0.17.0, follow the [Poppler installation steps](windows-installer.md#open-illustrator-and-pdf-files) and reopen Omuse. Illustrator's **Create PDF Compatible File** setting must have been enabled when saving. For a legacy or private-only file, use Illustrator to save a compatible copy or export SVG.

In **Artboards** (Shift+O), check each page. Layers marked **paths** contain editable vector objects. Double-click a shape to edit its nodes. **Pixels** identifies a rendered page when the artwork cannot be represented as supported paths. Keep the original for live type, native layers, links, effects, spot colours and profiles. Inspect the result before printing. Save edits as a new `.omuse` project. Export PDF or SVG to take the artwork back to Illustrator. Omuse does not write native AI files.

### Place one artboard or open the collection

**Open** loads all artboards in order, up to the 256-page project limit. **Import** places one artboard in the current document. Enter its number starting at 1, then choose how to fit it. A single dropped AI or PDF file offers the same controls. A batch drop places the first artboard from each file. **Open all artboards** switches to the full document and checks for unsaved edits first.

Where possible, Omuse expands embedded glyph outlines into editable paths. On some Illustrator artboards it can keep paths and image effects on separate layers in their original order. Look for **paths + pixels**. Import places these layers in a group. Undo removes the whole placement. If separation cannot be verified against the original rendering, the artboard opens as pixels.

The input limit is 64 MiB. At 144 DPI each artboard may use up to 16 megapixels, with 48 megapixels across the selected set. For a collection that exceeds the page or combined pixel limit, use **Import** to choose an individual artboard. A single artboard must still fit the per-page limit.

## Make a set of designs

1. Open a supported SVG, or start with a blank document and choose Vector. With Move selected, double-click artwork to edit paths and double-click live type to change the wording. Shift-click shapes to combine them. Pathfinder offers Unite, Subtract, Intersect, Exclude and Divide. Use Shape Builder to work with regions.
2. Press **Shift+O** or choose **Artboards**. Drag the background to pan, scroll to zoom and choose **Fit all** to find everything. Drag a board to arrange it. The rulers start at the active board. Hold Alt while arranging to bypass snapping. Double-click a board to edit it at full resolution.
3. Set the unit and DPI, enter dimensions and apply them, or choose **+ New** to make a board at that size. Changing the canvas bounds leaves the artwork at its existing scale. A 90 × 55 mm card at 300 DPI rounds to 1,063 × 650 pixels. Duplicate it for the back. **Earlier** and **Later** set the PDF order independently of the visual arrangement.
4. Use Ctrl-drag to reposition a layer, or Ctrl+Alt-drag to copy it to another board. You can also drag a copy or move from the Layout panel. The layer stays editable. Copy when moving would leave the source empty. A multi-object SVG is one layer in this view. Enter the Vector editor to manipulate individual paths.
5. Save the project as an **.omuse** package. Merely opening the overview preserves the existing destination. The first project-level change to a standalone document, such as adding a second board or a brand resource, requires a project destination. Save the original as well if you need both versions.

## Type and colour

Use T to click for point text or drag out a text frame. Select letters for font preview, weight, italics, size, colour and spacing. With the caret between letters, AV− and AV+ adjust the preceding character's tracking in half-pixel steps. With no selection, the weight, italic and size buttons affect existing text. Ctrl+Enter finishes. Save a heading or paragraph preset under **Artboards → Styles**. Presets store base font, size, tracking and leading. Explicit character overrides take precedence.

**Create outlines** converts a live type or shape layer to editable paths. Keep a live copy for wording changes. In Vector, create type on a curve. Editing that guide updates linked outlines during preview and commit. Removing the guide leaves the embedded curve in the type recipe. Reversing the type detaches the automatic link. Use the selected curve control to relink it.

Under **Styles**, save a named six-digit RGB swatch, choose the source fill in multi-colour artwork and select **Link**. Updating the named colour propagates across linked boards. **Unlink** removes the layer's links. This control targets solid fills. It does not replace gradient stops, stroke colours or pixels.

## Deliver files

Artboard export preserves explicit physical sizes in SVG and PDF. Reopening an Omuse artboard SVG restores its working DPI. A pixel-only SVG keeps pixel dimensions. Web PNGs at 1×, 2× and 3× use the working pixels independently of print size.

**Artboards → Export** offers one SVG or PDF, an ordered multi-page PDF, numbered SVGs and PNG sets at 1×, 2× and 3×. For a batch, supply a filename prefix. Omuse checks all names before rendering. If one already exists, choose a fresh prefix or folder. If another program creates a file during publication, the error reports how many were published. Existing files stay intact.

Vector output preserves supported paths and converts text to outlines. Bitmap content remains embedded pixels. Advanced adjustments, masks and unsupported blending require a different export. PDF page dimensions use each board's DPI and pixel bounds. This is RGB output. Check print specifications with the printer before relying on it for CMYK, PDF/X, spot inks, bleed or crop marks. Save the native project for subsequent editing.

## Try the Bloom example

Run the following command from `rust/` with a new destination folder.

```sh
cargo run --locked --example vector_identity -- ./bloom-proof
```

Open `bloom-proof/Bloom.omuse` and press **Shift+O**. The five boards contain a flower studio logo, two sides of a 90 × 55 mm card, a label and an A4 flyer. Double-click a board, then double-click a word to change it. Try updating the Poppy colour in Styles and check all five boards. The example also generates a PDF and separate SVGs. Its 127 DPI grid gives exactly five working pixels per millimetre.

## Qualification and limits

Smart guides snap the selected bounds as a group. Hold Alt during a move to bypass alignment to nearby objects and page edges.

The integration fixtures in `rust/tests/boards.rs` use generated shapes, text, an SVG icon and a small raster trace. They exercise representative parts of the design jobs. They do not qualify real customer artwork, every desktop gesture or professional printing. The overview uses thumbnails and hands off to one full-resolution editor at a time. Detached objects outside all boards and private Illustrator editing data remain outside this implementation.

### Open a vector PDF

Choose **Open** and select a PDF. This uses the same local Poppler tools as Illustrator import. Each supported page becomes editable path artwork on an artboard. Use Shift+O to review the pages and save a new .omuse project. Keep the source PDF for live type and press data.

The same file, page and pixel limits apply to PDFs. It stops if it cannot represent a page, including unsupported embedded images or effects. Use outlined vector-only files. Imported paths do not retain live fonts, spot inks, profiles, forms or links. Review layout and colour before printing. PDF and SVG export work without Poppler.

Run from `rust/` with the repository's locked toolchain and dependencies.

```sh
cargo test --locked --features ui-test --test boards --test vector_text_path
cargo test --locked --features ui-test --bin omuse -- boards_ui svg_import_ui inline_text
cargo test --locked --features ui-test --test boards -- --ignored --nocapture
```
