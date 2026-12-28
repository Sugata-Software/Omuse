# RAWmakase-inspired photo development roadmap

## Watch refinement — 27 November 2026 (research only)

Stable RAWmakase 0.8.0/41 assets and tag identity unchanged; main adds 79 commits/
224 paths and is 102 commits after the tag. Four targeted patches are later main.
Main CI has a macOS build-step failure; stable-tag CI metadata remains successful.
Neither is an executed Omuse test or proof of a selected patch's correctness.

- **Investigate content-aware JPEG/PNG input under RAW names:** Omuse currently
  selects RAW preflight/import/smart-source by extension. Define one bounded
  off-UI-thread classifier and owned orientation/PNG16/renamed-extension fixtures,
  preserving original bytes, actual type, depth/alpha and editable reopen. Include
  actual TIFF/DNG and Raspberry Pi JPEG-plus-Broadcom RAW, malformed/large inputs
  and cancellation. Do not copy an unbounded whole-file probe, assume a JPEG
  prefix settles RAW identity, or label this static gap a reproduced defect.
- **Refine Q02/Q04 export memory before considering GPU:** measure existing CPU
  buffer peaks/admission first. Upstream separate headless device, band halos,
  direct packed readback and two-tier fallback are architectural references.
  A future GPU investigation needs owned CPU-oracle/seam/resize/sharpen fixtures,
  device/storage/timeout/OOM limits and cancellation without starting fallback;
  retain admission until drain. No GPU backend, zero-copy, HDR or speed claim.
- **Refine Q05 look-preview identity:** record actual resolved dependencies before
  publishing cached previews, including same-path changed profile bytes. Omuse
  embeds cube tables/recipes; a named external profile library is not present.
- **Refine existing Q06 fake-worker tests:** cancellation after an uninterruptible
  attempt must prevent fallback or new work. Apple CoreML implementation remains
  deferred; no backend/model/provider/subscription capability inferred.

