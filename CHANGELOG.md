# Omuse changelog

User-facing changes are grouped by release. Version numbers belong to Omuse;
they do not follow Compositor or OmaPhoto. See the [release policy](docs/releases/README.md)
for numbering, qualification and publication.

## Unreleased

## [0.17.3](https://github.com/Sugata-Software/Omuse/releases/tag/v0.17.3) — 2026-12-31

- Close a document with **Ctrl+W** or the **×** beside its tab. Closing the last document returns to Welcome, where you can start a new document, open a file or revisit recent projects.
- **Ctrl+Q** and the window close button quit Omuse and ask about unsaved changes in each document.

## [0.17.2](https://github.com/Sugata-Software/Omuse/releases/tag/v0.17.2) — 2026-12-31

### Illustrator and PDF artwork

- Open up to 256 artboards in a PDF-compatible Illustrator file or supported vector PDF, subject to the existing file and pixel limits. The previous limit was 32.
- Import a numbered artboard as a layer or group, or choose **Open all artboards**. Dropping one AI or PDF file offers the same choice. This fixes the unrecognised image format error for AI files.
- Keep more outlined text editable and separate supported vector paths from embedded images on compatible Illustrator artboards. Complex boards can still open as labelled pixels.

## [0.17.1](https://github.com/Sugata-Software/Omuse/releases/tag/v0.17.1) — 2026-12-30

- Windows Setup now includes Poppler for PDF and PDF-compatible Illustrator files. Import works offline without changing PATH. The portable ZIP still uses separately installed tools.

## [0.17.0](https://github.com/Sugata-Software/Omuse/releases/tag/v0.17.0) — 2026-12-30

- Check every SVG and web PNG batch filename before exporting. A conflict names the existing file and leaves the batch untouched.

- Open PDF-compatible Illustrator (.ai) files with optional Poppler. Supported artboards become editable paths and complex pages can fall back to labelled pixels. Save a separate Omuse master.
- Keep physical page sizes through SVG exchange, native save and artboard PDF export. Preserve pixel-only SVGs and the resolution of Omuse artboards.
- Double-click inside letters to edit type and type directly into the editor. Generated layer labels follow wording changes while custom names stay intact.

- Open supported vector PDFs as editable artboards with optional local Poppler. Save changes to a separate Omuse project.

- Arrange artboards with Shift+O. Use rulers, physical units, smart guides, spacing hints and layer transfers across boards.
- Open supported SVGs as editable artwork. Double-click text or vector layers with Move, combine selected shapes with Pathfinder and adjust type directly on the canvas.
- Save type presets, link solid fills to project swatches, convert text and shapes to outlines and keep curved text attached to its guide.
- Export individual artboards, multi-page vector PDFs, numbered SVGs and PNG sets at 1×, 2× and 3×. See the [vector design guide](docs/vector-studio-0170.md) for print and compatibility limits.

## [0.16.0](https://github.com/Sugata-Software/Omuse/releases/tag/v0.16.0) — 2026-12-30

- Add as layer now offers **Expand canvas**, **Fit layer inside** and **Keep cropped**. Expand is the default. Canvas can recover oversized layers, and image export warns when visible layer bounds cross the canvas edge.
- Opening photos, creating pages and changing canvas dimensions refit the view. Returning to a cached page restores its zoom and pan. Phone preview keeps the artwork's proportions.
- On wide desktops, Open and Add as layer have separate text labels. The footer identifies the current tool or mask and layer. The Canvas dialog has more room for anchors and extension options.
- The local photo tools are reachable from AI Connections. Larger local previews show mask edges against a transparency grid. Camera Raw sections remain available while preview work runs.
- Command search prioritises exact titles. Export editable SVG artwork can open the selected vector layer directly. Merge and batch tools offer separate file and folder choosers where applicable.
- Guard early Wayland keyboard events during startup before the keymap arrives. Skip missed key repeats after a slow frame to prevent a burst of edits.

## [0.15.0](https://github.com/Sugata-Software/Omuse/releases/tag/v0.15.0) — 2026-12-29

- Switch between Photo, Vector and Create on one canvas. Keep the same layers
  and document undo history. Ask Omuse remains available in the header.
- In Develop, preview local person, hair, face skin and clothing masks. Use
  them as selections or add editable masked layers. An optional experimental
  removal tool reconstructs the selection on a separate layer.
- In Camera Raw, try High ISO or Fine edges and apply curve presets to one
  channel at a time. Magnetic Lasso also checks thin strands and soft edges.
- Edit conic fills, adjust Bézier handles with the keyboard and clean isolated
  scanner dust before tracing. Keep a copy for older builds before using
  [project format 21](docs/project-format.md).
- Open Print & colour from Export to preview print dimensions and set output
  density with an embedded RGB profile. Large 16-bit PNGs stream by row.
- Reuse eligible native Camera Raw preview samples and recent thumbnails.
  Clearing recent history immediately removes pending thumbnail results.

See the [editing guide](docs/user-guide/studio-015.md) for controls,
model setup, compatibility and limits.

## [0.14.1](https://github.com/Sugata-Software/Omuse/releases/tag/v0.14.1) — 2026-12-29

- Open document now has separate **Browse files** and **Project folder**
  buttons. On Windows, the file picker shows images in Downloads and other
  folders again.

- On fast launches, Omuse shows the splash for about a second including the
  fade. Click or press a key to skip it. Reduced motion skips the wait and fade.

## [0.14.0](https://github.com/Sugata-Software/Omuse/releases/tag/v0.14.0) — 2026-12-29

- Keep the default text boxes clear of neighbouring text and inside the
  canvas margin on all 80 template variants.
- Detect the native Codex and Claude Code programs behind the standard Arch
  launchers and the default Omarchy account shortcuts. Custom account
  dispatchers still require explicit setup.
- Set up the optional local Studio models from Git Bash on Windows x64.

- Keep automatic subtitles aligned when a video has a delayed audio track or
  a gap in its audio timestamps.
