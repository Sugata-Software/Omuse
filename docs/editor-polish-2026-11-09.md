# Editor polish — 9 November 2026 development

This working-tree batch follows the user-approved backlog. Published and installed
0.12.0 stays identified by its existing exact runtime and historical measurements.
These changes are not a new public release. Evidence is kept outside the repository
in `Omuse-release-evidence/editor-polish-2026-11-09`.

## Implemented in the development candidate

- Camera Raw shares the studio row as a right-side workspace. The photo receives
  the remaining canvas space without a full-screen dimming overlay. The controls
  scroll independently from Fit photo/Preview/Apply/Cancel. Explicit sampler
  references and curve surfaces stay present but cannot accept gestures during
  processing. Fitted views refit for the panel; detail views remain until Fit
  photo. Opened documents fit after usable canvas layout, guarded against newer
  source/view input; an initially unmeasured canvas defers fitting instead of
  silently choosing the minimum zoom. Startup restores shortcut ownership after
  the splash handoff.
- Subject matte refinement cooperatively cancels, retains its worker admission
  until drain, and rejects results after source, document, page or selection
  changes. Reused scratch preserves the dense filter's floating-point order and
  current 1400-pixel proxy. Six float planes is buffer accounting, not measured
  process RSS. Image crate resampling/shift blur remain indivisible calls with
  cancellation immediately before/after.
- Image Trace offers explicit All matching and Edge connected removal scopes.
  Four-neighbour traversal on the quantized processing image preserves enclosed
  matching colours. Transparent pixels do not bridge regions. Noise suppression
  runs before omission. Old recipes default to unchanged palette-wide omission.
- Outlined SVG curved text receives bounded complete accessible wording only
  when retained text has visible fill/stroke, visibility and opacity flags. Object names and source recipes remain.
  Import preserves inert labels without inventing editable text. Metadata limits
  remain enforced; browser/screen-reader verification is separate.

- Mask Copy/Move names both layers and reviews occupied-target replacement.
  The existing core retains document-space placement/link/enabled state and
  one Undo. Source/document/page/layer/target changes and locks refuse stale
  edits. Group targets remain excluded.
- 16-bit PNG/TIFF export accepts an explicit bounded RGB destination ICC with
  rendering intent and black point compensation. Conversion uses u16 samples
  and one row of scratch, preserves alpha, embeds exact profile bytes, and keeps
  display-proof forms separate. The compositor remains sRGB; no full-gamut or
  HDR claim follows from this output conversion.

- Cancelled restoration workers retain their dedicated admission until the
  callback drains. Source identity and current settings are checked again before
  accepting a preview or Keep. A completed older job cannot replace a newer
  dialog's status, busy state or focus.

- A selective native format 20 gate identifies retained edge-connected trace
  settings and SVG aria-label/role metadata, including collection pages. Older
  builds refuse these masters clearly. Default traces and prior inert SVG data
  retain their existing write versions; lowered manifests are refused by the
  new reader too.

## Qualification

The final frozen-source optimized application suite reports **1,926 passed,
zero failed and eight ignored**, across 91 targets: 661 library, 569 GPUI and
696 integration passes. The complete current source is included, with 418
build-input hashes unchanged. Nineteen focused actual-main GPUI checks also
pass, including an explicitly unmeasured canvas, exact fitted scale,
source/view guards and the first shortcut without a click. The final editing
self-test passes paint, Undo/Redo, save/reopen and PNG/JPEG/WebP/TIFF exports.
The full validation script exits successfully, including a six-page editable
Create project/story, six PNGs plus PDF, MP4/GIF exports, all 80 template
save/reopen text-and-pixel comparisons, and four retained auto-layout fixtures.

Actual XWayland pointer/keyboard inspection confirms Camera Raw entry, the
photo-visible side workspace, opt-in reference and its stage label, fixed footer
and Cancel without an artwork mutation. Native startup inspection caught the
zero-bounds fit timing defect that a weaker headless upper-bound assertion had
missed; the regression now compares the exact expected scale. The uninstrumented
opt0 app now opens the real photo fitted correctly,
accepts Ctrl+Shift+A as its first action without a pointer click, scrolls controls
independently of the footer, previews +1 exposure, applies it and returns to the
studio; one Ctrl+Z restores the original photo and clean state. The exact final
optimized executable also passes initial fit, first-shortcut
entry, photo fit beside the side panel and Escape cancellation in a separate
disposable profile. Default Wayland capture works, but its host
input plugin is unavailable, so XWayland evidence is not native Wayland input
qualification.

No new photo quality, end-to-end speed, calibrated colour or platform claim is
established by this source implementation. No upstream code, installers or live
AI provider was executed for this batch.

The test profile uses disposable configuration/data/recovery directories. No
live provider calls are part of these tests. Published 0.12.0 measurements stay
historical; no cross-platform or release-package result is inferred from this
local development run.

The eight ignored cases are two optional real-model jobs, five explicit
benchmarks and independent Poppler rendering. Optional external RAW and PSD
fixture cases can return early without configured inputs; a reported pass is
not evidence that those external corpora ran. Existing embedded independent
PSD fixtures remain part of the normal suite.

## Remaining priorities

Regional feathering, photographic removal/matte holdouts, measured transform
latency, SMB/NTFS and independent PSD qualification remain explicit follow-through.

## Reproduction and candidate identity

Run `CARGO_BUILD_JOBS=3 OMUSE_TEST_KEEP=1 scripts/test-rust.sh` from the repository.
The machine-local evidence directory records the full logs, 418 input hashes,
focused compiler receipts, native screenshots and installed-app preservation.
The optimized development executable checked natively has SHA256
`2f5bfe8413725c3d7d7d4322a293bac9c6f177f6befb90e69875800cab274374`.
This identity is separate from the published/installed 0.12.0 runtime.