Prior JPEG-size, edited-copy, precision/colour and Native16 removal plans retain
scope. No fitted tone constants, models, native dependencies or assets adopted.
[Ranked comparison and primary source/tests](upstream-adoption-review.md#daily-review--27-november-2026).

## Watch refinement — 26 November 2026 (research only)

New [RAWmakase 0.8.0](https://github.com/pch/rawmakase/releases/tag/v0.8.0)/41
assets advances 91 commits/199 paths from 0.7.2. Captured main adds 55 commits/
117 paths since yesterday and is 23 commits after the new tag. All six references
inspected yesterday are now stable-tagged upstream; edited-copy return, JPEG
size targeting and other Omuse proposals remain planned.

- Refine existing Q06 with cancellation-versus-crash classification, truthful
  per-request worker failures, remaining-listener ownership and next-request
  acceptance. Source panic recovery/model checks are references, not permission
  to hide engine corruption or release admission before drain. Later multi-hop
  fallback work must not imply automatic subscription/provider retries in Omuse.
- Refine Q05/Q06 with orientation/crop/region/profile identity during preview
  turnover, and export readiness for required committed edits. Keep unkept
  reviews advisory; never auto-Apply them to make an export succeed.
- Keep P07/Native16 removal/colour/precision photographic holdouts separate from
  published Lightroom tone-quality claims and reference-fitted parameters.
  Existing SmoothV1/retained LibRaw-developed RGB is not sensor-linear parity.
- Apple-only Neural Engine conversion is later platform-specific work, deferred
  for this Linux product. No model, Core ML dependency, payload or execution-
  provider capability adopted. Current Linux/Windows runtime not replaced.

Existing edited-copy, JPEG limits, looks, memory, external-drive, accessibility
and url-maintenance plans retain scope. [Cross-source review and source tests](upstream-adoption-review.md#daily-review--26-november-2026).

## Watch refinement — 25 November 2026 (research only)

Stable 0.7.2/41 assets unchanged; captured main advances 44 commits/123 paths,
59 commits after the tag. Six saved implementation/test patches remain later
main, not executed or installed here.

- Refine Q06 cancellation acceptance with queued-before-start and last/live
  listener cases where shared work actually exists, using deterministic worker
  counters/barriers. Existing guided inference has one admitted caller and a
  drain/termination contract; don't introduce an export-denoise queue or model.
  Small save/export lifecycle models can complement failure injection, not prove
  filesystem durability or replace native tests.
- UUIDs/non-recycled catalog IDs are upstream correctness references. Omuse
  already uses UUIDs plus editor/page/source/revision identities. Add twins,
  removed/recreated and reopened-session cases without adopting a catalog schema.
- Investigate optional external-editor **copy** return after core reliability.
  Current clean/dirty project reload is already delivered and remains distinct.
  Use a disposable converted copy, explicit local executable, bounded consistent
  readback and same-canvas review/Keep as one derived-layer Undo. Originals and
  `.omuse` stay untouched. Start with explicit Check for result; later consider
  active-only file events and bounded fallback, settled atomic replace, aliases,
  changed returns, Cancel/close and failure. Upstream Edit Original and automatic
  catalog refresh are not Omuse defaults. Inspect existing notify 7.0.0 feature/
  platform/notice graph before any watcher dependency choice; upstream uses 8.2.

Prior JPEG size-target, RAW-preview geometry, looks, colour/accessibility,
restoration model-rights and narrow url-maintenance plans retain scope.
[Ranked source/test comparison](upstream-adoption-review.md#daily-review--25-november-2026).

## Watch refinement — 24 November 2026 (research only)

Stable 0.7.2/41 assets is unchanged; captured main has 13 new commits/50 paths,
15 commits after the tag. Four saved implementation/test patches remain later
main, not published or executed by this watch.

Refine the existing JPEG byte-target plan with measured whole-file accounting,
explicit units, no-fit/encoder-error outcomes and exact winning bytes. Upstream
publishes an oversized minimum-quality result with a note when its budget cannot
be met; Omuse's proposed contract instead requires explicit user acceptance
before publication. Seven trials/global-best quality/gain-map support are not
Omuse guarantees. Keep bounded work, Cancel/drain, source and publication guards.

For planned read-only loading previews, qualify 16:9 embedded crop versus 3:2
sensor, metadata-first framing/orientation, late dimensions and half/full-size
region bases, with failed/cancelled-decode fallback. Inspect the follow-up's
metadata-based helper as well as the initial fix. Do not replace original RAW
with camera JPEG, adopt a catalog or imply all camera-colour qualification.

Optional dim/backdrop is later UX investigation: existing F7 inspector hiding
and Lasso's L remain. Preserve gpui-omarchy, keyboard/typing and popup/accessible
state on the shared canvas; no new editing window or copied shortcut.
Yesterday's patched-url maintenance follow-up remains unchanged and separate.
[Ranked review and source/tests](upstream-adoption-review.md#daily-review--24-november-2026).

## Research refinement — 23 November 2026 (planned only)

RAWmakase 0.7.2/41 assets is new: 69 commits/449 paths after 0.7.1, two later main
commits. Yesterday's five selected export-worker/monitor/brush/HDR+-preview/
semantic-audit references are now tagged upstream, not newly shipped in Omuse.
The url fix is later main; the published tag still resolves 2.5.8.

- Prioritize the narrow patched-url resolution and new-candidate checks in the
  [dependency review](dependency-url-advisory-2026-11-23.md). This is a confirmed
  lockfile-version match, not demonstrated application or installed exposure.
- Investigate optional current-photo tiles for explicitly admitted local looks/
  supported native settings, reusing existing embedded tables and reviewed XMP
  plans. No current preset catalog/grid exists. Bound visible-tile work/memory,
  invalidate by source/recipe/target/profile identity and keep keyboard/list
  navigation. Approximate tiles never replace full-resolution Apply/Keep/Undo
  or hide unsupported XMP fields. No imported tables/models/benchmark claims.
- Refine Q06 source-collision/no-clobber and repeated late-name fixtures. Current
  source retention, imported-photo Save and staged package paths already exist;
  no same overwrite defect demonstrated. Parallel export remains conditional on
  whole-job resource/cancel qualification. CropFrame already uses a fixed opposite
  corner; add held ratio, bounds, release and one-Undo acceptance before changes.
- Retain the existing LibRaw/decode/early-preview plan. Shared Bayer strip scratch
  accounting and whole-frame seam/gain-map oracles are test techniques; no reason
  established to replace the decoder or copy thread-count limits.

Current main and new tag CI/CodeQL passed; tag Release/Packaging/fuzz metadata
passed. No tests executed here, upgrade, source reuse, installer/model/provider
call or app/publication change. [Primary-source review](upstream-adoption-review.md#daily-review--23-november-2026).

## Research refinement — 22 November 2026 (planned only)

RAWmakase 0.7.1/41 assets stays published; main adds 39 commits/407 paths and is
50 commits beyond the tag. New selected findings are unreleased source/tests.

- Refine existing **Q05** with an explicit auxiliary-preview monitor policy.
  Omuse's main canvas conversion and thumbnail/review uploads currently take
  different routes. Keep canonical pixels/cache/source/export/provider bytes
  unchanged, convert only for presentation and fence converted results/textures
  by profile-byte/settings/source identity. Define soft-proof scope separately;
  test switches, invalid profiles, alpha and save/export invariance. GPUI/
  compositor qualification is required before device-RGB assumptions.
- Refine existing **Q06** with panic/failure around progress callbacks and whole
  exports, not only per-photo kernels. Omuse already reports content-worker
  disconnection and clears busy. Prove staging cleanup, accurate post-publication
  diagnostics, preserved originals and successful next export before changing
  recovery logic. Do not transplant a catalog queue or swallow arbitrary failures.
- Refine existing **accessibility** work with semantic roles/names/slider ranges/
  dialog titles for rendered views, discovering the actual GPUI tree boundary
  first. Upstream AccessKit tests have explicit omissions; they do not qualify
  screen readers, nor establish an Omuse unnamed-control count.
- Current coalesced brush feedback exists. A screen-overlay versus mask-raster
  oracle is a useful holdout for zoom/erase/alpha/release fidelity; no new measured
  latency or universal mask accuracy. HDR+ untagged DNG preview interpretation is
  a specific writer-evidence fallback for the existing labelled JPEG/LibRaw corpus,
  not blanket sRGB tagging or camera-profile compatibility.

No all-core thread-pool change, fitted camera tables, models, new dependencies
or source reuse. Current tag Release/Packaging/CI/CodeQL succeeded; later main
CI/CodeQL succeeded. No upstream/app tests were executed. [Primary-source review](upstream-adoption-review.md#daily-review--22-november-2026).

## Research refinement — 21 November 2026 (planned only)

[RAWmakase 0.7.1](https://github.com/pch/rawmakase/releases/tag/v0.7.1)
publishes 41 assets, 53 commits/267 paths beyond 0.7.0; main has eleven later
commits. Yesterday's alignment, deghosting, XMP-process-version and lossy-DNG
references are now tagged. In-app HDR replaces the older CLI-only limitation
for current upstream; its historical dated record is retained.

- **P10:** use the released dialog/tests to refine generation guards, worker
  panic/failure/drain, second-job waiting, shutdown, source/page switch and Cancel
  crossing publication. Current Omuse translation merging and export gates
  already exist. Report and preserve completed output if cancellation is too
  late, and retain one shared-canvas review/Keep/Undo. No catalog/stack transplant;
  broad motion/registration quality and P11 float/DNG/display remain separate.
- **Portable looks:** Hald remains proposed. Investigate exact embedded `.cube`
  table export first, then only explicitly eligible pointwise colour-operation
  baking with declared encoding/Amount/domains, bounded work/scratch, cancellation
  and independent reimport/fidelity fixtures. Spatial/masked/painted/geometry or
  unsupported colour/alpha operations must refuse, not silently disappear.
- **Photographic evidence:** aligned reference, baseline, result and input-stage
  dumps are a useful method; upstream's checker/photos are private. Use owned or
  appropriately licensed crops and artifact inspection beside scalar metrics.
  Fit Camera Look's upstream numbers are not Omuse quality. Later notes withdraw
  tone/clipping interpretations and reject refits; do not import rejected
  algorithms or change old recipe appearance under an existing version.
- **Platform qualification:** released Windows SDR/scRGB fallback depends on
  modified egui; the reported flicker was not reproduced upstream. Keep actual
  GPUI Linux/Windows device-transition checks separate from source or package
  success. No Omuse HDR-surface defect or fixed-hardware claim established.

Tag Release/Packaging/CI/CodeQL succeeded; captured later main has no workflow
runs. No tests executed here. Existing Q06 save-preview route holdouts, ORT
telemetry policy, partial-RAW plan and user-visible refinement priorities retain
scope. [Primary-source review](upstream-adoption-review.md#daily-review--21-november-2026).

## Research refinement — 20 November 2026 (planned only)

[RAWmakase 0.7.0](https://github.com/pch/rawmakase/releases/tag/v0.7.0)
is new: 41 assets, 156 commits/392 paths beyond 0.6.1. Current main has 24 later
commits. Yesterday's five inspected telemetry/cache/partial-read/float-DNG/
cancelled-publication references are now tagged upstream, not implemented here.

- Investigate **Hald PNG looks** through Omuse's existing bounded, embedded
  portable cube table with explicit file selection, colour/alpha policy,
  predecode and total scratch/table admission, 8/16-bit and malformed input
  fixtures, cancellation/reopen/Undo. Keep current grid limits; refuse larger
  grids until resampling and an honest fidelity report are independently tested.
  No bundled film packs or inferred redistribution rights.
- Refine existing **P10 bracket alignment/deghosting** and Q02 scratch ownership
  work. The published HDR feature is explicitly incomplete and CLI-only tripod
  merging. Alignment/deghosting are later main code/tests. Omuse already merges
  translated exposures; use owned handheld/noise/motion/clipped-region fixtures,
  weak-fit refusal, whole-job memory/cancel/source guards and reversible review.
  P11 persistent float radiance and output/display qualification remain separate.
- Released in-place chroma-noise and prefetch lifecycle source supply test
  techniques, not an Omuse memory claim. Keep an old-kernel numerical oracle
  before reducing scratch, and distinguish owned bytes from RSS/history. Do not
  add a neighbour prefetch or copy platform allocator trimming without evidence.
- Add RAF/CR2 discontiguous headers, partial-read metadata/orientation equality
  and fallback cost to the existing early read-only preview plan. Later lossy
  DNG compression-34892 source is a LibRaw-route corpus case; no failing Omuse
  sample established. XMP process version remains an inert claim in Omuse;
  copying an Adobe writer constant would misrepresent its renderer.
- Defer offline editable DNG/catalog proxies: `.omuse` already retains source
  and recipes. A reduced preview must never silently replace a saved original.

Tag Release/Packaging succeeded; CI/CodeQL were cancelled. Main only had Triage
metadata at capture. No upstream/app execution, quality measurement, model/
provider call or installation. [Ranked primary-source comparison](upstream-adoption-review.md#daily-review--20-november-2026).

## Upstream follow-through — 19 November 2026 (research only)

Public 0.6.1 notes and meaningful asset metadata are unchanged. Main 6ef32ab adds
81 commits/183 paths and is 120 commits beyond the tag. Its new memory, runtime,
partial-reader and float-DNG work is unreleased source. Captured main has no
workflow runs; unchanged release-tag Release/Packaging succeeded while CI/CodeQL
were cancelled. No upstream or Omuse tests ran here.

**Explicit local-runtime telemetry policy:** RAWmakase configures ORT telemetry
off. Omuse already has the C API binding, but its guided-mask environment setup
does not call DisableTelemetryEvents. Propose an explicit pre-session opt-out
with status/error cleanup and exact-runtime/fake-boundary acceptance. No network
traffic or photo upload was observed; do not infer Linux/Windows build behavior
without verification. This requires neither a provider nor a new model.

**Q02 source ownership and P03/early preview refinements:** upstream releases
dead photo references from pane/stage/device caches and refuses histogram
publication after cancellation under the result lock. Some device tests require
hardware and are ignored by default. Current Omuse already fences queued work
and clears camera/guided caches; audit remaining owners after source switch,
close, hidden panels, CPU fallback and late completion before changing anything.
Measure owned live bytes separately from allocator RSS and valid Undo/recovery
owners. Upstream macOS allocation/RSS observations are not Omuse/Linux results.
Partial header/preview reads now apply on local disks too upstream; refine the
existing bounded read-only loading-stage plan with byte counters, conservative
fallback and exact source/recipe retention. Do not add a catalog/custom decoder.

**P02/P11 float source preservation:** source distinguishes u16 and float DNG
samples and addresses predictor/black-white normalization. Use owned high-range
and ordinary u16 holdouts for any future float path. Current retained u16 RGB
and destination ICC are not float RAW/HDR composition. Calibration/profile,
photo/model quality and actual display hardware remain independent gates.

Optional learned-removal rights/quality/cancellation and minimum-Linux runtime
qualification retain their earlier scope; no model/provider capability inferred.
[Daily comparison and exact sources](upstream-adoption-review.md#daily-review--19-november-2026)

## Upstream follow-through — 18 November 2026 (research only)

[RAWmakase 0.6.1](https://github.com/pch/rawmakase/releases/tag/v0.6.1) is published
with 41 assets. Tag 40922862 adds 62 commits/241 paths from 0.6.0; the exact range
is captured, not fully reviewed. Previously selected headless/preview-cache
patches are now tag ancestors. Main 8abd2fc adds 88 commits/290 paths since yesterday
and is 39 commits beyond the tag. Main CI/CodeQL succeeded; tag Release/Packaging
succeeded while CI/CodeQL were cancelled. These are upstream metadata only.

- **Existing P03 calibration:** released Adobe-profile crop-edge framing and
  Canon CR2 focus-distance interpolation refine future owned near/infinity/unknown
  focus, barrel/pincushion and wide-angle fixtures. Check crop/mask registration,
  unknown metadata fallback and retained recipe identity. Current Omuse manual
  corrections/LibRaw are not calibrated Adobe profile support; clear profile and
  fixture rights first. Upstream numeric accuracy is not an Omuse measurement.
- **Existing Q06 storage acceptance:** upstream raster cleanup now rereads time
  under the write lock, restarts after backward/unreadable clocks and records
  compaction intent in the deletion transaction. Omuse has no corresponding SQL
  catalog or demonstrated leak. Begin with a read-only reachability inventory
  across saved/history/review/collection/recovery/user-library owners; automatic
  cleanup is deferred to a separately designed reversible policy. Keep concurrent
  writers, new references, crash-between-steps and clock rollback in acceptance.
  Do not copy its grace period or delete historical recovery/user assets/backups.
- **Linked retouch compatibility:** fresh branch/compare/release metadata shows
  extension 0.3.1 at fbdf32e, three commits/seven changed workflow/manifest/note/check
  files after 2d12d777. The source fixes Linux packaging's GLIBC baseline through
  Ubuntu 24.04 and a packaged readelf/load check. Inference/model implementation
  and pins are unchanged by the exact diff. Existing Omuse builders already pin
  Ubuntu 24.04; refine Q07 packaged runtime/optional-model loader requirements and
  minimum-host checks instead of changing frameworks. No upstream check or binary
  ran. The 17 November LaMa rights/quality/cancellation dossier remains dated and
  unqualified; its terms pages were not rechecked as fresh evidence today.

Failure diagnostics refine existing original-provider/request ownership; no new
provider entitlement, extension framework or learned removal capability inferred.
Current P07/P08 local-removal and P11 HDR investigations retain their gates.
No models/packages/datasets downloaded, tests executed, provider called or Omuse
runtime/installed app/public release changed.
[Daily review and exact sources](upstream-adoption-review.md#daily-review--18-november-2026)

## Upstream follow-through — 17 November 2026 (research only)

[0.6.0](https://github.com/pch/rawmakase/releases/tag/v0.6.0) is published with
41 assets. Its tag 205bf167 adds 174 commits/318 paths from 0.5.0; the exact
source range and all asset metadata were captured. Six selected 16 November
patches are now tag ancestors, so earlier removal/credential/quality references
are released upstream. Existing Omuse proposals retain their unimplemented
status. Main 1629428 adds 22 commits/91 paths since yesterday and is 13 commits
after the tag. Five captured tag workflows succeeded; the skip-CI main has no
runs. No runtime or provider tests were performed here.

**P07/P08 local learned inpainting** is now a concrete linked-source investigation.
Eight text source/manifest/test files from rawmakase-ai-retouch at 2d12d777 were
read. It has pinned/resumable model acquisition, 512-pixel mirrored padding and
thin-mask preservation; ordinary tests use a stand-in and the real-photo test
requires explicit ignored-test execution. Inference checks cancellation after
the model returns and constructs a CPU session per request using available
threads. Omuse already has better suited explicit-pack/terminating-worker
infrastructure for guided masks, but no learned removal model. Before acquiring
one, resolve weight/port/training-data rights, runtime redistribution and Linux
dependency costs; measure quality, peak memory, CPU threads, cancellation/drain
and repeated sessions on owned holdouts. Source/port/card Apache-2.0 labels do
not alone clear the pinned artifact: its separate licence URL404 and Places
terms connection refusal are recorded. No weights, datasets or binaries fetched.
Keep a source-preserving, optional local route on the usual canvas and Review/
Keep/Undo, with explicit acquisition/no-upload disclosure and large-region limits.

Existing removal finishing/crop-upload investigations retain their scope.
Hosted fal.ai/Replicate API-key support is separate from subscription entitlement;
no new provider or extension/keyring framework is adopted. Later-main headless
render and preview-cache changes are conditional engineering references: Omuse
already exports/batches before GUI initialization and keeps bounded layer samples.
Refine existing no-display CLI/quality/overwrite/cancel tests and future early-RAW
preview identity/eviction work rather than copy a database/catalog architecture.

P11 HDR/operator/display qualification, camera calibration and model/photo quality
remain separate gates. No installer, upstream code/tests, app tests, provider,
dependency, installed app or Omuse publication changed.
[Daily comparison and source evidence](upstream-adoption-review.md#daily-review--17-november-2026)

## Upstream follow-through — 16 November 2026 (research only)

Public 0.5.0 notes/meaningful assets are stable. Main ee82e60 adds 75 commits/
190 paths and is 165 commits beyond the tag. New experimental generated-removal
patches, extension protocol/keyring work and UI source are unreleased references.
Captured CI failed; CodeQL/triage and named dependency runs succeeded. No cause
or runtime/provider quality was established by this watch.

Refine **P07/Q06** removal quality using independent owned exposure/texture/grain
holdouts: compare raw answers with optional bounded finishing that preserves
mean colour, locked/outside pixels, original results and reversible native
recipes. RAWmakase's rendered-region exposure capture/inversion, checked stored
patches, local mixed-grain deficit and render-scale tests are useful techniques,
not permission to transplant its camera-colour pipeline or claim HDR recovery.
Any request crop/margin needs explicit upload preview and separately qualified
provider framing; current Omuse sends a bounded full-canvas composite/mask.

Pending-area stroke Undo, refusing send when displayed controls cannot commit,
restoring a draft after stop and rejecting stale owners refine existing native
AI/history acceptance. Subscription CLIs already own Omuse login/token storage;
the upstream extension secret-read/write/delete state machine does not establish
an Omuse credential flaw or justify a new extension/keyring framework. New keyring,
serde and workflow dependencies were inventoried; their transitive source is not
fully reviewed. Retain no-secret diagnostic fixtures without copying test keys.

Bounded early RAW preview, guided masks and P11 float HDR/display remain separate
plans. No upstream execution, application tests, live/paid provider calls, models,
dependency adoption, install or publication.
[Daily comparison and source/tests](upstream-adoption-review.md#daily-review--16-november-2026)

## Upstream follow-through — 15 November 2026 (research only)

Public 0.5.0 notes/meaningful asset metadata remain stable. Main 39dd71d adds
28 commits/87 paths and is 90 commits beyond the tag. Targeted source/test hunks
are merged unreleased references, not Omuse implementation or hardware tests.

- **P11 existing HDR qualification:** independently exercise non-sRGB primaries,
  curved ICC inputs, cICP/ICC contradictions, unknown-primary refusal and matrix
  roundtrips. For future overlays, define linear graphics-white blending after
  orientation/sizing and compare unmarked highlights against the master. Keep
  SDR output, source/recipe persistence and CPU/GPU equivalence separate gates.
  Current retained 16-bit SDR and destination RGB ICC do not establish float HDR
  composition or a qualified HDR output. Use owned fixtures; no copied profiles,
  calibrated-camera claims, new GPU backend or model adoption.
- **Existing lifecycle/edit ownership acceptance:** source-report write gates
  before file reads and inside catalog transactions, and preserving typed names
  before reload, are conditional references. Omuse already has stale-job and
  input ownership guards; add focused cancellation/reload holdouts where those
  current paths apply. A catalog transaction architecture is not proposed.

Bounded early RAW preview and existing guided-mask plans retain their scope.
No application tests, upstream execution, provider, installed app or release
changed. [Daily source evidence](upstream-adoption-review.md#daily-review--15-november-2026)

## Upstream follow-through — 14 November 2026 (research only)

Public 0.5.0 notes/asset identities remain stable. Main 68862fe adds 30 commits/
39 paths since yesterday and is 62 commits beyond the tag. Its short-endpoint
HDR curve continuation and sRGB-encoded HDR profile tables are merged unreleased
source, not new Omuse or hardware qualification.

Refine the existing **P11** acceptance with diagonal curves whose last point is
left of white, steep endpoint refusal, CPU/GPU continuation agreement, overrange
profile-table inputs, retained recipe/reopen and unchanged SDR output. Upstream
narrows admission by measured control/range; its reference-camera/photo results
must not be presented as an Omuse calibration or copied without fixture rights.
Keep retained 16-bit SDR and separate RGB output ICC as the current foundation.

The bounded early RAW loading preview, existing guided-mask lifecycle cases and
per-operator HDR/display gates retain their scope. No model/profile, provider,
extension framework, GPU backend or new codec is adopted by the watch.
[Daily review and source/tests](upstream-adoption-review.md#daily-review--14-november-2026)

## Upstream follow-through — 13 November 2026 (research only)

RAWmakase 0.5.0 is published with 41 asset records, including extension packages.
Its extension/HDR foundations, conditional proposal writes, curve-table heap
storage and reopen/interop work previously described as unreleased now belong
to the tag. Main cc017ca adds 81 commits/187 paths since yesterday and is 32
commits beyond 0.5.0. Newer operator/range changes remain merged unreleased code.

- **Existing guided-mask ownership qualification:** test setup/repair completed
  after changing the source/page/mask target; cancellation while preparing,
  inferring or queuing a reply; and a late result after returning to the same
  apparent state. Keep exact request identity, release admission only after
  drain, and commit a kept result once. Omuse already checks editor/page/source/
  selection identity and uses owned cancellation. Adopt regression ideas, not
  a replacement extension framework or a new model/provider entitlement.
- **P11 HDR stays planned:** independently qualify each admitted operator/range,
  retained recipe/reopen and master-versus-SDR behavior rather than accepting
  all controls because HDR output exists upstream. Release notes explicitly
  leave real Windows/Linux HDR displays unobserved and list unsupported edits.
  Current main's negative Clarity/range refinements do not establish Omuse
  appearance or hardware support. Preserve existing retained 16-bit SDR/ICC.
- Keep bundled extension program/package costs and capability declarations
  distinct from enforced isolation. Upstream notes say declared capabilities
  are not enforced. No framework, executable, installer or model is adopted.

[Daily comparison and exact source links](upstream-adoption-review.md#daily-review--13-november-2026)

## Upstream follow-through — 12 November 2026 (research only)

Published 0.4.12 remains stable. Main e7edcb8 adds 126 commits/235 paths and is
353 commits beyond that tag. Current source adds extension supervision/conditional
proposal writes, heap-held curve tables and HDR/JPEG XL qualification material.
These changes were inspected selectively and were not executed here.

- Refine **P11** with master/SDR recipe persistence through reopen, history,
  snapshots and XMP; independently decode proposed future HDR outputs with
  explicit colour/transfer negative controls. Record consumer limitations and
  actual display evidence separately. The upstream gain-map harness explicitly
  notes that its listed decoders do not apply JPEG XL gain maps, and Chrome's
  canvas readback cannot qualify HDR luminance.
- Refine existing owned-job acceptance with cancellation/deadline/source changes
  at final apply, no stale writes, deterministic failure replies and one Undo.
  Omuse already has bounded owned jobs and review/Keep/Undo. A multi-photo
  extension catalog is a different architecture; defer that framework.
- Use upstream's small-worker-stack regression as a future qualification idea
  if curve tables or nested parallel renders grow. Omuse currently has bounded
  curve evaluation; no matching large inline-LUT stack fault was established.

Retained 16-bit SDR/ICC development and the early RAW loading-preview plan keep
their current priority. New codecs, models, extension programs, provider access
and full HDR display work need separate costs, rights and qualification.
[Ranked decisions and primary evidence](upstream-adoption-review.md#daily-review--12-november-2026)

## Upstream follow-through — 11 November 2026

Merged shortcut changes add per-press arbitration and fresh-file persistence tests. Extend the existing Omuse keyboard plan with physical-versus-logical key layout checks and two-instance settings saves. The current recorder and conflict review remain the integration points.

Add mask-coverage agreement and HDR master invariance under SDR-only edits to the existing P11 qualification plan. RAWmakase’s source covers these cases. Omuse’s retained 16-bit SDR workflow remains the comparison baseline.

[Daily review](upstream-adoption-review.md#daily-review--11-november-2026)

## Upstream follow-through — 10 November 2026 (research only)

Public 0.4.12/23 assets remains unchanged. Fresh main 0807c35 adds 114 commits /
168 paths and is 170 commits beyond the tag; six branches/38 tags captured.
This is merged, unreleased source, not newly qualified Omuse functionality.
[Captured source](https://github.com/pch/rawmakase/tree/0807c35ca8b90ee98db4e15f402b16b756aff470).

- **Existing header/preview investigation → first visible photo:** eligible
  [embedded previews before full payload](https://github.com/pch/rawmakase/commit/2f0fb2a6855c7c326d3937763b68372ca80d2cf6)
  now reach the upstream Develop view, with [failure cleanup](https://github.com/pch/rawmakase/commit/f7319e7044c40c024543ec84a5c5e93080ce5095).
  Prototype only a bounded read-only loading stage on Omuse's shared canvas;
  retain LibRaw and the full embedded-source identity. Cap logical allocation
  separately from bytes read; label camera JPEG versus developed source, respect
  orientation, clear on failure/cancel/source switch and admit editing only after
  full decode. Measure owned local/network files and peak memory first. This
  refines the earlier thumbnail/partial-reader investigation, not a new catalog.
- **Existing P11 display boundary:** new [Wayland surface/headroom source/tests](https://github.com/pch/rawmakase/commit/1c685b3f09d9cd0413141f00115d2745c8c5e13e)
  use a float linear surface only with admitted output headroom and document
  SDR/restart fallback and swapchain colour-object ownership. Upstream explicitly
  has not observed an actual HDR Wayland output. Keep GPUI surface work deferred
  behind float-master/SDR fixtures and real hardware/compositor tests. Omuse's
  new u16 ICC output conversion is not full-gamut/HDR composition.
- **Existing preview fidelity gates:** [CPU/GPU shared sharpening taps](https://github.com/pch/rawmakase/commit/00ff459355f4f948d86d9ddccfc5b942bf180301)
  refine future reduced-scale spatial tests: sub-half-pixel sigma, crop scale,
  alpha, cold/warm buffers and bounded cancellation. Current Omuse pointwise-only
  drafts fall back for spatial operators; do not widen them without an oracle.
- **Conditional integration evidence:** [remote processing-version refusal](https://github.com/pch/rawmakase/commit/5ae8acfee2ade3851775f0ba6e23f13c3176aeb0)
  is useful only if a future remote worker exists. Omuse local artifacts already
  have verified identities. No new subscription capability, remote inference,
  model adoption or rmcp dependency is proposed by this watch.

Keep RAWmakase's MIT licence, egui/GPU fork costs and model/profile/fixture rights
separate. No upstream code, installer, provider or new application test ran.
[Full comparison](upstream-adoption-review.md#daily-review--10-november-2026).


## Upstream follow-through — 9 November 2026 (research only)

Fresh main `cbba59b` adds two commits across two paths. Public 0.4.12 and
23 asset records remain stable. The new synchronized-root matching code accepts
a catalog location's stored spelling alongside its canonical spelling, keeping
the most specific location. Fixtures cover a Unix symlink and an unprefixed
Windows root, plus moves and new subfolders.
[Root matching source/tests](https://github.com/pch/rawmakase/commit/284b385b8825cc1c46a5550d93b8d8b5967d7a2a)

Omuse explicitly imports canonicalized sources and embeds the exact developed
RAW bytes. It has no synchronized catalog with that matching path. Keep
path-alias and changed-file tests in future explicit relink qualification.
Existing filesystem and retained SDR/HDR work retains its scope. [Daily comparison](upstream-adoption-review.md#daily-review--9-november-2026).

## Upstream follow-through — 8 November 2026 (research only)

Public 0.4.12 remains stable. Main `016b07e` adds 15 commits across 63 paths and
is 54 commits beyond the tag. The reviewed source now includes gain-map input,
lossy JPEG XL and macOS HDR in zoomed/comparison views. The Fit-only upstream
description from 7 November is superseded by current main. The Omuse HDR master
and SDR/profile sequence remains in its existing planned phase.
[Current source](https://github.com/pch/rawmakase/tree/016b07e7a1728b91ee054b45269b3d911895dae0)

- **Q06 external-drive qualification.** Test Omuse package creation,
  replacement, Save Copy and raster export on disposable ntfs-3g. Preserve
  existing destination and recovery truth on unsupported primitives.
  Upstream's linked-placeholder fallback is scoped to photo files and
  documents a remaining concurrent-replacement race. Defer reuse until a
  project-package design satisfies Omuse's collision and recovery contracts.
  [NTFS source, tests and limits](https://github.com/pch/rawmakase/commit/4f55d53fbf5441fcdb7059dc93f75eb695ffb23d)
- **P11 HDR fixtures.** After retained SDR destination ICC, use owned fixtures
  to specify a full decoded master plus SDR base independently from display
  headroom. Future gain-map work needs malformed lengths/version, orientation,
  expanded-pixel bounds and an independent reader. Multi-view previews need
  identities for the source, settings, region and display generation, reusing
  existing stale-job and Cancel behavior.
  [Gain-map input](https://github.com/pch/rawmakase/commit/c250f47cceca5cace4063a365ca0789e70cdccaf) ·
  [HDR regions and comparisons](https://github.com/pch/rawmakase/commit/0f4099d5bd53a94e7c1a795fd1972ecf0f9faf58)
- **Defer lossy JPEG XL.** The upstream implementation pins jixel 0.5.7 and
  tests it with a separate decoder. Qualify retained colour, precision,
  quality settings, malformed input and dependency/notice cost before adding
  an Omuse codec.
  [Encoder and tests](https://github.com/pch/rawmakase/commit/a826e80fd9a4204d25834cc5116e0c8c9e1072c7)

[Daily comparison](upstream-adoption-review.md#daily-review--8-november-2026).

## Upstream follow-through — 7 November 2026 (research only)

Public 0.4.12 remains at 23 assets. The current main branch is 39 commits past
that tag. Its CPU HDR master for supported recipes supersedes the blanket
HDR-on refusal previously observed on main. Unsupported recipes and encodings
still refuse explicitly. Source tests cover above-white HDR TIFF, an imported
HDR master and gain-map JPEG reconstruction. macOS EDR is a separate Fit-view
presentation path. This review established no Omuse HDR or Linux display
behavior. [Current HDR source documentation](https://github.com/pch/rawmakase/blob/509dda0498c4719174a9f44d4dee1b58a798c592/docs/hdr.md)

- **P11 master/SDR contract.** After the existing 16-bit destination ICC test,
  investigate scene-linear float retention with explicit graphics white,
  peak bounds, source colour encoding, unsupported edit reporting and a
  separate SDR rendition. Start with an owned 1×/2×/4× ramp through save/reopen
  and independent 32-bit float TIFF readback. Keep SDR exports and the local
  editing defaults stable. [CPU master](https://github.com/pch/rawmakase/commit/d42ea6c5f146b1df315b1e0a61b9f78c1329ff60) ·
  [TIFF tests](https://github.com/pch/rawmakase/commit/9a70b455d453a8129cf42a713e66e081c4c80956)
- **Defer gain maps, additional HDR imports and display.** Stage codec
  dependencies, safe input admission and licensed fixtures independently.
  Match colour and brightness through independent readers before touching
  display behavior. The upstream EDR implementation uses a forked egui
  surface path on macOS. Omuse needs GPUI and platform-specific evidence.
  [HDR file admission](https://github.com/pch/rawmakase/commit/18ba71502bd5a8b4706d7fe8e819f4ac00466f42) ·
  [EDR path](https://github.com/pch/rawmakase/commit/7e18931915f1bc9caab26e625a0b4586461ee897)

[Daily comparison](upstream-adoption-review.md#daily-review--7-november-2026).

## Upstream follow-through — 6 November 2026 (research only)

RAWmakase 0.4.12 publishes 23 assets and the checked wide-gamut export, embedded
network-preview and timestamp-only edit retention source. Main is 11 commits
beyond its tag. HEIC/HEIF release notes still distinguish platform dependencies.
[0.4.12 release](https://github.com/pch/rawmakase/releases/tag/v0.4.12)

- **P11/Q04 destination colour.** Prototype only after a retained-source fixture
  proves that saturated colours reach the export transform before sRGB
  clipping. Qualify 16-bit TIFF with an independent ICC reader, preserve alpha,
  metadata and cancellation, and keep sRGB as the default. RAWmakase's two CC0
  profile files have a specific notice. Verify exact bytes and terms before
  using profiles. Keep HDR and monitor qualification separate.
  [Colour export and fixtures](https://github.com/pch/rawmakase/commit/3f9b435fca179850aa66d9b0be926d0abbbb8241) ·
  [ICC notice](https://github.com/pch/rawmakase/blob/v0.4.12/licenses/Compact-ICC-Profiles-CC0.txt)
- **Defer browse-only RAW thumbnails.** Upstream avoids much of the network
  read on eligible inputs, but its embedded reader can allocate the full
  logical RAW size. Any Omuse library prototype needs separate read and memory
  caps, ownership/cancellation checks and a safe fallback. Preserve original
  RAW development and full source identity checks.
  [Embedded reader and tests](https://github.com/pch/rawmakase/commit/469135d7993f21218caa1a9c336894ae9ba9dbad)
- **Q06 save and recipe admission.** Add metadata-only touch and tail-content
  change to existing source identity fixtures. Upstream's size-plus-prefix
  identity solves a catalog-specific problem. Later main also protects
  unreadable history and refuses an unsupported HDR-on recipe.
  [Identity patch](https://github.com/pch/rawmakase/commit/ff8839f35e49f84c371727a1583a2bffb4c9153b) ·
  [HDR/history patch](https://github.com/pch/rawmakase/commit/5537fc63ad1261aec2f2699ae9937e4b8e1856a6)

No runtime or new photographic qualification in this review. [Daily comparison](upstream-adoption-review.md#daily-review--6-november-2026).

## Upstream follow-through — 5 November 2026 (research only)

Fresh main `659cd6fb`:82 commits/519 paths, three heads/37 tags; one changed head
inventoried. Public0.4.11/23 assets and old notes/assets/tag identities unchanged;
main191 commits later. Many paths move modules and introduce local cancel/fs
crates, not new photo behavior. Core CI/CodeQL passed at capture; no tests run
here. Thirteen targeted patches across repositories and245 topical headings do
not establish complete source or Omuse qualification. See the
[daily review](upstream-adoption-review.md#daily-review--5-november-2026).

- **Existing calibrated-lens phase:** upstream Auto CA now measures the decoded
  input before Auto Tone's reduced/recovered copy and gives a cached full decode
  a fresh analysis state instead of sharing a half-size estimate. Refine future
  camera analysis keys to include source/decode dimensions, sampling stage,
  crop/orientation and recipe/profile dependencies; test cold/warm cache and
  preview/export equality on independently owned fixtures. Current Omuse uses
  explicit correction settings, not that measured shared-cache route; no same
  bug, new calibration or replacement RAW engine established.
- **Existing worker qualification:** derive close waits, status, pacing and stop
  order from actual job owners; test failure/panic/cancel plus queued waiters and
  later recovery, avoiding duplicated busy flags. Upstream task/cancel refactoring
  preserves existing behavior and does not prove new checkpoints/performance.
  Keep native GPUI/LibRaw and current outcome/identity/admission contracts.
- Open timestamp-only source-change issue870 is an unverified usability report,
  not evidence to weaken Omuse's source consistency. Existing strict identity,
  diagnostics and local Save Copy remain; qualify benign metadata-only changes
  and content-changing replacements separately within existing save work.
- Prior optional learned-denoise input-stage/provenance/rights/photographic gates,
  HEIC SDR/alpha/native-worker limits and individual camera-profile calibration
  remain planned. No model/native decoder/profile payload or runtime downloaded,
  installed, executed or adopted; prior rights evidence retains its dated scope.

## Upstream follow-through — 4 November 2026 (research only)

Fresh main `7bd0e614`:115 commits/360 paths since3November, six heads/37 tags and
four changed/new heads inventoried. Public0.4.11/23 assets is new, tag `1ae68629`,
main109 commits later; old tags/notes/assets unchanged. AI Denoise is now
tag-contained code, superseding yesterday's plan-only source status. Catalogue,
preset-pack and background-control references are also tag-contained. Selected
HEIC, file-identity and worker-death fixes are later main. Core CI/CodeQL were in
progress; no upstream/Omuse tests run. See the [daily comparison](upstream-adoption-review.md#daily-review--4-november-2026).

- **P08/Detail optional model gate:** existing local8/16-bit denoise and restored
  layers are not missing. Investigate learned RAW denoise only after defining a
  retained input stage: current LibRaw returns developed RGB, while RawNIND takes
  packed Bayer; upstream's X-Trans re-mosaic route is source evidence, not our
  camera qualification. Its source pins a31,057,086-byte graph,512px tiles/64
  overlap, model/cache/processing identity and CPU/CoreML providers; Linux GPU
  execution is not established. Keep the existing RAW engine and old recipes.
- Fresh pinned author README declares weights GPL3 or CC-BY-4.0; upstream chooses
  CC-BY with hashed graph/licence/NOTICE/model card and conversion claims. Verify
  artifact/provenance, attribution/change notices and redistribution separately;
  no model/data/runtime downloaded. A future opt-in pilot needs owned untuned
  camera/noise/colour/edge fixtures, full/tiled seam oracles, peak memory/stop,
  missing/corrupt/offline model behavior, explicit incomplete-result status and
  preview/Keep/Undo/save/reopen/export consistency. Upstream tests/timings do not
  qualify photographic quality, output fidelity or Linux speed here.
- **Q04/P02 HEIC input:** later-main lazy system-libheif source and follow-up
  coded-alpha/repeated-extent/checked-file tests supply requirements for the
  existing input-quality work. Omuse currently has no HEIC decoder. Investigate
  bounded SDR-primary import, missing-plugin diagnostics, colour/orientation/
  retained precision and preserve-alpha-or-refuse semantics before supporting
  phone photos. Upstream discards alpha, which is not the intended Omuse contract.
  Native decoder limits, interruption/shutdown and LGPL/plugin/HEVC distribution
  costs need explicit qualification. No system decoder installed or pipeline
  replaced. Details and priorities in the photo/vector roadmap.
- **Existing worker/cache holdouts:** running/queued jobs, panicking result sinks,
  worker exit and requests submitted during recovery each need terminal outcomes
  and bounded retained memory. Omuse already reports worker disconnects. Its
  consistent-read wrapper already guards ordinary open; future multiple-stage
  cache work must never publish a changed file under an earlier identity. No
  stranded-job or source-replacement bug reproduced here, and delivered save
  guards stay closed. Source catalogue metadata remains separate from DCP rights
  and independent photographic calibration; no source/database/model adopted.

## Upstream follow-through — 3 November 2026 (research only)

Fresh main `8f82f89f` adds 31 commits/77 paths. Active heads change 170 → 4
(167 removed refs, one added); exact inventories and earlier evidence retained,
with no administrative reason inferred. Public 0.4.10/23 assets and older notes/
tags remain unchanged, main 39 commits later. Current head is a `[skip ci]`
denoise-plan document; GPU-parity/triage observations are not regular core CI,
Omuse tests or runtime qualification. See the
[daily review](upstream-adoption-review.md#daily-review--3-november-2026).

- **Phase 5 catalogue requirements:** version/source and individual profile
  terms, camera identity, exact size/hash, bounded staged cancellation and
  portable resolved-recipe identity refine the existing profile pilot. Upstream
  catalogue metadata checks are not photographic calibration. Do not infer DCP
  rights from a source repository's GPL label, download profiles before the input
  stage/quality pilot, or build another generic asset installer. Current Omuse
  LibRaw development and retained RGB/profile limits stay unchanged.
- **Worker qualification:** issue #791 now has merged unreleased source/tests
  that service control/results/autosave without drawing. Extend the existing
  foreground/background, gesture-Undo and recovery cases; the foreign egui
  event-loop method is not a direct GPUI patch or a reproduced Omuse bug.
- **Detail/RAW research candidate:** RawNIND UtNet2 is an upstream implementation
  plan, not a delivered feature. A fresh pinned author README declares dual
  GPL3/CC-BY-4.0 weights; exact checkpoint/export notices, attribution, dataset
  provenance and redistribution still require review. Its mosaic/demosaic input
  differs from Omuse's developed RGB. Defer adoption until independent RAW
  noise/colour/edge, memory/cancellation and old-recipe/input-stage gates pass.
  No model/data/profile payload downloaded, provider called, or code executed.

## Upstream follow-through — 2 November 2026 (research only)

Fresh main remains `6a990c45`: no default-branch commits/paths or active-head
changes since 1 November; 170 heads/36 tags and all accessible collections freshly
inventoried. 0.4.10 and all prior notes/assets remain unchanged, main eight commits
later. No new source patch or runtime review claimed. Core CI/CodeQL passed; the
previous dependency-update failure remains separate. See the
[daily review](upstream-adoption-review.md#daily-review--2-november-2026).

- New [issue #791](https://github.com/pch/rawmakase/issues/791) reports macOS
  control/MCP requests expiring with a visible but unfocused window. This is a
  report, not an inspected fix or an Omuse/Linux reproduction. Add foreground/
  background completion/staleness to existing worker/provider qualification when
  that work is executed; no new adapter capability, subscription entitlement or
  foreign event-loop workaround follows.
- Existing camera-JPEG, measured-lens, source-colour, appearance-fit and metadata
  investigations keep their prior scope. Native16/old-recipe fidelity, licensing,
  memory/cancellation and independent photographic quality gates remain. No
  upstream/application code or installer executed, no model/database payloads
  downloaded, and no camera tables adopted or providers called.

## Upstream follow-through — 1 November 2026 (research only)

Fresh main `6a990c45` adds two commits/two paths; 170 heads/36 tags inventoried.
0.4.10 and all prior release notes/assets remain unchanged, with current main
eight commits after its tag. The selected
[EXIF segment-bound change/tests](https://github.com/pch/rawmakase/commit/23504b9302e870a09310a9c11f6e2d68158a33d9)
are merged unreleased code. Remote core CI/CodeQL passed; a dependency-update run
failed with cause unreviewed. No overall-CI, Omuse test or runtime claim follows.
See the [six-source review](upstream-adoption-review.md#daily-review--1-november-2026).

- **Future metadata interoperability:** current Omuse JPEG export writes ICC/DPI
  and does not copy source EXIF; no equivalent defect established. If an explicit
  preservation option is later designed, bound APP1 metadata before encoding,
  report unsupported/omitted fields, preserve valid pixel/ICC output on failure
  and make privacy/GPS choices clear. Do not silently reintroduce source metadata
  or copy upstream's trimming policy as a product requirement.
- Existing camera-JPEG reference, calibrated-lens, source-colour provenance and
  fitted-appearance investigations remain proposed at their 30–31 October scope.
  They have not shipped in Omuse. Model/checkpoint/dataset rights, activation
  memory, independent photographic quality and old-recipe/Native16 preservation
  gates remain; no model, camera table or database payload was fetched.

## Upstream follow-through — 31 October 2026 (research only)

Fresh main `0c3d1f62` adds 31 commits/189 paths. New
[0.4.10](https://github.com/pch/rawmakase/releases/tag/v0.4.10) has 23
metadata-only assets, with all old release notes/assets unchanged. Five selected
camera-JPEG/look/provenance/sky references are in the tag; selected Sony/Pentax
framing and histogram-top changes are six-commit-later main. Remote head
CI/CodeQL succeeded; no Omuse/upstream tests or models executed here. The
[daily review](upstream-adoption-review.md#daily-review--31-october-2026)
separates source, claims, actual support and qualification.

- **Phase 1 / P02 camera reference:** investigate embedded camera-JPEG display
  alongside existing before/after, using a compatible thumbnail route through
  the current LibRaw adapter, not a new decoder. Label camera-rendered JPEG
  separately from developed RAW. Bound compressed bytes/dimensions before
  decoding and retained/uploaded pixels; a post-decode resize alone is no memory
  gate. Qualify owned RAWs with orientation/crop/ICC differences, absent/large
  previews, source/page switches, cancellation, shortcut conflicts and offline
  reopen. Do not call the reference unedited sensor truth or a pixel oracle.
- **Phase 5 appearance/provenance:** first report usable/missing camera-colour
  provenance and qualify alignment. Later investigate an opt-in per-photo look
  fitted to the user's embedded JPEG, with held-out regions/refusal and resolved
  recipe/content identity. Same-photo tiles do not qualify a camera profile or
  cross-scene accuracy. Preserve old rendering and explicit Keep/Undo; no new
  automatic default, proprietary references or raw-stage formula transplant.
- **Phase 4 sky segmentation:** defer UperNet packaging pending exact checkpoint
  and dataset/derived-weight commercial/redistribution review, export provenance,
  memory/latency and independent foliage/sky corpus tests. The upstream manifest
  now pins a mirror commit and declares a 242,162,020-byte graph; payload and
  inference were not tested. A model-card MIT label and ADE20K's restrictive image
  terms do not alone settle checkpoint rights. Existing experimental EfficientSAM
  masks and refinement remain unchanged; no model was installed or downloaded.
- Existing calibrated-lens and source/crop/profile identity work remains planned.
  Later Sony/Pentax framing and histogram-top tone changes extend that corpus,
  not Omuse camera support or measured photographic quality. Keep Native16,
  alpha, colour-order, save/Undo/reopen and preview/export agreement gates.

## Upstream follow-through — 30 October 2026 (research only)

Fresh current main `08193ba9` adds 47 commits/203 paths since the 29 October
capture. New [0.4.9](https://github.com/pch/rawmakase/releases/tag/v0.4.9) has
23 metadata-only assets; seven selected Lensfun/sky/highlight references are
ancestors of its tag. Existing release notes/assets are unchanged. Current main
is one documentation `[skip ci]` commit later, with no returned head workflow
runs; this is not a passing-CI or Omuse qualification claim. Full collection/ref
inventories and targeted implementation/tests are in the
[adoption review](upstream-adoption-review.md#daily-review--30-october-2026).

- **Phase 5 / P03 calibrated lens pilot:** investigate a pure Rust Lensfun XML
  reader/evaluator as one route to the already planned camera/lens profiles,
  alongside camera-supplied coefficient provenance. Current Omuse uses LibRaw
  development, Native16 developed RGB and manual optics. No camera support or
  calibrated database is qualified from this watch.
- Retain resolved calibration, camera/lens/crop/aspect/focal identity, source
  version/content, evaluator identity and attribution in each project recipe.
  Database updates/removal must not reinterpret existing edits; unresolved XMP
  identities must stay visibly unresolved until an explicit choice is made.
  Keep manual overrides and one reversible inspector workflow.
- First qualify an independently owned/licensed camera+lens against distortion,
  lateral-CA and vignetting references, optical-axis/crop/orientation cases,
  no-fold/edge framing, alpha/Native16, preview/export and offline save/Undo/reopen.
  Refuse unsupported projection/coverage and ambiguous matches rather than
  silently applying a guessed profile.
- Use the existing pre-DOM XML depth/admission task before reading profile XML.
  Any future on-request install needs archive-byte/file/expanded-size caps,
  cancellation, staged publication, old-reader retention and no downgrade.
  No database/archive was downloaded or installer executed in this research.
- **Rights gate:** RAWmakase's MIT source does not license Lensfun's database.
  The official data licence is CC BY-SA 3.0; library LGPL3 and tool GPL3 are
  separate. Review attribution, adapted project calibration, redistribution and
  database-rights implications before shipping data or adopting dependencies.
  Do not inherit upstream's stated risk acceptance as legal clearance.
- **Existing phase 1/2 tone/mask corpus:** add sky under top-edge foliage and
  clipped-channel holdouts to the independent photographic tests already
  proposed. Upstream highlight reconstruction uses a different raw/linear stage
  and fitted data; no drop-in developed-RGB implementation, invented recovered
  detail or adopted weights are claimed. Catalog export/burst stacking remains
  deferred; GNOME/egui title bars do not replace `gpui-omarchy`.

## Upstream follow-through — 29 October 2026 (research only)

New [0.4.7](https://github.com/pch/rawmakase/releases/tag/v0.4.7) and
[0.4.8](https://github.com/pch/rawmakase/releases/tag/v0.4.8) each expose 23 assets.
Captured main `82446031` adds 37 commits/166 paths since `80d3bed3` and is 2 commits
beyond latest tag `bc306992`. Prior release notes/assets retain their identities.
See the [cross-source review](upstream-adoption-review.md#daily-review--29-october-2026).

- **P02/RAW tone quality:** released histogram/texture-conditioned shadows and
  highlights, plus a main-only per-level/four-fit refinement, suggest corpus work
  rather than copying fitted tables. Compare independently licensed smooth/rough
  shadows, portraits, skies and clipped tops; check monotonicity, noise/halos,
  neutral colour, masks, bounded source statistics and preview/Apply/export.
  Preserve existing versioned SmoothV1/Native16 output; new behavior is opt-in and
  provenance/inference-cost qualified, never a promise of missing sensor detail.
- **Canvas detail navigation:** released loupe/minimap source is a useful design
  reference. Omuse already crops native removal detail and supports zoom/pan/Fit.
  Investigate an optional lens/overview within the shared canvas with honest
  pixel/DPI labels, bounded work, independent source-fenced jobs and no stale
  image after changing page/photo. No second photo/vector window.
- **RAW cancellation/budgets:** upstream prediction now polls cancellation and
  refuses zero-bit speculative streams. Our dynamic LibRaw adapter has no
  inspected progress/cancel hook. Audit UI/worker stop semantics and add bounded
  admission/interruptibility qualification before advertising cancellation; do
  not replace LibRaw or implement upstream decoder code automatically.
- **Existing profile provenance:** distinguish content/file identity from a
  human-readable camera-profile name when that planned library is built. Current
  Omuse does not have the upstream duplicate-DCP library bug.
- **Defer catalog expansion:** batch Auto Settings/preset and folder-stack work
  remains a reference for the optional library phase. Omuse recipes/content
  variants already exist; broad stacks/import do not supersede reliable editing.

All changes remain research proposals. Earlier SMB/overlay/metadata tasks are
deduplicated; no camera/quality/performance/runtime test was executed by the watch.

## Upstream follow-through — 28 October 2026 (research only)

Fresh main `80d3bed3` adds 59 commits/131 paths since `40701bf6`; published
[0.4.6](https://github.com/pch/rawmakase/releases/tag/v0.4.6) and its 23 assets are
unchanged, with 97 later main commits. All selected findings below are merged
unreleased. See the [daily comparison](upstream-adoption-review.md#daily-review--28-october-2026).

- **Q06 remote-save qualification remains one task:** include metadata writes
  through the originally created handle, interrupted cleanup and a second client
  replacing names. Upstream leaves uncertain share copies rather than deleting
  replacement data. Omuse's package publication differs from catalog moves;
  preserve complete packages, source identity, refusal and local Save Copy.
- **Q06 stale confirmation:** add file-reappearance and competing-modal holdouts
  so a previously justified discard cannot remove now-saveable work. Existing
  dirty/recovery/close protections remain; this does not add a catalog relinker.
- **P04 mask UX:** keep the user's overlay choice while painting. Upstream fixes
  yesterday's report in later main; Omuse already has layer-mask inspection and
  guided review with different semantics. Future parametric masks should reuse
  the shared canvas and one-gesture history, not force a new editor or overlay.
- **Phase 5 colour:** add Display P3/Rec.2020 table interpretation to the existing
  wider-gamut LUT investigation. Retain primaries/transfer function/provenance,
  independently test near-black/breakpoint/out-of-gamut/amount/order cases, and
  preserve current encoded-sRGB project output. No imported Adobe profile rights
  or unmeasured colour-quality gain is implied.
- **Metadata corpus:** investigate bounded embedded CR3 XMP versus sidecar and
  user override precedence for ratings/title/creator. Keep reviewed XMP edit
  intent distinct from camera appearance, full Adobe settings or catalogue parity.
- **Cross-source reliability:** pre-DOM XML depth and PSD/selection working-memory
  proposals refine existing Q06/Q04/Q02 work. No upstream/application tests,
  installers, providers or camera fixtures were executed here.

## Upstream follow-through — 27 October 2026 (research only)

Fresh main `40701bf6` adds 86 commits/176 paths since `433ce600`; new
[0.4.6](https://github.com/pch/rawmakase/releases/tag/v0.4.6) resolves to
`151fdf86` with 23 assets and 38 later captured main commits. Old release notes/assets
retain their identities. See the [cross-source review](upstream-adoption-review.md#daily-review--27-october-2026).

- **Q06 save qualification:** prioritize disposable two-client Linux SMB publication
  races/disconnect/refusal/local-copy holdouts. The inspected exclusive-rename and
  copy-through-created-handle changes are after 0.4.6; its upstream race report is
  not an executed Omuse finding. Our project directory exchange is distinct from
  a catalog photo move; preserve delivered 0.12 save/recovery and both originals.
- **Q06 public support:** 0.4.6 releases bounded panic logging, concurrent rotation
  and system-report withholding. Design reviewed local diagnostics with explicit
  sharing, safe fields and no automatic upload; do not confuse reporting with
  recovery or promise abort/OOM/native-fault capture from an unwind hook.
- **Phase 5 colour/provenance:** 0.4.6 releases Adobe RGB/ProPhoto interpretation for
  LUTs and yesterday's Fujifilm scale fix. Omuse already embeds encoded-sRGB looks
  and developed Native16. Wider-gamut LUT space/encoding, camera coefficients and
  conversion/order need retained identity, independently licensed holdouts,
  precision/gamut/amount tests and opt-in versioning. Do not reinterpret saved
  sRGB looks or redistribute Adobe profiles/reference photographs.
- **P06 local masks, investigate later:** pins translating brush/gradient shapes
  and hover overlays are a usability reference. Omuse's layer-mask movement,
  inspection, range and guided review already exist, but do not establish the same
  parametric-mask model. Keep one shared canvas and fence history/source/tool
  changes; colour/tone/AI masks must not acquire invented positional semantics.
- **Metadata follow-up:** later main camera-EXIF precedence for CR3/MRW/X3F and
  capture dates is distinct from full RAW appearance support. Retain this inside
  the existing per-camera metadata/rights/export corpus, not a LibRaw replacement.

No new camera, filesystem, colour-quality, speed or desktop qualification was
executed by this research. Root licence is MIT; third-party inputs/profiles,
assets and model redistribution still require their own review.

## Upstream follow-through — 26 October 2026 (research only)

[RAWmakase 0.4.5](https://github.com/pch/rawmakase/releases/tag/v0.4.5) now publishes
camera-supplied lens correction extraction and optical-axis/framing work.
Captured main 433ce600 is 8 commits later, including a Fujifilm scaling correction;
release notes and later source must remain separate. The earlier mask-rename
PR630 is now merged/released, not still a proposal.

**Refine existing phase 5 camera/profile work:** Omuse's LibRaw/raw-source and
Native16 recipes do not yet extract camera-specific correction coefficients.
Investigate an explicit bounded provenance model: camera/lens/default crop,
orientation, optical centre, coefficient units/range and source identity. Start
with one independently licensed/owned family; test edge/green framing, no folds,
CA/alpha, exact source retention and save/reopen under a new opt-in recipe.
Preserve generic existing optics and grading interpretation. Version new retained
metadata where necessary. Existing developed RGB is not sensor-linear RAW, and
upstream Adobe comparisons or checked-in decode baselines are not independent
Omuse qualification. Do not copy commercial profiles or reference RAWs merely
because their coefficients are readable. Review per-crate/fixture licence and
LibRaw extraction support before adopting source or changing decode order.

Yesterday's uncommon JPEG corpus/error work remains one existing task; its
PhotoCraft reference is now released in0.16. Live text-baseline editing and TIFF/
rename holdouts are tracked in the photo/vector roadmap. No implementation,
model/provider test, decoder swap or installed-app change occurred in this run.

## Upstream follow-through — 25 October 2026 (research only)

RAWmakase [0.4.4](https://github.com/pch/rawmakase/releases/tag/v0.4.4) is newly
published at captured main 1fbd8024, including modal polish/macOS menus and earlier
calibrated-lens fixes. Those profiles do not map directly to Omuse's manual
optics. Current Native16, embedded looks, reviewed XMP and experimental guided
masks shipped in 0.12; do not reopen their completed bounded UI work.

**Extend phase1/5 interoperability and Q04:** PhotoCraft's merged-unreleased
[12-bit/arithmetic JPEG path](https://github.com/storytold/photocraft/commit/7cf4e6eca06340a82b6928108f7df8eebd9eec61)
exposes a remaining input gap. Omuse has a retained 16-bit source pipeline but
current image/zune-jpeg rejects non-eight-bit SOF. First qualify independently
licensed baseline, progressive, 12-bit, arithmetic, lossless and corrupt/no-scan
fixtures; unsupported precision is not corruption. Evaluate a bounded pinned
fallback only after exact licence/dependency review, preserve ICC/EXIF/orientation
and specify 12→16-bit conversion/provenance. Keep pixel/allocation limits and
source immutability; no codec trial or decoder replacement occurred in this run.

RAWmakase's new mask-rename PR630 remains a proposal. Tenzen Vector advertises
0.1.18; site changes concern separate Folio navigation and Capture Wayland portal
instructions, not qualified Vector/photo editing. Calibrated profiles, full XMP,
Dehaze photographic holdouts and broad DNG/camera acceptance remain future work.

**Release closure — 25 October 2026:** [Omuse 0.12.0](releases/v0.12.0.md)
is published and installed, exact public runtime `9c684cae4a4ccdb763d036b65adc440cc61419c2`.
[Qualification](release-0120-qualification.md) records 1,881 Linux and 1,838 Windows
application passes, zero failures/eight ignored each; native package backends,
installed launcher, actual cross-version rollback and all seven anonymous public
download checks passed. The user-approved save/removal/clipping, embedded looks,
gradients, paths, fonts, shortcuts, inert SVG metadata, Native16, reviewed XMP
intent and experimental guided-mask work is released. This closes those bounded
implementation tasks, not broad matting/reconstruction, calibrated profiles,
professional interchange, hardware/desktop or physical power-loss qualification.
No new live-provider result or entitlement is claimed. Historical research and
measurements below retain their original dates; no upstream watch baseline was
advanced by this implementation/release run.

Approved direction, 10 October 2026. This is a phased Omuse plan, not a release
announcement or a claim that the following work is complete. Omuse keeps its
native Rust/GPUI interface, Omarchy themes and shared photo/vector `.omuse`
workspace. The purpose is creating finished content; calendars, scheduling and
social publishing remain outside scope.

The reviewed upstream source is
[`pch/rawmakase` at `e64044c`](https://github.com/pch/rawmakase/tree/e64044cafd2b3bb2127d158017abeda66db5e3aa),
whose package declares version **0.2.2**. The
[versioned release](https://github.com/pch/rawmakase/releases/tag/v0.2.2) and
pinned source are separate references; this document does not equate later
source changes with that release. Upstream feature descriptions and test
reports are not Omuse execution evidence or comparative benchmarks.

**Earlier development follow-through — 25 October 2026:** retained Native16 Camera Raw,
embedded `.cube` looks and reviewed XMP intent import are integrated, with
versioned compatibility and guarded reversible review. Expanded qualification
is tracked in [editor quality](editor-quality-implementation.md). Calibrated
camera/lens profiles, full XMP/Adobe appearance and broad photographic/platform
qualification remain open; the dated phase plan below is preserved.

## Phase 1 — Colour regression and progressive previews

**First slice included in Omuse 0.10.0; the full phase remains open.** The
repeatable colour corpus and sampled Camera Raw drafts have the exact-source
checks in the [release qualification](release-0100-qualification.md). Earlier
focused/full-suite tests, a bounded CPU measurement and native Linux inspection
retain their own source identities in the [development record](photo-preview-qualification.md).
Publication does not turn CPU-stage timings into end-to-end or GPU benchmarks.

Initial corpus review exposed legacy near-black colour spikes and nonmonotonic
shadow/highlight ramps. The first bounded correction is versioned `SmoothV1`
tone mapping for new edits, with explicit legacy rendering compatibility.

- Keep synthetic charts, alpha ramps, gradients, saturated colours and retained
  precision fixtures alongside licensed photographic holdouts. Record input
  hashes, reference provenance, colour spaces, operator versions and tolerances.
- Separate regression against Omuse's approved output from agreement with an
  independent reference. A self-generated snapshot is not colour-accuracy proof.
  Review any changed baseline and its visible effect before accepting it.
- First progressive drafts sample original pixels and use the same per-pixel
  colour operations on admitted simple documents. They refine automatically
  through the full-resolution path; spatial effects and unsupported documents
  retain exact rendering. Never average pixels before nonlinear grading and
  call the result equivalent. Label temporary aliasing/limited detail honestly.
- Keep full-resolution Apply, selection/transform semantics and sampler inputs.
  Scopes wait for the appropriate full-detail result. Cancel, newer requests,
  document changes and failures must never publish stale or partial artwork.

**Acceptance:** reviewed corpus differences; exact admitted sampled-pixel
equivalence; preview optimization leaves full Apply/export unchanged for the
same versioned recipe; one Undo; cancellation and stale-job
checks; native draft-to-detail inspection; measured first-feedback and settled
latency plus peak memory. The first local CPU measurement covers sampling and
grading only, and native memory observation covers one photo/history journey.
End-to-end latency, worst-case memory and broader photographic qualification
remain open. Before calling the interaction polished, keep the photo visible
while adjusting controls, prevent preview refresh from shifting them, and
qualify Escape with numeric-control focus in the native window.

## Phase 2 — Retained RAW and versioned high-precision recipes

**Planned.** Extend existing retained originals into one explicit development
contract shared by preview, editable layers and export. Preserve source
identity, decode choices, orientation, camera/working colour space and precision.
Version operator semantics; old projects must retain their prior appearance.
Make an 8-bit conversion a deliberate operation with a retained original.

**Acceptance:** supported RAW/16-bit fixtures survive save/reopen and recipe
re-evaluation; full-detail preview and export follow the same declared pipeline;
alpha, masks, transforms and highlight behaviour have independent reference
checks. Refuse unsupported recipes, missing sources and resource overruns
without damaging the document. Test old-reader behaviour and rollback copies;
unchanged container numbers alone do not establish backward compatibility.

## Phase 3 — Native AI editing commands and optional MCP

**Planned extension of Ask Omuse.** Expose typed native editing commands through
one validated interface shared by the in-app assistant and an optional local
MCP adapter. Keep generation, provider selection, review and control in Omuse.
Protocol access does not grant a provider subscription or image capability.

Require explicit local enablement, bounded schemas and operation budgets.
Bind each plan to its document, layer/page IDs and revision; preview changes,
then Keep as one reversible transaction. Reject stale targets and duplicate
commits. Keep arbitrary shell execution and unrestricted file writes outside
the editing interface. Export requires a chosen destination and overwrite
policy; a tool response cannot authorize another operation.

**Acceptance:** wrong-target, stale-revision, cancellation, malformed-command,
replay and resource-limit cases leave artwork intact. Read-only inspection and
editing have distinct permissions. Provider failures preserve local work;
subscription/API costs remain visible with no silent provider or billing switch.

## Phase 4 — Qualify local click and box segmentation

**Planned qualification and integration.** Evaluate point/box prompting as a
complement to existing subject selection, using local inference and editable
mask coverage. Keep positive/negative prompts, refinement and undo within the
usual canvas. Preserve the source; a model prediction is a starting mask.

**Acceptance:** representative hair, transparent objects, products, low contrast,
multiple subjects and empty targets receive independent visual review. Verify
coordinates on rotated/scaled layers, feathered edges, repeatability, source
replacement, cancellation, bounded memory and missing-runtime/model errors.
Saved masks must render without rerunning inference. Verify model licence,
redistribution rights, download hashes and actual supported CPU/GPU providers.

## Phase 5 — Camera/profile and preset interoperability

**Planned.** Add explicit camera/profile identification and bounded DCP/XMP or
other compatible profile support behind Omuse-owned adapters. Import XMP
presets with a readable mapping report: applied, approximated and unsupported
settings. Preserve profile identity/version and report fallbacks rather than
silently claiming a camera-matched look. Do not bundle proprietary profiles
without redistribution rights; importing a user's licensed profile is separate.

**Acceptance:** chart and real-photo comparisons cover each supported transform;
malformed/oversized profiles fail safely. Missing profiles, unsupported process
versions, crop coordinates and local adjustments produce explicit reports.
Preset application is reversible, saves its supported semantics and never
rewrites the source sidecar. Broader Lightroom/Camera Raw parity is not implied.

## Phase 6 — Optional catalog migration

**Later, optional.** Consider read-only import of selected catalog metadata,
ratings, keywords, collections and supported edits after the editing contract
is stable. Preserve Omuse's direct document workflow; a catalog is not required
to edit or export. Missing-file relinking and duplicate handling need previews.

**Acceptance:** import works from a consistent snapshot, preserves the source
catalog/photos byte for byte, reports unsupported edits and can be cancelled or
repeated without duplicate damage. Test offline files, large libraries, path
relocation and atomic destination publication before claiming migration support.

## Hardware, architecture and adoption gates

For every performance claim, retain exact source/build, fixture hashes, CPU,
RAM, GPU, driver/backend, viewport/DPI and working dimensions. Compare cold and
warm runs, first feedback, settled output, peak memory and cancellation latency
on the same host. CPU results do not qualify GPU execution. Test GPU output
against the CPU reference and force the fallback; unavailable hardware is an
unrun gate. GPUI texture presentation is not evidence of GPU image processing.

RAWmakase uses egui/eframe; Omuse uses GPUI. Its
[domain separation](https://github.com/pch/rawmakase/blob/e64044cafd2b3bb2127d158017abeda66db5e3aa/docs/architecture.md)
is useful architectural input, not a drop-in UI. Treat internal crate APIs and
control schemas as unstable integration surfaces: pin revisions, use narrow
adapters and test migrations before upgrades. Prefer independent bounded work
over importing a second application or bypassing Omuse's history/lifecycle.

RAWmakase's [MIT licence](https://github.com/pch/rawmakase/blob/e64044cafd2b3bb2127d158017abeda66db5e3aa/LICENSE)
requires retaining its notice when applicable code is borrowed. Its
[dependency notices](https://github.com/pch/rawmakase/blob/e64044cafd2b3bb2127d158017abeda66db5e3aa/README.md#license)
also identify separately licensed SDK data, fonts, icons and native libraries;
review the actual files and model rights before reuse. No upstream code is
copied by this documentation change. Record implementation, local evidence,
hardware qualification and release publication separately in the
[project guide](project-guide.md) and [photo/vector roadmap](photo-vector-roadmap.md).

## Upstream qualification additions — 14 October 2026

The [current adoption review](upstream-adoption-review.md) inspects RAWmakase
`e8335b45e871bc4bd19814b9c9c7b50785d542be` and published v0.3.0 separately.
These are planned checks within phases 1, 2 and 5, not executed qualification.

1. **Unsupported Nikon HE admission:** Omuse's Linux and Windows asset builders
   pin LibRaw 0.22.2. Its return-code-only adapter has no explicit JPEG XS/HE
   check. Create independent Z5_2/Z8 unsupported fixtures and a supported
   lossless control; test the exact packaged libraries. Refusal must explain
   the unsupported compression and preserve document/history. Decide a bounded
   C-API-compatible guard only after reproduction; upstream C++ internal
   pointers are not a safe drop-in adapter.
2. **Separate decode from rendering quality:** hash licensed inputs and record
   camera, dimensions, black/white levels and decode fingerprints before
   assessing colours, clipping and preview/full/export consistency. Keep
   native-library identity in every result. A stable wrong decode must not pass
   because its rendered thumbnail resembles the previous thumbnail.
3. **Freeze acceptance gates:** define per-image and per-family tolerances,
   photographic holdouts and manual visual review. Report missing fixtures,
   failed decoding and inconclusive strata explicitly, including differences
   between Linux and Windows. Do not regenerate accepted references merely to
   make a new engine pass. Reuse Q06 instead of creating a parallel scorecard.
4. **Retain migration and licensing boundaries:** new upstream engine/catalog
   formats and proprietary camera profiles are not an Omuse migration plan.
   Preserve old `.omuse` recipes and source precision. Verify CC0 provenance
   per downloaded photograph, and keep private Adobe reference/profile data
   out of redistribution. Hardware GPU parity stays a separately executed
   backend-specific gate; a green CPU suite does not cover it.

Primary source/test links, current source limits and implementation effort are
in the cross-repository review. No upstream code, profile, model or dataset was
executed, installed or copied into the application by this research update.

## Upstream follow-through — 15–16 October 2026

Planned acceptance additions, linked to the [adoption review](upstream-adoption-review.md).
RAWmakase 0.3.2 is published; its claims do not qualify Omuse's output.

- **Phase 3/Q06 cancellation:** local fake-provider cases cover cancellation
  before dispatch, after execution starts and at completion. Keep cancelled
  versus unknown outcomes distinct, no automatic retry and no late automatic
  application. Omuse already has cooperative cancellation, source gates and
  explicit Keep; no remote inference server is proposed.
- **Phase 5 crop migration:** freeze sensor-frame versus displayed-coordinate
  semantics before XMP crop exchange. Test portrait/landscape, flips, camera
  aspect crops and old versioned recipes without changing their meaning.
- **Phase 5 source-aware presets:** distinguish RAW Kelvin/as-shot gains from
  relative rendered-file white balance; preserve target camera/profile identity
  and its baseline exposure when copying compatible edits across source kinds.
  Report skipped/approximated settings explicitly. Test RAW→JPEG, JPEG→RAW and
  same-kind transfer, missing profiles and save/reopen against frozen references.
  Current Omuse RAW decode and relative Camera Raw grading already exist; full
  XMP/profile exchange remains planned. Do not copy proprietary reference data
  or claim Lightroom colour parity from an upstream release description.
- **Phase 2/Q02:** retain current preview coalescing bounds while qualifying
  sustained editing on the actual host. Upstream's running-versus-replaced-job
  regression is test inspiration; its GPU pipeline and reported timings are
  not portable evidence for Omuse. A proposed configurable decode disk cache
  is not a new RAM-budget implementation requirement.

## Upstream follow-through — 17 October 2026

RAWmakase 0.3.3 now publishes an experimental Nikon HE decoder and a configurable
decode disk cache. The later X-Trans edge correction and mixed HDR/SDR-profile
import are only in subsequent main commits. See the [review](upstream-adoption-review.md).

- **Phase 1 camera corpus:** extend the existing Nikon refusal checks to
  investigate whether a narrow supported decoding path is worthwhile. Establish
  exact packaged-LibRaw behavior on independently licensed HE/HE-star fixtures
  first; include malformed precision/coefficient streams, repeated unpack,
  cancellation and supported lossless controls. A Rust decoder using LibRaw C++
  internals is not a drop-in replacement for Omuse's dynamic C API. Require
  codec/patent/asset and maintenance review before integration.
- **Phase 1 colour qualification:** add Fuji X-Trans repetitive detail and sharp
  edges, Canon reduced-RAW/high-ISO and Sony low-ISO strata to the frozen corpus
  as licensed files become available. Do not port upstream empirical camera
  constants or regenerate accepted references without independent review.
  Preserve old recipe output and distinguish decoded samples from rendered colour.
- **Phase 5 profile import:** plan explicit per-file imported/skipped/error
  outcomes for mixed supported and HDR profiles, with target identity preserved.
  Import only user-authorized files; do not redistribute proprietary profiles.

These refine existing phases, not a new catalogue or decoder implementation.
No camera samples, provider calls or upstream application were executed here.


## Upstream follow-through — 19 October 2026

Main/release remain at the previous captured identities (0.3.3; main five commits
later). The new [decoder rewrite PR #526](https://github.com/pch/rawmakase/pull/526)
is unmerged at `183e09fddc96a9e2c6ad007ce3d1019ed04455e6`: 95 commits and
226 paths beyond main. This is an investigation lead, not a replacement decision.

- **Phases 1/2/5:** preserve LibRaw and the current retained source/recipe contract.
  Review independent licensed decode/colour holdouts, malformed/cancellation and
  memory limits, monitor-profile transforms and changes to crop/black/white facts.
  Upstream discloses remaining raised-black LUT transform-gate differences and
  provenance questions for derived camera data/codecs; do not treat reset or
  self-generated corpus baselines as independent parity evidence.
- Inspect decoder/reference provenance, codec obligations and redistribution
  rights before any narrow source reuse. MIT at the repository root does not
  settle proprietary reference assets or derived camera-table rights.
- The new header/preview/cancellable-decode boundaries are useful engineering
  references; the full raw/colour pipeline is a high-risk integration. Existing
  Omuse camera-corpus, profile-import outcomes and saved-edit migration work
  remain the gates. No RAW fixture, decoder, native library or benchmark was run.

See [the cross-source review](upstream-adoption-review.md) for exact evidence and
separate released, main and proposal states.


## Upstream follow-through — 22 October 2026

**Publication update:** [#526](https://github.com/pch/rawmakase/pull/526) merged
19 October as `8d27bd61a895d13ecb496c097874ae75e8eed5e5` and shipped in
[0.4.0](https://github.com/pch/rawmakase/releases/tag/v0.4.0). Releases 0.4.1 and
[0.4.2](https://github.com/pch/rawmakase/releases/tag/v0.4.2) follow; captured main
matches the 0.4.2 tag. The 19 October *unmerged* description above is historical.
This changes upstream publication status, not the decision to preserve Omuse's
LibRaw/retained-source pipeline pending independent acceptance.

- **Phases 1/2/5 corpus:** add licensed linear phone DNG, monochrome DNG,
  HDR/panorama JPEG XL tiles and per-channel drone OpcodeList3 gain maps to the
  camera matrix. First record exact current packaged-LibRaw output/refusal,
  precision, framing/lens shading and saved crop/local-edit alignment. A new
  decoder must not silently reinterpret old Omuse masters or recipes.
- **Decode admission:** qualify malformed map areas/planes/warp ordering, huge
  tiles, float/HDR sample ranges, cancellation between decode units and aggregate
  allocations. Upstream's narrow refusal cases and tests are references, not
  executed Omuse results. Investigate codec/dependency/maintenance costs only
  after fixtures show a useful supported-path gap.
- **Colour and provenance:** current upstream docs still disclose raised-black
  LUT-profile differences at the monitor-transform gate. Retain independently
  held-out references and review camera data, proprietary reference output and
  codec redistribution before considering code/data reuse. Published upstream
  speed/colour improvements are not an Omuse comparison or universal camera parity.

Full decoder replacement remains deferred. No RAW sample, upstream program,
benchmark or provider was executed by this research run; no decoder was installed.

## 23 October — unreleased creative-look integration reference

Upstream main `8f1d0d97319c435fe971e7e7de11661617590a19` is 33 commits
beyond published 0.4.2. Its [cube-to-profile integration](https://github.com/pch/rawmakase/commit/1a18f670b70a596abe26febe8203bc00d6d5b70e)
and [grouped look menu](https://github.com/pch/rawmakase/commit/af8718a478f8bfd24a4b6ed43f918223d7dbf18b)
are merged **unreleased** code, not executed behavior in this review.

Extend planned phase 5 with a bounded user-imported `.cube` creative-look
adapter, explicit encoding/domain/interpolation/order/amount, portable embedded
table identity and reversible review/Keep/Undo. Omuse already has colour recipes
and presets; current Rust source has no imported `.cube` look stage. Phase 1/2
must qualify independent identity/channel-swap/domain and malformed/oversized
fixtures, 8/16-bit, alpha, preview/full export, cancellation and saved reopening.
Keep this separate from camera/display ICC profiles and decoder replacement.
Review table provenance and redistribution before sharing any look library;
MIT source does not license commercial LUTs or empirical reference tables.
No decoder, dependencies or installed application changed in this watch.

## 24 October — 0.4.3 publication and composition acceptance

[RAWmakase 0.4.3](https://github.com/pch/rawmakase/releases/tag/v0.4.3), tag
`290858a498ac8b7db7a68fc8cc2666b9dce8f274`, now includes the cube-import and
grouped-profile commits described as unreleased in the historical 23 October
section. Git ancestry confirms their inclusion; Omuse's adapter remains planned.
Current upstream main `6c60222a927ec54cea9bb11624615b3d2baa6aa9` is twelve
commits beyond that tag and is not interchangeable with the release identity.

Extend the existing phase 5/P02 look contract with 0/100/150/200% amount, explicit
clipping/extension in the named encoding, 1D shapers/domain handling, documented
table approximation and portable table identity. The released
[over-100% blend correction](https://github.com/pch/rawmakase/commit/4373b4b6aeb1f1ab9b8ece15a65997a30bcdea35)
is a test-design reference, not a reason to clamp all Omuse wide-gamut/high-depth
working data. User LUT permission and source licensing remain separate.

Phase 1/2 holdouts should include hazy bright skies and edges with negative
Highlights and mask Exposure. Upstream's released
[tone-consistent Dehaze fix](https://github.com/pch/rawmakase/commit/24336fd7fa52b032df917c2aea3f43b3e2291bb6)
corrects its measured airlight model; its final patch removes broader density
changes after photographic regressions. Omuse currently uses a different
contrast/luminance/saturation Dehaze operation. Freeze its existing recipe output,
judge independent photo quality, and version any change; upstream's private
Camera Raw references or self-reported errors do not qualify Omuse.

The later unreleased zoom-LCP normalization fix adds useful orientation,
interpolation and order cases to existing profile acceptance. Some upstream GPU
tests are explicitly ignored without hardware. Do not call the source tests
executed here or infer calibrated Omuse camera/lens support. No decoder,
dependency, provider or installed application changed during this research.