- Scale Guided Mask edge refinement to small photos and reduce noise and
  brightness shifts in local restoration and enlargement.
- Show how to prepare an RGB copy when a Photoshop file uses an unsupported
  8-bit colour mode.

- [Browse six grades on your photo](docs/user-guide/studio-014.md), export a
  selected look with Amount as a portable `.cube`, and target an exact JPEG
  size limit with entries such as `250k`.
- Open recent projects in tabs with independent undo histories. Newly saved
  projects up to 16 MP include thumbnail previews.
- Refine hair and clothing edges before manual mask corrections. Optionally
  match local colour, lighting and grain when keeping an AI removal.
- Try local restoration, 2× enlargement, depth maps, directional relighting
  and editable speech transcription with the optional Studio models on Linux and Windows x64.
- Panorama now aligns adjacent frames. HDR merge estimates relative stops
  automatically and still accepts manual exposure brackets.

- [Magnetic Lasso](docs/user-guide/photo-editing.md#follow-an-edge-with-the-lasso)
  follows nearby edges as you draw. Press **L** and switch on **Magnetic**.
  Hold **Ctrl** for a freehand section. Both modes show the live outline.
- [Inspect clipping in Camera Raw](docs/user-guide/photo-editing.md#check-individual-channels-in-camera-raw)
  with **F8**, **Shift+F8** or **Alt** while dragging a light control.
  Dragging toward zero now snaps near neutral. Hold **Shift** for fine control.

- Camera Raw now shows the three largest slider changes in an imported XMP
  preset, with signed amounts and counts for skipped and unchanged settings.
  [Review the changes](docs/user-guide/editor-quality.md#review-an-xmp-preset-as-editing-intent)
  before loading them into your draft. If the photo or draft changes, Omuse
  drops the stale review when you try to use it.

## [0.13.0](https://github.com/Sugata-Software/Omuse/releases/tag/v0.13.0) — 2026-12-28

**Studio · Linux / Omarchy pre-release · unsigned experimental Windows**

[Release notes and compatibility guidance](docs/releases/v0.13.0.md)

- Switch between Edit, Create and Ask Omuse from the [Studio header](docs/studio-preview.md).
  Find tools by purpose and check the document name and unsaved changes at a glance.
- Start a canvas with illustrated, editable size presets. Browse editable
  templates two at a time and filter by orientation. Built-in previews keep their
  proportions and load without building full-size pages as you browse. After
  adding a design, use Alt+Page Up and Alt+Page Down to switch pages immediately.
- Pick a foreground colour from the artwork or Sugata palette and check a sampled
  RGB histogram in Develop. The previews leave the source pixels unchanged.

- Keep the photo visible beside Camera Raw controls, with fixed Fit/Preview/
  Apply/Cancel actions, optional sampling references and stable preview controls.
- Fit opened files after layout and preserve fitted photos when entering Camera
  Raw; detail zoom and pan remain available until Fit photo.
- Cancel subject refinement cooperatively, reuse guided-filter scratch and reject
  stale results after changing the document, page, layer or selection.
- Choose edge-connected background removal in Image Trace to preserve enclosed
  matching colours; existing saved trace options retain their current appearance.
- Include bounded accessible wording for visible curved text exported as outlined
  SVG, preserving supported labels through editable import and project roundtrips.

- Review copying or moving a bitmap mask between layers, preserving placement
  and requiring deliberate approval before replacing an occupied destination.
- Export 16-bit PNG/TIFF to a chosen RGB ICC profile with rendering intent and
  black point compensation, independently of display proof settings.

- Keep cancelled restoration workers admitted until they drain, and reject
  stale restoration previews or Keep actions after artwork/settings changes.

- Mark projects retaining edge-connected trace settings or SVG accessibility
  metadata as format 20 so older builds refuse the unsupported project explicitly.

## [0.12.0](https://github.com/Sugata-Software/Omuse/releases/tag/v0.12.0) — 2026-10-25

**Precision, kept editable · Linux / Omarchy pre-release · unsigned experimental Windows**

- Confirm Open, Import, Save and Export directly with Enter in the path field, preserving replacement review and unsaved-work guards.

- Keep explicit clipped-content and direct object selections during canvas dragging, so Edit contents moves artwork without moving its mask.

These changes are documented in [direct vector controls](docs/user-guide/vector-controls.md)
and the [editor-quality guide](docs/user-guide/editor-quality.md).

- Develop retained 16-bit photo recipes through the versioned Native16 Camera
  Raw path, with guarded background preview, native stage sampling and memory
  admission that avoids double-counting the active document/history. New native
  recipes require project format 19.
- Review a bounded subset of XMP preset intent in Camera Raw with explicit
  supported/approximate/unsupported fields and retained mapping provenance.
- Add experimental optional local click/box mask review with pinned model
  verification/repair, manual coverage correction and reversible mask/selection
  actions. Mask quality remains experimental and requires manual review.
- Preserve frozen pixels during byte-warp operations and render dithered
  vector objects in PDF instead of silently omitting their image content.
- Preserve Linux project permissions and bounded visible ownership/ACL/xattr
  policy during replacement, including Create page/component inheritance. Keep
  staged payloads private and retain prior packages on unconfirmed publication.
- Retain save notices with Retry/Save a Copy, recovery data and pending-close
  protection when publication succeeds but final verification is incomplete.
  Refuse blind retries against an existing destination whose prior identity is unknown.
- Inspect controlled object removal with paired Fit/100% layer-pixel crops and
  pinned pan/Center/Refresh controls on smaller windows. Refresh replaces an obsolete removal request; stale
  settings cannot be kept as the current result.
- Switch between clipping mask/content editing and cancel only an active vector
  gesture with Escape. Explicit mask rows select the mask alone.
- Import bounded `.cube` looks into editable photo stacks with 0–200% Amount.
  Tables stay embedded in the project; look projects require native format 17.
- Add opt-in perceptual gradients and deterministic fill dither, with explicit
  SVG/PDF conversion reports and native format 18 master preservation.
- Review Simplify against retained original paths, preserve corners and reset
  previews. Add opt-in tangent/perpendicular contacts for straight Pen segments.
- Compare up to three installed fonts on the user's text. Review shortcut
  conflicts with their current owner before an atomic draft reassignment.
- Retain a bounded allowlist of inert SVG leaf-object application metadata
  through editing and native/SVG round trips; resource and script restrictions remain.

- Manipulate retained linear/radial gradient endpoints, focus, radius and colour
  stops directly on the shared canvas, with synchronized inspector controls.
- Isolate nested vector groups with dimmed surroundings, scoped selection and
  breadcrumbs; Escape steps out while retaining edits.
- Repeat the last vector transform, transform editable copies, and create
  configurable stars/polygons. Swap solid vector fill/stroke with X.
- Keep editable vector clipping silhouettes and contents through Undo and
  `.omuse` save/reopen. Clipped projects require native format 16 / scene 5;
  keep a separate original for older readers.
- Inspect structured SVG/PDF compatibility reports and retain accepted SVG
  import notes with artwork. Closing reports preserves unfinished vector work.

## Windows installer for 0.11.0 — 2026-10-12

- Add a per-user setup wizard with Start menu/optional desktop shortcuts,
  upgrade and repair support, downgrade refusal and an uninstaller that
  preserves projects and settings. Fresh installs and the 0.10 → 0.11
  upgrade passed native Windows lifecycle tests. The installer wraps the
  unchanged reviewed portable release and remains unsigned experimental.
  See the [setup guide](docs/windows-installer.md) and
  [installer receipt](docs/releases/installers/v0.11.0.json).

## [0.11.0](https://github.com/Sugata-Software/Omuse/releases/tag/v0.11.0) — 2026-10-11

**A clearer canvas · Linux / Omarchy source pre-release · unsigned experimental Windows**

- Add contextual actions on the shared canvas for photos, editable text and
  artwork, pixel selections, layer groups, vector drafts and floating pixels.
  The dock wraps within the viewport, yields during gestures and painting,
  and uses existing commands and Undo. Hide/restore it with **Canvas actions**
  in shortcut search; the preference is saved.
- Add retained auto-layout frames for direct photo, text and vector layers:
  horizontal/vertical flow, padding, gaps, alignment, hug/fixed/fill sizing and
  bounded wrapping. Reflow joins the original edit's Undo transaction. Rules
  preserve editable sources; layout projects require native format 15. Nested
  frames, rotated children, general constraints and clipping relationships
  remain unsupported. Keep the retained master and Release rules in a separate
  copy for older editors. See the [illustrated guide](docs/user-guide/canvas-workflows.md).
- Compare AI proposals side by side, inspect individual previews, highlight
  visible preview differences and pin one retained variation for comparison.
  Comparing is local and preserves existing Keep/stale-result checks. Differences
  are explicitly measured at preview resolution; mismatched framing and missing
  original previews do not produce misleading pixel comparisons.
  Completed reviews have a compact footer so previews get more space; expand
  the composer to refine, with draft text, references and active Stop controls
  preserved. Review thumbnails preserve image proportions instead of stretching
  rectangular artwork into a square.

See the [release notes](docs/releases/v0.11.0.md) and
[qualification record](docs/release-0110-qualification.md) for exact source,
package evidence and platform limits. Preview comparisons use local images;
this release does not establish new live-provider access or image quality.

## [0.10.0](https://github.com/Sugata-Software/Omuse/releases/tag/v0.10.0) — 2026-10-11

**Shape your next idea · Linux / Omarchy source pre-release · unsigned experimental Windows**

- Add curve-preserving vector booleans, path Simplify/Offset/Outline controls,
  node splitting and endpoint joining, and a bounded Shape Builder gesture on
  the existing canvas. Shape Builder follows the full drag path, including the
  final segment on mouse release, retains holes, and supports opaque fills.
  Unsupported appearance and over-budget work fail before changing artwork.
  Native and assistant vector commands share the same
  transactional geometry path.
- Snap main-canvas node and handle drags to other visible artwork anchors and
  visible guides/grid lines within six screen pixels. Cache targets per drag,
  account for layer placement, and show the snapped position. Shift bypasses
  snapping while retaining the existing 45-degree constraint; dense work falls
  back to an unsnapped drag with a notice. Initial Pen clicks, whole-object moves
  and legacy path dialogs keep their existing behavior.
- Add grid and radial repeat controls with editable copies, retained originals,
  optional radial rotation and Undo. Counts include the original motif. Accepted
  copies remain independent; no persistent live repeat recipe is saved.
- Add opt-in **Texture · experimental** controlled removal using bounded patch
  matching and original donor coordinates for retained 16-bit sources. Context
  remains the default. Real-photo results are mixed; preview before keeping.
- Add converted 8-bit layered PSD export with explicit warnings for baked
  text/vector/effect content, and 16-bit RGB PSD/PSB merged-composite import with
  ICC conversion and retained precision. Keep `.omuse` as the editable master.
  Unsupported exchange semantics are refused; new exports preserve existing
  destination files. See [exchange limits](docs/psd-exchange.md).
- Respect Photoshop's white-matte transparency convention for merged previews,
  preserving straight layer pixels on export and interpreting merged alpha
  before colour conversion on import.
- View the last layered PSD export's destination filename and conversion notes with
  **Export conversion report** in command search. Reports remain in the current
  editor session; they are separate from import conversion reports.
- Broaden editable SVG import with reported text outlines and supported stroke
  expansion, while continuing to reject unsupported group compositing, clipping,
  filters and external resources. These bounded conversions report changes to
  editability; general SVG compositing and clipping remain unsupported.

- Prevent saturated colour spikes when lifting near-black tones in new Camera
  Raw edits, and keep strong shadow/highlight adjustments monotonic. Explicitly
  version the new tone mapping; saved unversioned recipes retain their previous
  appearance. Neutral recipes preserve exact original pixels.
- Show a bounded quick Camera Raw preview for eligible plain photos at reduced
  zoom, then automatically refine to the existing full-resolution result.
  Keep full-resolution Apply, exact sampler/scopes references, source-aware
  cache reuse, cancellation and one-step Undo. Complex documents and spatial
  effects retain the existing renderer. Restore the original view if refinement
  fails; editable vector scenes require explicit raster conversion.
- Add a synthetic photographic colour-regression corpus with perceptual-error,
  alpha and byte-level checks. References describe Omuse's current rendering;
  they do not establish Adobe parity or physical camera accuracy.
- Give standalone **Design & layout** requests bounded text and layer IDs from
  other collection pages, so a page-specific revision can target existing text
  without first selecting that page. Incomplete context is marked explicitly;
  locked layers and review-before-Keep remain enforced. This command change
  does not establish new live-provider qualification.

- Run Blur, Smudge and Liquify stroke calculations in the background for pixel
  layers and masks. Cancel pending work with **Escape** or the footer's
  **Cancel · Esc** button; cancellation keeps the artwork and Undo history intact.
- Discard late retouch results after document, page, selection or target changes.
  Admit one image worker per editor window, including while a cancelled worker finishes.
  Successful strokes retain the native-pixel behavior and one-step Undo.

Exact-source validation reported **1,554 Linux** and **1,536 Windows**
application passes, zero failures and five ignored on each platform. Optional
external-fixture tests can return early when their inputs are absent. The
packaged Linux application passed a bounded native Shape Builder/history
journey. Download publication and anonymous asset verification are recorded
separately in the [release qualification](docs/release-0100-qualification.md).
See the [release notes](docs/releases/v0.10.0.md) for compatibility and limits;
new Texture and tone recipes require a reader that understands their versions.

## [0.9.0](https://github.com/Sugata-Software/Omuse/releases/tag/v0.9.0) — 2026-10-04

**Photo detail, precise control · Linux / Omarchy source pre-release · unsigned experimental Windows**

- Reconstruct new controlled-removal results from surrounding, unselected
  context inward, using only the allowed sampling area. Refuse an edit without
  enough donor context before committing artwork. Saved recipes record the
  algorithm; older recipes keep their original behavior. Omuse 0.8 can display
  a saved result, but editing or resaving its new recipe there can lose the
  algorithm choice: preserve the original and use a separate rasterized copy
  for backward editing.
- Preserve a typed numeric value when moving focus to another control, while
  still rejecting invalid values or edits whose target has changed.
- Preserve a valid long stroke when mouse-up repeats its last recorded point;
  refuse an over-limit path explicitly before altering artwork.
- Retouch the source pixels of scaled, rotated or flipped photo layers with
  Blur, Smudge and Liquify, retaining the layer's pixel dimensions and placement.
  Soft selections limit the edited area. Mask retouch retains the mask's extent
  and outside coverage. These tools require an 8-bit raster layer or an existing
  mask and are bounded to 16 MP; oversized work and recoverable buffer-allocation
  failures leave the edit unapplied.
- Set Blur's **Radius px** independently of brush size, from **0.25–128 canvas
  pixels**. Blur preserves source alpha; Smudge carries colour along the stroke,
  and Liquify samples the original pixels through the completed displacement.
- Configure major grid spacing and minor subdivisions in **Canvas → View &
  alignment**. Grid drawing and snapping share the chosen spacing; dense lines
  simplify at low zoom. Hold Shift to bypass grid snapping for a gesture.
- Alt-click a **MASK** badge, or run **Inspect layer mask**, for a temporary
  grayscale inspection view. Return to the artwork before painting the mask;
  inspection adds no Undo step and does not change exported artwork.
- Release an ordinary layer folder with **Ungroup folder**, retaining child
  order, editable contents and placement in one Undo step. The command refuses
  folders with their own appearance settings, locks or clipping relationships
  that would change the result. **Ctrl+Shift+G** still ungroups vector objects.
- Keep inline text Apply/Cancel within the compact panel and wrap its keyboard
  hint at the minimum supported window size.
- Preview installed fonts on selected letters in the canvas text editor, search
  font names, commit with Enter or restore the original with Escape. With a caret,
  choose the font for subsequent typing without restyling the existing text.
  Long font lists retain readable row heights while scrolling.

Qualification passed 1,405 Linux and 1,387 Windows application tests (four
ignored on each), final native compact controls and installed-launcher journeys,
and exact cross-version package/export checks. See the
[release notes](docs/releases/v0.9.0.md) and [limits](docs/release-090-qualification.md).

## Download publication — 2026-10-04

The reviewed 0.8.0 Linux and experimental Windows archives were published with
permanent checksums and completed anonymous-download verification. This was a
publication update, separate from the 0.9 editing changes above.

## [0.8.0](https://github.com/Sugata-Software/Omuse/releases/tag/v0.8.0) — 2026-10-04

**Colour, curves and control · Linux / Omarchy source pre-release · unsigned experimental Windows**

- Build and use the editor on Windows 11 x86_64 from source with
  `scripts/build-rust.ps1`: open, edit, save and reopen canvases and Create
  collections, with settings in `%APPDATA%\omuse`, data and recovery in
  `%LOCALAPPDATA%\omuse`, and save/recovery locks. Camera RAW, local subject
  selection and MP4/GIF motion export work with `scripts/prepare-rust-assets.ps1`
  and FFmpeg on `PATH`, including lossy and deflate-compressed DNG files;
  `omuse.exe` opens without a console window, carries the Omuse icon and needs
  no Visual C++ Redistributable for the core editor. The optional ONNX subject
  runtime still needs its documented Visual C++ runtime. The window follows
  the Windows light or dark app mode, save dialogs start in the Pictures or
  Videos folder (also when redirected into OneDrive), long paths are supported,
  and saves wait for sync clients and scanners that briefly hold project files.
  CI runs the test suite and editing and motion journeys on Windows and keeps
  an unsigned package zip. This is an
  unsigned experimental build. Ask Omuse runs on Windows with Codex
  (including npm installs) and native Claude Code, using workspaces only the
  current user can open. The Windows port uses the same project formats as
  Linux. Native desktop and live-provider qualification remain separate from CI.

- Prevent Image Trace from panicking at image edges in development builds
  with integer overflow checks enabled.

- Select several vector objects on the main canvas with Shift-click or a
  marquee. Move, nudge, duplicate, group, ungroup and change their shared style;
  align, distribute, rotate and scale through the Layers inspector or command
  search. Nested groups retain their editable children and stacking order.
- Construct filled shapes with Unite, Subtract, Intersect, Exclude and Divide.
  Operations run in the background, preserve Undo and refuse unsupported open
  or stroke-only inputs. Curves become bounded polygonal paths in the result.
- Add editable linear/radial fills with 2–16 colour/alpha stops, geometry,
  Pad/Repeat/Reflect spread and gradient fitting. Strokes gain butt/round/square
  caps, miter/round/bevel joins, dash/gap patterns, offsets and miter limits.
  Controls apply in the shared Layers inspector; variable widths, stroke
  expansion, pattern and mesh fills remain planned.
- Import and export multiple SVG objects with supported gradients and stroke
  settings, names, organizational groups, transforms and object opacity.
  Main-canvas import appends to existing artwork. SVG text import, clipping,
  group opacity, paint-server strokes and external resources remain unsupported.
- Create editable text along a single curve in the Layers inspector, with font,
  size, tracking, start position, alignment and reverse direction. Retain the
  source curve, update text from a separately edited curve, or explicitly
  convert the text to glyph outlines. Saved outlines preserve appearance;
  subsequent text edits can use available fallback fonts. SVG/PDF export keeps
  the outlines, not an editable text recipe.
- Export the active vector artwork or legacy path as a vector PDF at document
  DPI. The bounded exporter preserves supported paths, transparency and Pad
  gradients, and refuses Repeat/Reflect rather than changing their appearance.
  It does not export the complete mixed photo composition, embed editable text,
  import PDF/AI files, or establish print-ready CMYK output.
- Find objects with matching fill, stroke or opacity; toggle an outline view
  with Ctrl+Y. Supported simple documents rerender vector editing previews at
  up to 4× resolution within a 16-million-pixel preview budget.
- Preserve soft selection coverage when making reveal/hide masks, including
  fractional or rotated layer placement, and when masking editable filters.
  New group/adjustment masks retain the correct canvas extent without moving
  their children. Imported PSD masks retain their
  outside coverage. Read Photoshop Levels gamma correctly, distinguish master
  Hue/Saturation from Colorize and report unsupported selective bands; malformed
  adjustment/mask records fail explicitly.
- Read external format-11 UTF-16 font runs alongside colour runs without
  changing cached artwork on open. Invalid or split-character ranges and
  overlaps within the same run type are refused. This does not add mixed-style
  Photoshop text conversion.
- Add **Hue range** beside RGB distance in Colour range: sampled hue, tolerance,
  softness, minimum saturation and inversion, with selection, add, subtract,
  intersect or editable layer-mask output. The saved mask retains pixels;
  the hue settings are not a persistent mask-generation recipe.
  The preview shows the combined selection for Add/Subtract/Intersect and
  refuses a draft if the underlying selection has changed.
- Inspect the actual encoded JPEG with **Fit** and **100%** views, drag/arrow
  panning, quality, DPI and matte controls. Preview stays bounded to 16 MP and
  does not change the working image. Compact controls keep the preview and
  export actions visible at the minimum supported window size.
- Restore editor keyboard focus after applying Camera Raw or a refined subject
  selection/mask, so **Ctrl+Z / Ctrl+Shift+Z** work immediately. A cancelled or
  failed background operation does not steal focus from the current control.
- Preserve exact 16-bit blend rounding when a masked edit keeps the original
  alpha, including partially transparent pixels and hidden colour values.
- Improve Blur, Smudge and Liquify strokes with fractional footprints and
  consistent spacing. Smudge carries the evolving paint; Liquify samples the
  untouched stroke source through accumulated displacement. Work limits reject
  excessive strokes without committing partial results. These remain raster
  tools, with broader real-photo quality evaluation still required.
- Add **Match reference colour** to the editable Filter stack and Precision &
  colour workspace. Load a bounded raster reference, set Amount and Preserve
  lightness, and retain the result as a reversible recipe with optional node
  masking. Alpha-weighted Oklab statistics support 8-bit and retained 16-bit
  sRGB/Display P3 evaluation; saved recipes keep statistics rather than the
  reference filename or pixels. This is global palette transfer, not semantic
  matching, camera calibration or HDR look matching.
- Save grouped scenes as canvas format **12**, gradients/advanced strokes as
  **13**, and editable text on curves as **14**. Flat legacy scenes retain
  format 11; ordinary canvases retain format 10. Formats 12–14 require this
  0.8.0 reader. Older releases also cannot read the new reference-match
  operation; use **Save As** to preserve a compatible original.

The exact-source Linux/Windows validation passed, alongside local photo,
recovery and native checks. Preview downloads have their own reviewed manifest
and publication step; interactive Windows, live Windows AI and broader hardware
qualification remain open.

See the [development qualification record](docs/vector-workflow-qualification.md)
and [workflow instructions](docs/user-guide/photo-vector.md) for the tested scope
and remaining limits.


## [0.7.0](https://github.com/Sugata-Software/Omuse/releases/tag/v0.7.0) — 2026-10-02

**Photos and vectors, one studio · Arch Linux / Omarchy · x86_64 source pre-release**

- Unify buttons and text controls around the toolbar's tighter 3-pixel corners
  across editing, Create, AI, dialogs, command search and colour pickers. Shared
  styling replaces local overrides. Compact headers retain the document's
  status indicator and full-name tooltip; long command/provider labels use
  ellipsis instead of clipping into neighbouring controls.
- See live colour swatches beside vector Fill/Stroke, brand colours, finishing
  colours and the Target colour uniformity reference. Vector swatches show
  transparency and disabled strokes, with inline invalid-hex feedback. Style
  fields use consistent inspector spacing; unavailable path actions are disabled
  and SVG import guidance matches the main canvas's Done button.
- Convert bitmap layers into editable vector artwork with **Image trace** on the
  main canvas: Logo/Illustration/Photo art presets, colour/gray/B&W modes,
  detail, smoothing, corner protection, noise, resolution and point budgets.
  Compare Source/Trace, keep or cancel, retain the original bitmap, and reopen
  saved trace settings. Keeping creates one document Undo step.
- Draw smooth Bézier points by dragging with the Pen tool. Move anchors and
  handles, use Alt to break handle alignment and Shift for angle constraints,
  click the first point to close a contour, and insert points on existing
  segments without changing the curve.
- Edit vector artwork directly on the **main canvas**, with object and style
  controls in the shared **Layers** inspector. **P** draws paths, **A** edits
  nodes and **V** moves objects; double-click in Move mode for its nodes. The photo,
  layer placement, masks and blending remain visible in the settled preview.
- Use Undo/Redo for individual vector edits while the canvas session stays open.
  **Done/Enter** keeps the session as one document Undo step; **Cancel/Escape**
  discards it. Switching editing tools/layers or saving keeps valid work before
  continuing. Shared zoom/pan, command search and shortcut help remain available.
- Build several editable paths, rectangles and ellipses in one artwork layer
  with **Shift+P**. Pick objects on the canvas or in the inspector, arrange their
  order/visibility and change fill, stroke and opacity. Valid style changes
  preview automatically. Geometry shares one derived image per artwork layer.
- Save vector artwork in **canvas format 11** with bounded, validated geometry
  and a checked display cache. Ordinary canvases continue to use format 10.
  Omuse 0.6.0 cannot open format 11; use Save As to retain an older copy.
  Pixel tools require explicit Rasterize, and replacing artwork clears its
  obsolete geometry rather than leaving an inconsistent editable object.
- Add editable **Target colour uniformity** to Filter stack: reference colour,
  hue range/falloff and independent hue, saturation and lightness strengths,
  with retained 16-bit evaluation, opacity and selection masks. New recipe
  nodes require 0.7.0; retain a Save As copy for 0.6.0.
- Exchange one styled editable SVG path through the path editor, preserving
  curves and compound holes. Import fits the SVG viewport proportionally;
  export uses a new filename and retains existing files. Unsupported artwork
  is refused explicitly. General SVG raster import remains available.
- Add corner nodes, exact curve-midpoint insertion, reverse/new subpaths and
  fill-rule controls. Fix compound-hole previews and stale path-dialog jobs;
  Apply remains one Undo step and compact controls remain scrollable.
- Use scale-aware, premultiplied Lanczos sampling for high-quality 16-bit
  transformed exports. Keep explicit Smooth and Nearest choices and exact
  identity samples; integrate reduced masks into source sampling to prevent
  masked-out colour leakage. Quality/resource limits are documented in the
  [photo/vector guide](docs/user-guide/photo-vector.md).
- Preserve hidden RGB in fully transparent editable-node blends, and check
  cancellation during retained-source promotion, colour conversion and
  high-quality sampling. Interrupted exports preserve existing destinations.

The approved long-term [photo/vector roadmap](docs/photo-vector-roadmap.md)
includes the remaining precision, masking, restoration, illustration and
interchange work. See the [release notes](docs/releases/v0.7.0.md) and
[qualification record](docs/release-070-qualification.md). This release does
not claim full Photoshop/Illustrator parity.

## [0.6.0](https://github.com/Sugata-Software/Omuse/releases/tag/v0.6.0) — 2026-10-01

**More control over every edit · Arch Linux / Omarchy · x86_64 source pre-release**

- Preview text on the artwork through the committed rendering path, colour
  selected letters, and preserve Unicode formatting while typing. Cancel keeps
  the original; applying a text draft is one Undo step.
- Search ten recent canvases and collections with **Ctrl+Alt+O** or the clock icon.
  Successful opens/saves persist across launches; Clear history leaves files
  intact. Import retains its existing **Ctrl+Shift+O** shortcut.
- Adjust brush, layer and transform values by dragging their labels, typing,
  or using arrow keys. Shift gives finer control, double-click resets, and
  Escape cancels a drag. Layer-opacity previews commit as one Undo step.
- Add ten Dither styles, explicit Bloom Glow, Vignette Overlay and Local
  Contrast with reversible previews, selection-aware Apply and Undo. These
  finishing tools target 8-bit raster copies and preserve retained masters.
- Import bounded PSB and SVG/SVGZ, choose SVG raster dimensions in Open/Import,
  and recover supported editable Photoshop text while retaining cached artwork
  for unsupported records. Import reports describe conversion limits.
- Grow painted, filled and gradient masks while preserving their placement,
  source artwork and outside coverage. New saves use **canvas format 10**;
  older Omuse versions cannot read them. Save As retains an older project copy.
  Read versions 1–10 and validate upstream UTF-16 colour runs before converting
  them into Omuse's native rich text. New files continue to use `.omuse`.
- Review changes made to a saved project by another process. Clean, idle
  projects can reload; local edits offer Keep editing, Save a copy or explicit
  discard/reload. Repeated saves coalesce the latest snapshot, and delayed
  saves/reloads preserve newer edits and unrelated dialog drafts.
- Generate selection outlines in background work with zoom-aware detail and
  bounded point counts. Exact selection masks remain unchanged. Add a 3:4 crop
  preset and explain unavailable layer actions before execution; Merge Down
  refuses source/effect bounds that would be lost outside the canvas.
- Pick neutral white balance and green/purple fringes in Camera Raw, and drag
  sampled tones or colours to adjust curves and the colour mixer. Stage-aware
  samples account for earlier grading, while cancellation restores the draft.
  Coalesced preview work retains only one active job and the newest request.

- Keep finishing choices and fixed actions usable at the minimum window size,
  including scrolling and typing into lower effect controls.
- Preserve raster Eraser and sampled Clone/Heal behavior with a transparent
  foreground colour, with exact pixels and compact reversible history.

The [qualification record](docs/release-060-qualification.md) records 1,105
application cases, exact-source CI, production desktop checks, previous-release
compatibility and complete installation rollback. See the [release notes](docs/releases/v0.6.0.md).

## [0.5.0](https://github.com/Sugata-Software/Omuse/releases/tag/v0.5.0) — 2026-09-30

**One project, one extension · Arch Linux / Omarchy · x86_64 source pre-release**

- Use `.omuse` for all new editable projects, Save/Save As defaults, recovery
  snapshots, examples and CLI instructions. Existing `.comp` projects still
  open; their first Save offers an `.omuse` copy and preserves the original.
- Confirm replacement of an existing Save As destination and check that exact
  disk version again before publication. A legacy project with an existing
  `.omuse` sibling cannot silently replace it.
- Save Create collections as schema version 2 with nested `.omuse` pages and
  components. Read version 1 collections and preserve lazy pages, resources,
  metadata and undo snapshots during atomic migration. Earlier releases cannot
  read version 2; use Save As to keep a version 1 copy when needed.
- Include single-canvas and collection `.omuse` packages in batch recipes.
  Collections use their saved active page; old `.comp` inputs remain supported.

The [qualification record](docs/release-050-qualification.md) records 970 passing
application tests, migration interoperability, native checks and complete rollback.
See the [release notes](docs/releases/v0.5.0.md).

## [0.4.0](https://github.com/Sugata-Software/Omuse/releases/tag/v0.4.0) — 2026-09-30

**Your AI, a clearer studio · Arch Linux / Omarchy · x86_64 source pre-release**

- Refine the right-hand editing, Create and AI panels with consistent widths,
  grouped sections, clearer primary actions and aligned controls. Create uses
  two rows of equal tabs, while AI tasks use a two-column grid. Connections gets
  its own full-height view and preserves the current brief and result when
  returning. Colours and focus styling continue to follow the Omarchy theme.
  Unavailable editing actions show disabled states, mask and clipping controls
  display their state, and short windows use a compact AI prompt area.
  See the [panel guide](docs/inspector-panels.md).
- Choose **Auto** or pin a subscription provider separately for each Ask Omuse
  task. Set preferred Assistant and Images roles, exclude connections from Auto,
  and see first-use routing before submitting. Pins and failed requests never
  fall back silently, and separately billed API access remains disabled.
- Optionally finish one image or image-edit request with editable layout and a
  caption/alt-text step. The bounded sequence uses one brief, at most three
  displayed subscription requests and one final review/Undo transaction. Stop,
  Local-only, stale source state or an invalid step prevents unsent work; saved
  replay guards the exact generated layer identities used by later edits.
- Name image layers created by earlier steps when reopening a saved workflow
  review, while retaining warnings for missing artwork references.
  See the [routing qualification record](docs/ai-routing-qualification.md) for
  the exact tested candidates and remaining release checks.
- Resolve Omarchy's mise-managed provider shims to the installed runtime before
  checking its identity. This fixes signed-in Codex installations appearing as
  Unverified after launching Omuse from the desktop. Wrapper, account and
  isolation checks remain enforced. Clarify first-use connection labels in the
  manual; see the [connection fix record](docs/ai-desktop-connection-fix.md).
- Recognize Claude Code's internal schema-delivery `StructuredOutput` call only
  for a requested structured assistant result. Continue rejecting every other
  tool route, require the final validated result and refuse unvalidated prose
  JSON. The preceding connection-fix candidate completed one installed Claude
  Design journey with five editable operations, Review, Keep, Undo and Redo;
  that historical live receipt retains its original runtime identity.

The [0.4.0 qualification record](docs/release-040-qualification.md) identifies
the combined runtime and test scope. See the [release notes](docs/releases/v0.4.0.md)
for update instructions, provider limits and remaining qualification work.

## [0.3.0](https://github.com/Sugata-Software/Omuse/releases/tag/v0.3.0) — 2026-09-30

**Crop, zoom and editable clipboard · Arch Linux / Omarchy · x86_64 source pre-release**

- Preview a movable crop with Free, Original, square, portrait and landscape
  ratios. Swap orientation, resize corners, nudge with arrows, and Apply or
  Cancel. Original layer pixels remain available and Apply is one undo step.
- Keep the inspected artwork point fixed when changing keyboard zoom stops,
  viewing actual pixels, or zooming with the wheel around the pointer.
- Copy and paste complete editable layer trees within the running Omuse session,
  retaining groups, type, masks, transforms, locks and advanced sources. Internal
  mask links receive fresh identities; missing dependencies and oversized
  payloads refuse before changing the clipboard or document.
- Publish image clipboard formats correctly on both Wayland and XWayland so
  other applications receive PNG instead of empty text.
- Send Wayland clipboard data in bounded nonblocking chunks so slow image
  consumers cannot hold the UI in a blocking write.
- Refuse pixel Cut when masks, opacity, live appearances or resampling would
  omit source content from the copied image. Refused pixel/mask cuts preserve
  the existing clipboard and artwork; complete editable layer Cut stays available.
- Reject delayed paste completions after the document, selection, clipboard or
  editing interaction changes. Update the manual and searchable shortcuts.

The exact public runtime passed 901 application cases and the complete GitHub
workflow, including editing/Create/motion journeys and all 80 template variants.
Production Wayland, production XWayland and the installed Wayland launcher each
passed 24 native checks. Foreground editing, exact PNG clipboard exchange and
complete 19-file rollback to 0.2.1 and back passed. See the
[qualification record](docs/editing-workflows-qualification.md) and
[release notes](docs/releases/v0.3.0.md) for identities and limits.

## [0.2.1](https://github.com/Sugata-Software/Omuse/releases/tag/v0.2.1) — 2026-09-29

**Safer AI image editing · Arch Linux / Omarchy · x86_64 source pre-release**

### AI image editing

- Protect locked artwork when building replacement, removal and background
  masks, including locked groups whose clipped layers depend on unlocked bases
  or hidden mask sources. The unlocked base remains editable outside the
  protected clipped contribution.
- Refuse canvas expansion when reevaluating a live blur, motion blur, noise or
  grain adjustment would change pixels in the original canvas. Pointwise
  adjustments and layer-local effects remain editable when the original
  translated pixels are preserved.
- Keep completed image results and retained references available through review
  and refinement if local history persistence fails, then remove their private
  workspace after its final consumer releases it. Discard still works when the
  history store is unavailable, without replacing damaged history.
- Restore same-session image results against a newly drawn selection while
  continuing to block Keep after artwork, document, project or session changes.
  Generate and Expand no longer react to unrelated selection changes.
- Restore visible shadow and reflection controls when refining a background
  result. Custom historical values that the preset controls cannot represent
  leave the current controls unchanged.
- Stop an image-variation batch when a candidate is invalid, stale, not retained
  in history or not locally qualified, rather than dispatching and relabeling a
  later request as qualified.

- Return editor focus after Apply/Remove local finishing so Ctrl+Z immediately
  undoes the artwork transaction.
- Add a practical [user manual](docs/user-guide/README.md), including local/AI
  object removal, photo editing, backgrounds, social content, motion and export.
  Correct the older Create guide's shortcut and task labels.

858 application cases and the final full GitHub workflow passed. Production
Wayland/XWayland and installed Wayland each passed 24 checks; full payload
rollback passed. Five live image operations passed on the preceding image
runtime; the final focus correction passed UI/native/Cua checks separately.
See the [qualification record](docs/ai-image-editing-qualification.md) and
[release notes](docs/releases/v0.2.1.md) for exact identities and scope.

## [0.2.0](https://github.com/Sugata-Software/Omuse/releases/tag/v0.2.0) — 2026-09-29

**Task-based Ask Omuse · Arch Linux / Omarchy · x86_64 source pre-release**

### AI creation and photo editing

- Choose a task in Ask Omuse: design, photo enhancement, captions, generation,
  replacement, removal, backgrounds or expansion. Starter briefs stay editable;
  the primary action and Ctrl+Enter always submit the selected task.
- Preview native exposure, brightness, contrast and saturation adjustments as
  editable layers. Original photo pixels remain intact; Keep is one undo step.
- See what will be shared, choose whether a design request includes the canvas,
  compare Before/After, copy captions and alt text, or refine a saved proposal.
- Keep the original task and newly selected references when refining a result.
  Photo and caption tasks reject empty or out-of-scope responses before Keep.

### Reliability

- Preserve early provider responses and enforce forbidden-operation checks even
  when messages arrive before the submission acknowledgement.
- Check connections concurrently with bounded, cancellable probes. Show Codex
  allowance snapshots when the official runtime provides them, without charging
  a separate API or consuming reset credits.
- Reject inconsistent Claude subscription evidence. Preserve AI history across
  concurrent windows, failed writes and large retained plans.
- Close Omuse from a focused text field using the configured Close shortcut;
  unsaved-work protection still applies.

### Documentation

- Track OmaPhoto's whole repository, including unreleased commits, pull requests,
  issue reports, tests and packaging, in the [maintained comparison](docs/omaphoto-comparison.md).
- Establish versioned release notes and automated publication from reviewed
  notes tied to an exact tested public source revision.
- Correct the project-format guide to identify the current version-9 writer.

The exact public runtime at `3dc3e46` passed 843 application tests, the complete
editing/Create/export journeys, 24 native checks on Wayland and 24 on XWayland,
and [GitHub Rust/installer validation](https://github.com/Sugata-Software/Omuse/actions/runs/36528288193).
Live ChatGPT-via-Codex checks used a synthetic still life; the exact runtime
passed history reopening, safe refinement, readable change review,
Before/After, Keep/Undo and Ctrl+Q. Claude, Grok and the broader image-operation
set are not live-qualified by this release. Direct API billing remains disabled.

[Full release notes and limitations](docs/releases/v0.2.0.md) ·
[AI qualification](docs/ai-experience-qualification.md)

## [0.1.0](https://github.com/Sugata-Software/Omuse/releases/tag/v0.1.0) — 2026-09-29

**First public source release · Arch Linux / Omarchy · x86_64**

- Native Rust/GPUI editor following the active Omarchy theme.
- Layered photo editing, masks, clipping, live adjustments, editable text and shapes.
- Camera Raw controls, RGB histogram, hue/saturation vectorscope and background preview processing.
- PSD import, retained 16-bit photo workflows, and local subject selection within documented limits.
- Ctrl+K search across 171 commands, 101 default shortcuts and custom shortcut recording.
- Reliable group movement, frontmost Auto Select, middle-button pan and Eraser smoothing.
- Editable multipage content, 20 templates / 80 size variants, brand resources and CSV variants.
- Raster/PDF content packs, bounded MP4/GIF exports and an optional reviewed assistant workflow.
- Staged saves and exports, recovery, and a one-command source installer with complete-generation rollback.

The runtime at `9c99e50` passed 808 application tests, editing/Create journeys,
native Wayland/XWayland checks and installed rollback. This is an early source
release; downloadable binaries and broader hardware/portability qualification
remain open. GitHub marks it as a pre-release; the app is named **Omuse**.

[Full release notes and limitations](docs/releases/v0.1.0.md) ·
[Installation](docs/install.md) · [Release evidence](docs/main-install-qualification.md)
