# Omuse `.omuse` project format

Every new editable project uses **`.omuse`**, including single canvases and
multi-page Create collections. Both are directory packages: copy or back up the
whole directory. Readers identify the contents, not just the filename suffix.

| Package | Manifest | 0.15.0 development write version |
| --- | --- | --- |
| Single canvas | `manifest.json`, `com.compositor.project` | 10–21, according to retained features |
| Create collection | `project.json`, `com.omuse.create-project` | 2 |

Version 21 requires the 0.15.0 development build. Omuse 0.14.1 reads through version 20.
Version 20 requires Omuse 0.13.0 or later. Omuse 0.12.0 reads versions
10–19 and 0.11.0 reads versions 10–15. Keep a copy before using newer
features if you need to return to an earlier version.

| Document version | Required retained content |
| --- | --- |
| 16 | Editable vector clipping / scene 5 |
| 17 | Embedded `.cube` colour-look tables |
| 18 | Perceptual/dithered gradient semantics or inert SVG application metadata / scene 6 |
| 19 | `Native16V1` Camera Raw recipe nodes, including disabled or zero-opacity nodes |
| 20 | Edge-connected retained trace settings, or retained SVG `aria-label` / `role` attributes |
| 21 | Conic gradients in scene 7, retained Clean scan settings, or adaptive Camera Raw detail nodes |

The new detail and scan flags default to false and are omitted when disabled.
Saving a scene after removing its last conic fill uses the lowest compatible
sidecar version for its remaining paints and metadata. A portrait cutout uses
ordinary image and mask data. Neither local model is needed to reopen it.

The writer selects the highest required version across all layers, including
nested groups and collection pages. A 0.12.0 reader reports `Unsupported project version 20`;
open that master with the newer Omuse build. Default trace settings omit the new scope field and keep their
existing version; earlier inert SVG `data-*` metadata keeps version 18. Ordinary
retained 16-bit source images alone keep version 10; plain scene 6 artwork can
be serialized as compatible scene 5 when it contains neither new paint semantics
nor extended metadata. A reader rejects a lowered manifest that contains newer
features. Missing Camera Raw `processing` retains `ByteCompatible` behavior and
is omitted on resave; it is never silently interpreted as `Native16V1`.

Look tables are embedded values with explicit encoded-sRGB/domain/clipping
semantics. Native camera processing retains word precision in its declared RGB
working space; it does not imply sensor-linear RAW, HDR or camera-profile parity.
Review conversion reports before exporting to SVG/PDF, and keep `.omuse` for
original gradient controls and editable recipes.

The save dialog adds `.omuse` automatically. An entered `.comp` suffix becomes
`.omuse`; other suffixes are preserved as part of the name (`photo.png.omuse`).
An existing destination requires **Replace project**, except when saving the
currently opened project. Disk changes invalidate the replacement confirmation.
Background saves verify the destination again before publishing it.

In development builds, a completed publication is distinct from confirmed
storage/identity verification. An unconfirmed result keeps recovery, dirty state
and pending-close protection, and offers Retry or Save a Copy. A missing saved
identity never authorizes a blind overwrite of an existing destination.

Linux exchanges complete package directories atomically. Windows uses a sequence
of moves; it can briefly leave the destination absent. A failed restoration
preserves complete old/new packages at explicit recovery paths. A failed final
backup move retains the old package at its actual location so lazy pages remain
readable. These cases have deterministic filesystem fault tests; they are not
evidence of a power-loss experiment or new native Windows qualification.

## Existing projects and collection migration

Legacy `.comp` projects still open without modification. Their first UI **Save**
offers an `.omuse` copy and retains the original. New recovery snapshots also use
`.omuse`; older `.comp` recovery sessions remain discoverable.

Version 1 collections contain `pages/<UUID>.comp` and
`components/<UUID>.comp`. Version 2 uses `.omuse` for both. The declared version
selects the layout: missing or malformed current packages never fall back to
legacy siblings. Pages, components, shared resources, brand data and document
metadata survive migration. Inactive documents remain lazily loaded.

