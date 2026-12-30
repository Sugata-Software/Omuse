# Omuse 0.17.0 candidate guide

Vector design is the focus for this cycle. Photo and AI feature work is paused. The public version remains 0.16.0.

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

**Artboards → Export** offers one SVG or PDF, an ordered multi-page PDF, numbered SVGs and PNG sets at 1×, 2× and 3×. For a batch, supply a filename prefix. Use a fresh destination. A collision during publication can leave earlier files in place, and the error reports how many were published.

Vector output preserves supported paths and converts text to outlines. Bitmap content remains embedded pixels. Advanced adjustments, masks and unsupported blending require a different export. PDF page dimensions use each board's DPI and pixel bounds. This is RGB output. Check print specifications with the printer before relying on it for CMYK, PDF/X, spot inks, bleed or crop marks. Save the native project for subsequent editing.

## Try the Bloom example

Run the following command from `rust/` with a new destination folder.

```sh
cargo run --locked --example vector_identity -- ./bloom-proof
```

Open `bloom-proof/Bloom.omuse` and press **Shift+O**. The five boards contain a flower studio logo, two sides of a 90 × 55 mm card, a label and an A4 flyer. Double-click a board, then double-click a word to change it. Try updating the Poppy colour in Styles and check all five boards. The example also generates a PDF and separate SVGs. Its 127 DPI grid gives exactly five working pixels per millimetre.

## Development checks and limits

Across the 30 December Linux development builds, 675 distinct library checks, 102 desktop test cases and 37 integration checks passed. This total combines multiple runs by test name. A terminated run was reconciled against the test list and missing vector cases were run separately. Two ignored guided-mask tests, the full desktop suite and Windows are outside this count. Seven relevant desktop checks passed again after the last change to the initial selection tool. Release qualification is still pending.

The Bloom example reopened with five boards and Move selected. The card read 90 × 55 mm. Poppler reported 255.118 × 155.906 points for both sides of the card and 595.276 × 841.89 points for the A4 flyer, with no embedded images across the five pages. The example also changes the shared Poppy swatch after reopen and verifies that all five boards respond.

The Linux desktop exercise used a private 1920 × 1080 Wayland session. It covered an SVG logo, duplication, moving a board, recolouring one fill in one variant, exporting both pages through the file picker, entering node editing by double-click and exercising the inline type bar. Independent PDF rendering confirmed the two variants and no bitmap objects. A separate four-page generated fixture included an A4 page measuring 595.2 × 841.92 points.

The integration fixtures in `rust/tests/boards.rs` use generated shapes, text, an SVG icon and a small raster trace. They exercise representative parts of the design jobs. They do not qualify real customer artwork, every desktop gesture or professional printing. The overview uses thumbnails and hands off to one full-resolution editor at a time. Detached objects outside all boards and native Illustrator files remain outside this implementation.

### Open a vector PDF

Choose **Open** and select a PDF. Local Poppler tools (`pdfinfo` and `pdftocairo` on PATH) are optional and required for this import only. Each supported page becomes editable path artwork on an artboard. Use Shift+O to review the pages and save a new .omuse project. Keep the source PDF for live type and press data.

The importer accepts up to 32 pages and 64 MiB per source, with a combined 48 megapixel canvas limit at 144 DPI. It stops if it cannot represent a page, including unsupported embedded images or effects. Use outlined vector-only files. Imported paths do not retain live fonts, spot inks, profiles, forms or links. Review layout and colour before printing. PDF and SVG export work without Poppler.

Run from `rust/` with the repository's locked toolchain and dependencies.

```sh
cargo test --locked --features ui-test --test boards --test vector_text_path
cargo test --locked --features ui-test --bin omuse -- boards_ui svg_import_ui inline_text
cargo test --locked --features ui-test --test boards investigate_editable_pdf_import -- --ignored --nocapture
```

Release work still includes a full build and regression pass on Linux and Windows, normal-size desktop checks on the final binaries, interaction latency measurements on large documents, additional real-world SVG and print proofs and installer qualification.