Saving an older collection stages a complete version 2 replacement before the
atomic exchange. Reading alone never upgrades it. Omuse 0.4.0 and earlier cannot
read version 2 collections. Use **Save As** to a separate location to retain a
version 1 copy for those releases. Application versions and the two package
schema versions are independent.

CLI export and batch recipes use a collection's saved active page. Use Create's
content-pack export for multiple pages. The document manifest identifier remains
unchanged for compatibility; the public product and filename are Omuse.

## Single-canvas document schema, versions 1–15

A canvas package contains `manifest.json` and an `images/` directory of
`<layer UUID>.png` assets. Omuse reads and writes the JSON manifest and asset
layout through its native Rust document layer.

The manifest retains the legacy `com.compositor.project` identifier for wire
compatibility. Omuse writes version `10` for ordinary canvases, `11`–`14` for
vector scenes and `15` for retained layout. Versions `1`–`15` remain readable
subject to feature validation. It records the sRGB working space, document UUID, pixel
dimensions, active layer UUID, and layers in bottom-to-top order. Each layer
stores its UUID, name, visibility, transform (origin, size, clockwise rotation,
flips, sampling), and optional image filename. Blank layers have no image
asset. The identifier is format metadata, not the active product name; see the
[rename compatibility contract](omuse-rename.md).

Omuse 0.5.0 and earlier cannot open a new version-10 save, including canvas
pages saved inside a collection. Use **Save As** before editing if you need a
copy for an older release; application rollback does not downgrade project data.
A shared format number is not proof of complete cross-app interchange; a full
independently authored cross-app corpus remains a qualification gap.

Version 10 stores optional `maskOutsideCoverage` (integer `0` or `255`) so a
mask's reveal/hide background does not change when painting alters its border.
For newly grown folder masks this also selects their explicit placement, rather
than legacy edge-clamped folder sampling. Older records retain their previous
inference rule. Saving this new behaviour as version 9 would let old readers
silently change the artwork, so current saves require version 10.

The reader also accepts version-10 `text.colorRuns` from upstream packages:
`location` and `length` count UTF-16 code units; RGB components lie in `[0,1]`.
Runs must be ordered, non-overlapping and end at complete character boundaries.
They are converted to native UTF-8 byte ranges without rerendering the cached
text artwork. Conflicting native/upstream run encodings, oversized arrays and
malformed ranges are rejected. Native saves retain Omuse's richer `text.runs`.
Reading never changes the source package; `.comp` inputs still save to a new
`.omuse` copy.

Embedded PNGs preserve source pixels and transparency; transforms remain
separate. Projects survive moving or deleting imported source photos. Omuse
validates manifest data, writes package assets into a staged sibling and
replaces the destination only after the package is complete. The reader rejects
unsupported versions, invalid
metadata, missing assets, unsafe paths and oversized data before replacing the
live document.

Limits: 30,000 pixels per canvas/image side, 100 million total source pixels,
10,000 layers, 4 MiB manifest, 512 MiB per encoded asset. The active reader is
implemented in `rust/src/document.rs`. The inherited format contract is
attributed in [source provenance](source-provenance.md).

Undo history, pixel selections, and viewport are session-only. Opening fits the canvas, restores the active layer, and starts with clean history. Future editable features must extend the schema and round-trip tests. PNG export is a flattened derivative and does not mark project edits saved.

Image Size adds optional `resolution` (pixels/inch, 1–9600). Older manifests without it default to 72. This additive field retains version 1 compatibility. Both PNG and JPEG exports include document resolution metadata. Resampling stores the new layer pixels and bounds; undo retains the prior sources only during the current session.

Version 2 adds optional `parentID` and `isGroup` on layer records. A group has no image file. Root nodes have no parent; children refer to an existing group. Array order defines bottom-to-top sibling order; renderers traverse each group as a contiguous subtree. Visibility is inherited without changing child flags. Cycles, missing/non-group parents, image-bearing groups, and nesting beyond 64 ancestor levels are rejected. Group ancestors permit room for leaf nodes at the deepest level. Group metadata survives image/canvas resizing and cropping. Older app builds reject version 2 rather than misrender grouped documents. Collapse state is not serialized.

Version 3 adds optional per-layer `opacity` (finite 0–1) and `blendMode` (Normal, Multiply, Screen, Overlay, Darken, Lighten, Difference, Color Dodge, Color Burn). Missing fields default to full opacity and Normal. Group records required those defaults until version 8, which lets a folder carry its own opacity; a folder's opacity multiplies into every layer inside it, while its blend mode stays Normal because folders are pass-through. Effects are applied during compositing and retained as metadata when resizing sources. Files declaring older versions cannot contain non-default appearance values.

Version 4 adds optional `maskFile` and `maskEnabled` fields to individual layers. Mask filenames must be `<layer UUID>.mask.png` under `images/`; enabled defaults to true when a mask exists. Records without masks omit both fields. Groups cannot carry masks in this version. Files declaring versions 1–3 cannot contain mask metadata.

Masks store 8-bit grayscale coverage without alpha (white reveals, black hides). Their normalized extent matches the image’s local rectangle, so the same layer transform applies to both. A uniform 1×1 mask is valid and avoids allocating full-resolution pixels before painting. Nonuniform mask pixels and a thumbnail are immutable assets shared by history. Image Size resamples them with the image transform; Canvas Size and Crop preserve their pixels. Up to 100 million mask pixels may be stored in addition to the existing 100 million image pixels; per-side and per-file limits also apply to masks. Disabled masks remain embedded and editable but do not affect compositing. Image-versus-mask target selection is session-only and reopens on image pixels.

Version 5 adds optional `maskSourceID`: the UUID of a non-group layer supplying live alpha in document coordinates. It multiplies the target’s alpha alongside its enabled raster mask. Source pixels, transform, opacity, raster mask and upstream live masks contribute coverage; visibility and RGB color do not. Sources remain independent layers. Missing references, self-links, cycles, group endpoints and chains over 256 nodes are rejected. Deletion can bake the live coverage into dependent image pixels (retaining their raster masks) or remove the links, as one undoable operation. Links survive image/canvas resize and crop. Older versions default to no live mask; older app builds reject v5.

UI terminology: these alpha links are clipping masks. Alt-click assigns the lower sibling’s base or releases the connection. Multiple clipped layers share one base, show indented above it, and release when moved outside the contiguous stack. The underlying `maskSourceID` representation is unchanged.

Version 6 allows `maskFile` and `maskEnabled` on group records. A folder has no image, so its mask covers the folder's own transform rectangle (the canvas size when the folder was created); Image Size resamples it through that transform, and Canvas Size and Crop preserve its pixels, exactly as for layer masks. Groups are pass-through, so an enabled folder mask multiplies the coverage of every descendant layer, together with that layer's own mask and any enclosing folders' masks; clipping-mask coverage is unaffected. Files declaring versions 1–5 cannot give a group a mask, and older app builds reject v6.

Version 7 adds `adjustment` to non-group records without an `imageFile`. Its `kind` is `Hue/Saturation`, `Levels`, `Curves`, `Exposure`, `Gradient Map`, or `Grain`. The payload contains the corresponding settings. The legacy hue/saturation/lightness/colorize fields remain readable; optional `hsvSettings` takes precedence when present. Optional `exposureSettings`, `gradientMapSettings`, and `grainSettings` default to their identity settings. Adjustment records are rejected in versions 1–6. They retain the layer's placement, appearance, and mask metadata.

Current records also support these additive fields:

| Field | Meaning and default |
|---|---|
| `maskPlacement` | A transform locating a mask independently in document coordinates; omitted means the mask covers its layer's grid. Requires `maskFile` and a valid transform. |
| `maskLinked` | Whether moving the layer also carries the mask; omitted means `true`. A disabled mask retains its placement, linking state, and pixels. |
| `shape` | Optional raster-backed editable shape metadata: `kind` (`Rectangle` or `Ellipse`), `red`, `green`, `blue`, and `cornerRadius` in document pixels. Rounded rectangles use `Rectangle` with a nonzero radius. |

A shape still embeds an ordinary image. Loading associates its style with that image; painting or filtering replaces the image and ends the editable-shape association. Canvas resizing keeps the association; image resizing rasterizes it and drops the shape field. These fields are additive within the current schema; the validator does not impose a separate version gate on shape metadata or mask placement/linking.

An optional `effects` record contains independent `stroke`, `shadow`, `colorOverlay`, `innerShadow` and `outerGlow` records. Stroke carries a size (0–500 layer pixels), a color, an opacity and an `inside` flag choosing which side of the edge it sits on; drop shadow and inner shadow each carry an angle, a distance, a blur, a color and an opacity; color overlay carries a color and an opacity; outer glow carries a size (0–500 layer pixels), a color and an opacity. Each supports optional `enabled` visibility (missing means visible); hidden effects keep all parameters and remain listed under their layer. Effects, including their visibility, are saved and participate in document undo. Canvas previews run on a serial background worker with a shared pixel budget; exports render the full-resolution effects. A record omitting an effect means that layer does not have it, so older readers see the effects they understand and ignore the rest.

| Version | Required reader capability |
|---|---|
| 1 | Canvas, raster/blank layers, separate transforms, optional resolution |
| 2 | Layer hierarchy and groups |
| 3 | Per-layer opacity and blend modes |
| 4 | Raster layer masks |
| 5 | Live alpha links (`maskSourceID`) |
| 6 | Folder masks |
| 7 | Adjustment layers |
| 8 | Document guides and pass-through group opacity |
| 9 | Earlier writer baseline; full feature validation still applies |
| 10 | Explicit mask outside coverage; ordinary-canvas writer baseline |
| 11 | Flat legacy editable vector scenes |
| 12 | Grouped editable vector scenes |
| 13 | Gradient and advanced-stroke vector styles |
| 14 | Editable text on vector curves |
| 15 | Retained auto-layout frames and members |

Retained layout selects version 15 even when a frame contains only raster
photos. Its rules and member sizing survive saves together with editable
source layers. The reader validates the settled layout before accepting the
document; inconsistent or unsupported relationships are refused. This version
gate prevents older readers from silently discarding the layout rules.

**Omuse 0.10 and older refuse format 15.** Keep the retained master. In 0.11 or
later, choose **Auto layout → Release rules**, then **Save As** a separate
project for backward editing. The writer selects the format required by the
remaining content; a curved-text scene still needs 14, for example. Exported
images are flattened derivatives. Reinstalling an older application never
converts a project automatically. See the
[illustrated layout guide](user-guide/canvas-workflows.md) for supported members,
work limits and edit restrictions.

Omuse's Rust reader, writer and validation live in `rust/src/document.rs`, with
round-trip coverage under `rust/tests/`. Run `scripts/test-rust.sh` for the
current document and synthetic edit/save/reopen/export checks. The inherited
schema sources and the earlier implementation remain available through the
[historical source snapshot](source-provenance.md#application-lineage).

### Development Linux package access rules

Replacement preserves recognized generated files/directories' owner/group,
permission bits and bounded visible extended attributes, including POSIX access
and default ACLs. New children use the existing directory inheritance policy.
Staging stays inside a private outer wrapper, and concurrent policy changes or
unpreservable access metadata refuse publication with the prior package retained.
Unconfirmed publication retains the previous private payload. This contract does
not preserve timestamps, inode flags, hidden privileged attributes or qualify
Windows ACLs. Disposing expired non-retained read-only staging uses Linux
`/proc/self/fd`; retained backups keep their policy unchanged.
