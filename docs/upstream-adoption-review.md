# Upstream adoption review

## Daily review — 27 November 2026

**Investigate content-aware photo input; refine existing responsiveness and lifecycle plans.**
No new GitHub release, revised notes/assets or changed tag objects. Eleven saved
patches received targeted implementation/test reading; all are later main, not
in the current published stable/candidate tags. No Omuse implementation shipped
or qualification advanced in this research run.

| Source | Fresh independent evidence |
| --- | --- |
| [OmaPhoto](https://github.com/ZacharyZhang-NY/OmaPhoto) | Main `4c7d98b`, one branch/five tags/all five releases stable at 1.4.5. Open/recent issues/PRs, workflows and current source inventory checked; one open PR remains. No new parity gap established. |
| PhotoCraft | Main `702da02`: 125 commits/109 paths, 459 branches/29 tags. Candidate [0.24.0-rc.2](https://github.com/storytold/photocraft/releases/tag/v0.24.0-rc.2)/52 assets unchanged; stable 0.23.1. Eight candidate-only/245 main-only commits. [Exact range](https://github.com/storytold/photocraft/compare/b2debb06172d1eccfd5116a9019afa37eed7800d...702da02787db0e1daeb4502c2cb355cd08a7bb2d). |
| VectorCraft | Main `23c0577`: 1,082 commits/648 paths, 711 branches/28 tags. Stable 0.24.1/50 assets unchanged; three tag-only/10,075 main-only commits. The large range includes older branches newly merged; most hunks remain unreviewed. [Exact range](https://github.com/storytold/vectorcraft/compare/016ead2572d7d931d15d198ed44f66867b7893c7...23c05774b7523f28b01297402d15edcbcd2378e2). |
| RAWmakase | Main `90f1050`: 79 commits/224 paths, 17 branches/45 tags; stable [0.8.0](https://github.com/pch/rawmakase/releases/tag/v0.8.0)/41 assets unchanged, 102 later main commits. [Exact range](https://github.com/pch/rawmakase/compare/80dbcc9b7b62501f6f86c329020f48097191ab10...90f10508ffd81fd2a3b196584d58aaa039aba231). |
| [Omastrator](https://seanireton.com/omastrator) | Repo HTML/API remain 404. First-party 308 redirect to Sidelab, landing and old 0.3.6 notes unchanged. No current package link or source/version mapping; repeated failure recorded without another alert. |
| [Tenzen](https://tenzen.studio/vector/) | Advertised [0.1.38/six target records](https://tenzen.studio/api/v1/vector-studio/releases/latest), previously 0.1.37. Product/journal pages 1–2/download/Linux and linked legal/documentation text unchanged, as are all 792 component notices and input fingerprints. No attributable new Vector workflow notes, public app source or desktop qualification established. |

Coverage: **138 complete metadata collections / 244 pages**, including **107
release-asset lists** and the failed RAW main CI's ten-job inventory; all refs,
exact default-branch diffs, category inventories, unchanged tag ranges and **29
changed/new branch ranges**. Issues/PRs include all open and recent closed updates
from 25 November. Collection IDs are unique and captured API/Git heads agree.
Most full implementation bodies, branch diffs, discussions and dependency bodies
remain unreviewed; historical complete `reviewedHead` values retained. Evidence:
`Omuse-release-evidence/upstream-watch-2026-11-27`.

At capture PhotoCraft CI/SonarCloud and VectorCraft CI were in progress;
VectorCraft SonarCloud pending and Affinity corpus successful. RAW main CodeQL
passed but [CI failed](https://github.com/pch/rawmakase/actions/runs/45908781473):
macOS job failed its cargo build step for MCP/MIDI/AI masks; other nine jobs
passed. This is job/step metadata, without log-based cause attribution. RAW stable
tag CI/Release/Packaging/CodeQL/fuzz and PhotoCraft candidate Release passed.
These are upstream observations, not tests executed here or platform/payload
qualification.

### Ranked follow-through

1. **Investigate bounded content-aware Open/Import routing.** High practical
   compatibility benefit; medium effort/risk; strong fit. RAWmakase's
   [implementation and orientation/Native16 tests](https://github.com/pch/rawmakase/commit/41d290ad53fc65d7f4c6908a3a86f0fa3d12784f)
   route ordinary JPEG/PNG even under a RAW suffix. Current Omuse
   `raw_import::matches`, Open/Import preflight, `document::import_image` and
   `smart_source::import` select RAW by extension, bypassing the ordinary guessed-
   format raster decoder. This is a static gap, not an executed failure.
   Start with a bounded off-UI-thread probe shared across entry points and owned
   EXIF-orientation JPEG/PNG16 renamed `.CR2`/`.NEF`/`.dng` fixtures; verify actual
   source type, precision/alpha, project reopen and original protection. Include
   real TIFF/DNG, Raspberry Pi JPEG-plus-Broadcom RAW, truncated/large inputs and
   cancellation. JPEG prefix alone is insufficient; do not copy upstream's
   whole-file probe or misclassify TIFF-based RAW. New planned card
   `formats-misnamed-photo-input`; no universal format-compatibility claim.
2. **Adopt clipboard and completion holdouts in existing Q06 work.** High
   responsiveness/trust benefit; small–medium qualification effort; low test risk,
   moderate backend-change risk. PhotoCraft's [X11 fix/tests](https://github.com/storytold/photocraft/commit/bd8717625fef0bf6244d3ca563b63c69b3d9453d)
   avoids asking an image-only xclip owner for URI lists first. Omuse uses GPUI,
   process-local rich tokens and PNG; the same defect is not demonstrated.
   Extend the existing bounded asynchronous clipboard plan with TARGETS/INCR,
   image-only/mixed/unknown/slow/disappearing owners and rich-token precedence.
   Do not copy upstream's up-to-250-ms UI polling or potentially stranded probe
   thread. [Remove completion](https://github.com/storytold/photocraft/commit/b4cf5d20a0919a3983c9f027814bef952127cdeb)
   and [fresh export confirmation](https://github.com/storytold/vectorcraft/commit/e6d5e51f0efbe3a11bba7c434e66cd3b26fb1217)
   reinforce existing result/generation/source guards: fake delayed/failing/
   cancelled removal must not announce success; queued OK followed by page,
   document or output-scope change must require fresh confirmation. Omuse already
   prepares reversible results and captures confirmation identity. No stale-write
   or false-success defect established.
3. **Investigate focused GPUI invalidation within Q02.** High interaction benefit;
   medium effort/risk; strong native fit, performance unmeasured. PhotoCraft
   [view-only command invalidation/tests](https://github.com/storytold/photocraft/commit/112af3d7af77bb273a4bd346c319bd6fb4bca093)
   and [footer dependencies/tests](https://github.com/storytold/photocraft/commit/0672313602dae581e5279a4da496a13b01cd0529)
   replay unrelated chrome while retaining action-recording, colour and mode
   invalidation. Omuse already has mask/thumbnail caches and bounded/coalesced
   previews; its render builds the native view and validates draft context.
   Measure panel work/allocation for hover, pan/zoom and held keys first, then
   isolate expensive regions using complete editor/revision/selection/theme/
   focus/disabled/colour dependencies. Preserve context guards and gpui-omarchy;
   do not port the egui memo framework or claim an Omuse speed improvement.

### Existing plans refined; larger ports deferred

- **Q02/Q04 export memory:** RAW's [banded GPU backend, halo/fault/cancel tests](https://github.com/pch/rawmakase/commit/207831e58d76673037997d3713e8de7e329803aa)
  is a useful future reference, not a small port. Targeted band planner and fake
  mid-band cancellation tests were read, not the entire GPU engine. Omuse uses
  CPU raster export and retained developed16 pixels. First measure/admit existing
  CPU buffers; investigate bounded bands/readback with resize/sharpen halos,
  seams, CPU oracle, limits/device loss, drain and cancellation that never starts
  fallback. GPU source residency, dependency/driver costs and numerical parity
  need separate qualification; no zero-copy, faster export or HDR claim.
- **Q05 preview identity:** [Reduced drag-preview first-frame fix/tests](https://github.com/storytold/vectorcraft/commit/7954c994f1aa74f1aa9e22ec3c9f51e115d6e099)
  adds cold-cache/reduced-to-full/partial-update holdouts to existing scale/source/
  revision plans. Omuse already has tiled damage updates and coalesced geometry
  previews; no matching defect demonstrated. RAW's [resolved profile-library
  guard/tests](https://github.com/pch/rawmakase/commit/c2075566cd233c9d66173e0292fabb10640affc8)
  refines actual dependency-byte identity for planned look tiles, not a new
  profile catalog: current Omuse embeds cube tables/recipes.
- **V04/Q06 resource boundaries:** [COLR budget-before-raster-fallback fix](https://github.com/storytold/vectorcraft/commit/f182ad845be7fc42189402682734c9cb0599391f)
  has no new direct test in that commit. Omuse text-on-path uses usvg, limits
  glyphs/outlines and explicitly refuses colour/bitmap editable outlines; no
  matching COLR route established. Add budget-before-any-fallback cases only for
  admitted text routes with licensed fixtures, not new COLR support. RAW's
  [cancel-after-CoreML guard/tests](https://github.com/pch/rawmakase/commit/c915cd17a696169ab3ff943e35eb279c4bd0cbd3)
  supports a fake cancellation-between-attempts holdout; Apple backend deferred.
  Keep admission until drain and never infer automatic provider retry/entitlement.

Earlier save/removal/clipping, JPEG-size, edited-copy, segment-keyboard, colour,
precision and accessibility plans remain distinct and planned where recorded.
The existing url advisory follow-up is unchanged; no repeated alert or new
exposure assessment. Root licences remain PhotoCraft/VectorCraft **MIT OR
Apache-2.0**, RAWmakase **MIT**; exact component/model/profile/font/asset terms
still require review before reuse. VectorCraft adds FOGRA51/52 data attribution
and computed working spaces; its notice is not Fogra certification or permission
to redistribute unrelated ICC profiles. Shared dependency and signing-workflow
pins changed, with much implementation unreviewed; the new automatic nightly
transport is source-disabled. No signing/release pipeline copied or qualified.
No code/assets/models/dependencies adopted, upstream/application tests run,
provider calls, installer payloads, installed-app changes or publication.

## Daily review — 26 November 2026

**RAWmakase 0.8.0 and PhotoCraft 0.24.0-rc.2 are new.** Six RAW references
inspected yesterday are now stable-tagged upstream; three PhotoCraft references
are candidate-tagged. Neither advances Omuse's implementation/qualification.

| Source | Fresh independent evidence |
| --- | --- |
| [OmaPhoto](https://github.com/ZacharyZhang-NY/OmaPhoto) | Main `4c7d98b`, one branch/five tags/all five releases unchanged at 1.4.5. Open/recent issues/PRs, workflows and current source inventory checked; one PR open, PR14 closed unmerged. |
| PhotoCraft | Main `b2debb0`: 278 commits/314 paths, 453 branches/29 tags. New [0.24.0-rc.2](https://github.com/storytold/photocraft/releases/tag/v0.24.0-rc.2), prerelease/52 assets; stable stays 0.23.1. Candidate advances 548 commits/730 paths from rc.1; eight candidate-only/120 main-only commits. [Today's main range](https://github.com/storytold/photocraft/compare/ac2e39a063097f6760054554b834d58e14695044...b2debb06172d1eccfd5116a9019afa37eed7800d). |
| VectorCraft | Main `016ead2`: 417 commits/567 paths, 707 branches/28 tags; 0.24.1 notes/assets unchanged, three tag-only/8,993 main-only commits. [Exact range](https://github.com/storytold/vectorcraft/compare/9d050d2b0152a06d35c7c47b9d98df2b0d8b789f...016ead2572d7d931d15d198ed44f66867b7893c7). |
| RAWmakase | Main `80dbcc9`: 55 commits/117 paths, 12 branches/45 tags. New [0.8.0](https://github.com/pch/rawmakase/releases/tag/v0.8.0)/41 assets advances 91 commits/199 paths from 0.7.2; 23 later main commits. Its Lightroom tone-quality comparisons are published claims, not independently reproduced here. [Exact main range](https://github.com/pch/rawmakase/compare/046e62700a7e226ccec79fcaf1bd91e6959f0a92...80dbcc9b7b62501f6f86c329020f48097191ab10). |
| [Omastrator](https://seanireton.com/omastrator) | Repo HTML/API still 404; first-party product redirects 308 to Sidelab. Landing/old 0.3.6 notes unchanged; no current package link/source mapping. Repeated failure recorded without another alert; historical package names not rechecked. |
| [Tenzen](https://tenzen.studio/vector/) | Product/journal pages 1–2/download/Linux and linked documentation/legal text, advertised [0.1.37/six targets](https://tenzen.studio/api/v1/vector-studio/releases/latest), all 792 component notices and input fingerprints unchanged. No new attributable Vector workflow notes, public app source or desktop qualification established. |

Coverage: **138 complete metadata collections / 241 pages**, including **107
release-asset lists** and one linked two-file PR collection; all refs, exact main/
tag diffs, category inventories and 21 changed/new branch ranges. Twelve selected
implementation/test patches: four in RAW 0.8, two in PhotoCraft rc.2, six later
main. Also read agent-token implementation/tests and licence notices at the
actual current craft-libs dependency pin. Most full bodies/branch diffs/
discussions/transitive implementations remain unreviewed; historical complete
`reviewedHead` baselines retained. API/fetched heads agree; collection identities
unique. Old release notes/assets and tag objects unchanged. Evidence:
`Omuse-release-evidence/upstream-watch-2026-11-26`.

At capture PhotoCraft main CI/dependency run were in progress, SonarCloud pending,
Nix passed; new candidate Release passed. VectorCraft CI/SonarCloud/Packaging lint/
Nightly check passed. RAWmakase main CI/CodeQL and new-tag Release/Packaging/CI/
CodeQL/fuzz passed; OmaPhoto's historical Release passed. These are upstream
metadata, not tests executed here or payload/platform qualification.

### Ranked follow-through

1. **Adopt atomic edit and interleaved-gesture holdouts in existing Q06/V01.**
   High edit/Undo trust benefit; small–medium fixture effort; low integration
   risk; strong fit. PhotoCraft combines blending/effects/shared light into one
   style command; current pinned dialog/tests verify grouped Undo/Redo and Cancel.
   Omuse already validates complete effect metadata before `set_layer_effects`
   changes one layer and keeps vector draft checkpoints. No partial-style defect
   established. Extend owned tests to multi-field valid/invalid confirmation,
   unchanged OK, picker return, stale target, Cancel and one Undo/Redo. VectorCraft
   replays a drag on captured targets when a command changes selection or removes/
   locks/hides a target. Qualify Omuse command-search/selection/layer changes during
   node/handle/object gestures; preserve unrelated edits, explicit cancellation
   and exact replay without restoring deleted targets or foreign indices.
   PhotoCraft's Pen fix also treats history labels as insufficient ownership:
   Omuse uses snapshots/identity, so add same-label foreign-edit holdouts only on
   routes that synchronize drafts, not a new title-based protocol.
   [Atomic style source/tests](https://github.com/storytold/photocraft/commit/f5f4c2ff22e0c05f7455c0e832290b404e92b6de) ·
   [Drag ownership/replay tests](https://github.com/storytold/vectorcraft/commit/782715d46771fa709faf13f7ec917ba7e8a4dd4f) ·
   [Pen ownership](https://github.com/storytold/photocraft/commit/fbddf433cf857189356ae47d08289460fa858934).
2. **Adopt connection/worker failure classification tests, not automatic retries.**
   High responsiveness/recovery benefit; medium test effort; moderate lifecycle/
   account risk; strong fit. PhotoCraft's [dependency update](https://github.com/storytold/photocraft/commit/09e1d1cb60065de3e920914245f1ea05cbfc195f)
   links to a [merged token-retry fix](https://github.com/storytold/craft-libs/pull/3579).
   Read the actual [pinned implementation](https://github.com/storytold/craft-libs/blob/5c30761a86c2bb1814098139439be7c5b0a9e31c/crates/automation/src/agents/link.rs): permanent file refusal stops periodic retries; checked tokens are reused only for same-settings retry and cleared when settings change. Its Windows timing is an upstream measurement. Omuse already discovers providers on background workers, bounds/cancels processes, distinguishes outcomes and never retries a failed job on another subscription automatically. Use fake denied/slow executables and disposable profiles to qualify no UI-thread process/file checks, explicit Retry, settings/account-change invalidation and responsive Cancel. Do not copy deletion/rotation of an app-owned control-server token onto user provider credentials or infer subscription capability.
   RAW 0.8 separates cancellation-related termination from crashes and returns a
   per-request failure after a worker panic; later main follows multi-hop fallback
   ownership. Refine existing drain/unknown-outcome/next-request tests without
   swallowing arbitrary engine corruption or introducing cross-provider retries.
   Apple Neural Engine conversion is later platform-specific work, deferred for
   this Linux product; no model payload or execution-provider capability adopted.
   [Cancellation classification](https://github.com/pch/rawmakase/commit/a8076775e8d5a73c8c528f433ce2d394b122c4a9) ·
   [Panic boundary/tests](https://github.com/pch/rawmakase/commit/d6206a5bd1ecdd65977460de7589f1aca9fa3fad) ·
   [Fallback ownership/tests](https://github.com/pch/rawmakase/commit/17bda2bce71b8c8d73a76fd73184cff9ee8d486f).
3. **Investigate keyboard reshaping of selected curve segments within V01.**
   High precision/keyboard benefit; medium–high effort; moderate geometry/selection
   risk; strong shared-canvas fit. VectorCraft distinguishes selected segments
   from selected anchors: arrows keep curve endpoints fixed while adjusting
   handles, with straight/degenerate/no-op cases tested. Omuse already supports
   on-canvas curves/handles, node/whole-object source-pixel nudging and local Undo;
   no explicit selected-segment keyboard-bend route identified. Define that
   selection state and feedback first, preserving existing anchor/object arrows.
   Qualify transformed layers, open/closed paths, retracted/opposed handles,
   adjoining smooth nodes, coordinate/nonfinite bounds, normal/large steps,
   no-op history, Cancel and one document Keep/Undo on the usual canvas. Do not
   infer Illustrator parity from source or copy fitted projection thresholds.
   Document/search the new command only when implemented and qualified.
   [Implementation and numerical/Undo tests](https://github.com/storytold/vectorcraft/commit/53f5cf4228c979b8e5141b9ed21c49c7e8840e59).

### Existing plans refined, with release stage kept explicit

- **V06 physical SVG size:** Omuse's root dimensions and viewBox both use pixels;
  no matching 75% size bug demonstrated. Existing physical-unit investigation
  should define document DPI versus 96 CSS px/in, explicit mm/cm/in output and
  conversion of unsupported units, preserving geometry/viewBox. Vector PDF already
  takes document DPI. Test independent-reader physical readback and mixed page
  DPI without changing web/pixel export defaults. [Source/tests](https://github.com/storytold/vectorcraft/commit/2ffccc3e90d93f18aa4e0ad8aac6a80e0f5b7aff).
- **P07/precision:** PhotoCraft adds a 16-bit flat-field Patch fixture; that is not
  photographic-quality qualification or proof every current route passes.
  Omuse retains ContextualV1 sources and native16 donor samples; refine existing
  masks/alpha/texture/seams and exact unaffected-sample corpus. Do not copy fitted
  reference-app adaptation parameters. [Fixture and stated limits](https://github.com/storytold/photocraft/commit/6f946e0f4860d2b18c2187b3c39c4120f1a09463).
- **Q05/Q06 preview/export:** RAW 0.8 records orientation with each picture and
  refuses automation output while required edits are settling. Omuse already
  has source/revision guards, worker snapshots and explicit unkept reviews.
  Add turn/flip/region/crop/profile race cases only for admitted surfaces and
  export-during-required-commit holdouts. Advisory previews must not auto-Apply
  or silently become exported edits. No same mismatch demonstrated.
  [Orientation source/tests](https://github.com/pch/rawmakase/commit/115d575146e46396f76cc56b4cababa6300a1178) ·
  [Required-edit readiness](https://github.com/pch/rawmakase/commit/a4bd006daad042db7189d36c6ea0b139caacee4b).

Existing JPEG-size and edited-copy return cards remain planned, now with stable
RAW 0.8 references; look thumbnails, memory, colour/accessibility and interchange
work retain scope. Existing url-maintenance follow-up is unchanged; no repeated
alert or new exposure claim. Root code licences remain PhotoCraft/VectorCraft
**MIT OR Apache-2.0**, RAWmakase **MIT**; linked craft-libs MIT/Apache notices were
captured. Added icon/nightly attributions do not justify borrowing another app's
identity; models/profiles/fonts/assets/native dependencies need separate exact
rights/cost review. No source/assets/models/dependencies adopted. Keep Rust/GPUI,
gpui-omarchy, shared canvas, editable `.omuse`, review/Keep/Undo. No application/
upstream/model tests, provider calls, package-manager operations, installer
payloads, installed-app replacement or publication in this research run.

## Daily review — 25 November 2026

**Useful changes are later main, not new published releases.** Existing stable
releases and PhotoCraft's candidate retain their notes/assets/tag identities.
Twelve targeted implementation/test patches remain outside those tags. No
recommendation newly shipped in Omuse or became obsolete in this research run.

| Source | Fresh independent evidence |
| --- | --- |
| [OmaPhoto](https://github.com/ZacharyZhang-NY/OmaPhoto) | Main `4c7d98b`, one branch/five tags/all five releases unchanged at 1.4.5; open/recent issues/PRs and workflows freshly checked. One PR remains open; PR14 remains closed unmerged. |
| PhotoCraft | Main `ac2e39a`: 328 commits/290 paths, 451 branches/28 tags. Published 0.24.0-rc.1/30 assets remains a candidate; stable stays 0.23.1. Seven candidate-only/389 main-only commits. [Exact main range](https://github.com/storytold/photocraft/compare/089ce879e03752530150e3281f027f49189538f7...ac2e39a063097f6760054554b834d58e14695044). |
| VectorCraft | Main `9d050d2`: 150 commits/1,100 paths, 702 branches/28 tags; 0.24.1 notes/assets unchanged, three tag-only/8,576 main-only commits. Shared UI-framework migration is a material source change, not proof of better performance or a reason to replace GPUI. [Exact range](https://github.com/storytold/vectorcraft/compare/ce5af98dd56141e310851494917b20444aa8f320...9d050d2b0152a06d35c7c47b9d98df2b0d8b789f). |
| RAWmakase | Main `046e627`: 44 commits/123 paths, 16 branches/44 tags; published 0.7.2/41 assets unchanged, 59 later main commits. [Exact range](https://github.com/pch/rawmakase/compare/d2d546c70993ab2adc7cba17be4a11d6e8b730b1...046e62700a7e226ccec79fcaf1bd91e6959f0a92). |
| [Omastrator](https://seanireton.com/omastrator) | Repository HTML/API still 404, product redirects 308 to Sidelab; landing and old 0.3.6 notes unchanged. No current package link/source mapping. Repeated failure recorded without another alert; historical package names not rechecked. |
| [Tenzen](https://tenzen.studio/vector/) | [Latest metadata](https://tenzen.studio/api/v1/vector-studio/releases/latest) advertises **0.1.37**, previously 0.1.36, six targets. Product/journal pages 1–2/download/Linux and linked documentation/legal visible text, all 792 component notices and input fingerprints unchanged. No attributable new Vector workflow notes, public app source or desktop qualification established. |

Coverage: **135 complete metadata collections / 237 pages**, including **105
release-asset lists**, all refs, exact main/tag diffs, source-category inventories
and 39 changed/new branch ranges. Twelve saved patches supply targeted source/
test reading; most full bodies, branch diffs, discussions and shared-framework/
transitive implementations remain unreviewed. Historical complete `reviewedHead`
baselines retained. API/fetched heads agree; collection IDs unique. Evidence:
`Omuse-release-evidence/upstream-watch-2026-11-25`.

At capture PhotoCraft main CI/SonarCloud were in progress; unchanged candidate
Release failed, Packaging lint/Windows ARM64 passed. Candidate packaging limits
remain as recorded yesterday, without payload verification. VectorCraft CI was
cancelled, SonarCloud/Affinity 3 corpus passed; no cause inferred from cancellation.
RAWmakase main CI/CodeQL and stable-tag Release/Packaging/CI/CodeQL/fuzz passed;
OmaPhoto's historical Release passed. These are upstream metadata, not executed
tests or Omuse qualification.

### Ranked follow-through

1. **Adopt identity and cancellation holdouts within existing Q06 work.** High
   data-integrity/responsiveness benefit; small–medium fixture effort; low
   integration risk; strong fit. PhotoCraft fixes delayed rasterize/filter answers
   targeting a different open document whose imported layer IDs match. Its new
   tests read both live documents after answering; an earlier copied snapshot
   could not detect the write. Omuse already uses editor/page/revision/source
   guards; Convert to pixels executes directly and is not that prompt family.
   Add owned twin-document/same-layer-ID, close/reopen, source replacement and
   delayed-answer tests on actual asynchronous/confirmation routes, checking
   both live documents, history and dirty state. Do not claim the same defect.
   [Source and regressions](https://github.com/storytold/photocraft/commit/462d6c7f986705a5755452659b69d97a7ee45765).
   RAWmakase also drops queued denoise work when its last export waiter leaves,
   preserving remaining listeners and GPU-to-CPU fallback ownership; it adds
   bounded queue/autosave state models. Omuse's guided worker already refuses
   concurrent callers, terminates inference and retains admission until drain.
   Use deterministic worker-start counters/barriers to qualify cancellation
   before start, last-listener removal and live-listener preservation on routes
   that share work; don't introduce a queue just to copy its fix. A small owned
   state-transition model can complement save/export failure injection but cannot
   prove filesystem or physical-power-loss durability. No upstream model ran.
   [Queue implementation, tests and models](https://github.com/pch/rawmakase/commit/c151cc5a9beea023fb7906dcbd0fd2f1f5f3fabd).
2. **Investigate incremental vector-selection cost before adding caches.** High
   potential benefit for complex artwork; medium effort; moderate invalidation/
   history risk; good fit within Q02. VectorCraft reads only newly added whole
   objects and their paint summaries, and preserves lookup indexes through
   compatible deletions; source tests cover edited mixed paints, locks/guides,
   removed nested objects and fallback equivalence. Its own deletion report still
   identifies quadratic parent-list/Undo work. Omuse uses a bounded flat object
   vector (1,024 objects), indexed selection and grouped scope, not that nested
   document index. `set_scene_selection` rechecks selected scope and reloads style;
   no measured bottleneck established. Instrument owned 64/256/1,024-object
   add/remove/delete, style and history journeys first; optimize only measured
   repeated work. Cache identity must cover scene/document revision, object/style
   changes, selection/isolation and Undo/Redo, with a full recomputation oracle.
   Preserve mixed-style and clipping semantics. No borrowed timing claims or
   upstream object-count/cache thresholds. [Selection source/tests](https://github.com/storytold/vectorcraft/commit/4c60269d1ab9738a2b4421eee6d3e5d6f600ee02) ·
   [Deletion source, tests and remaining limits](https://github.com/storytold/vectorcraft/commit/0b8dae1401fc3a448b9c8a9d78db9819b4b8e26c).
3. **Investigate optional edited-copy return through the existing review canvas.**
   Medium–high interoperability benefit; medium–high implementation effort and
   integration risk; good fit as an optional workflow after core reliability.
   RAWmakase launches an external editor and follows returned file saves using
   folder events, settled-state checks, bounded retry, stop lifecycle and alias
   mapping. Source tests include a missing file during atomic replacement,
   unchanged files, permanent target loss and symbolic-link folders. Omuse already
   has import/export, retained originals, derived-layer Undo and debounced clean/
   dirty external-project reload; a managed copy-to-editor-to-reviewed-layer
   handoff was not identified. Start with an explicitly chosen local executable,
   a converted disposable copy and manual Check for result in the same review
   panel. Require exact source/session identity, bounded consistent decoding,
   colour/depth/alpha disclosure and Keep as one derived-layer Undo. Never send
   the original or `.omuse` package for in-place alteration. Later consider events
   plus bounded fallback only while a copy is actively followed; no repeated UI
   polling, shell command templates or silent auto-apply. Stop watching on close,
   target removal or user request; changed saves during review invalidate Keep.
   [Copy choices/source](https://github.com/pch/rawmakase/commit/e483373dbeae80f07803f65bc62e1bf4dc3a568c) ·
   [Event lifecycle/tests](https://github.com/pch/rawmakase/commit/42e9f594d08a2cbfb1452f56a0f7dd66bd3906e9) ·
   [Alias fix/tests](https://github.com/pch/rawmakase/commit/5aad51d8ae569c09f6c74b30886626c417eb2ae5).

### Deduplicated engineering and qualification notes

- **Identity is not a missing UUID feature.** RAWmakase adds non-recycled numeric
  IDs and per-photo UUIDs for cross-catalog/long-lived references. Omuse already
  validates UUIDs for projects/layers/resources/vector objects and has per-editor
  session identity. Add delete/recreate, imported twins and reopened-session
  holdouts to Q06; don't adopt a SQLite catalog/schema or treat UUID equality as
  authority to write. [Numeric identity tests](https://github.com/pch/rawmakase/commit/312f9661ef3299175ebdeb4da9a27b2d3274a778) ·
  [UUID transactions/migration tests](https://github.com/pch/rawmakase/commit/2fbcdf79259842cf0edd8c75819d8ffdee36cb35).
- **Q02 RAW admission:** PhotoCraft corrects a non-Bayer route that returns a full
  RGB frame but had been admitted under fused-strip assumptions, and avoids a
  flattening copy. Its test compares pixel output and low-budget refusal across
  equivalent dispatch paths. Omuse uses LibRaw and retains decoded u16 RGB; refine
  existing route-specific peak/source/orientation/cancellation accounting before
  decoder changes. Do not copy CFA dispatch or memory constants.
  [Source/test](https://github.com/storytold/photocraft/commit/928326271c3d48b646fc4ffede0be3689ae9269e).
- **P08 resampling:** upstream restricts a fitted de-ringing/sharpening correction
  to measured 8-bit 2x enlargement, keeping other scales/depths unchanged and
  bounding row/band scratch. Omuse already resamples and provides local
  restoration; no matching Preserve Details mode or universal quality gap was
  established. Extend owned edge/alpha/texture, mixed-axis and 8/16-bit corpus
  before changing algorithms, preserving old recipes through versioned behavior.
  No fitted amount/threshold or Photoshop-equivalence claim adopted.
  [Implementation/tests](https://github.com/storytold/photocraft/commit/e6035facfd3f1803b3c2e885df7cb61bc03eb5c2).
- **Thumbnails already exist.** Omuse's asset queue decodes one background request
  at a time with bounded ready/pending caches; layer previews retain small
  content-compared samples, not full sources. VectorCraft's panel now uses a
  framework store with UI-thread decode throttling and a revision based on PNG
  string length. Do not replace Omuse's worker with UI decoding or treat equal
  byte length as content identity. Reuse existing look-tile/profile/cache
  qualification; same-length changed content is a useful invalidation holdout.
  [Caller/source tests](https://github.com/storytold/vectorcraft/commit/9d050d2b0152a06d35c7c47b9d98df2b0d8b789f).

Root code licences remain PhotoCraft/VectorCraft **MIT OR Apache-2.0**, RAWmakase
**MIT**. VectorCraft's asset policy still excludes ArtCraft branding from open
source permission; no artwork/fonts/models/profiles or brand assets adopted.
RAWmakase newly lists notify 8.2 directly; its docs describe CC0-1.0 and native
backend costs. Omuse already locks notify 7.0.0, which is not automatic API,
feature or platform equivalence: inspect the existing backend/notice graph before
any watcher integration, without importing the upstream version wholesale.
Framework/dependency-pin changes remain inventoried, mostly unreviewed. Keep
Rust/GPUI, gpui-omarchy, shared canvas, `.omuse` and reversible review/Keep/Undo.
Existing url maintenance, JPEG targets, clipping/removal, colour/accessibility,
looks, PSD/PDF and RAW plans retain priority/scope. Lockfile advisory follow-up
is unchanged; no new exposure claim or repeated alert. Research only: no
application/upstream/model tests, providers, package-manager operations, payload
installers, runtime/app replacement or publication.

## Daily review — 24 November 2026

**New PhotoCraft release candidate; no stable release change.** Three of today's
nine inspected patches and three references inspected yesterday are contained in
its candidate tag. RAWmakase's new JPEG budget and preview-geometry work remains
later main. No recommendation shipped in Omuse during this research run.

| Source | Fresh independent evidence |
| --- | --- |
| [OmaPhoto](https://github.com/ZacharyZhang-NY/OmaPhoto) | Main `4c7d98b`, one branch/five tags/all five releases unchanged at 1.4.5. Fresh open/recent issue/PR, workflow and current source inventories; one PR remains open, PR14 remains closed unmerged. |
| PhotoCraft | Main `089ce87`: 378 commits/782 paths, 445 branches/28 tags. New [0.24.0-rc.1](https://github.com/storytold/photocraft/releases/tag/v0.24.0-rc.1), prerelease/30 assets, versus unchanged stable 0.23.1. Candidate advances 3,532 commits/3,096 paths from that stable tag; seven candidate-only/61 main-only commits. This large source range is inventoried, not fully reviewed. [Today's main range](https://github.com/storytold/photocraft/compare/b9c946246213d3db22f82395464f0fc2d494ff7d...089ce879e03752530150e3281f027f49189538f7). |
| VectorCraft | Main `ce5af98`: 26 commits/25 paths, 690 branches/28 tags. Stable 0.24.1 and meaningful notes/assets unchanged; three tag-only/8,426 main-only commits. [Exact range](https://github.com/storytold/vectorcraft/compare/5af36bae87a694b1e8a23eea15f0f8bd7f0578d0...ce5af98dd56141e310851494917b20444aa8f320). |
| RAWmakase | Main `d2d546c`: 13 commits/50 paths, 12 branches/44 tags. Stable 0.7.2/41 assets unchanged; 15 later main commits. [Exact range](https://github.com/pch/rawmakase/compare/506bf8f289c8110f6e3794a4d99a4288345cfd75...d2d546c70993ab2adc7cba17be4a11d6e8b730b1). |
| [Omastrator](https://seanireton.com/omastrator) | Repository HTML/API still 404; first-party product still redirects 308 to Sidelab. Landing and old 0.3.6 notes unchanged, no current package link/source mapping. Repeated access failure recorded without another alert; historical package filenames not rechecked. |
| [Tenzen](https://tenzen.studio/vector/) | [Latest metadata](https://tenzen.studio/api/v1/vector-studio/releases/latest) advertises **0.1.36**, previously 0.1.35, six target records. Product/journal pages 1–2/download/Linux and linked documentation/legal text unchanged; complete 792-entry notices and inputs unchanged. No new attributable Vector workflow notes, public application source or desktop qualification established. |

Coverage: **135 complete metadata collections / 237 pages**, including **105
release-asset lists**, all refs, exact main/tag diffs, category inventories and
23 changed/new branch ranges. Nine saved patches supply targeted implementation/
test reading: three in PhotoCraft's candidate, six later main. Most full bodies,
branch diffs, discussions, transitive code and the candidate's large cumulative
range remain unreviewed. Historical complete `reviewedHead` baselines retained.
API/fetched heads agree and collection IDs are unique. Evidence:
`Omuse-release-evidence/upstream-watch-2026-11-24`.

PhotoCraft candidate Release run failed; Packaging lint and Windows ARM64 runs
passed. Its notes describe assembling artifacts after a FreeBSD x86_64 failure,
with that build absent and Linux packages/checksum file not GPG-signed. Stated
Windows signing/macOS notarization are publication claims, not payload checks.
Main CI was in progress/SonarCloud pending. VectorCraft CI/SonarCloud passed;
RAWmakase main CI/CodeQL and stable-tag Release/Packaging/CI/CodeQL/fuzz passed;
OmaPhoto's historical Release passed. These are upstream metadata, not executed
tests or Omuse qualification. Source restores scheduled release dry-run after a
short-lived publication change: do not infer current automatic releases from
intermediate commit titles. [Reversion](https://github.com/storytold/vectorcraft/commit/3465b06c38099ba45d5871d96d649f4c0e6d7e66).

### Ranked follow-through

1. **Adopt JPEG budget outcome rules within the existing planned export card.**
   High benefit for upload limits; medium effort/risk; strong native-export fit.
   RAWmakase now searches real whole-file encodes, including metadata and a gain
   map when present; tests cover feasible, impossible and nonmonotonic sizes.
   Its bounded search can miss the global best quality, and its impossible-target
   policy still publishes a too-large file with a summary note. Omuse already
   has encoded-byte inspection and guarded background previews; target fitting
   remains planned since 18 November. Specify decimal kB versus KiB explicitly,
   retain exact winning bytes and report only a measured fit. If no tried quality
   fits, keep publication blocked until the user explicitly accepts another
   target/quality; never imply the requested limit was met. Retain dimensions,
   colour/alpha policy, source identity, cancellation/drain and no-clobber gates.
   Add exact-boundary/metadata-only-overhead/no-fit/encoder-error holdouts to the
   existing nonmonotonic, stale-scope and preview/final equality plan. No copied
   seven-trial guarantee, gain-map support claim or resize fallback.
   [Implementation and tests](https://github.com/pch/rawmakase/commit/f02aba02f85b2f67a9ad3ac4de54f29d7bbc7ed0).
2. **Adopt addressed-target preview holdouts in Q06; existing guards stay.**
   High wrong-target prevention benefit; small–medium test effort; low integration
   risk and strong fit. PhotoCraft's candidate adds addressed document/layer/
   mask parameters to filter-preview session identity; its test preserves slider
   continuity while rejecting another target. Omuse's Camera Raw already keys
   editor/page/revision/selection/dialog/layer/source, refuses mask editing and
   rechecks retained source identity. No same stale-frame bug demonstrated.
   Extend owned tests to queued target switches, close/reopen, inactive-page
   edits, source replacement and masks/channels on routes that actually accept
   them. Prove foreign frames cannot paint or Keep and same-target slider updates
   retain continuity. Keep unsupported targets refused.
   [Source and regression](https://github.com/storytold/photocraft/commit/b15b1f29c4592977df3232edc675e7e043df08b8).
3. **Adopt stronger isolated-candidate qualification within Q07.** High user-data
   protection benefit; small–medium harness effort; low runtime integration risk.
   PhotoCraft's candidate tests reject stable/portable/recovery aliases, retain
   one private profile through CPU fallback, and bind a Windows build to exact
   commit/version/date and clean pre/post source. Omuse already isolates test/
   package checks with XDG roots and identifies installed generations. Audit all
   settings/recovery/cache/legacy-migration paths during private Linux/Windows
   qualification, including symlink/junction aliases, busy-owner/fallback and
   before/after stable-profile hashes. Scope this to the existing private harness;
   no new public preview app/channel, installer or user-profile switch proposed.
   [Profile/fallback tests](https://github.com/storytold/photocraft/commit/dce2f8906226e57584dfff0aeb42245b6ab475ff) ·
   [Source identity and alias fences](https://github.com/storytold/photocraft/commit/c0dd6c81a5fc6dc35cdb28b3c42305c9737387ea).

### Existing investigations refined, not duplicate features

- **P02 loading-preview geometry:** Omuse retains/develops RAW with LibRaw; early
  read-only camera JPEG remains planned. Add 16:9 camera crop versus 3:2 sensor,
  orientation, metadata-before-decode, unknown-size/network arrival and half-size
  region replacement to that plan. Regions need their own coordinate/pixel basis;
  camera JPEG must not replace editable/saved source. A failed/cancelled decode
  must keep truthful state. Upstream's follow-up changes the earlier crop helper
  to use metadata, so inspect final composition rather than adopting the first
  patch alone. Its offline catalog/loupe assumptions are separate from Omuse.
  [Initial crop regression](https://github.com/pch/rawmakase/commit/3d206bdd33ff146c84310cf40154d5d576e26031) ·
  [Final geometry/fallback tests](https://github.com/pch/rawmakase/commit/7d4f859f940d9e480253be94b9cd47119dacf8ea).
- **Investigate optional focus/backdrop UX later.** Omuse already has F7 inspector
  hiding; L selects Lasso. RAWmakase's paint-only shade, typing guard, Escape and
  popup ordering are useful design cases, not a reason to steal that shortcut or
  add a separate editing window. First compare keyboard visibility/focus and
  accessible controls in the existing canvas. [Source/tests](https://github.com/pch/rawmakase/commit/fbfb6f59bde2c1e91a0599d17ad84d1fe5587aa4).
- **Windows text qualification:** add legacy symbol-font Tamil input to existing
  native IME/font holdouts where licensed fonts/input methods are available.
  VectorCraft intercepts egui/winit-filtered U+F020–U+F0FF events and preserves
  Backspace order; Omuse uses GPUI. Reproduce with native physical input before
  proposing a platform hook; do not blindly whitelist private-use characters or
  copy an egui fix into GPUI. Ordinary Unicode tests do not qualify that route.
  [Source/tests](https://github.com/storytold/vectorcraft/commit/ce5af98dd56141e310851494917b20444aa8f320).

Yesterday's patched-url follow-up remains first maintenance priority; the actual
Omuse lockfile hash and url 2.5.8 resolution are unchanged. No new reachability or
deployed-exposure claim and no repeated advisory alert. Existing look thumbnails,
colour/accessibility, clipping/removal, PSD/PDF, Hald/cube, cancellation and memory
plans retain scope. PhotoCraft/VectorCraft root licences remain **MIT OR
Apache-2.0**, RAWmakase **MIT**. Changed shared-library pins and paint-crate split
are dependency wiring, not independent behavior/performance qualification.
Source reuse needs exact attribution/licence and dependency review; fonts/models/
profiles/assets have separate rights. No third-party assets adopted. Keep
Rust/GPUI, gpui-omarchy, shared canvas, `.omuse` and reversible review/Keep/Undo.
No application/upstream tests, provider calls, installer payloads, dependency or
runtime changes, app replacement or publication in this research run.

## Daily review — 23 November 2026

**Priority follow-up: Omuse resolves a dependency covered by a new RustSec
advisory.** No exploitability or installed-artifact exposure established; no
upgrade performed. RAWmakase **0.7.2** is new, but its advisory fix is later main.
Five RAW references inspected yesterday (export panic recovery, monitor previews,
live brush overlay, HDR+ preview interpretation and control-label audit) are now
tagged upstream, not newly implemented or qualified in Omuse.

| Source | Fresh independent evidence |
| --- | --- |
| [OmaPhoto](https://github.com/ZacharyZhang-NY/OmaPhoto) | Main `4c7d98b`, one branch/five tags/all five releases stable at 1.4.5; fresh source/workflow/open/recent metadata. |
| PhotoCraft | Main `b9c9462`: 326 commits/834 paths, 441 branches/27 tags; 3,212 main-only/four tag-only commits versus unchanged 0.23.1. [Exact range](https://github.com/storytold/photocraft/compare/71b76f89126c74fc9d5fb13220f92176745580e2...b9c946246213d3db22f82395464f0fc2d494ff7d). |
| VectorCraft | Main `5af36ba`: 146 commits/226 paths, 688 branches/28 tags; 8,400 main-only/three tag-only commits versus unchanged 0.24.1. [Exact range](https://github.com/storytold/vectorcraft/compare/88f5ece15be88c335994e730c73832daabaa685c...5af36bae87a694b1e8a23eea15f0f8bd7f0578d0). |
| RAWmakase | Main `506bf8f`: 21 commits/59 paths, 13 branches/44 tags. [0.7.2](https://github.com/pch/rawmakase/releases/tag/v0.7.2) publishes 41 assets, advancing 69 commits/449 paths from 0.7.1; two later main commits. [Exact main range](https://github.com/pch/rawmakase/compare/22f0ddc6dd6f279e63451a9bbb987603b95504f5...506bf8f289c8110f6e3794a4d99a4288345cfd75). |
| [Omastrator](https://seanireton.com/omastrator) | Repository HTML/API still 404; product still redirects 308 to Sidelab. Landing and old 0.3.6 notes unchanged, no current package link/source mapping. Historical download identity not rechecked; repeated failure not alerted again. |
| [Tenzen](https://tenzen.studio/vector/) | [Latest metadata](https://tenzen.studio/api/v1/vector-studio/releases/latest) advertises **0.1.35**, previously 0.1.34, for six targets. Product/journal pages 1–2/Linux/download and linked documentation/legal visible text stable; complete 792-entry component notices and inputs unchanged. No new attributable Vector workflow, public app source or desktop qualification established. |

Coverage: **133 complete metadata collections / 233 pages**, including **104
release-asset lists**, all refs, exact main/tag diffs, source-category inventories
and 24 changed/new branch ranges. Eleven saved patches supplied targeted source/
test reading: four tagged RAWmakase changes, seven later-main changes including
the dependency fix. Most full bodies, branches, discussions, generated material
and transitive implementations remain unreviewed. Historical complete
`reviewedHead` baselines retained. All API/fetched heads agree and current
collection IDs are unique. Evidence: `Omuse-release-evidence/upstream-watch-2026-11-23`.

At capture PhotoCraft CI was in progress/SonarCloud pending. VectorCraft CI was
in progress, SonarCloud failed; Nix/Affinity corpus/named dependency runs passed.
RAWmakase main CI/CodeQL and new tag Release/Packaging/CI/CodeQL/fuzz workflow
passed; OmaPhoto's historical release run passed. These are upstream metadata,
not tests executed here or Omuse qualification.

### Ranked follow-through

1. **Adopt a narrow patched-url resolution before the next candidate release.**
   High stability/security-maintenance benefit; small expected update effort;
   moderate verification risk; strong fit. First-party
   [RUSTSEC-2026-0592](https://rustsec.org/advisories/RUSTSEC-2026-0592.html)
   covers origin-function stack exhaustion in url through 2.5.8; 2.5.9+ is patched.
   Both Omuse's committed and modified lockfiles resolve one registry url 2.5.8.
   Immediate parents are GPUI core/Linux/HTTP/reqwest crates; inspected 2.x
   constraints permit a patch update. No direct affected call found in Omuse or
   those four immediate source trees; feature/target reachability and installed
   dependency identity remain unverified. Do not equate version presence with a
   demonstrated application exploit. Plan a focused lockfile refresh, verify the
   resolved graph/checksums and required Linux/Windows/URL regressions, then
   qualify new artifacts. Do not copy RAWmakase's parent chain or whole lockfile.
   Its 0.7.2 tag still resolves 2.5.8; its [fix](https://github.com/pch/rawmakase/commit/49a661c610a9711321881b0e785626e767764d7a)
   is unreleased main. No package manager, exploit, upgrade or installation ran.
   [Local evidence and qualification steps](dependency-url-advisory-2026-11-23.md).
2. **Investigate current-photo previews for admitted looks/settings.** High
   creative discovery benefit; medium effort; moderate render/resource/staleness
   risk; good shared-panel fit. RAWmakase's released grid renders visible preset
   tiles on reduced copies after foreground work settles; source tests cover
   cancellation, new-photo identity, rendering parity and cache/worker lifecycle.
   Omuse already embeds editable cube looks and reviews supported XMP settings;
   no current-photo look/preset grid identified. Start optionally with explicitly
   chosen admitted local looks/native settings, not a new Adobe-profile catalog.
   Use bounded visible-tile work and memory, source/recipe/target/profile identity
   and existing stale-result guards; list/keyboard navigation remains available.
   A tile is a labelled approximation: selecting it must use the authoritative
   full-resolution review/Apply/Keep path, preserve XMP refusal reports and retain
   one Undo. Do not import upstream thread counts, latency thresholds, camera
   recovery defaults, fitted tables or preview benchmarks. Share the planned
   monitor-only presentation policy without altering stored/provider pixels.
   [Implementation and source tests](https://github.com/pch/rawmakase/commit/48487a95d6f92d84d30729f0b803e3e3ca61b39d).
3. **Adopt batch-source collision holdouts within existing Q06 publication
   work.** High original-photo integrity benefit; small–medium fixture effort;
   low integration risk; strong fit. RAWmakase previously protected only the
   current photo while overwriting; new source protects every batch original and
   continues numbering when late collisions recur. Omuse already uses staged
   package publication/no-clobber paths, retained sources and imported-photo
   Save protection; no same overwrite defect demonstrated. Test names colliding
   with another current/inactive source, aliases where supported, two late
   collisions and concurrent exports. Prove every original stays exact and
   cancellation/publication outcomes are explicit. Keep parallel page/photo
   export deferred until aggregate source/scratch/encoder memory and bounded
   cancellation are measured; indexed outcomes alone do not establish safe
   throughput. [Original protection/tests](https://github.com/pch/rawmakase/commit/79515226dbd62aa630e3a519e3e02f6ef725e54f) ·
   [Per-photo step refactor](https://github.com/pch/rawmakase/commit/25c8b1616b9201235288396f80be07d2e6819b11).

### Deduplicated qualification and deferred integration

- **Q02 RAW peak admission:** PhotoCraft counts simultaneous strip buffers and
  nested worker scratch before selecting parallelism; tests compare odd strip
  seams and cropped/rotated DNG gain maps with a whole-frame oracle. Omuse uses
  LibRaw, not that shared Bayer engine. Refine the existing retained/native-RAW
  admission and corpus with aggregate peak/decode/cancel cases; don't replace
  its decoder or copy byte constants without measurement. Saved-detail bounds
  and CPU/GPU preview agreement are reference fixtures, not proof of same
  controls/renderer or a speed gain. [Memory source/tests](https://github.com/storytold/photocraft/commit/406ac677e15248cd78f3cdf68377c52e90437d9d) ·
  [Gain-map oracle](https://github.com/storytold/photocraft/commit/3c7bcd47348af172f078eebdc427a4f62e0d91ad) ·
  [Detail/preview source](https://github.com/storytold/photocraft/commit/33949ab5be93c7d274fc19a7c9b5dcf235c2cf2c).
- **Crop:** Omuse's `CropFrame` already stores the opposite corner and bounds
  ratio-constrained resizing against it. Keep boundary/release/one-Undo tests;
  don't label RAWmakase's centre-drift fix a missing Omuse implementation.
  Automatic mask-overlay dismissal is a separate UX choice, not a universal
  parity rule. [Source/tests](https://github.com/pch/rawmakase/commit/d2bafbffbb475e4e9622abe7fc49e08dc6b1c2d5).
- **PSD masks:** use mask-default white outside a small rectangle, transparent
  drawn support, pass-through groups, clipped adjustments and tight-budget
  refusals as owned Q04 fixtures. Omuse supports bounded 8-bit RGB layers but
  takes 16-bit PSD/PSB as one retained merged composite; it must not silently
  drop unsupported adjustments or claim layered high-depth parity. Compare
  rendered output and explicit conversion diagnostics before any shortcut.
  [Drawn-support tests](https://github.com/storytold/vectorcraft/commit/365823add69ec4da79543861fd002d9f09977f77) ·
  [Budget/clip preservation](https://github.com/storytold/vectorcraft/commit/0d272049445a08835527e63b364d553ba4b10b2b).
- **Defer PDF file-font reconstruction.** VectorCraft now retains reconstructed
  glyph fonts until text edits, with bounds and embedding flags; source includes
  stricter combined permissions. This is large parser/font/serialization and
  redistribution scope. Omuse's editable import still accepts SVG and its PDF
  export outlines text. Keep existing PDF editable-versus-outline investigation;
  don't bundle third-party glyphs or equate flags with blanket redistribution
  permission. [Implementation/tests/limits](https://github.com/storytold/vectorcraft/commit/5af36bae87a694b1e8a23eea15f0f8bd7f0578d0).

Root licences remain PhotoCraft/VectorCraft **MIT OR Apache-2.0**, RAWmakase
**MIT**; transitive assets/code/fonts/models require their own review. No code,
profiles, fonts, film packs, models or dependencies adopted. Keep Rust/GPUI,
gpui-omarchy themes, shared canvas, editable `.omuse` and reversible review.
Existing save/clipboard/stroke/XML, ORT privacy and preview-colour/accessibility
plans retain scope. Research only: no runtime/upstream tests, provider/model
calls, installer payloads, app replacement or publication.

## Daily review — 22 November 2026

All four accessible repositories keep their published identities and meaningful
notes/assets: OmaPhoto **1.4.5**, PhotoCraft **0.23.1**, VectorCraft **0.24.1**,
RAWmakase **0.7.1**. No earlier recommendation newly shipped in Omuse or became
newly tagged upstream in this run. Useful findings are in later main source.

| Source | Fresh independent evidence |
| --- | --- |
| [OmaPhoto](https://github.com/ZacharyZhang-NY/OmaPhoto) | Main `4c7d98b`, one branch/five tags/all five releases stable; PR14 remains closed unmerged, one PR open. Fresh tree/workflow/open/recent collection coverage. |
| PhotoCraft | Fetched main `71b76f8`: 323 commits/342 paths, 433 branches/27 tags; 2,886 main-only/four tag-only commits versus 0.23.1. Initial API head `085ca2d` was three commits earlier; both observations retained, fetched commit independently confirmed and CI refreshed for it. [Exact source range](https://github.com/storytold/photocraft/compare/06afefff534fb18ca7ea2725a9f476fe477dbd29...71b76f89126c74fc9d5fb13220f92176745580e2). |
| VectorCraft | Main `88f5ece`: 129 commits/157 paths, 685 branches/28 tags; 8,254 main-only/three tag-only commits versus 0.24.1. [Exact range](https://github.com/storytold/vectorcraft/compare/063f55080244009e0e4bf28c24068479089481ac...88f5ece15be88c335994e730c73832daabaa685c). |
| RAWmakase | Main `22f0ddc`: 39 commits/407 paths, 16 branches/43 tags; 50 commits beyond 0.7.1. [Exact range](https://github.com/pch/rawmakase/compare/60783cb2b6a4fbe2d9f9205b1a17f023c619fd61...22f0ddc6dd6f279e63451a9bbb987603b95504f5). |
| [Omastrator](https://seanireton.com/omastrator) | Repo HTML/API still 404. Product URL still redirects 308 to Sidelab; landing text and old 0.3.6 notes unchanged. No current package link/source mapping. Failure retained without another alert; historical filename not rechecked. |
| [Tenzen](https://tenzen.studio/vector/) | [Latest metadata](https://tenzen.studio/api/v1/vector-studio/releases/latest) advertises **0.1.34**, previously 0.1.33, for six targets. Product/journal pages 1–2/Linux/download and linked documentation/legal text stable; complete 792-entry notices and inputs unchanged. No attributable new Vector workflow notes, public application source or desktop qualification. |

Coverage: **133 complete metadata collections / 235 pages**, including **103
release-asset lists**, both PhotoCraft head workflow observations, all refs,
exact main diffs, latest-tag ranges, category inventories and 22 changed/new
branch ranges. Eleven saved patches supplied targeted implementation/test
reading; all eleven remain outside published tags. Most full bodies, branch
diffs, discussions, generated tables and transitive dependencies are unreviewed.
Historical complete `reviewedHead` baselines retained. PhotoCraft's first recent-
closed issue/PR paginations contained duplicate IDs; six initial pages retained
separately, only those two collections refetched, final ID uniqueness verified.
Live collection/head observations remain non-atomic. No new persistent access
failure. Evidence: `Omuse-release-evidence/upstream-watch-2026-11-22`.

At capture fetched PhotoCraft main CI was in progress/SonarCloud pending.
VectorCraft CI/Nix/Affinity corpus and named dependency run succeeded, SonarCloud
failed. RAWmakase main CI/CodeQL succeeded with Triage skipped; unchanged 0.7.1
Release/Packaging/CI/CodeQL succeeded. OmaPhoto's historical release run
succeeded. These are upstream metadata, not tests executed or Omuse qualification.

### Ranked follow-through

1. **Investigate consistent monitor conversion for auxiliary photo previews.**
   High colour-review trust benefit; medium effort; moderate colour/cache risk;
   strong fit within existing Q05 colour work. RAWmakase now captures a display
   profile per preview job, keeps canonical cache pixels in sRGB, converts on
   workers and rejects old-profile results; source tests cover grid, edited/
   Develop thumbnails and profile switches. Its own import/watermark previews
   remain exceptions. Omuse's `present_pixels` applies selected monitor/proof
   settings to the main canvas, but template thumbnails and review images use
   the separate `render_image` BGRA upload helper. That helper has no profile
   context. This is a static routing gap, not a measured monitor mismatch.
   Inventory template/phone/asset/AI/JPEG/Camera Raw comparison surfaces; design
   one explicit monitor-only presentation policy, separately defining opt-in
   soft-proof scope. Preserve canonical source/cache/export/provider pixels.
   Key converted textures and queued results by resolved profile-byte identity,
   settings/generation and source identity; invalidate on profile change without
   re-decoding sources. Test alpha, disabled/missing/invalid profile fallback,
   same-path changed profile bytes, profile switches during jobs and exact
   save/export invariance. Do not copy Metal/egui unmanaged-surface assumptions
   into GPUI: qualify compositor/surface behaviour to prevent double conversion.
   [Implementation/tests and stated limits](https://github.com/pch/rawmakase/commit/36d31bbb1911277b4a09527740a4c4161abd0af6).
2. **Adopt a semantic-control audit within existing accessibility qualification.**
   High keyboard/assistive-use and native-automation benefit; medium effort;
   low–moderate integration risk; strong fit. RAWmakase walks an AccessKit tree
   for actual rendered views, requires interactive names and slider ranges, and
   checks titled dialogs. Two narrow fields are explicitly allow-listed; its
   source/audit is not a general screen-reader acceptance result. Omuse already
   centralizes GPUI/Omarchy buttons/inputs and has focus/shortcut tests; its
   current display/accessibility card still leaves AT-SPI exact-window coverage
   open. First establish what semantic-tree inspection the pinned GPUI backend
   exposes. Inventory labels, roles, current values/ranges, disabled state and
   modal focus/title across Create, photo/vector panels, colour picker,
   Connections/AI review, save/export and shortcut search. Use stable synthetic
   documents and inspect the actual exposed controls, not only constructor IDs
   or screenshots. Keep any omissions narrowly explained; separately qualify
   keyboard journeys, Linux AT-SPI and Windows assistive tools. No missing-control
   count or assistive-tool compatibility was measured for Omuse today.
   [Audit source/tests](https://github.com/pch/rawmakase/commit/f9e5ec8832a3547945029a6482d81337d0deb04d).
3. **Adopt failure-injection cases within Q06 export/worker acceptance.** High
   stability benefit; small–medium test effort; low integration risk; strong fit.
   RAWmakase catches batch/status-callback panics outside per-photo catches and
   verifies the next queued batch runs. Omuse's content export uses one dedicated
   worker, not the same queue; `poll_content_job` already handles disconnection,
   clears `create.job` and reports failure. Do not call that a missing recovery
   feature. Inject failure before page render, in progress reporting, during
   staging/publication and after a successful publish; prove busy clears, staged
   files clean up, original files stay exact, completed output is named accurately,
   and a subsequent export succeeds. Keep no-clobber and Cancel/publication gates;
   don't catch arbitrary corruption and pretend a partial pack succeeded.
   [Upstream failure regression](https://github.com/pch/rawmakase/commit/9ebd7f3dc2b68b06ddd78d77e184f7e22bd13ef3).

### Deduplication and integration limits

- PhotoCraft's cache follow-up keys background document/scratch-error changes
  and keeps pattern-dialog textures owned while open. Its tracked/memoized UI
  migration is substantial; inspect dependency/semantic costs before reuse.
  Omuse already keys many drafts by source/revision and owns `Arc<RenderImage>`
  previews. Refine Q02 cache admission/invalidation/eviction tests for changes
  without an Undo step, inactive pages and open-dialog texture eviction; no
  whole-framework migration or same stale-cache defect established.
  [Source/tests](https://github.com/storytold/photocraft/commit/268dd52f2561b12e8e114142474a00ef34237997).
- Vector release-only final-position/tool-switch Cancel and preview-cancelled
  geometry caches refine existing V03/Q02 pointer/cache holdouts. Omuse already
  uses release coordinates for several tools and has vector gesture cancellation.
  Test each node/gradient/repeat/text-guide route with no final move event,
  release outside, tool switch and Cancel without a revision increment. Empty
  operands must obey boolean operation identities after flattening/precision;
  don't drop a collapsed operand before Intersect and return unrelated artwork.
  No same Omuse geometry defect or new tool implementation established.
  [Release/Cancel tests](https://github.com/storytold/vectorcraft/commit/e3ccd346add9c2bb196d9181b27d4e4eeb50a575) ·
  [Cache-shape tests](https://github.com/storytold/vectorcraft/commit/ce2fd222674b6c81783fe78819d3873f325c3702) ·
  [Empty-operand tests](https://github.com/storytold/vectorcraft/commit/6db229c28458a9489024ae6ebce0b7c76bd44415).
- Omuse already coalesces live stroke display. RAWmakase's bounded screen overlay
  matching its mask raster is an additional fidelity oracle, not a missing
  instant-brush feature or measured speed gain. [Source/tests](https://github.com/pch/rawmakase/commit/2bf6c332360c6fb146d3f61d8a619bca6b7e2873).
- PSD Camera Raw reopen coverage and partial/opaque settings refine existing
  interchange diagnostics. Omuse's PSD export is converted pixels, not live
  Adobe Camera Raw roundtrip. Upstream overlapping artboard export does not map
  to independent Create pages; preserve current page isolation and source/Undo
  invariance rather than make neighbouring pages bleed together.
  [PSD test](https://github.com/storytold/photocraft/commit/1f86f4bacf1ec4b5aaa779277fa67334ac564ea5) ·
  [Artboard contract/tests](https://github.com/storytold/photocraft/commit/df9ef26b8789e52c2680b74e4040911127f6e855).
- HDR+ DNG untagged-preview interpretation is a specific fallback tied to writer
  evidence. Add it to the existing LibRaw/embedded-JPEG colour corpus, retaining
  explicit profile priority and labelled assumptions; do not mark all untagged
  previews sRGB or infer camera/HDR compatibility. More logical CPU threads and
  fitted-look defaults need independent memory, responsiveness and quality
  measurements; no automatic thread-pool change recommended.
  [DNG source/test](https://github.com/pch/rawmakase/commit/3e15a52de4d49a66ef6b345eb42e3c6b3e213a1e).

Root licences remain PhotoCraft/VectorCraft **MIT OR Apache-2.0**, RAWmakase
**MIT**. Exact reused code/notices and transitive framework/codec licences need
review; no source, assets, models, fitted profiles or dependencies adopted.
Keep Rust/GPUI, gpui-omarchy themes, the shared canvas, editable `.omuse` and
Keep/Undo. Existing save/clipboard/stroke/XML reliability, local ORT telemetry
policy and bounded Hald/cube-export plans retain priority. Research only: no
app/upstream tests, implementation, provider/model calls, installer payloads,
installed-app replacement or publication.

## Daily review — 21 November 2026

**RAWmakase 0.7.1 is published.** Alignment, deghosting, process-version and
lossy-DNG references inspected yesterday are now in that tag. HDR merging now
has an app dialog: the dated 20 November CLI-only/later-main observation is
superseded for current upstream. No corresponding Omuse work shipped during
this research run. PhotoCraft 0.23.1, VectorCraft 0.24.1, OmaPhoto 1.4.5 and
Tenzen's advertised 0.1.33 are unchanged; old release notes and meaningful asset
identities are unchanged.

| Source | Fresh independent evidence |
| --- | --- |
| [OmaPhoto](https://github.com/ZacharyZhang-NY/OmaPhoto) | Main `4c7d98b`, one branch/five tags/all five releases stable. [PR14](https://github.com/ZacharyZhang-NY/OmaPhoto/pull/14) closed **unmerged**; one open PR remains. No app-store integration established by that closure. |
| PhotoCraft | Main `06afeff`: 455 commits/421 paths, 431 branches/27 tags; 2,563 main-only/four tag-only commits versus 0.23.1. [Exact range](https://github.com/storytold/photocraft/compare/7a2dbc9b6fa7eb93bedea93113413dc6967fd024...06afefff534fb18ca7ea2725a9f476fe477dbd29). |
| VectorCraft | Main `063f550`: 30 commits/41 paths, 683 branches/28 tags; 8,125 main-only/three tag-only commits versus 0.24.1. [Exact range](https://github.com/storytold/vectorcraft/compare/7a519eea686c5f3d38ebb134781785f77c514cd4...063f55080244009e0e4bf28c24068479089481ac). |
| RAWmakase | Main `60783cb`: 40 commits/212 paths, 11 branches/43 tags. [0.7.1](https://github.com/pch/rawmakase/releases/tag/v0.7.1) publishes 41 assets; tag advances 53 commits/267 paths, with eleven later main commits. [Exact main range](https://github.com/pch/rawmakase/compare/5b7f1eef7990026457243337700e833c9cd4b47e...60783cb2b6a4fbe2d9f9205b1a17f023c619fd61). |
| [Omastrator](https://seanireton.com/omastrator) | Repo HTML/API still 404. Product still redirects 308 to Sidelab; landing text and old 0.3.6 notes unchanged. No current package link/source mapping; historical filename 0.3.6-1 not rechecked. Repeated failure recorded without another failure alert. |
| [Tenzen](https://tenzen.studio/vector/) | [Metadata](https://tenzen.studio/api/v1/vector-studio/releases/latest) remains 0.1.33/six targets. Product, journal pages 1–2, download/Linux and linked documentation/legal text unchanged; complete 792-entry notices and inputs unchanged. No public application source or desktop qualification established. |

Coverage: **132 complete metadata collections / 232 successful pages**, including
**103 release-asset lists**; all refs, exact main diffs, latest-tag ranges,
test/workflow/dependency/documentation/packaging/licence inventories and 18
changed/new branch ranges. Eleven saved patches supplied targeted source/test
reading: three tagged RAWmakase changes, eight later-main PhotoCraft/VectorCraft
changes. Current PhotoCraft export error routing and RAWmakase merge lifecycle
tests were also read. Most complete implementation bodies, branches,
discussions and transitive dependencies remain unreviewed. Historical complete
`reviewedHead` baselines retained. Public workflow-definition GETs used the known
direct-REST fallback; no new access failure. Evidence:
`Omuse-release-evidence/upstream-watch-2026-11-21`.

Upstream CI observations: PhotoCraft CI, Nix, packaging, documentation and the
named dependency run succeeded; SonarCloud failed. VectorCraft CI/SonarCloud/
Affinity corpus succeeded. RAWmakase 0.7.1 Release/CI/CodeQL/Packaging succeeded;
captured main had no runs. OmaPhoto's historical release run succeeded. No
upstream or Omuse tests were executed here; these results do not qualify Omuse.

### Ranked follow-through

1. **Adopt preview/persistence route holdouts within existing Q06 save work.**
   High data-integrity benefit; medium fixture effort; low integration risk;
   strong fit. PhotoCraft's first fix restored the committed document before
   commands/autosave, but a follow-up found menu and unsaved-close Save bypassed
   that dispatcher. Its later tests cover those separate routes. Omuse already
   snapshots `editor.document`/Create pages for save and recovery; Camera Raw
   preview replaces the disposable display, while Apply changes retained state.
   Restoration drafts are separate until Keep. No equivalent preview-save
   defect was demonstrated. Test Save, Save As, shortcut/menu Save, unsaved-close
   Save and recovery while Camera Raw/restoration/AI/vector drafts are visible;
   include active/inactive Create pages, Cancel and late completion. Each route
   must save committed state or an explicitly chosen commit, never silently a
   disposable draft. Reopen and compare retained samples/recipes and Undo.
   Do not add a global skip-autosave rule that could lose genuine later edits.
   [Initial fix/tests](https://github.com/storytold/photocraft/commit/720e5b20ad60034942e7003d541a5f3432cfb0fa) ·
   [Bypass fix/tests](https://github.com/storytold/photocraft/commit/c7544cd080fb092036eb0ee82ead753fee7a4e4b).
2. **Investigate reusable `.cube` look export, with an explicit eligibility
   contract.** High consistent-brand/creative-look benefit; medium–large effort;
   moderate colour/fidelity risk; good fit. Omuse embeds bounded 1D/shaper/3D
   encoded-sRGB tables with amount/gamut semantics, but no cube writer or grade-
   to-LUT command was identified. First export an existing embedded table with
   domains/order/encoding preserved, explicit handling of Amount, atomic no-
   overwrite publication, reimport equality and independent reader checks.
   Then investigate baking **only proven spatially invariant colour operations**
   onto an admitted grid; report approximation error on owned holdout colours.
   Reject masks, painted pixels, local selections, grain, spatial clarity/denoise,
   geometry and unsupported colour/alpha semantics rather than calling their
   whole appearance a reusable LUT. PhotoCraft instead samples a lattice under
   its visible canvas, masks and pixels included: this is inspiration for bounded
   sampling, not a general scene-to-colour equivalence. Source includes 64-bit
   positions, pre-allocation work/tile limits and error propagation; current main
   narrows fallback to the expected work refusal. Keep typed failure reasons;
   don't copy message-prefix classification or silently drop unsupported edits.
   Hald import remains yesterday's separate planned format extension.
   [Bake source/tests](https://github.com/storytold/photocraft/commit/81657abadfa8c310f8c341c6616133cc982d6128) ·
   [Work limits](https://github.com/storytold/photocraft/commit/1a38b92f17d4f2654d163a141f761ea7500be66a) ·
   [Current error routing](https://github.com/storytold/photocraft/blob/06afefff534fb18ca7ea2725a9f476fe477dbd29/crates/engine/src/cmd/file_cmds/export.rs).
3. **Adopt publication/close holdouts in existing P10 robust merges.** High
   stability benefit; medium fixture effort; moderate lifecycle risk; strong fit.
   RAWmakase's released dialog uses generation guards, a worker and progress/
   Cancel. Read source tests cover panic/failure, cancellation before publication,
   completed output arriving with cancellation, closed/switched catalog, failed
   catalog import, shutdown deadline and second-job drain. Omuse already has
   bounded translation merges, export publication gates and stale-source guards;
   this is not a missing basic HDR feature. Extend P10 with close/source/page-
   switch tests and exact published-copy reporting if cancellation arrives too
   late. Retain one review/Keep/Undo and aggregate frame/pyramid/mask admission.
   No need to import its catalog/stack system or silently delete a published file.
   HDR registration/deghost photo quality and persistent float/DNG/display remain
   separate qualification. [Dialog implementation/tests](https://github.com/pch/rawmakase/commit/1f3e36dc531b190c697504e9b106f237773acf5c).

### Deduplication, qualification and rights

- VectorCraft's document-switch range-anchor reset is a targeted selection
  fixture reference. Omuse Shift-click adds rather than selecting the same
  target-circle range, and current clicks update `LayerSelection.primary`.
  Test page/document switch, locked/hidden targets and shared IDs before calling
  it the same bug. Its text quick actions are an ergonomics reference: Omuse
  already has contextual text/artwork actions and command search. Don't add a
  second dispatcher or claim outlined-text recognition/Retype support.
  [Anchor source/tests](https://github.com/storytold/vectorcraft/commit/e38e92e0d18bf2ea02c2298902144f654a959285) ·
  [Text actions/tests](https://github.com/storytold/vectorcraft/commit/0b57d2233bbeef82886f1ecee1696eb7823738d6).
- Dirty-row text conversion refines Q02 measurement only. Its patch removes a
  temporary full-row oracle; no same bottleneck or speedup established in Omuse's
  renderer. Keep a reference path and compare empty/colour glyphs, alpha, sparse
  rows and large bounds before any analogous optimization.
  [Source](https://github.com/storytold/photocraft/commit/12eb024b79ed1c1e0c0019484bceb7bece21f534).
- RAWmakase's fit-look dump records aligned baseline/result/reference and LUT
  inputs; its private-photo checker is not accessible. Refine existing licensed
  photographic quality evidence with aligned views, local artifacts and crop/
  colour context; global mean error alone must not establish portrait/sky quality.
  Adopt neither fitted camera tables nor private photos. Later main contains
  withdrawn clipping/tone interpretations and rejected fits: those are research
  records, not new working renderers. Existing Omuse recipes must keep their
  versioned appearance if future algorithms change.
  [Dump source](https://github.com/pch/rawmakase/commit/c163aca57c987e77ab785eae5b21007d3ce8b16d).
- Released Windows SDR presentation fallback depends on a modified egui stack;
  it is not a GPUI patch. Notes say the reported flicker was not reproduced.
  Keep P11 SDR/HDR/device-transition qualification; no current Omuse HDR-surface
  defect or tested Windows fix established. [Source](https://github.com/pch/rawmakase/commit/f414c5b77580b7b2dc04e9b441ae128a8552d582).

Root licences remain PhotoCraft/VectorCraft **MIT OR Apache-2.0**, RAWmakase
**MIT**. Exact notices/transitive licences must be reviewed before reuse. No
assets, film packs, models, profiles, fitted tables or new dependencies adopted;
LUT export can start with existing Omuse structures. Native Rust/GPUI,
gpui-omarchy themes, shared canvas, editable `.omuse` and reversible Keep/Undo
remain. Existing clipboard/stroke/XML/save reliability and explicit local ORT
telemetry opt-out retain priority. Research only: no code implementation,
runtime/upstream tests, provider calls, installers, app replacement or publication.

## Daily review — 20 November 2026

**RAWmakase 0.7.0 is new; PhotoCraft 0.23.1, VectorCraft 0.24.1 and OmaPhoto
1.4.5 are unchanged.** Previous release notes and meaningful asset identities
are unchanged. Five RAWmakase references inspected yesterday (telemetry opt-out,
cache ownership, partial reads, float DNG and cancelled histogram publication)
are now ancestors of the published tag. They remain **unimplemented or
unqualified Omuse proposals**, not newly shipped Omuse work. No earlier proposal
was established as newly shipped in Omuse during this review.

| Source | Fresh independent evidence |
| --- | --- |
| [OmaPhoto](https://github.com/ZacharyZhang-NY/OmaPhoto) | Main `4c7d98b`, one branch/five tags and all five releases stable; current tree, workflows and open/recent issue/PR collections checked. |
| PhotoCraft | Main `7a2dbc9`: 464 commits/411 paths, 430 branches/27 tags; main has 2,108 commits outside 0.23.1 and four tag-only commits. [Exact range](https://github.com/storytold/photocraft/compare/1995d4bd9488313b5cb96e59d1805c05db778eb4...7a2dbc9b6fa7eb93bedea93113413dc6967fd024). |
| VectorCraft | Main `7a519ee`: 1,717 commits/711 paths, 682 branches/28 tags; main has 8,095 commits outside 0.24.1 and three tag-only commits. [Exact range](https://github.com/storytold/vectorcraft/compare/fc2a525ee1c842a4eabbd9c822615c2147f78cac...7a519eea686c5f3d38ebb134781785f77c514cd4). |
| RAWmakase | Main `5b7f1ee`: 60 commits/285 paths, 12 branches/42 tags. [0.7.0](https://github.com/pch/rawmakase/releases/tag/v0.7.0) publishes 41 assets; tag advances 156 commits/392 paths from 0.6.1, with 24 later main commits. [Exact main range](https://github.com/pch/rawmakase/compare/6ef32ab87ef109166b481ee7c810354e5f5d7191...5b7f1eef7990026457243337700e833c9cd4b47e). |
| [Omastrator](https://seanireton.com/omastrator) | Repository HTML/API still 404; product URL still redirects 308 to Sidelab. Landing text and old 0.3.6 notes unchanged, with no current package link or verified source/version mapping. Repeated failure recorded without repeating its alert. |
| [Tenzen](https://tenzen.studio/vector/) | [Latest metadata](https://tenzen.studio/api/v1/vector-studio/releases/latest) advertises **0.1.33**, previously 0.1.32, for six targets. Product/journal pages 1–2/Linux/download and linked documentation/legal text stable. All 792 component entries and inventory inputs unchanged. No attributable Vector workflow notes, public app source or desktop qualification established. |

Coverage: **131 complete metadata collections / 232 successful pages**, including
**102 release-asset lists**. All refs, exact main diffs, latest-tag ranges,
test/workflow/dependency/documentation/packaging/licence inventories and 33
changed/new branch ranges captured. Seventeen saved patches supplied targeted
implementation/test reading: five in published 0.7.0, twelve later main. Most
full implementation bodies, branches, discussions, dependency implementations
and generated material remain unreviewed; historical complete `reviewedHead`
baselines stay unchanged. Initial sandbox DNS failures were recovered using
host access. The connector rejected workflow-definition endpoints; separate
public REST reads completed them. Failed-attempt evidence is retained separately.

At capture PhotoCraft/VectorCraft CI was in progress and SonarCloud pending;
PhotoCraft Packaging lint and VectorCraft Affinity corpus succeeded. RAWmakase
main had only Triage runs (success/skipped). Its new tag Release/Packaging
succeeded, while CI/CodeQL were cancelled. OmaPhoto's historical release run
succeeded. These are upstream observations, not Omuse test results. Evidence:
`Omuse-release-evidence/upstream-watch-2026-11-20`.

### Ranked follow-through

1. **Investigate Hald PNG look import through the existing portable-look path.**
   High practical film-look benefit; medium effort; moderate colour/resource
   risk; strong shared-canvas fit. RAWmakase's released reader checks PNG header
   dimensions before decode, expands palette/grayscale/16-bit inputs and tests
   red-fastest node order, header refusal and equivalent cube output. Omuse
   already embeds editable `.cube` tables, amount/gamut choice and a stable
   interpretation; `look_lut::import` currently reads bounded UTF-8 cube text.
   Add an explicit Hald file choice using the same retained table and review,
   initially accepting only levels whose grid fits the existing 65³ limit.
   Refuse larger grids clearly until bounded resampling and reported fidelity
   have independent acceptance. Bound compressed bytes, decoder/scratch/table
   memory and work before allocation; test 8/16-bit, alpha policy, grayscale,
   palette, malformed dimensions, truncation, cancellation, source preservation,
   reopen and one Undo. A same-sized photo is not automatically a LUT. Defer
   folder sniffing/heuristics and bundled film packs: independently review each
   pack's redistribution licence and colour interpretation first. Do not copy
   upstream thresholds or silently resample. No camera-profile or Adobe parity
   claim follows from RGB-table import.
   [Reader and source tests](https://github.com/pch/rawmakase/commit/df307eaeed33b86319ed3eebcd57cb67516db593).
2. **Investigate robust bracket alignment/deghosting within approved P10.** High
   handheld/moving-subject benefit; large effort; high image-quality/resource
   risk; strong fit after current reliability work. Omuse already has bounded
   translation alignment and exposure merging (`multiframe.rs`), a 16 MP limit
   and linear-sRGB normalization; this is not a missing basic HDR button.
   RAWmakase 0.7.0 explicitly releases an **incomplete CLI-only tripod merge**;
   auto-alignment/deghosting are later main source. Targeted code/tests include
   robust multi-scale fitting with refusal, exposure-normalized disagreement,
   noise-only controls, clipped reference and one-source empty-region fallback.
   Build owned tripod/handheld/rotation/perspective/moving-foliage and clipped-
   highlight holdouts; measure registration/ghosting separately from tone mapping,
   reject weak fits, account total frame/pyramid/mask memory and cancellation,
   and retain exact source IDs/options as one reversible review. A persistent
   float master or DNG output remains separate P11 work. No upstream code/tests
   were executed and no photographic improvement is measured here.
   [Alignment implementation/tests](https://github.com/pch/rawmakase/commit/02cad2fe5935fba48e43bb9b13b5ce8223e72c34) ·
   [Deghosting implementation/tests](https://github.com/pch/rawmakase/commit/f88c858efddc3f0f6e4e7e90854cd94e8da90657).
3. **Adopt scratch-lifetime/oracle fixtures within existing Q02, before tuning.**
   High large-photo stability benefit; medium measurement effort; moderate
   correctness/Undo risk; strong fit. RAWmakase releases in-place colour-noise
   planes with a retained side-by-side numerical oracle and delays neighbour
   prefetch until first full-size render completion, including failure/cancel
   tests. Omuse already bounds/coalesces Camera Raw work, fences late results,
   retains intentional originals/Undo and has a different developed-RGB kernel;
   no equivalent neighbour-RAW prefetch was identified. Measure actual concurrent
   decoded/source/scratch/model/device ownership and allocator RSS separately.
   Reuse allocations only after a byte/sample oracle, odd-size/border/alpha and
   Cancel/source-switch tests. Don't add prefetch just to copy its scheduling,
   copy `malloc_trim` policy, or turn upstream macOS/Linux measurements into an
   Omuse speed or memory claim. Explicit local ORT telemetry opt-out remains the
   small, unimplemented privacy proposal from 19 November.
   [In-place oracle](https://github.com/pch/rawmakase/commit/8ce9f3329ebe4b0942d258b128fcf1c16293d836) ·
   [Prefetch lifecycle tests](https://github.com/pch/rawmakase/commit/27ef601e5d83c7ae5e28f858d5fe9dc7480ae30c).

### Deduplication and deferred work

- **RAW loading/interoperability:** released RAF/CR2 partial reads refine the
  existing early read-only preview plan. Add discontiguous-header/offset bounds,
  whole-file fallback cost and metadata/orientation equality fixtures; retain
  full source bytes for editing/saving. Later compression-34892 DNG decoder work
  is a corpus case for Omuse's existing LibRaw route, not evidence LibRaw fails.
  Omuse's XMP importer retains process/profile identity as inert claims and has
  no equivalent Adobe settings writer; do not copy a process-version constant.
  [Partial-reader tests](https://github.com/pch/rawmakase/commit/9a2f2eb7a2afcaff7d727337ea7117692555ca06) ·
  [DNG source](https://github.com/pch/rawmakase/commit/b29e7a8a889ef9eb07c2831fd9b14f727a9acd10) ·
  [XMP writer fix](https://github.com/pch/rawmakase/commit/ae953cb29541b1f6cc163a922d612ffba48d107e).
- **Photo editing holdouts:** PNG band cancellation/fallible scratch, transform
  picture ordering, copied clipping-base identity and active-layer transparent
  selection are useful test references. Omuse's ordinary layer duplication
  inserts beside each source and remaps batch IDs; no same upstream placement
  defect established. Omuse does not retain indexed-PNG palettes or expose the
  same Quick Selection mode. Refine existing background import, clipping,
  preview/Undo and selection-policy tests rather than adopting those contracts
  blindly. [PNG source/tests](https://github.com/storytold/photocraft/commit/f85acd7773449fa363fae85c6cee2e0884a5524f) ·
  [Clipping duplication](https://github.com/storytold/photocraft/commit/20f566779f7e879a7c8de5f7d3c4e82c56aa2381) ·
  [Transform paint ordering](https://github.com/storytold/photocraft/commit/84ee720e61051509bc536e15baafbb79ff506487) ·
  [Selection policy](https://github.com/storytold/photocraft/commit/6c795466063315f1c674128cf1fbe9751d970bc8).
- **Vector interaction/interchange:** stale sampler press ownership must last
  through release without swallowing the next fresh gesture. Add that to
  existing modal/pointer cancellation holdouts; Omuse's trace dialog has no
  equivalent canvas ignore-colour sampler. Shape Builder already refuses clipped
  paths through `world_path`; no same isolation leak established. SVG export uses
  canonical pixel dimensions with a matching viewBox; no equivalent 75% scale
  defect established. Future retained physical units need 96 px/in versus
  document-DPI fixtures and independent readback, not copied point math. PDF
  editable-versus-outline import is an investigation under existing interchange,
  not an existing Omuse import: current editable import explicitly accepts SVG,
  while PDF export already outlines text. A new PDF parser, font/resource limits,
  fidelity reports and licensing are substantial separate gates.
  [Sampler regression](https://github.com/storytold/vectorcraft/commit/42f69621a23998e2ebbb0ac76992feab52395bb3) ·
  [Clipping/isolation source](https://github.com/storytold/vectorcraft/commit/6adc5c651c03c813af2b560f9f28257018167b6f) ·
  [SVG units source/tests](https://github.com/storytold/vectorcraft/commit/8fcadbc3c15371db0ac2a4c94835735e90880839) ·
  [PDF choice UI/tests](https://github.com/storytold/vectorcraft/commit/c50ff0e5b25245136a70fbc21509fef15b08ea9e).
- **Defer offline proxy/catalog machinery.** RAWmakase releases editable 2560px
  DNG previews and catalog integration. Omuse already embeds source/recipes in
  `.omuse` projects; no removable-drive catalog dependency was identified. Don't
  add reduced proxies that silently replace originals or a new catalog just for
  parity. [Preview encoder/decode source](https://github.com/pch/rawmakase/commit/64307a0c3ba17c024dd800260f20536dfdc34342).

Root licences remain PhotoCraft/VectorCraft **MIT OR Apache-2.0**, RAWmakase
**MIT**. This establishes neither transitive/asset/model rights nor redistribution
permission for external film packs/fonts/Adobe profiles. Any reuse needs exact
notices and dependency review; the Hald route can investigate Omuse's existing
PNG dependencies rather than a new RAW engine. No code, assets, models, measured
results or dependencies adopted. Keep native Rust/GPUI, gpui-omarchy themes,
shared photo/vector canvas, editable `.omuse` and Keep/Undo. Research only:
no runtime/upstream tests, provider calls, package downloads, app installation
or publication. Existing clipboard/stroke/XML/save reliability retains priority.

## Daily review — 19 November 2026

Published identities, notes and meaningful asset metadata are stable: OmaPhoto
1.4.5, PhotoCraft 0.23.1, VectorCraft 0.24.1 and RAWmakase 0.6.1. Useful later-main
findings concern explicit local-inference privacy and cache/resource ownership.
Existing clipboard, cumulative stroke and pre-DOM XML reliability retain priority.

| Source | Fresh independent evidence |
| --- | --- |
| [OmaPhoto](https://github.com/ZacharyZhang-NY/OmaPhoto) | Main `4c7d98b`, one branch/five tags and all five releases stable. Public HTML/API/Git, current tree, workflows and all open/recent issue/PR collections checked. |
| PhotoCraft | Main `1995d4b`: 386 commits/716 paths; 423 branches/27 tags. Main has 1,644 commits outside 0.23.1; four tag-only commits remain. [Exact range](https://github.com/storytold/photocraft/compare/c337d6e4e831584e7f9ad11481c683a9b45ea134...1995d4bd9488313b5cb96e59d1805c05db778eb4). |
| VectorCraft | Main `fc2a525`: 1,485 commits/778 paths; 668 branches/28 tags. Main has 6,378 commits outside 0.24.1; three tag-only commits remain. [Exact range](https://github.com/storytold/vectorcraft/compare/ee60c51fd978838559f923fb92c6d018fc907c55...fc2a525ee1c842a4eabbd9c822615c2147f78cac). |
| RAWmakase | Main `6ef32ab`: 81 commits/183 paths; 16 branches/41 tags. Main is 120 commits beyond 0.6.1. Memory, float-DNG and RAW-reader changes are unreleased source. [Exact range](https://github.com/pch/rawmakase/compare/8abd2fcac907caf6c4d8271a852a5f38df8ce663...6ef32ab87ef109166b481ee7c810354e5f5d7191). |
| [Omastrator](https://seanireton.com/omastrator) | Repository HTML/API still 404. Product URL still returns 308 to Sidelab; landing text and old 0.3.6 notes unchanged. No current package link or source/version mapping. Repeated failure recorded without another failure alert. |
| [Tenzen](https://tenzen.studio/vector/) | [Latest metadata](https://tenzen.studio/api/v1/vector-studio/releases/latest) advertises **0.1.32**, previously 0.1.31, with six targets. Product, journal pages 1–2, download/Linux and linked documentation/legal text stable; complete 792-entry notices JSON unchanged. No attributable Vector workflow notes, public app source or desktop qualification established. |

Coverage: **130 complete metadata collections / 229 successful pages**, including
**101 release-asset lists** and RAWmakase tag-run metadata. All refs, exact main
diffs, latest-tag ranges, current source-category inventories and 79 changed/new
branch ranges captured. Eleven saved patches supplied targeted source/test hunks;
all are outside current published tags. Most full implementation bodies, branch
diffs, discussions and transitive code remain unreviewed. Historical complete
`reviewedHead` baselines retained. VectorCraft's first all-ref fetch timed out
after 180 seconds; an isolated retry recovered and its failure evidence is
separate. Completed checks were retained. PhotoCraft CI/SonarCloud were in
progress, with Nix and the named dependency run successful. VectorCraft CI was
in progress/SonarCloud pending, with its Affinity corpus successful. RAWmakase's
skip-CI main had no runs; unchanged 0.6.1 Release/Packaging succeeded while tag
CI/CodeQL were cancelled. No upstream or Omuse application tests ran. Evidence:
`Omuse-release-evidence/upstream-watch-2026-11-19`.

### Ranked follow-through

1. **Adopt an explicit no-telemetry policy for local inference.** High privacy/
   product-trust benefit; small implementation effort; low–moderate runtime/API
   integration risk; strong fit. RAWmakase now configures its ORT environment
   with telemetry disabled. Microsoft's first-party C API documents
   `DisableTelemetryEvents` and its fallible status return. Omuse's API-23 binding
   exposes that call, but `guided_mask::Runtime::load` creates the environment
   and CPU memory info without invoking it. No actual network traffic or image
   upload was observed; Linux build behavior and Windows telemetry defaults are
   not inferred from that omission. Explicitly disable telemetry before sessions,
   propagate failure without leaking the environment, and document the policy.
   Qualify call ordering, missing/error responses, shutdown and existing model
   cancellation using a fake runtime boundary plus the exact bundled runtime on
   supported platforms. Keep no-network verification separate from model quality;
   a static flag alone does not prove every optional dependency is offline.
   No provider, account or model change is required.
   [Upstream change](https://github.com/pch/rawmakase/commit/4b8d6d0453e2a60c98f183405b1389ea81a79817) ·
   [First-party API contract](https://onnxruntime.ai/docs/api/c/struct_ort_api.html#a74a22efe6571fe538e60f677654ae01f).
2. **Adopt ownership/lifetime holdouts within existing Q02 memory work.** High
   large-photo stability benefit; medium measurement/fixture effort; moderate
   lifetime/Undo risk; strong fit. RAWmakase removes dead-photo ownership from
   pane caches, retires unreachable stage/device entries and refuses histogram
   publication after cancellation under the result lock. Some device tests are
   explicitly hardware-ignored. Its allocation measurements are not Omuse results.
   Omuse already bounds Camera Raw active/queued work, checks source/page/dialog
   identity, clears camera caches, keys guided embeddings by source and clears
   idle inference cache; small layer thumbnails do not retain full rasters.
   Audit remaining source owners after A→B→close/Cancel, Fit→100%, hidden panels,
   CPU fallback and late completion. Measure owned decode/preview/model/device
   bytes separately from allocator RSS and intentionally retained Undo/recovery.
   Test that an obsolete completion neither publishes nor reacquires a closed
   source. Change only proven accidental ownership; do not blindly replace strong
   owners with weak pointers, evict active history or copy macOS allocator trimming
   into Linux. Existing cache-clearing behavior is implemented, not a new feature.
   [Ownership implementation/tests](https://github.com/pch/rawmakase/commit/c7f30f8f3cbe4e6f7085acfcc0aaccf800cde2cd) ·
   [Cancelled publication regression](https://github.com/pch/rawmakase/commit/c4556386e4523434e881fab870d42d0ba4837554).
3. **Investigate bounded partial reads inside the existing early-RAW-preview
   plan.** High loading/I/O benefit; medium–large implementation effort; high
   format/identity/fallback risk; good fit. RAWmakase now uses its partial preview/
   header reader on local disks as well as network volumes, with explicit whole-
   file fallback and byte/read counters. Omuse currently develops through LibRaw
   and retains the source; an early read-only preview remains planned. Start with
   owned local/network fixtures and measure bytes read, allocated/retained bytes
   and time to first visible photo separately. Bound encoded offsets/logical
   dimensions, preserve orientation and exact source identity, label embedded
   camera JPEG versus developed output, clear on cancel/source switch and keep
   editing unavailable until full decode. Retain full source bytes for the saved
   recipe; never substitute the thumbnail. Specify unsupported/no-preview fallback
   and account both preliminary and fallback work. Do not import a catalog or
   custom RAW engine, copy upstream timing or claim an unmeasured Linux speedup.
   [Partial-reader source/tests](https://github.com/pch/rawmakase/commit/76f0eef1cd643cdef063b6a107b59173cb4c6be3).

### Deduplication and integration limits

- PhotoCraft's cache keys now include filename and explicit/automatic decode
  classification. This refines existing cache identity/admission acceptance;
  Omuse's strict SVG path builds a fresh tree, and no equivalent shared smart-
  source cache was identified. Keep limits, font/colour/decode context and refusal
  policy in any future cache contract; a hit must never bypass admission.
  [Source/tests](https://github.com/storytold/photocraft/commit/ccc82156ce9d8dd9ac89a99618d8e0bac372f84e).
- Fallible outside-stroke scratch and dependency-aware toolbar measurement refine
  existing allocation/latency plans. Measure Omuse's composition/layout phases
  before optimizations; its native GPUI controls remain. No copied egui memoization
  keys, thresholds or claimed speed gain.
  [Allocation source](https://github.com/storytold/photocraft/commit/9cf0e44a53eda76ee1c62852eb758effba92db7d) ·
  [Toolbar invalidation tests](https://github.com/storytold/photocraft/commit/93dc0493bfc29c4cd1ddf3390dfb000a19ed6360).
- Omuse editor snapshots omit brush settings, so VectorCraft's history-setting
  fix is not an identified Omuse defect. Single-layout text export and late save-
  cancellation cases refine typography/Q06 tests. Keep typed save outcomes and
  preserved-copy diagnostics; do not classify errors by copied message strings.
  [History source/tests](https://github.com/storytold/vectorcraft/commit/6e44c63cc3470065e74e364d2845733adc775345) ·
  [Text export](https://github.com/storytold/vectorcraft/commit/1aef05110bc05f16fd3526eb0aab8550556145bc) ·
  [Late cancellation](https://github.com/storytold/vectorcraft/commit/4c15d161fb691b6e4f60f5556a2fc0051f50409b).
- Float-DNG predictor/black-white normalization cases belong in existing P02/P11
  qualification. Omuse's retained developed u16 RGB is not a float RAW/HDR master.
  Preserve ordinary u16 fixtures and recipe appearance; define a complete float
  pipeline before a decoder change or an HDR claim.
  [Float-source implementation/tests](https://github.com/pch/rawmakase/commit/b16047ecd21ac084e0a266f4e94ba735ba2c316c).

Root licences remain PhotoCraft/VectorCraft MIT OR Apache-2.0 and RAWmakase MIT;
Microsoft ORT source is separately licensed. Workflow, shared codec/runtime and
platform dependency changes were inventoried; transitive implementations remain
largely unreviewed. VectorCraft's craft-CMS cutover was reverted before the captured
head, so do not recommend it as completed. Fonts, profiles, models and photos
require item-specific redistribution review. Keep Rust/GPUI, gpui-omarchy, shared
canvas, .omuse and Review/Keep/Undo. No upstream code/tests, package/model payloads
or live providers ran; runtime, installed app, changelog and published Omuse notes
are unchanged. The 9 November locally tested batch remains unreleased/uninstalled.

## Daily review — 18 November 2026

[RAWmakase 0.6.1](https://github.com/pch/rawmakase/releases/tag/v0.6.1) is new,
with 41 assets. Its 0.6.0→0.6.1 range has 62 commits/241 paths; the exact diff
was saved, not fully read. Previously inspected headless-render and preview-cache
work is now released upstream. Lens framing, focus-distance selection and catalog
cleanup are published/source findings, not measured Omuse improvements. The
Windows flicker item is explicitly unconfirmed upstream. OmaPhoto 1.4.5,
PhotoCraft 0.23.1 and VectorCraft 0.24.1 notes/meaningful asset metadata are stable.
Existing clipboard, cumulative stroke and XML admission retain first priority.

| Source | Fresh independent evidence |
| --- | --- |
| [OmaPhoto](https://github.com/ZacharyZhang-NY/OmaPhoto) | Main `4c7d98b`, one branch/five tags and all five releases stable. Public HTML/API/Git, current tree, workflows and open/recent issue/PR collections checked. |
| PhotoCraft | Main `c337d6e`: 21 commits/1,549 paths; 419 branches/27 tags. Much of the path delta is craft UI migration/source relocation, not 1,549 new features. Main has 1,258 commits outside 0.23.1; four tag-only commits remain. [Exact range](https://github.com/storytold/photocraft/compare/957b10cccbb4bcd402394d250e52a9b9e1b63d74...c337d6e4e831584e7f9ad11481c683a9b45ea134). |
| VectorCraft | Main `ee60c51`: 493 commits/419 paths; 619 branches/28 tags. Main has 4,893 commits outside 0.24.1; three tag-only commits remain. [Exact range](https://github.com/storytold/vectorcraft/compare/9a01d266b0438f96608c9f75b51437f912587d22...ee60c51fd978838559f923fb92c6d018fc907c55). |
| RAWmakase | Main `8abd2fc`: 88 commits/290 paths; 17 branches/41 tags. Main is 39 commits beyond 0.6.1. Later crop/colour/collection changes are separate from the tag. [Exact range](https://github.com/pch/rawmakase/compare/16294283ad2b4ade65ffb118c5f41f9b26399191...8abd2fcac907caf6c4d8271a852a5f38df8ce663). |
| [Omastrator](https://seanireton.com/omastrator) | Repository HTML/API still 404. Product URL still returns 308 to Sidelab; landing text and old 0.3.6 notes unchanged. No current package link or source/version mapping; repeated failure recorded without another failure alert. |
| [Tenzen](https://tenzen.studio/vector/) | Advertised [0.1.31 metadata](https://tenzen.studio/api/v1/vector-studio/releases/latest) unchanged, six targets. Product, journal pages 1–2, download/Linux and linked documentation/legal text stable; complete 792-entry notices JSON unchanged. No attributable new Vector workflow, public app source or desktop qualification established. |

Coverage: **130 complete metadata collections / 227 successful pages**, including
**101 release-asset lists** and RAWmakase tag-run metadata. All refs, exact main/tag
diffs, current tests/workflows/dependencies/docs/packaging/rights inventories and
37 changed/new branch ranges captured. Eleven saved patches supplied targeted
source/config/test hunks: four released, seven later main. Most full change
bodies, discussions and transitive code remain unreviewed; complete historical
`reviewedHead` baselines retained. No collection failed or needed retry today.
Captured PhotoCraft CI/SonarCloud failed; VectorCraft CI was cancelled, with its
other eight head runs successful. RAWmakase main CI/CodeQL succeeded; the 0.6.1
Release/Packaging runs succeeded while tag CI/CodeQL were cancelled. These are
upstream metadata observations, not tests run here or diagnosed Omuse faults.
Evidence: `Omuse-release-evidence/upstream-watch-2026-11-18`.

### Ranked decisions

1. **Adopt a target-file-size export design.** High practical content benefit;
   medium implementation effort; moderate encode-cost, colour and stale-result
   risk; strong fit. VectorCraft searches by actual encoding, handles nonmonotonic
   size-versus-quality results, reports when no tried setting fits, writes no trial
   files and invalidates results on artwork/selection/slice changes. Omuse already
   previews an actual encoded JPEG, reports its bytes, exposes quality/matte/DPI
   and guards background preview generations. No target-byte search was found.
   Add an optional size target within the existing export form, JPEG first; use
   the final encoder and complete metadata/profile policy, and inspect the exact
   winning bytes. Bound trial count, aggregate CPU work, retained bytes and
   cancellation/drain. Key results by editor/page/revision, scope and all output
   settings; fail visibly if the bounded search cannot fit. Keep dimensions,
   transparency/matte and format changes explicit, preserve source/.omuse and
   avoid automatic preference changes. Test nonmonotonic sizes, impossible targets,
   stale selection/page/output settings, large metadata, Cancel and preview/final
   byte equality. Do not promise a global optimum or copy upstream search limits.
   [Search implementation/tests](https://github.com/storytold/vectorcraft/commit/6be2ef508b7f95ece38a9d56b72b0e6215eeac15) ·
   [Scope invalidation](https://github.com/storytold/vectorcraft/commit/84e9cf26b7b98e734fc074ec5191dbfd859b36d4).
2. **Adopt optional-runtime compatibility cases within existing Q07.** High
   installation benefit; small symbol-inspection effort plus medium minimum-host
   qualification effort; low design risk; strong Linux fit. The linked retouch
   source advanced three commits/seven files to declared/published 0.3.1. Its
   Linux runner now pins Ubuntu 24.04 and its package-check script inspects GLIBC
   requirements and invokes the packaged executable on that baseline. Source
   records a prior GLIBC 2.43 startup incompatibility and targets ≤2.39; no binary
   was downloaded or run here. Omuse already pins Ubuntu 24.04 builders and has
   package inventories/native smoke, so a runner migration is not missing. Refine
   clean-machine qualification to record required GLIBC/GLIBCXX and optional ORT/
   helper library requirements, loader paths and startup on the declared minimum
   host. A runner label or symbol ceiling alone is not complete compatibility
   proof. Model inference source/pins are unchanged by the exact linked comparison;
   the 17 November rights/quality/cancellation dossier remains dated and unresolved.
   [Exact linked change](https://github.com/pch/rawmakase-ai-retouch/compare/2d12d777dc508222d3b76b9b7a14e25757e380ea...fbdf32e84739a9abdc62fd3649ffa812191fc13d) ·
   [Package-check source](https://github.com/pch/rawmakase-ai-retouch/blob/fbdf32e84739a9abdc62fd3649ffa812191fc13d/scripts/check-linux-package.py).
3. **Investigate storage reachability before any cleanup; defer automatic GC.**
   Potentially high storage benefit; medium audit effort and high implementation/
   data-loss risk; conditional fit. RAWmakase deletes only repeatedly unreferenced
   rasters after a grace period, reads the clock again under its write lock,
   restarts the wait after backward/unreadable time, and records deletion plus
   pending compaction in one transaction. Omuse has atomic project/recovery
   publication and a content-addressed user asset library, not this SQL catalog.
   No equivalent leak was demonstrated. Extend existing Q06 ownership/recovery
   acceptance with a read-only reachability inventory first: open/history/review/
   collection/recovery/library references, competing writers and failed publication.
   Only a separately designed, reversible cleanup may follow. Include clock
   rollback, crash between deletion/maintenance and newly created references;
   never treat absent live-document references as permission to delete user assets,
   historical recovery or backups. Do not copy the upstream week or backup policy.
   [Atomic maintenance intent](https://github.com/pch/rawmakase/commit/a7ad21a29b6b17ca7274b58e6e2de413928951e0) ·
   [Lock/clock correction and tests](https://github.com/pch/rawmakase/commit/47573e498d77bcb48917d4cea8bc18286d5bf4d8).

### Existing capabilities and qualification retained

- Omuse XMP already uses Linux O_NOFOLLOW/O_NONBLOCK, opened-handle type/size
  checks, capped reads and before/after freshness. PhotoCraft's corresponding
  sidecar correction is a reference test, not a missing Omuse safeguard.
  [Sidecar source](https://github.com/storytold/photocraft/commit/43c2d1bd4540bbb21268461993a64023b8e5957d).
- PSD text-template copy/font-name budgets refine conditional interoperability
  fixtures. Omuse currently exports converted pixel layers, not the foreign
  editable-style writer affected upstream. Preserve visible format limits and
  test aggregate decoded/copy memory before broader editable PSD text support.
  [Style-copy source/tests](https://github.com/storytold/photocraft/commit/d71e9fd1bf34b137338a4b9db4e128c5115bb3ef).
- Keep failed-request diagnostics tied to their original provider/task; current
  Omuse prepared-provider ownership already exists. Numeric-reference invalid-
  input/no-mutation cases refine existing geometry acceptance; do not invent a
  corresponding Omuse parser bug or copy upstream's index clamping policy.
  [Failure context](https://github.com/pch/rawmakase/commit/a57a54827b13c742e006f90dffaaf50f4fbe5d1e) ·
  [Numeric reference tests](https://github.com/storytold/vectorcraft/commit/9ae9da71b801128ef9536fb515c17e8323efe0a5).
- Released lens-profile crop-edge/focus-distance cases refine planned P03 only.
  Omuse manual corrections/LibRaw development are not calibrated Adobe profile
  support. Use owned near/infinity/unknown-distance and wide-angle holdouts;
  verify masks/crops stay registered, pin recipe behavior and separately clear
  calibration/profile rights. No copied database or upstream accuracy claim.
  [Framing source/tests](https://github.com/pch/rawmakase/commit/33ce062a4549ef2cd6a09606123646cba992d1f4) ·
  [Focus-distance selection](https://github.com/pch/rawmakase/commit/de0ec5220abe2262c1a78a18d0341957d2080bb2).

Fresh root licences remain PhotoCraft/VectorCraft MIT OR Apache-2.0 and RAWmakase
MIT; linked extension source remains MIT. PhotoCraft's craft facade/egui fork,
shared codec pins and source relocation add dependency/maintenance scope; no UI
framework migration is recommended for Omuse. Transitive implementations, fonts,
models, profiles and photo-fixture redistribution require separate review. Keep
native Rust/GPUI, gpui-omarchy themes, shared canvas, editable .omuse and reversible
review. No upstream code/tests, packages, model weights or providers ran. Omuse
runtime, installed app, Unreleased changelog and immutable published notes remain
unchanged; the 9 November locally tested batch remains unreleased/uninstalled.

## Daily review — 17 November 2026

[RAWmakase 0.6.0](https://github.com/pch/rawmakase/releases/tag/v0.6.0) is newly
published with 41 assets and experimental AI Retouch. Six RAWmakase patches
inspected on 16 November are now tag ancestors: their status changes from merged
unreleased to released upstream, not implemented or qualified in Omuse. The tag
adds 174 commits/318 paths over 0.5.0; its exact diff was captured, not fully read.
OmaPhoto 1.4.5, PhotoCraft 0.23.1 and VectorCraft 0.24.1 remain stable, including
reviewed notes and meaningful asset metadata. Existing clipboard, cumulative
stroke and XML admission work retains first priority.

| Source | Fresh independent evidence |
| --- | --- |
| [OmaPhoto](https://github.com/ZacharyZhang-NY/OmaPhoto) | Main `4c7d98b`, one branch/five tags and all five releases unchanged. Public HTML/API/Git, workflows, current tree and open/recent issue/PR collections accessible and checked. |
| PhotoCraft | Main `957b10c`: 91 commits/101 paths; 420 branches/27 tags. Main has 1,237 commits outside 0.23.1, with four tag-only commits. [Exact range](https://github.com/storytold/photocraft/compare/e48e49d5e2eababe274bf59a177c56921a3491a3...957b10cccbb4bcd402394d250e52a9b9e1b63d74). |
| VectorCraft | Main `9a01d26`: 580 commits/665 paths; 611 branches/28 tags. Main has 4,400 commits outside 0.24.1, with three tag-only commits. [Exact range](https://github.com/storytold/vectorcraft/compare/cad4bb0c6e8f15bdc6f94fb1820507b5a7b6d1af...9a01d266b0438f96608c9f75b51437f912587d22). |
| RAWmakase | Main `1629428`: 22 commits/91 paths; nine branches/40 tags. Main is 13 commits after 0.6.0; headless-render and preview-cache changes are later source. [Exact range](https://github.com/pch/rawmakase/compare/ee82e60b6e1c1230d07c86131e31968013876aad...16294283ad2b4ade65ffb118c5f41f9b26399191). |
| [Omastrator](https://seanireton.com/omastrator) | Repository HTML/API still 404. Product URL still returns 308 to Sidelab; landing text and old 0.3.6 notes unchanged. No current package link or source/version mapping; repeated failure recorded without another failure alert. |
| [Tenzen](https://tenzen.studio/vector/) | [Latest metadata](https://tenzen.studio/api/v1/vector-studio/releases/latest) advertises **0.1.31**, previously 0.1.30, retaining six targets. Product, journal pages 1–2, download/Linux and linked documentation/legal text stable. Complete 792-entry notices JSON unchanged. No attributable Vector workflow notes, public app source or desktop qualification established. |

Coverage: **129 complete metadata collections / 228 successful pages**, including
**100 release-asset lists** and separate RAWmakase release-tag workflow coverage.
All refs, exact main/tag diffs, current source-category inventories and 40 changed/
new branch ranges captured. Ten saved patches supplied targeted source/test hunks;
one is released and nine are later main. Eight linked retouch source/manifest/test
files were read separately. Most complete bodies, branch diffs, discussions and
transitive implementations remain unreviewed; historical complete `reviewedHead`
baselines retained. PhotoCraft open-issues page 6 hit a connector internal error,
then resumed successfully through page 55; the failed attempt is separate evidence.
Captured PhotoCraft CI/SonarCloud and all seven VectorCraft head runs succeeded.
RAWmakase's skip-CI main had no runs; five 0.6.0 tag runs, including CI, Release
and Packaging checks, succeeded. These are upstream metadata, not tests run here.
Evidence: `Omuse-release-evidence/upstream-watch-2026-11-17`.

### Ranked follow-through

1. **Investigate optional local learned removal within P07/P08, with acquisition
   and release deferred pending qualification.** High offline/privacy benefit;
   large integration/qualification effort; high model-rights, quality and resource
   risk; good native fit. The linked MIT
   [retouch extension](https://github.com/pch/rawmakase-ai-retouch/tree/2d12d777dc508222d3b76b9b7a14e25757e380ea)
   contains real local inference code, pinned byte/hash checks, resumable locked
   downloads, mirrored padding and coverage-preserving mask reduction. It uses
   a 512-pixel LaMa model, so large regions lose detail. Ordinary tests use a tiny
   stand-in; the real-weight photo test is ignored unless explicitly enabled.
   Inspected inference creates a session, uses available CPU threads and checks
   cancellation after `run` returns; do not copy that into Omuse's cancellable
   worker. Omuse already has local TextureV2/controlled removal, AI masked
   replacement/review, and explicit verified model packs plus terminating ORT
   infrastructure for guided masks. No local learned removal route was found.
   First define an independently licensed model/runtime dossier and owned small,
   large, thin-wire, sharp-edge and low-texture comparisons against current
   removal. Bound peak runtime/session/scratch memory, threads, region size and
   cancellation/drain latency; retain original/mask, no-upload disclosure,
   deterministic placement, preview and one Keep/Undo. Reuse existing pack and
   review architecture, not the upstream extension framework or automatic
   first-use download. Model card labels Apache-2.0 and original/port source
   licences are Apache-2.0; a dedicated pinned model licence URL returns 404 and
   the Places terms page was unreachable. Redistribution/training-data terms
   remain unresolved; no weights, model example images or binaries were fetched.
   [Local implementation](https://github.com/pch/rawmakase-ai-retouch/blob/2d12d777dc508222d3b76b9b7a14e25757e380ea/src/local.rs) ·
   [Stand-in tests](https://github.com/pch/rawmakase-ai-retouch/blob/2d12d777dc508222d3b76b9b7a14e25757e380ea/tests/local.rs) ·
   [Pinned model card](https://huggingface.co/Carve/LaMa-ONNX/blob/c3c0c9e468934d62e79c329e35d82dd09ff8c444/README.md).
2. **Investigate visible-geometry booleans within V01 clipping work.** High
   illustration workflow benefit; medium–large effort; high geometry/style risk;
   strong shared-canvas fit. VectorCraft intersects each clipped member with the
   effective mask before Pathfinder, including empty masks and nested scopes.
   Omuse already retains editable clipping and bounded curve-preserving booleans;
   `vector_geometry::validate_input` explicitly refuses clipped objects until
   Release. This is a missing workflow, not demonstrated hidden-art corruption.
   Prototype only supported independent filled masks first, using existing
   intersection limits and explicit reviewed conversion. Preserve originals,
   style/selection/isolation, Cancel and one Undo; charge intermediate intersections
   as well as final anchors. Test wholly hidden/disjoint/empty-area masks,
   holes/fill rules, transformed curved masks and mixed clipped/plain selections.
   Preserve current refusal for nested/unsupported cases instead of silently
   removing masks or including hidden artwork.
   [Implementation/tests](https://github.com/storytold/vectorcraft/commit/8c53f8ce8863fcd9ecf4df12d3644c8596fde061) ·
   [Empty-region correction](https://github.com/storytold/vectorcraft/commit/ab141cfa109e704b7c3b7dbf96fa88a8bf0824f0).
3. **Adopt transformed-seam holdouts into existing V05/Q02 investigation.**
   Medium–high artwork benefit; small fixture effort before medium–large geometry
   work; high transparency/detail risk; strong fit. New VectorCraft seam patches
   clip underpainting to image bounds, outline strokes in image space under
   nonuniform transforms, account extra anchors and cancel during outlining.
   They explicitly allow a small reach into transparent/omitted areas: that is a
   tradeoff to measure, not a policy to inherit. Omuse has no seam-underpainting
   stage; its existing overlap/seam proposal remains one task. Compare unchanged,
   overlap and underpainted output in independent renderers at several zooms,
   including rounded proxy dimensions, mirror/shear/degenerate transforms,
   image borders, transparent holes and hairlines. Require bounded intermediates,
   cancellation throughout, exact old recipes and retained method disclosure.
   No copied width, fixed cancellation interval or claimed Omuse quality gain.
   [Clipped seam source](https://github.com/storytold/vectorcraft/commit/cf2de372c9e847991c7fe88e00f87085c4ce9a65) ·
   [Stretched-image tests](https://github.com/storytold/vectorcraft/commit/1ead2bf80979458bf76b4d057efeefb7f1ef6ba7) ·
   [Admission/cancellation refinement](https://github.com/storytold/vectorcraft/commit/c207c08edb07d54a75de6b7867c7e73c41650390).

### Deduplication and integration limits

- PhotoCraft keeps a pending fill workspace open on failure and ignores other
  jobs/documents. Omuse's advanced removal already retains its draft with job,
  instance/revision/dialog guards and cancellable background preparation. Add
  duplicate Apply/OK, late completion, failure/retry and Cancel cases to existing
  acceptance; no second workspace feature is needed.
  [Lifecycle/tests](https://github.com/storytold/photocraft/commit/6a82de14116499cca0df985a430bfdb5448085f6).
- Omuse already refuses incomplete embedded SVG art. Retain that default and
  existing pre-DOM/style-work admission, rather than adopt permissive omission
  behavior or let cached renders bypass policy.
  [Strict-cache source/tests](https://github.com/storytold/photocraft/commit/19aec5eb44131de44361189d64910e7b3e19e57c).
- Headless export/batch and bounded content-compared layer thumbnails already
  exist. RAWmakase's library-render dependency boundaries and conditional
  embedded-versus-developed cache generations refine future CLI/early-RAW-preview
  acceptance, not a new catalog or a measured Omuse speedup.
  [Headless source/tests](https://github.com/pch/rawmakase/commit/3149cd46d8a40724c8916e7506e2eec52fdd34e1) ·
  [Preview cache](https://github.com/pch/rawmakase/commit/d67ca92507ff4ca7f15a3ffa5af77010495d8616).

Root licences remain PhotoCraft/VectorCraft MIT OR Apache-2.0, RAWmakase and its
linked extension MIT. Shared codec/PSD pins, JPEG notices, platform packaging
and workflow changes were inventoried; transitive source remains largely
unreviewed. The linked extension's additional prebuilt ONNX runtime/build-time
download, model storage and CPU/session costs require review before reuse.
Fonts, profiles, fixtures and model rights are separate. Hosted fal.ai/Replicate
API-key integrations do not grant subscription entitlement or new Omuse routing.
No upstream code/tests, installers, models or providers ran; no app, dependency,
Unreleased changelog, installed release or published Omuse notes changed. Keep
Rust/GPUI, gpui-omarchy, shared canvas, .omuse and Review/Keep/Undo; the locally
tested 9 November batch remains separately unreleased and uninstalled.

## Daily review — 16 November 2026

Published identities, notes and meaningful asset metadata remain stable:
OmaPhoto 1.4.5, PhotoCraft 0.23.1, VectorCraft 0.24.1 and RAWmakase 0.5.0.
Later source adds removal-finishing and vector-history references plus a useful
personalized shortcut sheet. Existing bounded clipboard receive/decode and
cumulative stroke admission remain ahead of these additions.

| Source | Fresh source and website evidence |
| --- | --- |
| [OmaPhoto](https://github.com/ZacharyZhang-NY/OmaPhoto) | Main `4c7d98b`, one branch/five tags and all five releases stable. Public HTML/API/Git accessible; workflows and all open/recent issue/PR collections checked. Corrected the dashboard's stale 29 October access-failure description; the earlier recovery was already recorded in the comparison/watch. |
| PhotoCraft | Main `e48e49d`: 398 commits/293 paths since yesterday; 412 branches/27 tags. Main has 1,146 commits outside 0.23.1, with four tag-only commits. [Exact range](https://github.com/storytold/photocraft/compare/fd105cccc4ea723b38c010d40cd09980c7b59ab0...e48e49d5e2eababe274bf59a177c56921a3491a3). |
| VectorCraft | Main `cad4bb0`: 1,005 commits/683 paths; 603 branches/28 tags. Main has 3,820 commits outside 0.24.1, with three tag-only commits. [Exact range](https://github.com/storytold/vectorcraft/compare/895e9493d2dada35bca88044e06b6f63883b2405...cad4bb0c6e8f15bdc6f94fb1820507b5a7b6d1af). |
| RAWmakase | Main `ee82e60`: 75 commits/190 paths; eight branches/39 tags. Main is 165 commits beyond 0.5.0. Experimental generated removal patches are later source, not a new released or provider-qualified capability. [Exact range](https://github.com/pch/rawmakase/compare/39dd71df1087532a7e4d087621aded67191f01d7...ee82e60b6e1c1230d07c86131e31968013876aad). |
| [Omastrator](https://seanireton.com/omastrator) | Repository HTML/API still 404. Product URL still returns 308 to Sidelab; landing text and old 0.3.6 notes stable. No current package link or public source/version mapping. Repeated failure recorded without another failure alert. |
| [Tenzen](https://tenzen.studio/vector/) | [Latest metadata](https://tenzen.studio/api/v1/vector-studio/releases/latest) advertises **0.1.30**, previously 0.1.29, with six targets. Product, journal pages 1–2, download/Linux and linked documentation/legal visible text stable. Complete 792-entry notices JSON unchanged. No attributable Vector workflow notes, public app source or desktop qualification established. |

Coverage: **127 complete metadata collections / 227 pages**, including **99
release-asset lists**. All branch/tag refs, exact main diffs, latest-tag ranges,
current tests/workflows/dependencies/docs/packaging/rights inventories and 56
changed/new branch ranges captured. Fourteen saved patches supplied targeted
source/test hunks; all are outside published tags. Most full change bodies,
branch diffs, discussions and transitive implementations remain unreviewed.
Historical complete `reviewedHead` baselines were retained. Captured PhotoCraft
CI/SonarCloud were in progress; VectorCraft CI/Affinity corpus succeeded with
SonarCloud in progress. RAWmakase CI failed, while CodeQL, triage and two named
dependency runs succeeded; the failure was not attributed or reproduced here.
No upstream or Omuse application tests ran. Evidence:
`Omuse-release-evidence/upstream-watch-2026-11-16`.

### Ranked follow-through

1. **Investigate optional removal tone/detail/grain finishing within existing
   photo holdouts.** High photo-quality benefit; large implementation effort;
   high colour, invented-detail and memory risk; strong editing fit. RAWmakase
   renders a bounded region with a captured invertible rendition, validates and
   stores the returned patch, and adds local residual detail/grain after boundary
   matching. Its current tests cover dark-region exposure inversion, mixed
   smooth/copied texture and grain at the rendered scale. The representation is
   intentionally lossy and refuses HDR. Omuse already offers local controlled
   texture removal and AI removal, protected masks, request context, source
   guards, Before/After, editable results and one Keep/Undo. AI replacement
   currently aligns a full-canvas result and applies the protected mask; there
   is no dedicated generated-patch tone/grain finishing stage. First compare
   unchanged raw answers with a bounded opt-in finishing prototype on owned dark,
   bright, patterned, soft-edge and mixed-grain fixtures. Keep unselected pixels
   and locked art exact, preserve mean colour/alpha, deterministic reopen and the
   original answer, and report weak donor context. Measure quality, cancellation
   and peak scratch before defaults. A cropped request is a separate investigation:
   show its exact upload region, capture placement/colour state, and qualify the
   specific route's framing before enabling it. No automatic provider calls,
   linear-camera transform transplant or claim of recovered clipped HDR detail.
   [Patch validation/rendition tests](https://github.com/pch/rawmakase/commit/18826f8a1866663c013926b4ee07c8103ed4788b) ·
   [Regional exposure and texture](https://github.com/pch/rawmakase/commit/fcae40fd21eb78109f3b8181f7c2b3ca10e35284) ·
   [Local grain refinement/tests](https://github.com/pch/rawmakase/commit/1279006db755147d54cf766234fd2723178eaea3).
2. **Investigate vector edit deltas inside the existing aggregate-history plan.**
   High large-art responsiveness/memory benefit; large structural effort;
   high Undo/serialization risk; strong native fit. VectorCraft shares anchor
   chunks and accounts only changed allocations, with long-path Undo/Redo tests.
   Omuse already bounds scene history by count/retained bytes, moves redo branches
   and coalesces gestures. Its paths use `Vec<Anchor>` and scene snapshots still
   retain whole artwork versions. Raster tile history already exists and should
   not be re-proposed as missing. Measure retained/peak bytes for single-anchor,
   handle, insertion and mixed-scene Undo/Redo at current limits first; compare
   targeted deltas with shared chunks, including metadata and shared-owner
   accounting. Preserve serialized .omuse lists, old-file equality, one gesture/
   Undo, selection/isolation, cancelled drags and saved-state identity. No copied
   chunk size, limit increase or unmeasured speed claim.
   [Representation, accounting and tests](https://github.com/storytold/vectorcraft/commit/a5493a1cd07f52c9361a9103eae6683af2ce5f3f).
3. **Adopt a personalized shortcut-reference export design after reliability
   work.** Medium discoverability/onboarding benefit; small text-export effort,
   medium printable-output effort; low integration risk; strong keyboard fit.
   VectorCraft exports resolved bindings into categorized printable pages.
   Omuse already has command search/execute, recording/reassignment, atomic
   settings and a generated default manual. What is missing is an in-app export
   of the current custom/unbound map. Start with text/CSV from the same resolved
   catalog as search; distinguish saved bindings from unapplied drafts. Later
   add a theme-independent printable sheet using existing output paths, with
   bounded pagination, Unicode/long labels, aliases, literal punctuation, quoted
   CSV fields and A4/Letter checks. Fixed gestures and reserved desktop keys
   need clear labels. Do not import the upstream UI/PDF stack or bundle its font.
   [Exporter, layout and tests](https://github.com/storytold/vectorcraft/commit/6bc3249fdfd9f1a890d71167ec850526547ca128).

### Existing plans refined; no duplicated capabilities

- **Trace quality:** shared-edge underpainting is an alternative to the existing
  overlap investigation. Upstream adds strokes only beneath shared opaque fill
  edges; transparent/omitted boundaries get none. Omuse has bounded independent
  compound paths, holes and alpha-aware trace resampling, without this separate
  seam stage. First reproduce a seam with independent renderers, then compare
  underpainting, overlap and unchanged geometry at several scales; admit extra
  paths/scratch, preserve transparent holes and old recipes. Do not copy a fixed
  pixel width or add a global outline. The selected follow-up repairs a compile
  mismatch with chunked anchors; that is a concrete integration warning, not a
  quality measurement.
  [Seam source/tests](https://github.com/storytold/vectorcraft/commit/63dab14ee72d65bfb0d992fc2f52fd3a8801a054) ·
  [Integration correction](https://github.com/storytold/vectorcraft/commit/0f08d53b060f922cc8337950e85eee410aa22076).
- **Clipboard/XML/ICC:** pre-copy native allocation admission and file-list menu
  availability refine yesterday's clipboard task; Windows/macOS code is not a
  Linux fix. PhotoCraft's decoded-text retry accounting is conditional reference:
  Omuse currently requires UTF-8, caps SVGZ and refuses incomplete embedded art.
  Preserve those policies while completing existing pre-DOM/style-cost work.
  Same-colour conversion still needs destination-profile byte/metadata checks
  within Q04, not another colour engine.
  [Pre-copy bounds/tests](https://github.com/storytold/vectorcraft/commit/04b312312087ed79213ef8f40abcc44eee97af29) ·
  [Decoded-text budgets](https://github.com/storytold/photocraft/commit/4ff1927338e6191d8d66d23c02adb4fc185c146e) ·
  [Destination ICC regression](https://github.com/storytold/photocraft/commit/680b34f424beacfd43da35580a25c4af5be32679).
- **Draft ownership:** hidden refused Pen drafts must not intercept another
  tool's Undo. RAWmakase pending-mask stroke Undo, restoring the area after stop,
  and refusing send when displayed settings cannot commit refine Omuse's existing
  draft/history acceptance. Do not add a second retouch window/history system.
  Its extension credential races do not imply an Omuse credential defect or
  require replacing the external CLIs that own subscription login/token storage.
  [Pen tests](https://github.com/storytold/photocraft/commit/a864229579b661eacf54330a5523bbe28654e720) ·
  [Request settings/restore](https://github.com/pch/rawmakase/commit/9b25608256d0c0ff10284fcf83682d2d29bba110) ·
  [Pending stroke Undo](https://github.com/pch/rawmakase/commit/b87a46d4fd04c7e83341fa76e8cb309f123bbacb) ·
  [Credential lifecycle tests](https://github.com/pch/rawmakase/commit/1ab755664e148d88a3cb6f85ddf2583caeabf4ec).

Fresh root licences remain PhotoCraft/VectorCraft MIT OR Apache-2.0 and RAWmakase
MIT. Shared craft codec/PSD pins, native keyring dependencies and workflow updates
were inventoried; transitive source remains largely unreviewed. A new extension
protocol, decoder stack or provider integration is not recommended by this watch.
Profiles, models, icons/fonts and reference photos require item-specific rights
and attribution before reuse. No subscription entitlement or provider capability
follows from upstream source. Keep Rust/GPUI, gpui-omarchy, the shared canvas,
editable .omuse and Review/Keep/Undo. Runtime/changelog/published notes and the
installed/public release are unchanged; the 9 November locally tested batch
remains separately unreleased and uninstalled.

## Daily review — 15 November 2026

Public release identities, notes and meaningful asset metadata remain stable:
OmaPhoto 1.4.5, PhotoCraft 0.23.1, VectorCraft 0.24.1 and RAWmakase 0.5.0.
Later main adds useful clipboard and import-admission references. Bounded
external clipboard receive/decode remains the first reliability priority.

| Source | Fresh evidence |
| --- | --- |
| [OmaPhoto](https://github.com/ZacharyZhang-NY/OmaPhoto) | Main `4c7d98b`, one branch/five tags and all five releases are stable. Current tree, workflows, open/recent issues and PRs checked independently. |
| PhotoCraft | Main `fd105cc`: 90 commits/406 paths since yesterday; 391 branches/27 tags. Main is 748 commits beyond 0.23.1, with four tag-only commits. [Exact range](https://github.com/storytold/photocraft/compare/f143ce58498f201a8dfc9c07f5e24147c6a22bee...fd105cccc4ea723b38c010d40cd09980c7b59ab0). |
| VectorCraft | Main `895e949`: 1,205 commits/660 paths; 584 branches/28 tags. Main is 2,815 commits beyond 0.24.1, with three tag-only commits. [Exact range](https://github.com/storytold/vectorcraft/compare/71cef8ac8db46fd95ab35a2dea981f6c221b6405...895e9493d2dada35bca88044e06b6f63883b2405). |
| RAWmakase | Main `39dd71d`: 28 commits/87 paths; 15 branches/39 tags. Main is 90 commits beyond 0.5.0. [Exact range](https://github.com/pch/rawmakase/compare/68862fe8612d27bdcfc2de8dfde67238a2336f75...39dd71df1087532a7e4d087621aded67191f01d7). |
| [Omastrator](https://seanireton.com/omastrator) | Public repository HTML/API still 404. Product URL still returns 308 to Sidelab; landing text and old 0.3.6 notes unchanged. No current package link or source/version mapping. Repeated failure recorded without another failure alert. |
| [Tenzen](https://tenzen.studio/vector/) | [Latest metadata](https://tenzen.studio/api/v1/vector-studio/releases/latest) advertises **0.1.29**, previously 0.1.28, with six targets. Product, journal pages 1–2, Linux/download and linked documentation/legal text stable. Complete 792-entry notices JSON is byte-identical. No attributable Vector workflow notes, accessible app source or desktop qualification established. |

Coverage: **127 complete metadata collections / 224 pages**, including **99
release-asset lists**. All branch/tag refs, exact main diffs, latest-tag ranges,
current tests/workflows/dependencies/docs/packaging/rights inventories and 58
changed/new branch ranges captured. Fourteen saved patches supplied targeted
implementation/test hunks; all are outside current published tags. Most full
change bodies, branch diffs, discussions and transitive implementations remain
unreviewed. Historical complete `reviewedHead` baselines were preserved.
Captured PhotoCraft CI was cancelled, Documentation succeeded and SonarCloud
was in progress. VectorCraft's Affinity corpus succeeded; CI/SonarCloud were
in progress. RAWmakase's head triage was skipped. These are upstream metadata,
not tests run here. Evidence: `Omuse-release-evidence/upstream-watch-2026-11-15`.

### Ranked follow-through

1. **Adopt local file-manager Paste into the existing bounded clipboard plan.**
   High everyday benefit; medium effort; moderate platform/ownership risk;
   strong shared-canvas fit. VectorCraft main handles Wayland URI and GNOME
   copied-file lists with malformed/remote/percent-encoded cases. Omuse already
   supports guarded native file drops, background photo imports and SVG import
   choices. Its clipboard read selects text/images, and the editor Paste path
   handles rich layers/images; file-list Paste integration is missing. After
   bounded receive/decode, support explicit Paste of copied local images/SVGs
   through those existing imports. Preserve rich-token priority, document/page/
   selection guards, reversible insertion and SVG review. Bound list bytes,
   paths, decoded files and retained admission; qualify Unicode, CRLF, comments,
   duplicate paths, malformed escapes, remote hosts, directories and mixed lists.
   GNOME `cut` must never delete or move source files. Keep no background polling
   or shell helpers. Add stalled sender/receiver and queued-buffer reclamation
   cases to existing absolute-deadline work; inactivity limits alone do not bound
   trickling owners. Do not transplant upstream limits or replace GPUI's backend.
   [File-list implementation/tests](https://github.com/storytold/vectorcraft/commit/9735e51473ad5d2bc7fc1ed4aee4e9ff5bddbc4a) ·
   [Pipe lifetime/tests](https://github.com/storytold/vectorcraft/commit/82842e4fe00e4b5ce6de9021ed63def1597af1c3).
2. **Investigate style-copy and CSS-work admission within existing XML preflight.**
   High hostile-input stability benefit; medium effort; moderate compatibility
   risk; strong fit. VectorCraft measures expanded SVG cost before style cascade,
   including copied style-value bytes, using a nonrecursive walk. Omuse already
   caps source/SVGZ bytes, nodes, expanded references, reference depth and render
   scratch, rejects cycles/external resources and preflights before usvg. Expanded
   node counting is not missing. First inspect pinned usvg costs with owned deep,
   wide and style-heavy use-reference fixtures; measure copied attributes and
   selector work as well as nodes. Extend the existing **pre-DOM XML depth** task
   with these cases and a visible bounded refusal; current post-DOM depth cannot
   alone protect tokenizer recursion. No Omuse crash or exploit was reproduced.
   [Expanded-cost source](https://github.com/storytold/vectorcraft/commit/8ea413f054d3b37d004bf8156fd13271ffa1844e).
3. **Adopt decoder/colour qualification cases within Q04/Q06.** High artwork and
   stability benefit; small fixture effort before any decoder changes; moderate
   compatibility risk; strong fit. VectorCraft adds TIFF strip/tile-table and
   JPEG-in-strip admission before decode. Omuse already has file/pixel/decoder
   allocation bounds: establish pinned-decoder metadata allocation behavior with
   independent classic/BigTIFF fixtures before changing policy. Add malformed
   ICC and transparent-edge roundtrips to existing interop tests. Retain explicit
   profile refusal/reporting: upstream PDF's discard-malformed-profile policy
   is not an Omuse recommendation. Omuse tracing already uses alpha-weighted
   resampling; check other preview/export paths rather than reimplementing it.
   [TIFF source/tests](https://github.com/storytold/vectorcraft/commit/025711215832ffbdc079c523da8fef4dacc34ae9) ·
   [Profile handling](https://github.com/storytold/vectorcraft/commit/af47bc5c3bb640aa434963bbb1a381f4dc27d551) ·
   [Alpha-aware resampling](https://github.com/storytold/vectorcraft/commit/786dcc55810259e036ad8489b83fa11e6ec5cd35).

### Deduplication, integration and rights

Current editor/page/revision guards already cover cross-document trace results;
new upstream identity tests are regression references. Bounded trace delta lists
refine existing working-memory measurements, not a measured Omuse speed gain.
[Identity](https://github.com/storytold/vectorcraft/commit/01359bc7536ddc49dba7616d0c96ad7bea9da674) ·
[Trace storage](https://github.com/storytold/vectorcraft/commit/4aa2147fba2efe915d45a3c23bfda854dd095f67).
PhotoCraft gesture ownership and hardlink replacement tests refine native wheel
and save acceptance; they do not establish current Omuse defects or justify
relaxing source/package alias protections.
[Wheel ownership](https://github.com/storytold/photocraft/commit/2d7580d5b8f62ec56405c0424dcf6349b12081aa) ·
[Atomic replacement](https://github.com/storytold/photocraft/commit/fd105cccc4ea723b38c010d40cd09980c7b59ab0).

RAWmakase's source-report cancellation/typed-name guards and HDR primary/overlay
fixtures refine existing job lifecycle and planned P11 work; retained 16-bit SDR
and destination RGB ICC remain distinct from full HDR composition/display.
[Cancellation](https://github.com/pch/rawmakase/commit/11accff40024ca167d2305f2d5a4a0be6883abc5) ·
[HDR overlay](https://github.com/pch/rawmakase/commit/99695f9e730a81bdc3de18088c3517685aae18f8) ·
[HDR primaries](https://github.com/pch/rawmakase/commit/d99118ed0f72261878cec40ecce7bf4f99dd8472).

PhotoCraft now delegates codecs/CMS/XML/SVG into shared craft libraries; a
VectorCraft codec cutover was reverted before the captured head. Final manifests
and exact changes were captured; dependency cutover is not recommended without
transitive source, policy and compatibility review. Root licences remain
PhotoCraft/VectorCraft MIT OR Apache-2.0, RAWmakase MIT. Fonts, icons, profiles,
models and photo fixtures require separate rights/attribution checks. Prefer
independent acceptance fixtures; inspiration grants no asset redistribution.
Keep native Rust/GPUI, gpui-omarchy, shared canvas, editable .omuse and Review/
Keep/Undo. No runtime, dependency, application test, provider, installed app,
changelog or published release changed. The locally tested 9 November batch
remains separately unreleased and uninstalled.

## Daily review — 14 November 2026

Public release identities, notes and reviewed asset IDs/sizes/digests are stable: OmaPhoto
1.4.5, PhotoCraft 0.23.1, VectorCraft 0.24.1 and RAWmakase 0.5.0. Useful changes
are in later main source, not new releases. Yesterday's bounded external
clipboard receive/decode work remains the first reliability priority; the
following refines existing stroke, trace and save qualification plans.

| Source | Fresh evidence |
| --- | --- |
| [OmaPhoto](https://github.com/ZacharyZhang-NY/OmaPhoto) | Main `4c7d98b`, one branch/five tags and all five releases remain stable. Open/recent issues and PRs, workflow metadata and current tree were independently checked. |
| PhotoCraft | Main `f143ce5`: 474 commits/324 paths since yesterday; 376 branches/27 tags. Main is 658 commits beyond 0.23.1; four tag-only commits remain. [Exact range](https://github.com/storytold/photocraft/compare/78f00f4af2590ed06c9eebb8426d3de79b4cc266...f143ce58498f201a8dfc9c07f5e24147c6a22bee). |
| VectorCraft | Main `71cef8a`: 747 commits/812 paths; 567 branches/28 tags. Main is 1,610 commits beyond 0.24.1; three tag-only commits remain. [Exact range](https://github.com/storytold/vectorcraft/compare/487ffbba4b9250f92b0d506f630f538f216fe776...71cef8ac8db46fd95ab35a2dea981f6c221b6405). |
| RAWmakase | Main `68862fe`: 30 commits/39 paths; eight branches/39 tags. Main is 62 commits beyond 0.5.0. [Exact range](https://github.com/pch/rawmakase/compare/cc017caa079dc96f4fbe7ca2497fe3fe3ce6d7ae...68862fe8612d27bdcfc2de8dfde67238a2336f75). |
| [Omastrator](https://seanireton.com/omastrator) | Public source HTML/API still 404; the product URL still returns 308 to Sidelab. Landing text and old 0.3.6 notes are unchanged. No current package link or source/version mapping. Repeated failure is recorded without a new failure alert. |
| [Tenzen](https://tenzen.studio/vector/) | Advertised [0.1.28 release JSON](https://tenzen.studio/api/v1/vector-studio/releases/latest) is byte-identical. Product, journal pages 1–2, Linux/download and linked documentation/legal text remain stable. All 792 notice entries match; two HEIF/JXL build-script input fingerprints changed. Hashes do not establish accessible application source, codec behavior or desktop qualification. |

Coverage: **127 complete metadata collections / 216 pages**, including **99
release-asset lists**. All branch/tag refs, exact main diffs, latest-tag ranges,
current tests/workflows/dependencies/docs/packaging/rights inventories and 21
changed/new branch ranges were captured. Fourteen saved patches supplied
targeted implementation/test hunks; all are outside the current release tags.
Most full change bodies, branch diffs, discussions and transitive source remain
unreviewed. Historical complete `reviewedHead` baselines were preserved.
PhotoCraft CI was in progress and SonarCloud cancelled; VectorCraft CI/SonarCloud
were in progress/pending, with an Affinity corpus success. RAWmakase's captured
skip-CI head returned no runs. These are upstream metadata observations, not
tests executed here. Evidence: `Omuse-release-evidence/upstream-watch-2026-11-14`.

### Ranked follow-through

1. **Investigate footprint-based work admission within the existing cumulative
   stroke plan.** High responsiveness benefit; medium implementation effort;
   high gesture/Undo risk; strong fit. PhotoCraft main charges rasterized dab
   rectangles over a gesture, skips dabs that cannot reach the paintable area,
   and tests boundary-straddling coverage and shared dual-brush accounting.
   Omuse already clips raster loops, limits per-batch dabs and ordinary stroke
   segments, and has retouch memory admission. Its live dynamics state has no
   cumulative footprint ledger. Measure small-versus-large tips, finest spacing,
   repeated segments, off-canvas travel and transformed layers first. Charge
   actual visited/allocated footprints without resetting at each input event;
   preserve random progression and visible edge coverage. Specify a clear
   stopped/refused gesture state, cancellation and one Undo. Do not copy the
   upstream threshold or its machine-specific timing as an Omuse budget.
   [Implementation and tests](https://github.com/storytold/photocraft/commit/d98b9ea17be9b1b96aa3e052fb33e981b36928b9).
2. **Investigate an optional overlapping trace within V05/Q02 quality work.**
   High logo/content benefit; large geometry/qualification effort; high alpha,
   topology and memory risk; good shared-canvas fit. VectorCraft main fills
   underlying shapes whole and stacks enclosed art above them, preserving holes
   for transparent/omitted colours. Tests cover nested rings, work/memory refusal,
   cancellation and repeated runs under different thread orders. Omuse already
   traces bounded RGBA8 into deterministic compound paths with holes, smoothing,
   point/work caps, background-removal scope and reversible review. It has no
   separate overlap method. First render current independent-region output
   against a bounded overlap prototype on owned flat logos, nested rings,
   hairlines and transparent centres. Count retained components plus concurrent
   scratch, preserve omitted regions, and require deterministic geometry, Cancel,
   one Keep/Undo and old-recipe equality. Any method is explicit and retained;
   existing defaults and limits stay. The upstream blurred-edge reduction also
   records worse thin-line and askew-area cases: fewer paths alone is not a
   quality gate, and its thresholds must not become global Omuse defaults.
   [Overlap source/tests](https://github.com/storytold/vectorcraft/commit/b4ad756721b7185474629aa43773677e81805765) ·
   [Thread-order tests and memory scope](https://github.com/storytold/vectorcraft/commit/55820e48b44893dd46e9e55b90ad020b75d5f8c5) ·
   [Edge reduction and stated tradeoffs](https://github.com/storytold/vectorcraft/commit/9bf05dece4c8e01a98f0d84cfcb112f5532db215).
3. **Adopt portal-disappearance cases into existing save/picker qualification.**
   High recovery benefit; small fixture effort before any medium-sized backend
   work; moderate event/lifetime risk; strong Linux fit. VectorCraft main races
   a request response against the actual portal owner's disappearance, retaining
   a response queued before exit and rejecting unrelated owner signals. Its
   private-bus tests can return early when that fixture cannot start. Omuse
   already awaits GPUI/ashpd requests, ignores stale dialog generations and
   exposes manual path entry plus save-copy recovery. Qualify a disposable mock
   portal closing before and after an answer, Cancel, parent close and stale
   replies. First establish the pinned backend's behavior; preserve a valid
   queued answer and restore manual entry/retry on failure. Do not kill the
   user's desktop portal or force a timeout on a legitimate long file choice.
   [Implementation and private-bus tests](https://github.com/storytold/vectorcraft/commit/4dad65667f9b9a4c775524600684768502dce959).

### Deduplication and limits

- Refine yesterday's bucket investigation: the new upstream regression keeps
  the previous alpha band for unmeasured different-colour semi-transparent
  seeds. Keep explicit measured cases separate from a broad tolerance change.
  Omuse's binary fill and transparent hidden-RGB handling remain implemented.
  [Narrowed rule/test](https://github.com/storytold/photocraft/commit/80bd726158c289e10c908f92cf7f7e5f74a45fc7).
- Omuse already rejects trace results after editor/page/revision changes. Keep
  source replacement and same-size changed-pixel fixtures in that contract;
  VectorCraft's new encoded-byte identity guard is not evidence of an Omuse race.
  [Trace identity tests](https://github.com/storytold/vectorcraft/commit/08e1b7af8002cefc107673bc970ce833b5f42e0d).
- Add current export-profile/embedding/source-invariance cases to Q04 rather
  than another colour system. Omuse already retains native 16-bit sources and
  separate destination ICC drafts. VectorCraft's re-encoding preservation and
  warped-image PDF reuse are conditional references: Omuse's shared vector
  scene has no arbitrary placed-image object, though dithered paints may embed
  bounded raster compatibility data. No byte cache should be keyed only by a
  reused resource ID.
  [Export dialog tests](https://github.com/storytold/photocraft/commit/ce4885876dee0dafa23adaec0773f88153188a09) ·
  [16-bit/ICC preservation](https://github.com/storytold/vectorcraft/commit/d7740ff587cb5b96cce3fdd89690aad5b2199c0f) ·
  [PDF reuse/tests](https://github.com/storytold/vectorcraft/commit/55f43d2acb31f868b15c516c92c1229afa285158).
- Upstream transform timing thresholds are upstream regression guards; measure
  Omuse's preparation/drag/display phases first. Keep native window closure
  separate from bounded clipboard handover; do not transplant VectorCraft's
  27-second process wait. These refine existing latency/clipboard plans.
  [Transform guard](https://github.com/storytold/photocraft/commit/b6643e30e8eb613908edd00755f404fd65d31145) ·
  [Clipboard shutdown source/tests](https://github.com/storytold/vectorcraft/commit/0fd757c6b840438308a9cad7cd7e14b6d0b4b09d).
- RAWmakase's new short-endpoint HDR curves and profile-table work refine P11
  operator/range and CPU/GPU equivalence fixtures only. Calibrated camera looks,
  radiance/HDR composition and hardware display remain separate Omuse work.
  [Curve continuation/tests](https://github.com/pch/rawmakase/commit/30357238743b09ad4f425ac1a9ca9611b6827087) ·
  [Profile-table tests](https://github.com/pch/rawmakase/commit/cad310ff2ddbfe3c88436d3de0836242c6fe96ea).

PhotoCraft/VectorCraft root licences remain MIT OR Apache-2.0; RAWmakase MIT.
Shared craft flags/UI/PDF dependencies, additional portal request handling and
trace working storage carry integration/maintenance costs. Models, camera
profiles, icons/fonts and reference-photo fixtures need item-specific rights
and attribution. No source, asset, dependency, installer or provider was adopted
or run. Keep Rust/GPUI, gpui-omarchy, the shared canvas and editable .omuse work.
Application inputs, installed/public releases, Unreleased changelog and immutable
published notes are unchanged; the locally tested 9 November editor batch is
still distinct from these proposals.

## Daily review — 13 November 2026

New public releases are [PhotoCraft 0.23.1](https://github.com/storytold/photocraft/releases/tag/v0.23.1),
[VectorCraft 0.24.1](https://github.com/storytold/vectorcraft/releases/tag/v0.24.1)
and [RAWmakase 0.5.0](https://github.com/pch/rawmakase/releases/tag/v0.5.0).
PhotoCraft's previously inspected dense/stroke/ICC admission fixes are now in
its tag. RAWmakase's extension/HDR foundations, conditional proposal writes and
reopen/interop work are now released, with explicit limitations. Current main
still differs from each tag. These observations do not qualify Omuse behavior.

| Source | Fresh source and metadata evidence |
| --- | --- |
| [OmaPhoto](https://github.com/ZacharyZhang-NY/OmaPhoto) | Main `4c7d98b`, one branch/five tags, all five releases and 1.4.5 notes/assets remain stable. Open/recent issues and PRs were independently paginated. |
| PhotoCraft | Main `78f00f4` adds 206 commits/479 paths; 371 branches/27 tags. Latest 0.23.1 has 52 assets. Main is 184 commits beyond the tag; four commits are tag-only. [Compared range](https://github.com/storytold/photocraft/compare/2a4e0f4c99d2bda42981c2a2e95753c990f45ddb...78f00f4af2590ed06c9eebb8426d3de79b4cc266). |
| VectorCraft | Main `487ffbb` adds 997 commits/960 paths; 567 branches/28 tags. Latest 0.24.1 has 50 assets. Main is 863 commits beyond the tag; three commits are tag-only. [Compared range](https://github.com/storytold/vectorcraft/compare/7f3a046b184661e8e9386acf3706f9a1eeb1d1c6...487ffbba4b9250f92b0d506f630f538f216fe776). |
| RAWmakase | Main `cc017ca` adds 81 commits/187 paths; five branches/39 tags. Latest 0.5.0 has 41 assets, including separate extension packages. Main is 32 commits beyond its tag. [Compared range](https://github.com/pch/rawmakase/compare/e7edcb8ef2b4f83ddcb96a1608e68caa48f1ce09...cc017caa079dc96f4fbe7ca2497fe3fe3ce6d7ae). |
| [Omastrator](https://seanireton.com/omastrator) | Repository HTML/API remain 404. Product request remains 308 to Sidelab; landing text and old 0.3.6 notes match yesterday. No current package link or public-source/version mapping. Repeated failure recorded without a new failure alert. |
| [Tenzen](https://tenzen.studio/vector/) | [Latest metadata](https://tenzen.studio/api/v1/vector-studio/releases/latest) now advertises **0.1.28**, previously 0.1.27, with six targets. Product, journal pages 1–2, Linux/download and linked documentation/legal text remain stable. The 792 component entries match. Notice input fingerprints changed for two ONNX staging scripts and added a native-build-environment input. These are provenance hashes, not accessible application source or attributable runtime changes. |

Coverage: **127 complete metadata collections / 212 pages**, including **99
release-asset lists**; all branch/tag refs, exact main diffs, latest-tag ranges,
current tests/workflows/dependencies/docs/packaging/rights inventories and 33
changed/new branch ranges. Thirteen saved patches supplied targeted source/test
hunks. Automated metadata topic inventory does not establish behavior; most
full change bodies, branch diffs, discussions and transitive implementations
remain unreviewed. Historical complete `reviewedHead` baselines were retained.
PhotoCraft and VectorCraft main checks were still pending/in progress except
the latter's successful Affinity corpus run. RAWmakase's captured head returned
no workflow runs. No application or upstream test was run. Evidence:
`Omuse-release-evidence/upstream-watch-2026-11-13`.

### Ranked decisions

1. **Adopt a bounded external clipboard receive/decode design within Q02/Q06.**
   High everyday Linux benefit; medium implementation effort; moderate platform
   and ownership risk; strong fit. VectorCraft's released worker/deadline and
   late-owner tests provide useful acceptance cases. Omuse already retains rich
   layer trees, guards delayed paste targets and bounds image decode dimensions.
   However, the pinned GPUI `read_from_clipboard_async` default calls the native
   synchronous read before returning a ready task. The Linux backend does not
   override it; Wayland reads its pipe inline. Its four-second wait applies to
   each poll, with a growing byte vector and no total receive-byte or elapsed
   deadline in that helper. PNG decoding then occurs inside `view.update`.
   This is a source-level responsiveness/resource gap, not a measured freeze.
   First qualify a silent owner, trickled data, oversized data, changed owner,
   malformed/large PNG, repeated paste and close/source/selection changes on
   Wayland and XWayland. Design asynchronous pipe draining with absolute time
   and byte limits, bounded worker decode, retained admission and existing
   identity checks. A borrowed Wayland connection must remain on its owning
   thread; do not move it wholesale to a worker. Preserve one Undo and rich
   clipboard ownership.
   [Released read limits/tests](https://github.com/storytold/vectorcraft/commit/825620eb6cd17a4298b4fa9041013abe3d35190c) ·
   [Bitmap worker](https://github.com/storytold/vectorcraft/commit/78f412f0a34ce73d98335a5d7cd601265fac35c4) ·
   [Late-owner tests](https://github.com/storytold/vectorcraft/commit/ab91a4a7055db567e8f54f2d90d449072f85f5d7).
2. **Investigate antialiased bucket edges within practical photo editing.**
   High illustration/cutout benefit; medium effort; moderate alpha/selection
   risk; strong fit. PhotoCraft's unreleased fix confines transparent-seed
   coverage to the one-pixel, eight-neighbour ring and blends at `1 − alpha`.
   Its fixtures check colour and coverage, anti-alias off, distant faint pixels
   and multiple depths. Omuse already ignores hidden RGB when flooding fully
   transparent pixels. Current `fill_at` selects a binary contiguous region and
   replaces those pixels; an optional antialiased boundary is additional scope.
   Begin with independent transparent-hole/soft-rim/diagonal/selected-edge
   fixtures. Define premultiplied colour/coverage and work limits, preserve
   today's hard fill when the option is off, and require Cancel/Undo/reopen
   truth before exposing the control. Do not globally raise every faint pixel.
   [Implementation and tests](https://github.com/storytold/photocraft/commit/3a23cf3e6b10283637e927e4c6923eb3804d3a56).
3. **Investigate bounded conic vector fills within V03.** Medium-to-high design
   benefit; medium-to-large effort; high export/format risk; good fit after
   clipboard reliability. Omuse already has linear/radial paints, 2–16 alpha
   stops, Classic/Perceptual, dither and Pad/Repeat/Reflect. VectorCraft's released
   conic implementation adds a sweep, transformed seam and mirrored direction.
   SVG lacks a conic paint: upstream uses clipped wedges for eligible opaque
   fills and bounded raster output for translucent/perceptual/dithered ones;
   character paints have a separately reported downgrade. Define Omuse's
   editable native representation and visible export/fallback contract first.
   Qualify the seam, zero vector, mirrored/sheared geometry, transparent stops,
   repeated transforms and independent PNG/SVG/PDF output. Bound pixel/point
   costs and selectively version the new kind. Do not silently linearize text
   or describe a raster fallback as editable SVG paint.
   [Released source/tests](https://github.com/storytold/vectorcraft/commit/1b744eae520b7f0e1980d030560194b2121ae651).

### Deduplication and conditional follow-through

- Omuse already presents **Save again / Save a copy** after a failed save, and
  keeps dirty/recovery state. VectorCraft's later typed read-only continuation
  and adjacent-output collision fix are useful fixtures for the existing save
  qualification, not missing Save As features. Keep permission errors distinct
  from policy refusals; Cancel must leave every output untouched. No automatic
  elevation, source overwrite or automatic multi-output retry is proposed.
  [Read-only source/tests](https://github.com/storytold/vectorcraft/commit/f0e50437c22649353e53f80ac6f572d7df686420) ·
  [Adjacent-output regression](https://github.com/storytold/vectorcraft/commit/95d90511e89163b70d27f9ec835211698040be21).
- RAWmakase 0.5's mask lifecycle tests invalidate setup/preparation/queued replies
  when their generator or target changes. Omuse's guided masks already compare
  editor/page/source/selection identity and cancel owned work. Extend those
  tests across model setup/repair and late replies instead of adding an
  extension framework. Its later HDR range changes refine P11 only. The release
  explicitly leaves real Linux/Windows HDR display unobserved and extension
  declared capabilities unenforced; neither is qualified by this watch.
  [Generator lifecycle](https://github.com/pch/rawmakase/commit/a6a29b59f5f214c97ac393ad3c67bcae44c3ac10) ·
  [Setup target guard](https://github.com/pch/rawmakase/commit/2c7c77f8bc02c3dab46f11a24d2a9ec421ed6420).
- PhotoCraft's new fullscreen/Wayland Camera Raw fix concerns coupled egui
  viewports. Omuse's Camera Raw lives in the main canvas/panel, so retain
  fullscreen/hide/restore acceptance without adding another window. Its cgroup
  fallback is conditional evidence for future effective-memory budgeting; fixed
  Omuse limits do not have that same probe. VectorCraft's later many-stop repeat
  fitter is conditional on expansion; Omuse already caps stops and evaluates
  Repeat/Reflect directly. Keep current hard stops and gradients exact.
  [Viewport tests](https://github.com/storytold/photocraft/commit/dbde10cfb1faa39eb3fcb512318ca3e9d0cca07e) ·
  [Cgroup probe/tests](https://github.com/storytold/photocraft/commit/dc78b558209b1e9e83961a6036cbcd4891ff12a4) ·
  [Repeat fitting/tests](https://github.com/storytold/vectorcraft/commit/0691e1acbee30059f35f7acbe116967c3d4e5e07).

Root licences remain PhotoCraft/VectorCraft MIT OR Apache-2.0, RAWmakase MIT.
Shared craft UI/affinity/PDF pins, Flatpak runtime/application metadata, new
extension executables and codec dependencies add maintenance/qualification
cost. Icons, fonts, models, profiles and test fixtures need separate rights and
attribution; no upstream asset or implementation was copied. Tenzen hashes and
website claims grant no source/asset reuse rights or provider entitlement.
Keep Rust/GPUI, gpui-omarchy, one canvas and reversible .omuse work. Installed
and public Omuse, application inputs, Unreleased changelog and published release
notes remain unchanged. The tested 9 November development batch stays distinct
from these research proposals.

## Daily review — 12 November 2026

PhotoCraft **0.23.0** and VectorCraft **0.24.0** are newly published. Their tags
now contain yesterday's reviewed cumulative-stroke/clipped-preview and aggregate
history changes respectively. That changes their upstream release status;
Omuse's outstanding qualification and implementation decisions remain open.
[PhotoCraft release](https://github.com/storytold/photocraft/releases/tag/v0.23.0) ·
[VectorCraft release](https://github.com/storytold/vectorcraft/releases/tag/v0.24.0)

| Source | Fresh observation |
| --- | --- |
| [OmaPhoto](https://github.com/ZacharyZhang-NY/OmaPhoto) | Main `4c7d98b`, one branch/five tags, all five releases/notes/assets and latest 1.4.5 remain stable. Open/recent issues and PRs were independently paginated. |
| PhotoCraft | Main `2a4e0f4` adds 889 commits/756 paths since yesterday; 359 branches/26 tags. New 0.23.0 has 52 asset records. Main is 74 commits beyond its tag, which has three tag-only commits. [Exact range](https://github.com/storytold/photocraft/compare/7f4e4461bb30b214deb5b96156c19896baf2983b...2a4e0f4c99d2bda42981c2a2e95753c990f45ddb). |
| VectorCraft | Main `7f3a046` adds 387 commits/486 paths; 561 branches/27 tags. New 0.24.0 has 50 asset records. Main is 53 commits beyond its tag, which has two tag-only commits. [Exact range](https://github.com/storytold/vectorcraft/compare/7ea056c7bd26293b5be96adb2b878d0d20d092f5...7f3a046b184661e8e9386acf3706f9a1eeb1d1c6). |
| RAWmakase | Main `e7edcb8` adds 126 commits/235 paths; five branches/38 tags. Published 0.4.12/23 assets is stable; main is 353 commits beyond it. [Exact range](https://github.com/pch/rawmakase/compare/203fd01105e578130b659517e7fb0bd875fa48fe...e7edcb8ef2b4f83ddcb96a1608e68caa48f1ce09). |
| [Omastrator](https://seanireton.com/omastrator) | Repository HTML/API still return 404. The live product request still redirects with 308 to Sidelab private-beta marketing; old notes still lead with 0.3.6. Both pages' visible text matches yesterday. No current download link, source/version mapping or subscription entitlement established. Historical package headers were not rechecked. |
| [Tenzen](https://tenzen.studio/vector/) | Advertised [0.1.27 metadata](https://tenzen.studio/api/v1/vector-studio/releases/latest), six platform/architecture targets, product/journal pages 1–2, Linux/download and linked documentation/legal text are stable. All 792 notice entries match. Website watch only; no published application source or executed desktop evidence established. |

Coverage: **124 complete metadata collections / 206 pages**, including **96
release-asset lists**. All current refs, exact main diffs, current category
inventories, latest-tag ranges and 53 changed/new branch ranges were recorded.
Fourteen saved patches supplied targeted implementation/test hunks. Most full
change bodies, branch diffs, discussions and transitive implementations remain
unreviewed; historical complete `reviewedHead` baselines were preserved. Open
metadata candidates such as bounded Linux clipboard reads and cancellable plug-in
filters remain proposals. Captured VectorCraft CI and packaging lint succeeded
while SonarCloud failed; PhotoCraft and RAWmakase checks were pending/in progress.
These are upstream observations. No upstream code, application test, package or
provider ran. Private evidence: `Omuse-release-evidence/upstream-watch-2026-11-12`.

### Ranked follow-through against current Omuse

1. **Adopt additional working-memory and busy-worker acceptance cases into
   Q02/Q06; investigate changes only after reproduction.** High large-photo
   benefit, medium fixture effort, high ownership/Undo risk, strong fit.
   PhotoCraft's later main checks all simultaneous dense planes before expanding
   sparse content and refuses oversized sequential-dab working rectangles before
   reading them. Its released tests hold a live worker busy during release,
   Cancel and injected panic. Omuse already has 30,000-side/100-Mpixel document
   caps, a 256-MiB retouch work allowance, fallible preparation, retained-owner
   accounting and drain-safe matte/restoration jobs. Those are existing support.
   Extend the planned cumulative-stroke/aggregate-history work with distant
   dabs, off-canvas bounds, selection halos, multiple retained pages and a held
   worker. Verify refusal precedes allocation, pixels/history stay unchanged on
   failure, late results cannot publish, reservations persist until drain and a
   successful gesture has one Undo. Measure peak resident memory separately from
   estimates; do not transplant upstream's 4-GiB threshold.
   [Dense admission/tests](https://github.com/storytold/photocraft/commit/f7771c8545a5a3a8e9694e3af42b4ad8082731b6) ·
   [Stroke admission/test](https://github.com/storytold/photocraft/commit/abeb16c96bb6c55c70f11a50f57138d17d546db1) ·
   [Busy-worker tests](https://github.com/storytold/photocraft/commit/d4002746e7f8a811de15fb40b6edd3318886c318).
2. **Investigate text clipping within V03/V06.** High design-content benefit,
   medium-to-large implementation effort, high font/import risk, strong shared
   canvas fit. VectorCraft 0.24.0 clips using glyph outlines, with source/tests
   for text plus shapes, transforms, textPath, use references and fill rules.
   Omuse already retains closed-path clips, outlines text and explicitly asks
   users to outline live text before using it as a mask. Editable SVG scene
   import admits one compound path per clip, so arbitrary text/multi-shape masks
   are outside that contract. First qualify independently authored SVG text
   silhouettes against an independent renderer, define explicit compound-outline
   conversion and font-failure reporting, and preserve originals with one Undo
   and .omuse reopen. A live text mask needs a separate retained-text contract;
   keep nested clips and external references refused until admitted.
   [Released implementation and fixtures](https://github.com/storytold/vectorcraft/commit/afdaa47cd51d65dcaec0044cc100201cfd216092).
3. **Investigate decoded ICC working cost within existing colour admission.**
   Medium benefit, small initial measurement/fixture effort, high parser/colour
   risk, strong fit. PhotoCraft's unreleased custom ICC parser charges every
   decoded CLUT copy, including aliased tags, against one profile budget.
   Omuse already bounds profile bytes at 16 MiB, reads selected profiles with a
   bounded handle, and uses pinned LittleCMS rather than that parser. An input
   byte cap alone is not a measured decoded-memory bound. Inspect LittleCMS
   transform allocation and benchmark valid large/aliased-table profiles in an
   isolated qualification process before considering tighter admission. Preserve
   destination/source/proof separation, alpha, cancellation and exact source
   pixels. No reproduced Omuse defect or parser replacement is claimed.
   [CLUT budget and test](https://github.com/storytold/photocraft/commit/c6a71929efd1163418a287d21749aa9444b6e916).
4. **Adopt compatibility fixtures into Q04, keeping current format limits.**
   High artwork-preservation benefit, medium fixture effort, moderate-to-high
   compositing/font risk. VectorCraft's released PDF flattening tests compare
   clipped artwork across layers and hidden/printing states. PhotoCraft's
   released missing-font fix retains cached type through resize and rotation.
   Omuse already exports scene clips and retains Photoshop cached text until an
   actual text edit, with reported raster fallback for unsupported descriptors.
   Add missing-font resize/rotate/export/Undo/reopen fixtures and independently
   rendered clip/transparent-sibling PDF comparisons to existing acceptance.
   This does not add PDF/X, CMYK, arbitrary nested clips or full PSD text parity.
   [PDF implementation/tests](https://github.com/storytold/vectorcraft/commit/22189986a9aac6973e3a850182ea1465abd98def) ·
   [Cached-type implementation/tests](https://github.com/storytold/photocraft/commit/78b69911243ef6c7e38f512e7e1543bb25bef842).

RAWmakase's later source adds conditional multi-photo proposal writes, heap-held
curve tables, HDR reopen fixtures and an opt-in independent JPEG XL decoder
harness. Refine existing P11 with retained master/SDR reopen and negative-control
colour/transfer tests. Its record explicitly limits Chrome/ImageIO gain-map and
HDR readback; reported upstream results were not rerun here. Omuse's owned jobs,
review/Keep/Undo and bounded curve evaluation already exist. Defer an extension
framework, new codecs and GPU/display changes until a concrete gap and dependency
budget justify them.
[Conditional writes](https://github.com/pch/rawmakase/commit/185c01d3c9767bafcac3f8cca2eaf07c1f49f8c1) ·
[Worker-stack regression](https://github.com/pch/rawmakase/commit/1cd25fd4ab05834838b357a0fb4c0528e84c092e) ·
[HDR reopen tests](https://github.com/pch/rawmakase/commit/b59089a5e438fb3d75124065e1052ac511d94596) ·
[Interop harness and recorded limits](https://github.com/pch/rawmakase/blob/7c18d98afc878fbd2e5a6da7074b2b614405d547/docs/records/hdr-jxl-interop.md).

Other inspected techniques are conditional references: PhotoCraft's narrow-image
proxy avoids repeated row reads, while Omuse deliberately samples centres before
nonlinear grades; do not replace that math with box averaging. VectorCraft's
single-read format fallback and first-ID/reference/blank-line limits add future
adversarial fixture ideas; Omuse already bounds native JSON/SVG work and refuses
external linked SVG reads.
[Proxy source/test](https://github.com/storytold/photocraft/commit/d49ebf4a41fe3b754295ea0898522a69461d47df) ·
[Format fallback](https://github.com/storytold/vectorcraft/commit/75fc513a6fb54f8125f1c60a13fc4d2de8b16f22) ·
[SVG limits](https://github.com/storytold/vectorcraft/commit/566f720868c180c862311fb174cefe91e81e7abd).

Root licences remain PhotoCraft/VectorCraft MIT OR Apache-2.0 and RAWmakase MIT.
Shared craft-heif/UI/PDF pins, codecs, font/translation assets, models, profiles
and fixture rights need item-specific review; root licences do not grant asset
redistribution. RAWmakase's new extension programs increase package/protocol
maintenance costs. PhotoCraft's nightly release dry run and runner-action changes
were inventoried, not adopted or treated as proof of hardening. Keep Rust/GPUI,
gpui-omarchy themes, one canvas and editable .omuse projects. No dependency,
runtime, installed/public release, Unreleased changelog or published note changed.
The 9 November locally tested editor batch stays distinct from these proposals.

## Daily review — 11 November 2026

Omastrator’s former product URL now redirects to Sidelab’s private-beta page. The Omastrator release-notes URL still serves notes headed by 0.3.6. The new landing page supplies no Omastrator package link or version mapping, and the public repository still returns 404. Sidelab advertises keeping a brief and design decisions alongside the work. Omuse already retains project context and reviewed alternatives. Keep this as a design reference for the existing project-context roadmap and defer adoption pending a specific editing gap. Access to the beta, provider capabilities and subscription terms remain unverified. [Former product URL](https://seanireton.com/omastrator) · [Sidelab](https://seanireton.com/sidelab) · [Omastrator release notes](https://seanireton.com/omastrator/releases)

Tenzen now advertises Vector Studio 0.1.27 for the same six platform and architecture combinations. Product, journal and Linux page text match the prior capture. The 792-entry notice inventory changed in 15 rows, covering app associations and model attribution texts. Those notices cover shared components across products. The monitored pages supply no release-specific Vector workflow changes or desktop test evidence. Continue tracking the version and request a reproducible workflow comparison once there are attributable release details. [Release metadata](https://tenzen.studio/api/v1/vector-studio/releases/latest) · [Journal](https://tenzen.studio/blog/) · [Vector notices](https://tenzen.studio/legal/notices/vector.json)

| Source | Captured change |
| --- | --- |
| OmaPhoto | Main 4c7d98b and release 1.4.5 match the prior capture. Open and recent issue and PR collections were checked. [Repository](https://github.com/ZacharyZhang-NY/OmaPhoto) |
| PhotoCraft | Main 7f4e446 adds 281 commits across 332 changed paths. Release 0.22.0 metadata matches the prior capture. [Compared source range](https://github.com/storytold/photocraft/compare/625ea98a376898ff87f55b3b300ab5ada4ac0c46...7f4e4461bb30b214deb5b96156c19896baf2983b) |
| VectorCraft | Main 7ea056c adds 322 commits across 374 changed paths. Release 0.23.0 metadata matches the prior capture. [Compared source range](https://github.com/storytold/vectorcraft/compare/bca98461c47547db819e98643f3bb49d0a1cff6f...7ea056c7bd26293b5be96adb2b878d0d20d092f5) |
| RAWmakase | Main 203fd01 adds 57 commits across 100 changed paths. Release 0.4.12 metadata matches the prior capture. [Compared source range](https://github.com/pch/rawmakase/compare/0807c35ca8b90ee98db4e15f402b16b756aff470...203fd01105e578130b659517e7fb0bd875fa48fe) |

The four accessible repositories have exact main diffs, branch and tag inventories, changed branch ranges, and 122 paginated metadata collections across 198 pages, including 94 release asset lists. Fourteen selected main patches were inspected against Omuse source, its tests and the 9 November local qualification. All reviewed changes postdate their release tags by ancestry. Historical reviewed heads remain the reference for complete source review. Full discussion and transitive dependency reviews remain open. Captured CI for the three changed heads was pending or in progress. No application, upstream code or installer was run.

### Ranked follow-through

1. **Investigate a cumulative live-stroke work budget.** High responsiveness benefit, small initial qualification effort, moderate gesture and Undo risk, strong fit. PhotoCraft’s walker stops emitting after a cumulative count and covers long distance and time-spaced input in its tests. Omuse limits batch dabs and individual live segments. The live adapter increments a persistent index while checking the size of each returned batch. Measure repeated long segments, zero-pressure motion and ordinary long strokes on the current input routes. If a gesture needs a total budget, define how it stops and verify cancellation, one-step Undo and unchanged short strokes. [Walker and tests](https://github.com/storytold/photocraft/commit/0ff76d6f0c089157ddf9c380abd6381a92946311)
2. **Investigate shortcut saves from two instances.** Moderate benefit, small reproduction effort, moderate settings-conflict risk, strong fit. RAWmakase rereads the latest key map and tests sequential edits by two owners plus refusal of newer file formats. Omuse already validates and atomically saves a draft, then installs its bindings. The apply path writes that draft without checking for a newer on-disk map. Reproduce with two temporary profiles sharing one settings file. Preserve disjoint edits or explicitly refuse a stale draft. Check same-chord conflicts and failed apply before considering merge behavior. Keep the existing JSON settings and GPUI command registry. [Persistence implementation and tests](https://github.com/pch/rawmakase/commit/a80ac137d51c00e033c7ab14d125482c855de0ea)
3. **Adopt clipped-layer preview acceptance cases within the existing render work.** High photo-editing benefit, medium qualification effort, high compositing risk, strong fit. PhotoCraft isolates eligible clipped targets in a temporary group and compares with final command output. Styled targets and styled enclosing groups retain a fallback. Omuse already has clipping, retained grade previews and conservative regional admission. Compare full preview/apply pixels and frame cost for 8-bit and retained 16-bit clips, nested effects, selection edges and unrelated siblings before extending eligibility. Time cold and warm paths independently. [Preview eligibility and oracle tests](https://github.com/storytold/photocraft/commit/c616c77002bf8990160ecce991bc1f4e614a847a)
4. **Investigate aggregate history pressure before eviction changes.** Medium benefit on large collections, medium measurement effort, high Undo risk, strong fit. VectorCraft trims across histories while protecting held entries and deferring trimming for open groups. Omuse already caps per-editor history and limits cached Create pages. Measure actual memory across cached pages, structural history and in-flight save or recovery, then identify whether shared limits would help. Require current artwork, grouped Undo, recovery and cancellation to stay correct. [History policy and tests](https://github.com/storytold/vectorcraft/commit/c8d0cdf6a1ba6e2785913ce74bb1ccc9fb7d60e2)
5. **Refine P11 acceptance and defer HDR implementation.** Specialist benefit, large implementation effort, high colour and platform risk. RAWmakase tests matched mask coverage in HDR and SDR and preserves HDR master pixels when SDR rendition controls change. Omuse’s current retained 16-bit workflow and destination ICC export provide the starting point. Add independent coverage and master-invariance fixtures to the existing HDR proposal before widening admission or pursuing display work. [Mask parity tests](https://github.com/pch/rawmakase/commit/a436383a6bbaf4067811eb56d534418bcce64bf0) · [Master invariance tests](https://github.com/pch/rawmakase/commit/af47570054375b750a4223efa235ec310a696d07)

Keep the existing vector split and text-field workflows and use the inspected upstream endpoint and focus tests as qualification references. Defer in-place JPEG saving in favor of the existing editable project and explicit export workflow. Edge-connected trace, accessible SVG labels, mask transfer review, matte cancellation, restoration draining and 16-bit destination ICC remain in the locally tested development batch.

PhotoCraft and VectorCraft declare MIT OR Apache-2.0 at their roots. RAWmakase declares MIT. VectorCraft’s shared UI pin and font/macOS dependency changes, RAWmakase’s TOML editor and egui fork, and Tenzen’s notices require separate dependency and redistribution review before any reuse. The proposed fixtures and measurements fit Omuse’s existing Rust/GPUI stack. See the dated evidence folder for the source and metadata receipts.

## Daily review — 10 November 2026

All six sources received fresh independent checks. PhotoCraft **0.22.0** and
VectorCraft **0.23.0** are newly published; earlier tags, notes and asset metadata
match the previous review. Release identities are separate from current main:
PhotoCraft main has 193 commits beyond its tag and VectorCraft 102, with one
tag-only commit each. No packages were downloaded or upstream code executed.

| Source | Fresh evidence and limits |
| --- | --- |
| [OmaPhoto](https://github.com/ZacharyZhang-NY/OmaPhoto) | Main `4c7d98b`, one branch/five tags and all five releases remain unchanged. Open/recent issues and PRs were independently paginated; packaging proposals remain proposals. |
| [PhotoCraft 0.22.0](https://github.com/storytold/photocraft/releases/tag/v0.22.0) | 52 asset records. Main `625ea98` adds 233 commits/274 paths since the captured head; 369 branches/25 tags. The released JPEG patch and later feathered-damage, swatch precision and perspective-crop source/tests were inspected. |
| [VectorCraft 0.23.0](https://github.com/storytold/vectorcraft/releases/tag/v0.23.0) | 50 asset records. Main `bca9846` adds 589 commits/457 paths; 546 branches/26 tags. The tag contains the reviewed winding checks, extreme-gutter guard and gradient-split placement. Later main changes export/flatten backdrop handling and bounds-cache ownership. |
| [RAWmakase](https://github.com/pch/rawmakase/tree/0807c35ca8b90ee98db4e15f402b16b756aff470) | Public 0.4.12/23 asset records is unchanged. Main adds 114 commits/168 paths and is 170 commits past the tag; six branches/38 tags. Embedded-preview-first loading, failure cleanup, processing-version refusal, CPU/GPU sharpening taps and Wayland HDR capability boundaries are merged, unreleased source. |
| [Omastrator](https://seanireton.com/omastrator) | Source HTML/API still 404; historical successful source baseline retained. Product0.3.2, notes 0.3.6 and two HEAD filenames0.3.6-1 remain unchanged. No payload/source mapping or runtime claim. |
| [Tenzen](https://tenzen.studio/vector/) | Product, journal pages1–2 and linked editorial/deployment/legal material are unchanged. [Latest JSON](https://tenzen.studio/api/v1/vector-studio/releases/latest) stays0.1.26/six targets; all 792 component records match. Website claims only; no app source or desktop qualification established. |

Coverage: **122 complete metadata collections / 199 pages**, including94
release-asset collections. All current heads/tags, main/tag diff inventories,
changed branch head ranges, tests/workflows/dependencies/docs/packaging/rights
categories were recorded. Seventeen new/changed branch heads were inventoried.
Sixteen saved patches supplied targeted implementation/test hunks. Automated
metadata topic selection is not full discussion or complete source review;
most branch bodies and shared fork implementations remain unreviewed. Existing
complete-source `reviewedHead` baselines were not advanced. Four connector
workflow-definition endpoint refusals were resolved by fresh direct REST GET;
no source monitor remains newly blocked. Captured-head CI observations are
metadata, not qualification: PhotoCraft CI passed while other checks were still
pending/in progress; RAWmakase's captured skip-CI head had no returned runs.
Evidence: `Omuse-release-evidence/upstream-watch-2026-11-10`.

### Ranked follow-through against current Omuse

| Decision and priority | Existing support, remaining gap and next step |
| --- | --- |
| **1 · Investigate V01/Q04 boolean correctness** — high artwork value, small initial fixture effort / medium-to-large repair effort, high geometry risk, strong fit | VectorCraft's released [winding/operand-area check and regressions](https://github.com/storytold/vectorcraft/commit/6725f24a80c697c803b40685510bdc6d4a38d7b0) catch a self-crossing operand whose boolean result gains/loses regions. Omuse already uses bounded Bézier/linesweeper geometry with fill-rule, hole, transform, cancellation and output limits; no matching area-conservation check was found. Recreate independent self-crossing/touching/overlap fixtures under NonZero/EvenOdd, compare analytic area plus sampled coverage and Undo/reopen, then decide whether a bounded validation/repair or clear refusal is needed. This is not a reproduced Omuse defect. Do not copy an upstream fallback that can retain its first suspect result without a separate contract. |
| **2 · Investigate within P02/RAW load responsiveness** — high large/network-photo value, medium-to-large IO/UI effort, high identity/memory risk, strong shared-canvas fit | RAWmakase [reads an eligible camera preview before the sensor payload](https://github.com/pch/rawmakase/commit/2f0fb2a6855c7c326d3937763b68372ca80d2cf6) and [clears it on load failure](https://github.com/pch/rawmakase/commit/f7319e7044c40c024543ec84a5c5e93080ce5095). Omuse already loads behind its animated splash and has a retained LibRaw source; it does not expose an early camera-JPEG stage. Extend the existing header/preview investigation with a bounded read-only loading preview, orientation/colour label, exact request/file identity and failure/cancel/source-switch cleanup. Editing waits for the full source. First measure first-visible-photo time, bytes read and peak memory on owned files/network fixtures; keep LibRaw and source/recovery contracts. A sparse reader may still reserve the full logical file, so read-byte savings do not establish a memory saving. |
| **3 · Adopt Q04 JPEG qualification ideas; defer encoder/default changes** — medium-to-high social-content value, small test effort, low qualification risk, strong fit | PhotoCraft's newly released [real JPEG sampling/readback tests](https://github.com/storytold/photocraft/commit/b49c6c97c5742f6747658ebf9656fc5d03b21f8c) distinguish quantization from lost chroma detail and skip embedded-thumbnail frames. Omuse already shares encoded bytes between Preview/export and checks matte/ICC/DPI. Its pinned image 0.25.10 encoder constructs all three components with1×1 factors; a matching subsampling defect is not established despite a contradictory decoder comment in that dependency. Add an independent SOF-segment parser and saturated one-pixel graphics/text cases at quality 1/50/51/85/100, source invariance and actual decoded colour-error limits. Keep current defaults; do not import an arbitrary upstream percentage cutoff. No JPEG was generated in this watch. |
| **4 · Adopt bounded redraw/export regression cases within Q02/Q04** — high reliability value, small-to-medium qualification effort, low initial risk, strong fit | PhotoCraft's [feather/effect damage expansion tests](https://github.com/storytold/photocraft/commit/437cd7f0fea104e9286d75c37e6672b88a0d3bc7) and VectorCraft's [background-under-finished-art](https://github.com/storytold/vectorcraft/commit/5eb6b62632f834de4e977e134b83517d15e35c45) fixes supply acceptance ideas. Omuse already refuses regional composition for masks, groups, non-Normal blends and unsupported effect metadata, falling back to a full refresh; JPEG matte is applied after compositing. No same stale-ring or backdrop defect is established. Extend existing full-versus-region/display checks with tile-edge feather dabs, nested shadows, hidden effects, transparent/white/coloured export backgrounds and alpha 0/128/255. Require the full-render oracle before widening eligibility; retain existing regional-feather and latency plans. |
| **5 · Refine P11 gates; defer HDR display/GPU adoption** — specialised benefit, large effort, high colour/platform risk | RAWmakase's [Wayland capability/source tests and documented limits](https://github.com/pch/rawmakase/commit/1c685b3f09d9cd0413141f00115d2745c8c5e13e) separate float surface, encoding, headroom, restart and SDR fallback. Its own notes explicitly lack an HDR-display observation. [Shared CPU/GPU sharpening taps](https://github.com/pch/rawmakase/commit/00ff459355f4f948d86d9ddccfc5b942bf180301) refine reduced-scale parity tests. Omuse's new u16 destination export starts from an sRGB composite; full float/HDR and a GPUI display path remain planned. Preserve SDR and pointwise-only draft admission. Specify owned above-white fixtures, unsupported settings, source/profile/display generations, actual HDR hardware and per-stage CPU/GPU tolerances before any GPUI surface or spatial-preview optimisation. |

### Deduplication and costs

The 9 November [editor-polish batch](editor-polish-2026-11-09.md) already locally
qualifies edge-connected trace, SVG outline labels, matte cancellation, reviewed
mask transfer, restoration drain safety and u16 destination ICC. Those are no
longer missing-feature proposals, but remain unreleased; browser accessibility,
photo holdouts, regional feathering, transform latency, shared-drive and broad
platform work retain their existing priority. Yesterday's shapes-first PDF
prototype remains planned, not completed by upstream's wider PDF/ink claims.

The [gradient-split fix](https://github.com/storytold/vectorcraft/commit/2dc6991cf318ae2f49f55145f897d9c1f2d61e2d)
uses upstream bounds-fitted paints. Omuse retains explicit gradient vectors and
its split operation retains subpaths; use a future independent-piece fixture,
not automatic gradient refitting. The [extreme-gutter guard](https://github.com/storytold/vectorcraft/commit/7d465d4fa3569496581fc7c9c98fe52aeadd0eb8)
is not evidence of an Omuse multi-column layout bug. Perspective-crop jitter,
full CMYK swatch erasing and remote model processing-version negotiation remain
conditional future evidence; Omuse has no matching full CMYK or remote inference
route, and local model artifacts are already pinned/verified. No provider or
subscription entitlement follows from these integrations.

Source reuse still needs item-specific attribution, notices and fixture rights:
PhotoCraft/VectorCraft root licensing remains MIT OR Apache-2.0, RAWmakase MIT.
Shared craft-libs/linesweeper and egui forks, font/translation assets, models,
profiles and codecs need separate licence/dependency review. No dependency,
code, model or asset was adopted. The rmcp lockfile advisory-driven bump was
inspected as upstream maintenance; Omuse's lockfile has no rmcp entry and this
watch makes no broader security assessment. Installed/public Omuse, application
source, Unreleased changelog and published notes are unchanged by this watch.


## Omuse implementation follow-through — 9 November 2026

After approval, the edge-connected trace and retained outlined-text label
recommendations below have working-tree implementations and regression cases.
They are no longer unimplemented proposals; the final local optimized suite
passes 1,926 cases with zero failures/eight ignored. Broader photographic and
platform qualification remains separate. The same batch adds Camera Raw layout, subject-matte cancellation,
mask transfer review and destination u16 ICC conversion. See the
[development record](editor-polish-2026-11-09.md). Published upstream identities
and the historical research observations below remain unchanged.

## Daily review — 9 November 2026

All six sources received fresh checks. Four repositories were accessible.
Their reviews cover exact main/tag/ref ranges, changed branches, source/test
and configuration inventories, paginated releases and asset records, open and
recent issue/PR metadata, workflow definitions and captured-head runs.
There are 120 collections over 195 pages, including 92 asset
lists. Triage selected 215 topic headings. Closed metadata overlaps from
7 November and heading triage starts 8 November. Live pagination is non-atomic. Source inspection is targeted to implementation and test hunks in
13 saved patches plus the current PDF adapter. Most full branches, discussions
and external dependency implementations remain unreviewed. Historical complete
reviewed heads are retained. Evidence is in
`Omuse-release-evidence/upstream-watch-2026-11-09`.

| Source | Fresh state |
| --- | --- |
| OmaPhoto | Main `4c7d98b`, one branch and five tags remain stable, with zero new commits or paths. All public notes/assets match. AppImage and OmaStore remain open proposals. [Source](https://github.com/ZacharyZhang-NY/OmaPhoto) · [1.4.5](https://github.com/ZacharyZhang-NY/OmaPhoto/releases/tag/v1.4.5) |
| PhotoCraft | Main `8892640` adds 419 commits across 297 paths, with 369 branches and 24 tags. Public 0.21.0/55 asset records remains stable. The tag and main diverge by eight tag-side and 1,379 main-side commits. New code includes experimental editable PDF import and transform preparation changes. [Source](https://github.com/storytold/photocraft/tree/88926409783d6266c596097f67a40fd770cc6ec2) · [0.21.0](https://github.com/storytold/photocraft/releases/tag/v0.21.0) |
| VectorCraft | Main `44a37b0` adds 814 commits across 756 paths, with 546 branches and 25 tags. Public 0.22.0/52 asset records remains stable, with nine tag-side and 975 main-side commits. New source includes background-only tracing, outlined SVG text labels and export/readback guards. Counts include earlier work merged in this interval. [Source](https://github.com/storytold/vectorcraft/tree/44a37b0729c3061386837884493c791b02c8a433) · [0.22.0](https://github.com/storytold/vectorcraft/releases/tag/v0.22.0) |
| RAWmakase | Main `cbba59b` adds two commits across two paths, with five branches and 38 tags. Public 0.4.12/23 asset records remains stable. The new catalog root-spelling fix is merged source, 56 commits beyond the tag. [Source](https://github.com/pch/rawmakase/tree/cbba59bb507de4e82fb4272da4fd7e4000c1f82d) · [0.4.12](https://github.com/pch/rawmakase/releases/tag/v0.4.12) |
| Omastrator | Source HTML/API still return 404. Fresh product 0.3.2, notes 0.3.6 and two package header identities at 0.3.6-1 remain stable. The historical successful source review is retained. [Repository](https://github.com/iretonsean/Omastrator) · [Product](https://seanireton.com/omastrator) · [Notes](https://seanireton.com/omastrator/releases) |
| Tenzen | Product, journal pages 1–2, download, Linux, six legal pages and linked editorial/deployment text remain stable. Latest JSON remains 0.1.26 with six targets. The Vector notice JSON and all 792 component entries match. Checked pages establish no new Vector workflow, app source publication or release-note mapping. [Latest JSON](https://tenzen.studio/api/v1/vector-studio/releases/latest) · [Journal](https://tenzen.studio/blog/) · [Component notice](https://tenzen.studio/legal/notices/vector.json) |

All existing public tags, notes and asset metadata match the prior check.
PhotoCraft and VectorCraft captured-head CI were in progress and SonarCloud
pending. RAWmakase CI and CodeQL succeeded. Those are upstream observations. This review executed no upstream/app tests, installers, models,
providers or performance benchmarks.

### Ranked proposals

1. **Investigate edge-connected background removal in V05.** VectorCraft main
   flood-fills ignored labels from the image border through four-neighbor
   runs, preserving enclosed regions of the same colour. It tests ring art,
   narrow images, retained-region bounds and old parameter defaults. Omuse's
   `omit_background` identifies a dominant border palette entry, then skips
   that colour throughout the image. It already has trace preview, Keep/Undo,
   work/point limits and retained options. Add an explicit removal scope in
   that panel, preserving the current scope for existing recipes. Use an
   iterative bounded fill with Cancel checkpoints. First qualify a white
   background around a dark ring with a white centre, then an edge-touching
   foreground, diagonal contacts, narrow images, alpha and palette ties.
   Require exact old-option output and save/reopen. **High logo and product
   artwork value, medium effort, medium topology and recipe risk, strong fit.**
   [Implementation and tests](https://github.com/storytold/vectorcraft/commit/0de0cb7cb9f334f8eeeaea4346a98e58d87a8f46)
2. **Investigate accessible names for outlined SVG text in V06/Q04.**
   VectorCraft exports the original text as a label on a group of outlined glyphs and
   tests XML escaping, RTL, vertical text, inline graphics and name retention.
   Omuse exports retained curved text as outlines and preserves a small
   allowlist of inert leaf metadata. It has no generated accessible-text
   label path. Start with visible retained text only, escaping and bounding a
   group `aria-label` and defining precedence with authored object names.
   Preserve it through editable import and .omuse save/reopen. Test empty
   strings, multilingual content, controls, XML metacharacters and repeated
   objects. Validate browser/accessibility output independently from pixel
   equality. Ordinary paths cannot supply missing words. **Medium-to-high
   content-sharing value, small-to-medium effort, medium metadata/privacy
   risk, strong fit.**
   [Exporter and tests](https://github.com/storytold/vectorcraft/commit/0e7bd1003338d8cf40312e02ce88c590846dcf9b)
3. **Investigate a shapes-first PDF import prototype in V07/V09.**
   PhotoCraft main has an opt-in experimental interpreter route. Supported
   painted paths become shape layers; supported embedded-font text can
   become text only when its layout reproduces recorded glyph positions.
   Images, complex clips, groups, annotations or unsupported paints trigger
   a warning and whole-page raster fallback. Current source bounds paths,
   glyph records and allocated shape/text cache tiles, and watches Cancel
   beyond paint callbacks. Omuse currently imports editable SVG and exports
   scene PDF; its native vector import directs PDF/AI/EPS users through SVG.
   First prototype one page of admitted solid paths into the existing scene,
   with Omuse's layer/point/work limits and one reversible import. Qualify
   CropBox, rotation, miter bounds, page order and independent raster equality.
   Admit unsupported pages only through an explicit raster fallback and report.
   Keep embedded-font registration, broad PDF/AI compatibility and multipage
   editing behind separate dependency, font-rights and fidelity gates.
   **High interchange value, large effort, high parser/font/fidelity risk,
   good fit as a staged adapter.**
   [Initial paths and tests](https://github.com/storytold/photocraft/commit/80a254050b6799bc66be900bbf6e3f644448ab5c) ·
   [Fidelity and cache admission](https://github.com/storytold/photocraft/commit/5ae31d3de2bf945332e5777789cc759eba8fbdf9) ·
   [Current adapter](https://github.com/storytold/photocraft/blob/88926409783d6266c596097f67a40fd770cc6ec2/crates/io/src/pdf_editable.rs)
4. **Investigate transform preparation within Q02/Q06.** PhotoCraft main
   prepares large transform images as a job and narrows redraw damage. Its
   follow-up checks document revision and selected layer, stops between
   prepared images, and retains the identity of a newly placed/copied layer.
   Omuse already has pure transform overlays, reversible placements,
   coalesced paint updates and background photo/Camera Raw work. Its general
   refresh still composites the document synchronously. Measure time from
   transform press and drag to display on current supported documents,
   separating preparation, composition and upload. Use existing job
   ownership patterns for any justified background preparation. Count both
   prepared images and retained snapshots, and test Cancel, close, changed
   selection, successive placed inputs and one Undo. **High possible latency
   value, medium-to-large effort, high cache/state risk, strong native fit.**
   [Preparation and damage](https://github.com/storytold/photocraft/commit/60eb1e80bed250048a12c6850de58b5acedfb0a2) ·
   [Cancel and identity](https://github.com/storytold/photocraft/commit/ff683eb60182b5c2f5935be438df920e592e44da)

### Small fixes and existing plans

- **Read code alongside open reports.** The open aggregate-text-cache issue
  describes a limitation that the selected current PDF code already addresses
  through a shared per-page shape/text allowance and allocation-before-render
  tests. Preserve that distinction when designing Omuse admission. Its own
  scene limits and independent memory measurements still govern a prototype.
  [Open issue](https://github.com/storytold/photocraft/issues/12303) ·
  [Current implementation and tests](https://github.com/storytold/photocraft/commit/5ae31d3de2bf945332e5777789cc759eba8fbdf9)

- **Refine existing SVG scanner work.** VectorCraft now strips CSS comments
  outside quoted strings before parsing declarations. Omuse's editable style
  admission still splits at semicolons, while its resource guard has separate
  rules. The shared bounded scanner and comment/string holdouts are already
  planned. Add the upstream inline-style examples to that task and preserve
  external-resource, escape and compositing restrictions.
  [CSS source/tests](https://github.com/storytold/vectorcraft/commit/194364304bec7b677a8d8a7118ecaaf6a865fb71)
- **Refine existing export qualification.** VectorCraft's SVG filter writer
  tests its exported form against its own import limits, with explicit raster
  fallback. Omuse currently refuses general editable SVG filters. Keep the
  export → independent render → reimport → edit/save sequence as a gate for
  future supported effects. The upstream font-database rollback test is a
  useful fixture for planned font repair/import, including failed operations
  that touch process-wide caches. Existing font loading has different scope.
  [Readback gate](https://github.com/storytold/vectorcraft/commit/83248b9bb47363ccf0bf01e5a9082de9a48b1710) ·
  [Font rollback](https://github.com/storytold/vectorcraft/commit/4fadb4456672eaaaad85c6bf679a99ac8ea3499a)
- **Retain small numeric and memory checks.** PhotoCraft discards a field's
  invalid typed draft when that field loses focus. Add tool-switch and
  reopen cases to the existing numeric/preview plan. Its Patch destination
  classifier now caps area and scans in 64-row bands. Omuse's texture
  removal is a different algorithm with existing selected-pixel, workspace
  and comparison budgets. Reuse the bounded temporary-allocation test idea
  where a measured scan needs it.
  [Draft ownership](https://github.com/storytold/photocraft/commit/c4416cfd01932d0888bd575a0045b216765f5245) ·
  [Banded classifier](https://github.com/storytold/photocraft/commit/76ad52bf47edbf097e7b33687ef30f27c5bde305)
- **Deduplicate Unicode names and source identity.** VectorCraft avoids
  truncating PSD names inside a surrogate pair. Omuse's vendored PSD writer
  serializes whole names through `UnicodeString` under the export name bound
  and already has a typed Unicode-name fixture. Keep boundary emoji checks
  in the existing external-reader plan. RAWmakase's new root-spelling match
  handles catalog aliases and Windows prefixes. Omuse explicitly imports
  sources with canonical paths and embedded bytes and has no equivalent
  synchronized-root catalog. Retain path-alias fixtures for future explicit
  relink work.
  [Unicode boundary](https://github.com/storytold/vectorcraft/commit/b73a880b3cb19efbc659a8af0bcc8836d452624b) ·
  [Catalog source/tests](https://github.com/pch/rawmakase/commit/284b385b8825cc1c46a5550d93b8d8b5967d7a2a)

Root terms remain PhotoCraft/VectorCraft MIT OR Apache-2.0 and RAWmakase MIT.
The proposed PDF route would add parser, font and cache responsibilities.
PhotoCraft uses craft-pdf/Hayro from its pinned shared tree. That external
implementation and its transitive notices need a separate audit before reuse.
Clear rights for embedded font extraction and fixtures independently.
VectorCraft's release workflow now bundles regenerated contributor credits, a
packaging change that leaves the published release records stable. Omuse already
retains third-party notices and provenance. No source, dependency or asset was
adopted in this review.

## Daily review — 8 November 2026

All six sources received fresh checks. The four accessible repositories have
exact main and ref comparisons, changed-branch counts, categorized source,
tests, dependency, workflow, documentation and packaging inventories, and
paginated metadata. Coverage totals 120 collections, 195 pages and 92 release-asset
lists. Triage selected 251 topic headings. Closed metadata overlaps from
6 November and heading triage starts 7 November. Live pages can change while read. The source review uses targeted implementation
and test hunks from 14 saved patches. Complete historical reviewed heads stay
at their previous values. Local evidence is in
`Omuse-release-evidence/upstream-watch-2026-11-08`.

| Source | Fresh evidence and publication boundary |
| --- | --- |
| OmaPhoto | Main `4c7d98b` has zero new commits or changed paths, one branch and five tags. Public notes and assets are stable. AppImage and OmaStore remain proposals. [Source](https://github.com/ZacharyZhang-NY/OmaPhoto) · [1.4.5](https://github.com/ZacharyZhang-NY/OmaPhoto/releases/tag/v1.4.5) |
| PhotoCraft | Main `f27b78a` adds 777 commits across 424 paths, with 368 branches and 24 tags. Public 0.21.0 and its 55 asset records are stable. The tag has eight commits outside main; main has 960 outside the tag. Selected current fixes are merged source beyond the tag. The commit count includes older work merged today. [Source](https://github.com/storytold/photocraft/tree/f27b78a75c3aef74e4c62f66a5389dfd461976a9) · [0.21.0](https://github.com/storytold/photocraft/releases/tag/v0.21.0) |
| VectorCraft | Main `ff9deee` adds 26 commits across 84 paths, with 546 branches and 25 tags. Public 0.22.0 and its 52 asset records are stable, with nine tag-side and 161 main-side commits. The selected dialog-key, offset and preference changes are merged source. [Source](https://github.com/storytold/vectorcraft/tree/ff9deee46d1c59dc9ecef0b668c25e57cd80b55e) · [0.22.0](https://github.com/storytold/vectorcraft/releases/tag/v0.22.0) |
| RAWmakase | Main `016b07e` adds 15 commits across 63 paths, with five branches and 38 tags. Public 0.4.12 and its 23 asset records are stable. NTFS, gain-map input, lossy JPEG XL and broader macOS HDR views inspected here are on main, 54 commits beyond that tag. [Source](https://github.com/pch/rawmakase/tree/016b07e7a1728b91ee054b45269b3d911895dae0) · [0.4.12](https://github.com/pch/rawmakase/releases/tag/v0.4.12) |
| Omastrator | Fresh source HTML/API still return 404. Product 0.3.2, release notes 0.3.6 and both package response headers identifying 0.3.6-1 are stable. The historical successful source review is retained. [Repository](https://github.com/iretonsean/Omastrator) · [Product](https://seanireton.com/omastrator) · [Notes](https://seanireton.com/omastrator/releases) |
| Tenzen | Product, journal pages 1–2, downloads, Linux, legal, deployment and tracked editorial content are stable. Latest JSON remains 0.1.26 with the same six targets. All 792 component records and the notice JSON are unchanged. The checked pages provide no public app source or matching release notes. The Ubuntu 24.04 baseline remains a first-party claim. [Latest JSON](https://tenzen.studio/api/v1/vector-studio/releases/latest) · [Journal](https://tenzen.studio/blog/) · [Notices](https://tenzen.studio/legal/notices/vector.json) |

All existing tags, release notes and asset records are stable. Captured-head VectorCraft CI and corpus checks succeeded, as did RAWmakase CI
and CodeQL. PhotoCraft CI was in progress and SonarCloud pending.
The review executed no upstream or Omuse code, tests, installers, models or
providers. Full discussions, most implementation bodies and external dependency
sources remain outside this targeted review.

### Ranked refinements of existing work

1. **Investigate SMB visibility within existing Q06 save qualification.**
   PhotoCraft main creates its temporary flat file without a leading dot and
   recognizes old and new leftover names strictly. Its source explanation
   connects a server's dotfile policy with a hidden flag that can survive
   rename. Omuse flat exports use dot-prefixed siblings. Projects use a
   separate private wrapper with an inner package and already have metadata
   preservation and durability results. Qualify both paths on the existing
   disposable two-client SMB fixture. Check destination visibility and DOS
   attributes from each client after new save, replacement and interrupted
   publication. Only consider a name or metadata change after reproducing the
   behavior. Preserve exclusive creation, recovery and cleanup boundaries.
   **High reliability value, small fixture effort, medium metadata and
   filesystem risk, strong fit.**
   [Save fix and tests](https://github.com/storytold/photocraft/commit/fc94ac59e2639130908ef6fc6e7839ae1b88750a) ·
   [Strict leftover names](https://github.com/storytold/photocraft/commit/489d994524ef56ed610362b2389271f035d04b15)
2. **Adopt keyboard boundary fixtures in Q01/Q06.** VectorCraft main records
   which dialog or command surface a held Enter/Escape started on. Its tests
   cover held Enter reopening Move, held Escape closing an inner panel,
   command search, rejected fields and normal repeated newlines. Omuse's
   keyboard paths use GPUI actions and key events, with dialog generations,
   focus and stale-job checks. The inspected root handler has no general
   held-key transition check. Exercise key down, repeat, release and a fresh
   press through command search → transform → canvas, an inner popup and
   multiline text. Require one commit and one Undo step, stable focus and no
   effect from a late repeat on the next surface. Add a guard only if these
   fixtures fail. **High keyboard safety value, small-to-medium effort,
   medium focus/IME risk, strong Omarchy fit.**
   [Source and regression tests](https://github.com/storytold/vectorcraft/commit/20f35e4655ffa423b545857812c4f7161219325a)
3. **Investigate explicit mask transfer in P04/Q04.** PhotoCraft main supports
   Move and Copy with a protected occupied target and one history step.
   Omuse already copies a dragged mask and its placement to eligible layers.
   Its core also accepts a move flag, while the GUI passes copy and refuses
   group targets. Start with explicit Move mask and Copy mask actions for
   current supported targets. Preview the affected layer names and require
   explicit replacement when a target has a mask. Reuse document-space
   placement, lock, pixel-budget and no-op checks. Qualify rotated/flipped and
   partial masks, occupied targets, stale drops, Undo/Redo and save/reopen.
   Group targets need their own compositing fixture. **High editing value,
   medium UI/model effort, medium-to-high coverage and replacement risk,
   strong fit in the current Layers panel.**
   [Transfer implementation and tests](https://github.com/storytold/photocraft/commit/911aa4dede1b09b1912ba2551050db37879bfe27)
4. **Qualify NTFS refusal before considering a fallback in Q06.**
   RAWmakase main handles photo-file renames on ntfs-3g with a linked
   placeholder and journal recovery. It documents a remaining race if another
   program replaces the checked file immediately before rename or removal.
   Omuse Linux package publication uses `renameat2` exchange/no-replace and
   export packages use no-replace. Package directories have different
   contracts from a photo-file rename. On a disposable ntfs-3g fixture,
   exercise new package publication, replacement, Save Copy, raster export
   and an existing destination. Keep complete originals and named recovery
   data when a primitive is unavailable. Defer placeholder fallback until a
   design can satisfy the project collision contract. **High external-drive
   value, medium qualification effort, high fallback/concurrency risk,
   useful Linux fit.**
   [Implementation, tests and stated race](https://github.com/pch/rawmakase/commit/4f55d53fbf5441fcdb7059dc93f75eb695ffb23d)

### Smaller editing and engineering lessons

- A new PhotoCraft issue reports nested-SVG tests passing in debug and
  overflowing the stack in its release corpus profile. Keep Omuse's existing
  pre-DOM XML depth plan and add production-profile, subprocess-isolated
  hostile-depth qualification on Linux and Windows. A successful debug run
  cannot close that gate. The report describes upstream behavior and has not
  been reproduced here.
  [Release-profile report](https://github.com/storytold/photocraft/issues/11863)

- PhotoCraft's brush picker reverts only values it still owns, and resets its
  restore point on each opening or preset pick. Its transform test changes X
  while retaining the exact fractional Y. Add these cases to existing
  field/preview ownership and numeric tests, including a concurrent shortcut
  change, Cancel, reopen, an untouched axis and one Undo. Omuse's existing
  draft and numeric infrastructure is the starting point.
  [Brush ownership](https://github.com/storytold/photocraft/commit/8bedbbf5074ad9fb9b7793c2be1d1750332beb16) ·
  [Transform precision](https://github.com/storytold/photocraft/commit/4b3eb2ffd1164997f90fc64ef805e88551a6d106)
- PhotoCraft's eyedropper samples the targeted pixel mask in its current-layer
  modes and keeps image sampling in composite modes. Omuse's picker currently
  reads its composited canvas pixels. Read-only mask inspection already has
  separate ownership. Investigate an explicit **Sample mask value** action in
  the mask workflow after transfer qualification. Test transformed placement,
  outside coverage and brush colour semantics. Keep it separate from ordinary
  image sampling. [Mask sampling source and fixtures](https://github.com/storytold/photocraft/commit/c392cb8cdfd71d6e0a9b12aac461693b26b3718b)
- VectorCraft's offset contour index matches its serial scan in synthetic
  tests, including nonfinite boxes, negative offsets and joins. Omuse's
  bounded offset uses normalized boolean geometry and a stroke ring, so that
  index has no matching hot loop here. Defer until an Omuse profile identifies
  a comparable cost. Its recovery-folder validation probes actual operations
  before accepting a setting. Omuse already reports recovery ownership and
  I/O failures; extend those tests if a user-selected recovery root is added.
  [Offset source and oracle](https://github.com/storytold/vectorcraft/commit/2e8e8a1909d42a2668ebc3d87779ec675f32eabe) ·
  [Recovery-folder validation](https://github.com/storytold/vectorcraft/commit/104d9562d42cfbccf1d3b5046cfbabc16e808d40)
- PhotoCraft's sandbox memory fix now treats a truncated mountinfo line as
  unreadable. The prior zero-free-memory reports have a source-backed
  refinement. Omuse uses explicit file, pixel and work bounds. Keep
  unavailable, malformed, constrained and confirmed-unconstrained readings
  distinct if adaptive admission is investigated.
  [Source and fixture](https://github.com/storytold/photocraft/commit/5e9eefc3b03e9a5d228b52abc7c52f6bc5b61434)

### HDR roadmap correction and reuse costs

RAWmakase main now opens eligible ISO gain-map JPEG and JPEG XL inputs as a full
HDR master paired with the SDR base. Source fixtures include malformed lengths,
metadata versions, orientation and display-independent decoded light. Its macOS
HDR preview expands from Fit to zoomed regions and comparison views, with
per-slot request identities and cancellation. This supersedes the Fit-only
description recorded on 7 November. Omuse's Camera Raw previews already carry
editor/dialog/layer/selection generations and cancel obsolete work. Retain those
guards. Extend future HDR qualification with source identity, part-of-image and
independent reader oracles after the existing retained SDR/profile work.
[Gain-map input](https://github.com/pch/rawmakase/commit/c250f47cceca5cace4063a365ca0789e70cdccaf) ·
[HDR views](https://github.com/pch/rawmakase/commit/0f4099d5bd53a94e7c1a795fd1972ecf0f9faf58)

Lossy JPEG XL adds exactly pinned `jixel 0.5.7`, with selected SIMD features and
independent `jxl-oxide` decoder tests. Defer this codec until Omuse's existing
precision and colour pipeline has the required qualification. Root source
terms remain PhotoCraft/VectorCraft MIT OR Apache-2.0 and RAWmakase MIT. Font,
icon, model, reference-image and codec rights require their own review before
reuse. Existing component notices and an upstream integration establish no
provider entitlement or permission to redistribute unrelated assets.
[Codec source/tests](https://github.com/pch/rawmakase/commit/a826e80fd9a4204d25834cc5116e0c8c9e1072c7) ·
[PhotoCraft terms](https://github.com/storytold/photocraft/blob/f27b78a75c3aef74e4c62f66a5389dfd461976a9/LICENSE-MIT) ·
[VectorCraft terms](https://github.com/storytold/vectorcraft/blob/ff9deee46d1c59dc9ecef0b668c25e57cd80b55e/LICENSE-MIT) ·
[RAWmakase terms](https://github.com/pch/rawmakase/blob/016b07e7a1728b91ee054b45269b3d911895dae0/LICENSE)

## Daily review — 7 November 2026

All six sources were checked independently. Four public Git repositories were
reachable. The review includes exact main and tag ranges, ref and changed-branch
inventories, paginated issue/PR and release/asset collections, and current
workflow metadata. There are 120 collections across 197 pages,
including 92 release-asset lists. Triage selected 173 topic headings. Closed
metadata overlaps from 5 November. Live pagination can observe concurrent edits. The 17 selected patches include targeted source
and test review. Historic complete reviewed heads are retained. Local evidence
is in `Omuse-release-evidence/upstream-watch-2026-11-07`.

| Source | Fresh evidence |
| --- | --- |
| OmaPhoto | Main `4c7d98b` has zero changes, one branch and five tags. All five release notes and asset lists match the prior check. AppImage and OmaStore remain open proposals. [Source](https://github.com/ZacharyZhang-NY/OmaPhoto) · [1.4.5](https://github.com/ZacharyZhang-NY/OmaPhoto/releases/tag/v1.4.5) |
| PhotoCraft | Main `f68e227` adds 308 commits across 279 paths, with 368 branches and 24 tags. New 0.21.0 has 55 asset records. The tag adds 1,156 commits across 688 paths from 0.20.2, with eight tag-side and 183 main-side commits across the divergence. The tag includes the sparse matte, binary Remove dilation and mixed PDF work reviewed on 6 November. [Source](https://github.com/storytold/photocraft/tree/f68e227026701cf24e0e182530694240e2d3cfe4) · [0.21.0](https://github.com/storytold/photocraft/releases/tag/v0.21.0) |
| VectorCraft | Main `2908e6f` adds 137 commits across 206 paths, with 546 branches and 25 tags. New 0.22.0 has 52 asset records. The tag adds 1,207 commits across 461 paths from 0.21.1, with nine tag-side and 135 main-side commits across the divergence. The tag contains the selected SVG clip union, region, linearRGB, text-length and Find Font changes from 6 November. [Source](https://github.com/storytold/vectorcraft/tree/2908e6f9f8b93e9387cbbbe0df5e54d41f5fbdf7) · [0.22.0](https://github.com/storytold/vectorcraft/releases/tag/v0.22.0) |
| RAWmakase | Main `509dda0` adds 28 commits across 164 paths, with three branches and 38 tags. Public 0.4.12 and its 23 assets are stable. HDR work inspected here is on main, 39 commits past that release. [Source](https://github.com/pch/rawmakase/tree/509dda0498c4719174a9f44d4dee1b58a798c592) · [0.4.12](https://github.com/pch/rawmakase/releases/tag/v0.4.12) |
| Omastrator | Source HTML and API still return 404. Product 0.3.2, release notes 0.3.6 and package header names 0.3.6-1 remain stable. Source mapping and runtime remain unverified. [Repository](https://github.com/iretonsean/Omastrator) · [Product](https://seanireton.com/omastrator) · [Notes](https://seanireton.com/omastrator/releases) |
| Tenzen | Latest JSON remains 0.1.26 with the same six platform/architecture targets. Vector product, journal pages 1–2, downloads, Linux, legal, deployment and tracked editorial content remain stable. The 792 component entries and notice JSON are byte-stable. Public app source, matching release notes and desktop qualification remain unestablished. [Latest JSON](https://tenzen.studio/api/v1/vector-studio/releases/latest) · [Journal](https://tenzen.studio/blog/) · [Notices](https://tenzen.studio/legal/notices/vector.json) |

All earlier release notes, asset records and tag objects are unchanged.
Captured-head CI and CodeQL succeeded for RAWmakase. PhotoCraft and VectorCraft
CI were in progress. These are upstream workflow observations. Package signatures and runtime were outside the review.

### Ranked follow-through

1. **Adopt the PSD evidence pattern in Q04/Q06.** PhotoCraft 0.21.0's PSD
   recipe runner pins the input bytes and retains the exported candidate plus
   its hash when a later check fails. It labels external-editor checks
   separately. Omuse has provenance-pinned high-depth inputs and synthetic
   independent-reader checks. Its 0.12 record still has external PSD fixture
   cases that returned early. Add a manifest for one independently authored
   layered fixture and one retained 16-bit fixture. Record source, build and
   output hashes, alpha/ICC/mask checks and an explicit external-editor verdict
   for each candidate. Include a forced reopen failure to verify the candidate
   and its diagnostics survive. **High compatibility benefit, small-to-medium
   effort, low integration risk, strong fit.**
   [Source and tests](https://github.com/storytold/photocraft/commit/146d49f5a28ef47ece6b6e1cb36a012db3a26cce)
2. **Investigate bounded PSD read-at within Q02/Q04.** The tagged PhotoCraft
   path checks a single open handle and feeds PSD/PSB through a read-at source;
   layers and masks use bounded row bands. The release note for the new
   streaming PR covers a broader initial scope. Its final rescope adds
   flat scanline EXR to the existing PSD reader. Omuse checks the fixed
   header and caps the input at 512 MiB, or 64 MiB for high depth, before
   reading the file into a buffer. It also limits decoded dimensions and work.
   Measure input, output and scratch peaks separately on the same valid and
   hostile corpus. Prototype one 8-bit layer codec with bounded bands and
   cancellation only if measurements justify it. Test a changed file across
   preflight, mid-band cancel and output equality. Differentiate a format cap
   from measured memory pressure in any new diagnostic. **High potential
   benefit, medium-to-large effort, high parser and I/O risk, strong fit.**
   [Tagged read-at source](https://github.com/storytold/photocraft/blob/v0.21.0/crates/io/src/lib.rs) ·
   [Tagged PSD bands](https://github.com/storytold/photocraft/blob/v0.21.0/crates/io/src/psd_import.rs) ·
   [EXR scope](https://github.com/storytold/photocraft/blob/v0.21.0/docs/streaming-io.md) ·
   [Memory refusal tests](https://github.com/storytold/photocraft/commit/20c0d65342ba7731e74949705fb9efaaa356df9c)
3. **Investigate clearer long-open feedback in Q02/Q06.** VectorCraft main
   waits about 400 ms before showing an indeterminate job with its file name.
   Cancel discards the eventual result while the reader exits; Continue in
   Background hides the panel. Omuse already has background open, visible
   status and Cancel/Esc. Its tests guard artwork identity, late publication
   and repeat decoder admission. First test an accessible filename on the
   existing status row, with a controlled slow import, modal collision and
   dirty close. Measure whether the actual decoder stops at each boundary.
   Preserve the single in-flight slot and safe edit rules. **Medium usability
   benefit, small UI effort, medium focus/state risk, strong fit.**
   [Progress and tests](https://github.com/storytold/vectorcraft/commit/4333c5803386d03e553f1e6d17c190f42866bd61)
4. **Investigate an HDR master contract in P11 after SDR profile export.**
   RAWmakase main now renders supported recipes to a bounded linear f32
   ProPhoto master above graphics white and retains an SDR rendition. This
   supersedes the blanket main-branch refusal recorded on 6 November.
   Unsupported recipes and source encodings still have explicit refusal.
   Selected TIFF, PNG, JPEG XL and AVIF paths can retain imported HDR light.
   TIFF and gain-map JPEG have source tests. The EDR presentation path is
   macOS Fit view only, with SDR fallbacks. Omuse has retained 16-bit SDR,
   proofing and ICC-tagged sRGB exports. Its bounded arithmetic cannot carry
   this master. After the existing destination-ICC work, define an opt-in
   versioned float master and SDR rendition. First qualify a generated linear
   ramp with 1×/2×/4× white through save/reopen and an independent TIFF reader.
   Defer gain maps, extra codecs and compositor/display claims until each has
   its own oracle. **High specialist benefit, large effort and schema/display
   risk, good fit as a staged colour feature.**
   [HDR master](https://github.com/pch/rawmakase/commit/d42ea6c5f146b1df315b1e0a61b9f78c1329ff60) ·
   [Imported HDR](https://github.com/pch/rawmakase/commit/18ba71502bd5a8b4706d7fe8e819f4ac00466f42) ·
   [TIFF](https://github.com/pch/rawmakase/commit/9a70b455d453a8129cf42a713e66e081c4c80956) ·
   [Gain-map JPEG](https://github.com/pch/rawmakase/commit/1a26e7bdf029dfe416ccd3eaa1a32e99a3cc59bc) ·
   [EDR](https://github.com/pch/rawmakase/commit/7e18931915f1bc9caab26e625a0b4586461ee897)

### Other qualification notes

- Recent 0.21.0 reports describe a PSD/PSB refusal and zero available memory
  in a Fedora Flatpak. They are open reports. If Omuse ever adds adaptive
  admission, exercise real low-memory, missing/unreadable readings and fixed
  format caps separately with deterministic fixtures. Keep the current
  allocation bounds. [PSD/PSB report](https://github.com/storytold/photocraft/issues/11715) ·
  [Flatpak report](https://github.com/storytold/photocraft/issues/11720)

- PhotoCraft's tagged no-op filter fix seeds dialog controls from saved values.
  Add a no-edit reopen/Apply fixture to existing adjustment checks where the
  representation is comparable. Its main-branch pinned Crop bar uses a shared
  crop action. Omuse already offers crop controls and Enter/Esc. Defer an extra
  bar unless a usability session identifies a reach or focus problem.
  [Filter source](https://github.com/storytold/photocraft/commit/805d238a9780721eae435d7cea75caaf000d1808) ·
  [Crop source and tests](https://github.com/storytold/photocraft/commit/c7b5373ba8608ca0d90826f8851c19fe2f3cbb7a)
- VectorCraft main aligns SVG text on a path to the authored span. Omuse's
  retained curved text exports as outlines. Add centered and end-aligned spans
  to the existing SVG visual oracle. Live text exchange needs separate font
  and shaping qualification. VectorCraft's stale swatch-file and EPS-count
  tests are useful identity and admission examples. No matching Omuse bug or
  EPS support was established.
  [Text on a path](https://github.com/storytold/vectorcraft/commit/86564528d33a26e92f891cc97b6390b8992edc39) ·
  [Library identity](https://github.com/storytold/vectorcraft/commit/4e11389bf0ca54b1c58116b080db8a37641f86f7) ·
  [EPS admission](https://github.com/storytold/vectorcraft/commit/8c57a65ee0ae477dbb225c097cbe2e75537521b2)
- PhotoCraft's tagged Linux job requires the Vulkan software backend and fails
  on skipped GPU parity tests. Apply the evidence idea to future required Omuse
  fixture jobs by recording which cases exercised the target. Keep software
  Vulkan separate from real GPU and Wayland/XWayland qualification. Existing
  matte, mixed PDF and SVG plans retain priority and remain Omuse proposals.
  [CI change](https://github.com/storytold/photocraft/commit/2ff8f419cb)

PhotoCraft and VectorCraft root terms remain MIT OR Apache-2.0; RAWmakase
remains MIT. Use owned/generated HDR fixtures and independently clear rights
for reference photos, profiles and embedded assets. New HDR paths add codec
and platform dependencies, including a JPEG XL crate and a forked egui
surface path. Keep those costs and transitive notices separate from borrowing
the file-contract idea for native GPUI. This review ran no upstream or app
tests, benchmarks, providers or installers.

## Daily review — 6 November 2026

Fresh independent checks cover six sources. Evidence is in
`Omuse-release-evidence/upstream-watch-2026-11-06`. The four accessible repositories
have exact main and release-tag comparisons, branch/tag inventories and paginated
open/recent issues and PRs, releases and asset metadata, workflow definitions and
captured-head runs. Coverage totals 118 collections, 199 pages and 90 release-asset lists.
The topic inventory selected 440 headings for triage. The selected 14 patches and topic triage are a
targeted source review. Historic complete reviewed heads are retained. Closed
metadata overlaps from 4 November and heading triage starts 5 November. Live
pagination can observe concurrent edits. Workflow records describe upstream
runs. This review performed no app, upstream, provider or installer execution.

| Source | Fresh state and publication boundary |
| --- | --- |
| OmaPhoto | Main `4c7d98b`, one branch and five tags, with zero commits or changed paths. All five public releases retain their notes and assets. The existing outline-shape and installer proposal comparison still applies. [Source](https://github.com/ZacharyZhang-NY/OmaPhoto/tree/4c7d98b17f80c3cbaecc17ac75c27af74f2f703b) · [1.4.5](https://github.com/ZacharyZhang-NY/OmaPhoto/releases/tag/v1.4.5) |
| PhotoCraft | Main `7904eee` adds 539 commits across 612 paths, with 368 branches and 23 tags. The new 0.20.2 has 55 assets. Its tag has five release-side commits and 1,028 main-side commits across the divergence. The tag lacks the sparse refinement, bounded square dilation and selectable-text PDF modules or tests inspected on main. [Source](https://github.com/storytold/photocraft/tree/7904eee7610e1ef7c0fd65384170ff1545af55fd) · [0.20.2](https://github.com/storytold/photocraft/releases/tag/v0.20.2) |
| VectorCraft | Main `f3d9970` adds 366 commits across 454 paths, with 546 branches and 24 tags. The new 0.21.1 has 52 assets. Its tag has five release-side commits and 1,201 main-side commits across the divergence. The checked tag files lack the selected clip-union, filter-region, linear-light gradient, text-length and Find Font refresh implementations or tests. [Source](https://github.com/storytold/vectorcraft/tree/f3d9970f690fdc1a018980b00fc68863efb3f006) · [0.21.1](https://github.com/storytold/vectorcraft/releases/tag/v0.21.1) |
| RAWmakase | Main `ecd2c62` adds 55 commits across 153 paths, with four branches and 38 tags. The new 0.4.12 has 23 assets and is 11 commits behind main. The tag contains the checked colour-export, thumbnail and timestamp-only edit-retention changes. HEIC appears in the published notes with platform-specific decoder requirements. [Source](https://github.com/pch/rawmakase/tree/ecd2c62f9f5736f6d4c833d695ddf4878b88d722) · [0.4.12](https://github.com/pch/rawmakase/releases/tag/v0.4.12) |
| Omastrator | Public source HTML and API still return 404. The prior successful source baseline remains. Fresh product text says 0.3.2, notes say 0.3.6 and package response headers name 0.3.6-1. The source mapping and runtime are unverified. [Repository](https://github.com/iretonsean/Omastrator) · [Product](https://seanireton.com/omastrator) · [Notes](https://seanireton.com/omastrator/releases) |
| Tenzen | Latest JSON advances 0.1.24 → 0.1.26 with the same six platform and architecture targets. Product, journal pages 1–2, download, Linux, legal and linked editorial/deployment text remain stable. The Vector notice input metadata changed while all 792 component records stayed identical. The observed pages contain no matching Vector release notes or public application source. Ubuntu 24.04 remains an advertised baseline. [Latest JSON](https://tenzen.studio/api/v1/vector-studio/releases/latest) · [Journal](https://tenzen.studio/blog/) · [Notices](https://tenzen.studio/legal/notices/vector.json) |

Existing public tag objects, release notes and asset metadata remain unchanged.
The new PhotoCraft and VectorCraft releases each add 23 asset names, including
detached Linux signatures, a signing-key file, signed checksum metadata and OCI
manifest metadata. Their workflows pass the Linux signing key and the release
lists show the outputs. Omuse already verifies public checksums and exact package
contents. Defer a signing change until a release-security review can specify key
ownership, trust distribution, rotation and independent verification.
[PhotoCraft workflow](https://github.com/storytold/photocraft/blob/v0.20.2/.github/workflows/release.yml) ·
[VectorCraft workflow](https://github.com/storytold/vectorcraft/blob/v0.21.1/.github/workflows/release.yml)

Captured-head CI succeeded for PhotoCraft, VectorCraft and RAWmakase. RAWmakase
CodeQL succeeded and its Triage run was skipped. OmaPhoto's released-head
workflow remained successful. These are API observations.
The tag-to-tag diffs span 5 commits and 460 paths in PhotoCraft, 5 and 672 in
VectorCraft, and 235 and 680 in RAWmakase. PhotoCraft and VectorCraft use release
snapshot history, so ancestry alone cannot place a feature in the shipped tree.
The selected implementations above were checked against specific tag files and
symbols. Package payloads, signatures and runtime remain unverified.

### Ranked refinements of existing work

1. **Investigate bounded matte refinement in Q02/Q06.** PhotoCraft's main branch
   skips constant tiles with sufficient halo, batches active regions and drops
   partial results when cancelled. It has dense-oracle fixtures for unaligned
   edges and cancellation after a batch. Omuse already runs subject refinement
   off the UI thread and guards stale publication. Its guided filter still uses
   dense scratch planes on a bounded proxy, emits a full-size mask and lacks
   kernel cancellation. Measure scratch peaks and Cancel latency first. Compare
   any regional kernel with the current dense output on hair, cropped subjects,
   holes and unaligned edges, preserving border behavior and Keep/Undo. Count
   the final dense mask separately. **High benefit, medium effort, medium
   numerical and cancellation risk, strong fit.**
   [Refinement source and tests](https://github.com/storytold/photocraft/commit/a38e544faf19f46636f3026d7889a73e584a4d23)
2. **Investigate mixed photo/vector PDF in V07.** PhotoCraft main keeps an eligible
   top run of visible text and shapes as vectors over a raster backdrop. Its
   outlined glyphs get a separate extraction layer with Unicode mapping and a
   bounded Type 3 font. Omuse already exports single vector scenes as PDF,
   including outlined text and Pad gradients, and has an independent Poppler
   fixture. Mixed and multipage content exports currently use raster pages.
   Prototype one mixed page and verify paint order, transparency and backdrop
   fidelity with an independent renderer. Qualify optional searchable text
   separately with Unicode, RTL, hidden text and unsupported effects. Explain
   fallbacks at export and keep the editable project master. **High benefit,
   medium-to-large effort, medium-to-high fidelity and disclosure risk, strong
   fit.** [Export implementation and tests](https://github.com/storytold/photocraft/commit/0a9717fa64a62376721ef43400125c5e6eb65862)
3. **Investigate explicit 16-bit export profiles in P11/Q04.** RAWmakase 0.4.12
   includes Adobe RGB (1998) and ProPhoto RGB export. The source tests inspect
   independent profile readback, saturated greens, metadata, watermarking and
   format refusal. ProPhoto is restricted to 16-bit TIFF. Omuse already has
   sRGB, linear-sRGB and Display P3 working spaces plus monitor/proof ICC
   handling. Its 16-bit PNG/TIFF export composites in sRGB and embeds the
   canonical sRGB profile. Test an explicit destination transform before
   sRGB gamut clipping, keeping default exports, alpha, cancellation and atomic
   publication. Independently verify out-of-sRGB patches, neutral ramps, ICC
   bytes, EXIF consistency and quantization. **High value for print and
   interchange, medium-to-large effort, high colour-correctness risk, strong
   fit.** [Export and tests](https://github.com/pch/rawmakase/commit/3f9b435fca179850aa66d9b0be926d0abbbb8241)
4. **Investigate one SVG clip expansion in V06/Q04.** VectorCraft main tests
   sibling clip shapes as a union after applying each child's fill rule. Omuse
   already retains a single local user-space compound clip and refuses
   multiple children, nested clips and object-bounding-box clips. Start with
   two user-space siblings with mixed winding, overlap and a hole. Compare
   editable import, save/reopen and export with an independent SVG raster
   oracle and enforce the existing geometry budget. Defer nested and
   object-bounding-box clips, filter/mask-region semantics, linear-light
   gradient conversion and broader text-length layout pending separate
   fixtures and warning behavior. **Medium-to-high exchange value, medium
   effort, medium geometry risk, strong shared-canvas fit.**
   [Clip union](https://github.com/storytold/vectorcraft/commit/446c3f071ffe5d06c18ed29d878458f8ffd98f5c) ·
   [Filter/mask regions](https://github.com/storytold/vectorcraft/commit/f08381df8dfacf1d118d61744b1cfeddb57a2d40) ·
   [Gradient approximation](https://github.com/storytold/vectorcraft/commit/427ec0017c16d51bb4be279a38c9df98a5f56749) ·
   [Text-length fitting](https://github.com/storytold/vectorcraft/commit/8236a8e006d4e10189026b5b4dfb437de62cd45e)

### Smaller lessons and decisions

- **Keep open reports in the qualification backlog.** The blank-reopen and SMB
  metadata reports add useful checks to existing save fixtures. Reopen and
  compare actual rendered pixels as well as layer lists. On the existing
  two-client SMB fixture, observe visibility and metadata from both clients.
  An open feathered-mask damage fix suggests testing brush updates at and past
  the radius boundary. These are upstream reports or proposals.
  [Blank reopen](https://github.com/storytold/photocraft/issues/11590) ·
  [SMB visibility](https://github.com/storytold/photocraft/issues/11624) ·
  [Mask-damage PR](https://github.com/storytold/photocraft/pull/11531)

- **Adopt fixture ideas within existing photo-quality work.** Add cropped
  subjects, detached head/hair, nearby distractors and low-contrast boundaries
  to the current matte holdouts. The separate square-dilation optimization
  belongs to PhotoCraft's binary Remove target. Omuse's circular selection
  growth and texture-patch search have different semantics. Keep any future
  separable kernel tied to its own dense oracle and measured profile.
  [Subject fixtures](https://github.com/storytold/photocraft/commit/a3c0b7258c16b312b51bca82904be413bbafda8f) ·
  [Square dilation](https://github.com/storytold/photocraft/commit/f127459ca3cf1f6c33aa29f06497af3d75711135)
- **Refine the planned font audit.** VectorCraft refreshes replacement warnings
  after artwork changes, including unlocking skipped text and resolving a
  stand-in style. Add revision-aware warning refresh and Undo to the existing
  current-page font audit/repair plan. Omuse's existing fallback indicators and
  audition remain the starting point. Compact tracing, font replacement and
  batch trace findings from 5 November remain proposals here. Their exact
  upstream commits are outside the new release tag history.
  [Find Font warning tests](https://github.com/storytold/vectorcraft/commit/fdde506ec7e7a8b4f6a29b5fdfd608d61d2cfedb)
- **Defer network RAW previews until there is a library import need.** The
  published path reduces read traffic on eligible files. The selected
  implementation can allocate a zero-filled buffer sized to the entire RAW
  (up to 4 GiB). Omuse already uses a bounded background thumbnail queue and
  validates imported library assets by SHA-256. For a future browse-only RAW
  preview, cap bytes read and allocated independently, recheck source identity
  and measure I/O, RSS and Cancel on small and large fixtures. Use the existing
  RAW decoder for development. [Worker policy](https://github.com/pch/rawmakase/commit/11bc936da4eaa9d3310f5a30b3e80d0f7d493ef7) ·
  [Embedded preview reader](https://github.com/pch/rawmakase/commit/469135d7993f21218caa1a9c336894ae9ba9dbad)
- **Keep save and HDR checks scoped.** RAWmakase 0.4.12 now preserves an edit
  across a timestamp-only change using size plus prefix hash. Keep Omuse's
  full-content validation and add metadata-only and changed-tail cases to
  existing save/source holdouts. Later main protects unreadable edit history
  and explicitly refuses unsupported HDR-on recipes. Preserve the boundary
  between retained SDR precision and HDR. [Source identity](https://github.com/pch/rawmakase/commit/ff8839f35e49f84c371727a1583a2bffb4c9153b) ·
  [HDR and history protections](https://github.com/pch/rawmakase/commit/5537fc63ad1261aec2f2699ae9937e4b8e1856a6)

PhotoCraft and VectorCraft retain MIT OR Apache-2.0 root terms. RAWmakase retains
MIT. The RAWmakase profile notice identifies two exact Compact-ICC-Profiles
files under CC0 1.0. Verify provenance and hashes for any proposed profile and
keep font rights, transitive notices, `lopdf` parser footprint and codec or
model redistribution separate. Existing HEIC admission and model quality/rights
gates remain. None of this changes Omuse's Rust/GPUI canvas, gpui-omarchy themes,
project format, runtime or release. [PhotoCraft manifest](https://github.com/storytold/photocraft/blob/7904eee7610e1ef7c0fd65384170ff1545af55fd/Cargo.toml) ·
[VectorCraft manifest](https://github.com/storytold/vectorcraft/blob/f3d9970f690fdc1a018980b00fc68863efb3f006/Cargo.toml) ·
[RAWmakase license](https://github.com/pch/rawmakase/blob/v0.4.12/LICENSE) ·
[Profile provenance](https://github.com/pch/rawmakase/blob/v0.4.12/licenses/Compact-ICC-Profiles-CC0.txt)

## Daily review — 5 November 2026

Research only. Fresh independent checks cover all six sources. Evidence:
`Omuse-release-evidence/upstream-watch-2026-11-05`. Four accessible repositories:
all heads/tags, exact main commit/path/tree/configuration/category inventories,
changed/new branch counts, paginated open/recent issues/PRs, every release's asset
metadata, workflow-definition records and captured-head runs. **115 collections /
191 pages / 87 release-asset collections**; all returned ids unique. Open lists
use created-ascending order; closed updates overlap from3November, heading triage
from4November. Source review is targeted: **13 saved patches**, selected
implementation/test hunks and **245 topical headings** with selected excerpts.
Most full source/branch/discussion content remains unreviewed; historic complete
reviewed heads stay unchanged. No application/upstream code or tests executed,
installer/release-asset/model payload downloaded, provider call, implementation,
installed-app or publication change.

| Source | Fresh state and publication boundary |
| --- | --- |
| OmaPhoto | Fresh [HTML/API/Git](https://github.com/ZacharyZhang-NY/OmaPhoto) accessible; [`4c7d98b`](https://github.com/ZacharyZhang-NY/OmaPhoto/tree/4c7d98b17f80c3cbaecc17ac75c27af74f2f703b) unchanged, zero commits/paths, one head/five tags. All five release notes/assets and proposal comparison unchanged;1.4.5 six assets including checksums. No new gap. |
| PhotoCraft | [`8e9277e2`](https://github.com/storytold/photocraft/tree/8e9277e20e8d5185ed4259908022a719a647237e): **185 commits / 150 paths**,364 heads/22 tags,22 changed/new heads inventoried. Public [0.20.1](https://github.com/storytold/photocraft/releases/tag/v0.20.1)/32 assets unchanged; main489 commits later. Selected picker, recovery-path, blob-budget and post-save identity fixes are merged unreleased code. Passing a Linux signing key in source is not evidence that published packages were newly signed. |
| VectorCraft | [`1fc630e6`](https://github.com/storytold/vectorcraft/tree/1fc630e69753e5d76bf24552c31f475cdd0f3615): **507 commits / 460 paths**,539 heads/23 tags,22 changed/new heads inventoried. Public [0.21.0](https://github.com/storytold/vectorcraft/releases/tag/v0.21.0)/29 assets unchanged; main835 commits later. All six selected trace/font/thumbnail references are merged unreleased code. Initial batch-trace core command has moved to a Document Tools add-on; current implementation inspected separately. |
| RAWmakase | [`659cd6fb`](https://github.com/pch/rawmakase/tree/659cd6fb50db58147322064c5f1fe723e0a6cdda): **82 commits / 519 paths**,three heads/37 tags,one changed head inventoried. Public [0.4.11](https://github.com/pch/rawmakase/releases/tag/v0.4.11)/23 assets unchanged; main191 commits later. Much of the path count is module moves and typed-cancel/local-crate refactoring, not519 new features. Auto-CA and work-policy/task references are later main. |
| Omastrator | Fresh [source HTML/API](https://github.com/iretonsean/Omastrator) still404; historical successful review retained, no cached substitution or repeated alert. [Product](https://seanireton.com/omastrator)0.3.2/[notes](https://seanireton.com/omastrator/releases)0.3.6/HEAD-only package names0.3.6-1 unchanged; source mapping, package contents and runtime unverified. |
| Tenzen | Fresh [latest JSON](https://tenzen.studio/api/v1/vector-studio/releases/latest) advances **0.1.23→0.1.24**, same six platform/architecture targets. Product, journal pages1–2, download/Linux, six legal pages, enterprise/trust/deployment text, tracked Capture article and792-entry [Vector inventory](https://tenzen.studio/legal/notices/vector.json) unchanged. No attributable new Vector workflow, release-note mapping or public app repository. Ubuntu24.04 deployment claims do not qualify Arch/Linux runtime. |

All old public notes/assets/tag objects unchanged. Captured PhotoCraft core CI,
Sonar and packaging passed; Vector core CI in progress/Sonar pending/corpus passed;
RAW core CI/CodeQL passed with separate triage rows; OmaPhoto old released-head
Release succeeded. Workflow definitions include disabled/historical records and
the run lists cover captured heads, not every historical run. Direct public REST
was used for definitions because the connector excludes that endpoint. Pagination
is live/non-atomic; no new ongoing monitor failure or desktop qualification.

### Ranked refinements of existing work

Reliability, XML-depth, retained precision, PSD/feather memory, HEIC admission,
SVG clipboard and enclosing-lasso qualification keep their prior priorities.
Delivered0.12 work stays closed; new source evidence is not Omuse implementation.

| Priority / decision | Primary evidence and actual Omuse support | Concrete next step / benefit, effort, risk and fit |
| --- | --- | --- |
| **1 · Investigate Q02/V05 compact, deterministic trace work** | VectorCraft's [u32 region storage/reference tests](https://github.com/storytold/vectorcraft/commit/63b8c88168973e50325df48a063e12fcc3e3a95c) and [chunked fitting/order/refusal tests](https://github.com/storytold/vectorcraft/commit/007e15ad8b8b5f10d06813b9b0e9c90fc5dc300f) follow yesterday's reports. Omuse already traces editable cubics in a background worker with cancellation,4,194,304 working-pixel/work/point limits and retained settings. Its `suppress_speckles` retains `Vec<usize>` per small component and applies replacements from the original labels together; upstream repeatedly merges regions. The algorithms' semantics differ. | First measure Omuse peak allocations/fragmentation and Cancel latency on owned within-contract noisy/transparent/logo fixtures. Investigate a flat compact index arena and reused local scratch **while preserving current simultaneous replacement, tie and transparency rules**. Do not transplant upstream union-find merging or raise limits. Only then investigate a small bounded fitting chunk/worker cap, admitting concurrent scratch/output, preserving scan order and serial geometry/byte oracles, stopping promptly at Cancel/budget refusal. Existing rotation/palette invariance and rare-detail tests remain gates. **High possible memory/responsiveness benefit; medium effort; medium–high result/order risk; strong native trace fit. Upstream2.7×/1.9× claims are not Omuse measurements.** |
| **2 · Investigate Q04/V04 Fonts in this artwork: audit, refresh, explicit repair** | VectorCraft's [family/style replacement rows and UI tests](https://github.com/storytold/vectorcraft/commit/ad7cd71c390a56ae64b56fe4eeab3eafe6ca67ea), [exact-style eligibility/catalog-only lookup](https://github.com/storytold/vectorcraft/commit/31f05d3545b3a7994a221bb8f27a1c406b0b04d9), and current [replacement engine/tests](https://github.com/storytold/vectorcraft/blob/1fc630e69753e5d76bf24552c31f475cdd0f3615/crates/engine/src/cmd/fonts.rs) distinguish listed missing/stand-in faces from valid targets, skip noneditable text and avoid no-op history. Omuse already has fallback/layout warnings, resolved-family reporting, installed-font search and reversible three-font audition on captured UTF-8 selections. No document-wide audit/replace route found; `font_names` is cached for the view lifetime, and raster text engines also cache their font databases. | Begin with a read-only **current-page** requested/resolved family/weight/style/use-count report, including hidden/noneditable and curved text without changing it. Add an explicit replacement preview using installed faces and existing text/inspector controls; preserve unrelated span attributes, show reflow/overflow/fallback and skipped counts, and commit one reversible edit. Prototype **Refresh installed fonts** across GPUI and shaping/font/layout/audition cache generations before exposing it: refreshing chooser names alone is insufficient. Qualify missing styles, aliases/Unicode, mixed spans, stale page/revision, Cancel/no-op Undo, curved-text cached outlines and save/reopen/export. Project-wide lazy-page repair needs a later explicit transaction scope. **High brand/import repair value; medium–large model/UI/cache effort; medium–high font/reflow risk; strong shared-canvas fit without a new workspace.** |
| **3 · Defer V05 batch trace until single-image/preset/export gates pass** | The initial [batch-folder implementation/tests](https://github.com/storytold/vectorcraft/commit/7c04fd8973dc8a4ed377de42f43bad3d67743583) is now [a Document Tools add-on](https://github.com/storytold/vectorcraft/blob/1fc630e69753e5d76bf24552c31f475cdd0f3615/crates/engine/src/cmd/addons/document/batch_trace.rs); current source refuses truncated listings. Omuse has single-image trace review/Keep/Undo, built-in trace presets, editable .omuse/vector export and general content batch export; no bulk-trace queue found. User-defined named trace presets are already a planned V05 task. | After the first two qualification gates, prototype a bounded selected-files queue using snapshots of existing resolved TraceOptions. Keep the active artwork unchanged, process one image at a time and offer review/Keep for staged results, with .omuse masters and optional SVG. Qualify cancelled decode/trace/export, changed/symlinked inputs, truncated directories, repeated basenames and exclusive no-overwrite publication; accurately list completed/failed/cancelled outputs. No second preset store, foreign add-on runtime, broad AI/EPS compatibility or unbounded folder traversal. **Medium repetitive-asset benefit; medium–large workflow effort; high aggregate I/O/state risk; useful but secondary to core quality.** |

### Small correctness lessons and work already covered

- PhotoCraft's [failed-restore recovery errors/tests](https://github.com/storytold/photocraft/commit/fbe7680328d4673e6d6d6ea93b778830f71198cc) now turn yesterday's issue into merged unreleased code. Omuse's `ExchangeError::RollbackFailed` already names previous/staged paths and says the original destination may be absent. Keep lost/externally removed recovery-copy and filesystem failure injection within existing save qualification; no newly missing recovery feature or reproduced Omuse bug. Its [post-save document-id fix/tests](https://github.com/storytold/photocraft/commit/f7f2983f781cb59fa6a9d209343b8ab64da79974) is a future hook/batch identity holdout, not a request to add post-save scripting.
- The [remaining-byte inflation guard](https://github.com/storytold/photocraft/commit/37a01ca8746c121170644a07968d11263ef64407) already has an Omuse counterpart: `load_vector_scene` clamps decompression to remaining cumulative expanded bytes before allocation, with a second-sidecar regression. Preserve it; evaluate other decoder peak allocations within existing budgets rather than transplant a browser/pcraft format.
- [Picker target ownership](https://github.com/storytold/photocraft/commit/c02842e8f57a0101cfbf6ac86cee8bf741455c13) refines current field/presenter stale-target, parent-close and Cancel/one-Undo holdouts. Omuse does not expose upstream's mutable `__dialog`/`__field` routing. Retain gpui-omarchy presentation and3px controls; no same bug established.
- VectorCraft's [large-path thumbnail worker/tests](https://github.com/storytold/vectorcraft/commit/e73f51debc6e55c0dac8fb25b9e4782e3e952fc0) is useful admission/oracle evidence, not a missing bitmap feature: Omuse layer previews sample at most1,024 pixels, cache at most256 small images without retaining source layers, and asset thumbnails already have bounded queues. Measure any future vector thumbnail path before adding another worker. Its font-startup fix does not replace Omuse's existing lazy font loading; the missing piece identified here is explicit refresh and artwork-wide repair.
- RAWmakase [Auto-CA input-domain/cache tests](https://github.com/pch/rawmakase/commit/f54426028214671e809b4648a9b91566c9234bf6) refine the existing calibrated-lens plan: full/source versus reduced/recovered images need distinct analysis identities, even with shared metadata. Omuse currently uses explicit bounded correction settings, not that shared measured-CA cache. No matching regression established. [Work-policy ownership](https://github.com/pch/rawmakase/commit/ba45000dbe32919966a7c01798ed1581a3a8f2f8) and [one-off task handling](https://github.com/pch/rawmakase/commit/48ca4eef29d0caba17a853f538d7d99dafbc1918) refine existing worker/close/status/cancel tests. Typed Cancel wrappers/refactoring do not establish more cancellation checkpoints or speed. Prefer deriving each UI status from its actual job owner; retain GPUI/LibRaw and current outcomes.
- Open PhotoCraft [save-loss proposal](https://github.com/storytold/photocraft/pull/10898) and RAWmakase [timestamp-only save report](https://github.com/pch/rawmakase/issues/870) remain proposals/reports. Existing loss reports, strict source identity, dirty state and local Save Copy remain; do not weaken consistency checks or infer a reproduced Omuse defect.

Fresh root licences remain PhotoCraft/VectorCraft **MIT OR Apache-2.0**, RAWmakase
**MIT**; exact OmaPhoto/current roots retained. VectorCraft changes its shared
craft-libs pin to `9be9a63782298ab59cd9b7a42ee9cba4f42a5ccb`; external implementation/
notice audit is still needed before reuse. Font work should use installed/user-
licensed faces; no upstream font/model/test asset redistributed. Prior4November
RawNIND/libheif/profile rights reviews keep their dated scope. No source,
dependency, decoder/model payload, provider entitlement or release adopted.

## Daily review — 4 November 2026

Research only. All six sources received fresh independent checks before comparison.
Evidence: `Omuse-release-evidence/upstream-watch-2026-11-04`. Four repositories are
accessible today: source/ref/category inventories, paginated open/recent collections,
every release's asset metadata, workflow-definition records and captured-head runs.
Closed updates overlap from 2 November; heading triage starts 3 November. Source
review is targeted: **13 saved patches**, selected implementation/test hunks and
**220 topical headings** with selected excerpts. Most full patches/branch bodies,
discussions, inference internals and model provenance remain unreviewed. Historic
complete-source reviewed heads stay unchanged. No application/upstream code or
tests executed; no installer, release-asset payload or model artifact downloaded,
and no providers called. No implemented-feature, runtime/dependency, installed-app
or publication changes.

| Source | Fresh state and publication boundary |
| --- | --- |
| OmaPhoto | Public [repository](https://github.com/ZacharyZhang-NY/OmaPhoto) HTML/API and bare Git access **restored** after repeated 404; no cause inferred. Main remains [`4c7d98b`](https://github.com/ZacharyZhang-NY/OmaPhoto/tree/4c7d98b17f80c3cbaecc17ac75c27af74f2f703b), **zero commits/paths**, one head/five unchanged tag objects. All five releases' notes/assets match the historic successful snapshot; [1.4.5](https://github.com/ZacharyZhang-NY/OmaPhoto/releases/tag/v1.4.5) has six assets including checksums. Open OmaStore/AppImage PRs remain proposals. Outline-shape request already covered by Omuse; no new feature gap established. |
| PhotoCraft | [`205db62a`](https://github.com/storytold/photocraft/tree/205db62a29842e31703df0fb1e014f0c75a77caa): **304 commits / 373 paths**, 367 heads/22 tags; 54 changed/new branch heads inventoried. New [0.20.1](https://github.com/storytold/photocraft/releases/tag/v0.20.1), **32 assets**, tag resolves to yesterday's captured main `327c4cc8`; current main 304 commits later. Yesterday's SVG paste/buffer/allocator references are now at a public tag. Today's selected save/staging/texture-budget references are later main, not 0.20.1. |
| VectorCraft | [`4338ef75`](https://github.com/storytold/vectorcraft/tree/4338ef75e35e1f92fa89e013a2770ca22cdd5867): **328 commits / 391 paths**, 529 heads/23 tags; 70 changed/new heads inventoried. New [0.21.0](https://github.com/storytold/vectorcraft/releases/tag/v0.21.0), **29 assets**, tag resolves to yesterday's `11862f61`; main 328 commits later. Yesterday's palette-board/presentation references now published; today's enclosing-lasso/caret/culling/entity references are later main. |
| RAWmakase | [`7bd0e614`](https://github.com/pch/rawmakase/tree/7bd0e614babf723581f6b793e6dfa2481261b0f7): **115 commits / 360 paths**, six heads/37 tags; four changed/new heads inventoried. New [0.4.11](https://github.com/pch/rawmakase/releases/tag/v0.4.11), **23 assets**, tag `1ae68629`, main 109 commits later. AI Denoise has moved from yesterday's plan to tag-contained implementation; community-profile catalogue/background work also at this tag. Selected Linux HEIC, file-identity and worker-death fixes are later main. |
| Omastrator | Fresh [source](https://github.com/iretonsean/Omastrator) HTML/API remain404, so current repository review unavailable and successful historical baselines retained. [Product](https://seanireton.com/omastrator)0.3.2/[notes](https://seanireton.com/omastrator/releases)0.3.6/HEAD-only downloads0.3.6-1 unchanged. No package payload/source mapping/runtime qualification. Repeated failure stays quiet. |
| Tenzen | Fresh [latest JSON](https://tenzen.studio/api/v1/vector-studio/releases/latest) advances **0.1.22 → 0.1.23**, same six platform/architecture targets. Product/download/Linux differences are links to [organizations](https://tenzen.studio/enterprise/) and [trust](https://tenzen.studio/trust/); no attributable new Vector editing behavior. Journal pages1–2 and tracked Capture article unchanged. All792 normalized [Vector component entries](https://tenzen.studio/legal/notices/vector.json) unchanged despite changed raw input metadata; legal page count changes concern Photon/Light. Newly linked [deployment brief](https://tenzen.studio/trust/pack/deployment-baseline.md), dated30October, advertises Ubuntu24.04 ARM64/x64 Flatpak/AppImage and user-triggered Vector updates. These are website claims, not Arch/Linux desktop qualification or a public app repository. |

All older public notes/assets and tag objects remain unchanged. PhotoCraft core CI
was in progress, Sonar pending and documentation passed. VectorCraft core CI/corpus
passed, Sonar failed. RAWmakase core CI/CodeQL were in progress. OmaPhoto's old
released-head Release run succeeded. Workflow records include disabled/historical
definitions; captured-head runs are not the entire historical run collection or
Omuse qualification. Live pagination is non-atomic. An initial open-PR capture
returned one duplicate; the affected collection was recaptured in created order
with1,398 unique records/14 pages, retaining the original attempt and diagnostics.
The connector rejects workflow
definition endpoints; direct public REST GET succeeded for all four repositories.
Tenzen's deployment text initially returned403, then200 with the normal research
agent; both attempts retained, no new ongoing monitor failure.

### Ranked refinements of existing milestones

Existing save/precision/XML-depth/PSD-memory/feather/camera qualification stays ahead
of expansion. Yesterday's SVG paste and brand palette board remain planned; public
upstream tags do not implement them in Omuse. Delivered0.12 work stays closed.

| Priority / decision | Primary evidence and actual Omuse support | Concrete next step / benefit, effort, risk and fit |
| --- | --- | --- |
| **1 · Investigate Q04/P02 bounded phone-photo HEIC import** | RAWmakase later-main [Linux libheif adapter](https://github.com/pch/rawmakase/commit/468fee0d96044562f14b8c3e91fff5586ccc757d) opens the system decoder lazily; [follow-up and tests](https://github.com/pch/rawmakase/commit/72ca0011d84eebcc863dadf32025ebcdf127365e) account for auxiliary alpha, repeated coded extents and decoding the checked file. Omuse's explicit image features are PNG/JPEG/WebP/TIFF/GIF/BMP; no HEIC/HEIF adapter found. Existing import already handles colour/orientation, retained16-bit sources, workers/admission and undoable placement. | First specify a supported **SDR primary still-image** subset and prototype metadata/decoder capability admission outside the UI. Use the checked file/bytes consistently; budget coded tiles plus auxiliary images before the native decoder, then enforce decoded size/depth/stride and aggregate memory. Qualify rotation/mirroring/crop once, ICC/nclx colour,10/12-bit→retained16, missing library/plugin, corrupt/truncated/repeated extents, changed files, cancellation and save/reopen/export. Preserve alpha or explicitly refuse unsupported alpha/HDR/gain maps/sequences; upstream dropping alpha is not Omuse's desired contract. Native-plugin memory/stop/shutdown behavior requires a bounded worker/isolation design before default enablement. Keep .omuse and shared canvas. **High direct phone-photo benefit; medium–large effort; high codec/FFI/colour risk; strong native import fit.** |
| **2 · Investigate Q02/Q04 measured PSD export staging/bands** | PhotoCraft later-main [encoded-channel staging and byte comparisons](https://github.com/storytold/photocraft/commit/dbcee2ba476d694b5e59ecdd5324f4dd709dfbac), [per-band cancellation](https://github.com/storytold/photocraft/commit/996a52cb8fc920f3b5883dd8d77d42bfa18d1302) and [commit-point status](https://github.com/storytold/photocraft/commit/26d151d061ded4150d2f7200091228a375742c42) are portable design evidence, not drop-in APIs. Omuse already preflights converted8-bit PSD output (256MiB file/768MiB adapter-work limits), builds a Vec through its older vendored PsdBuilder, stages publication and has a cancellation/publication gate. Its source explicitly permits a bounded codec call to finish before noticing Cancel. | Extend the existing measured PSD-memory task to **export**, measuring copies/retained source/composite/channel/encoded peaks and cancellation during the builder. First establish within-contract fixtures and independent decode/appearance oracles. Investigate a narrow interruptible writer/banded-channel seam, with private scratch bytes/space charged to admission, cleanup and failure/Cancel/late-publication tests. Cancellation must not trigger a second raw encoding pass. Upstream's1GiB staging threshold and in-memory fallback are not Omuse policy: a failed scratch path must not exceed our budget. Keep current byte/semantic contract and publication/old-destination guarantees; no limit increase or new save-fix claim. **High stability/responsiveness benefit; medium–large writer effort; high serialization/disk-lifetime risk; fits existing Q02/Q04 work.** |
| **3 · Investigate V01 whole-object enclosing lasso** | VectorCraft later-main [freehand enclosure and tests](https://github.com/storytold/vectorcraft/commit/bbbce4318f79e32a852f8255c7d3f2de4e0b2ada) check concave boundaries, curve excursions, self-crossing holes, scope/modifiers and cancellation; current source uses neutral `enclosingLasso` id and a bounded loop. Its geometric/no-stroke selection policy differs from Omuse. Omuse already has raster lasso, direct node/object tools and a rectangular whole-object marquee with clipped containment, Ctrl-click and isolation; no freehand whole-vector enclosure route found. | Add an optional mode of existing vector selection/shortcut search on the shared canvas, clearly distinguished from raster-pixel and node selection. Define visible clipped/painted versus geometric enclosure explicitly and retain the existing rectangular marquee policy. Use coarse boxes only to reject candidates; test curved segments between inside anchors and filled regions around lasso holes. Budget gesture samples, candidates/intersections/boolean work; reject invalid/over-budget input without partial selection. Preserve groups/clips/isolation, Shift/Alt semantics, first-Escape rollback, preceding draft edits and selection, then Keep/Undo/save/reopen. **Medium–high crowded-artwork benefit; medium effort; medium–high geometry/scope risk; strong seamless-tool fit.** |

### Denoise, small correctness work and deduplication

- **P08/RAW optional restoration:** [0.4.11](https://github.com/pch/rawmakase/releases/tag/v0.4.11) now contains [RawNIND implementation](https://github.com/pch/rawmakase/commit/46f278ab3084cf2d5bf501f8b836bff0c78ac2f2). The source packs Bayer, provides an X-Trans resampling route, tiles512 with64 overlap and blends the cached result; the pinned graph is31,057,086 bytes. Its provider list is CPU/CoreML, not a Linux GPU capability. Omuse already has local8/16-bit denoise/restoration and opt-in guided masks; its LibRaw adapter returns developed RGB, not this model's mosaic input. **Investigate input-stage/provenance and independent photographic qualification within existing P08; defer implementation until those gates pass.** No inference runtime, model, custom RAW decoder or subscription/provider capability adopted. Upstream real-model tests are opt-in and were not run here; its device timings are not Omuse measurements.
- Rights evidence is more concrete, not automatic approval: fresh pinned [author README](https://github.com/trougnouf/rawnind_jddc/blob/e80fb7b14dc440bba38c01f312fd3cc02deb566c/README.md) declares GPL3 or CC-BY-4.0 weights. [RAWmakase's manifest](https://github.com/pch/rawmakase/blob/7bd0e614babf723581f6b793e6dfa2481261b0f7/crates/rawmakase-inference/src/manifest.rs) chooses CC-BY, pins graph/licence/NOTICE/model-card hashes and declares conversion provenance. Independently review the exact artifact, attribution/change notice and dataset/conversion provenance before any Omuse distribution. Fresh [libheif COPYING](https://github.com/strukturag/libheif/blob/master/COPYING) identifies LGPLv3 library terms; plugins/HEVC distribution and patent rights are separate. Prefer investigating optional system capability; bundling has its own notice/redistribution cost. No models/codecs/profile tables downloaded or reused.
- RAWmakase's [worker-death outcome tests](https://github.com/pch/rawmakase/commit/f65245f7d41696b1371e74947599500b600a36a8) refine existing worker qualification: final-sink panic, dying worker with queued waiters and request-during-failure must each reach a terminal state before a later request restarts. Omuse already reports disconnected workers and bounds active operations; no stranded-job reproduction here. Its [file-version fix](https://github.com/pch/rawmakase/commit/c960d29064cd3b361806bca8f98f0c7e187072f9) is a future cache/load-stage holdout; current `prepare_photo` already wraps open/composition in `read_consistent`. Do not reopen delivered save identity work or replace LibRaw.
- PhotoCraft's [shared texture-budget tests](https://github.com/storytold/photocraft/commit/1b7b56d9f5f6a0893cf20306a6ebb2bd8cf061b5) refine existing global retained/concurrent memory measurements, particularly active/inactive Create pages and hidden windows. Current Omuse tile-byte counters are not GPU-residency telemetry. No measured leak, memory reduction or faster renderer established.
- VectorCraft [compound control-hull culling](https://github.com/storytold/vectorcraft/commit/f0e72fb11acc69904d7c865930b9eea56c350a09) offers a full-path oracle test technique. Omuse already bounds paths by anchors/control points; any member/subpath acceleration needs measured hotspots plus fill-rule/wide-stroke/clip equivalence, not a duplicate bounding-box feature. [Ligature caret tests](https://github.com/storytold/vectorcraft/commit/e1ea0ecad1cd4a2555fbf863c80584f824f21cea) extend existing Q04 language/curved-text coverage (GDEF/fallback, RTL, tracking, variation and vertical placement); this foreign shaping engine is not an immediate GPUI text replacement.
- VectorCraft's [DTD declaration guard](https://github.com/storytold/vectorcraft/commit/c972c15d0fd526e070edb514dd479e4e74a20134) does not justify allowing DTDs: Omuse already uses `allow_dtd:false` and external-entity refusal. Keep the distinct pre-DOM XML-depth work open. Open [boolean-refusal](https://github.com/storytold/vectorcraft/issues/5465) and [trace-memory](https://github.com/storytold/vectorcraft/issues/5462) reports/PRs remain unverified references for current geometry/trace budgets; Omuse already bounds coordinates and work, so no same bug or upstream speed claim established.
- Open PhotoCraft [Flatpak/NTFS save report](https://github.com/storytold/photocraft/issues/11185) and [Windows recovery-path report](https://github.com/storytold/photocraft/issues/11178) refine existing independent portal/filesystem/error-recovery holdouts. No Omuse reproduction or qualification here; an upstream refusal PR is not a portable save fix. Existing Photoshop exchange reports and no-silent-loss controls remain.

Fresh PhotoCraft/VectorCraft roots remain MIT OR Apache-2.0, RAWmakase MIT;
exact root notices/manifests and configuration deltas retained. Every copied file,
font, profile, model or dependency would still need its own attribution and cost
review. No application feature, package, model, dependency or release implemented.

## Daily review — 3 November 2026

Research only. All six sources received fresh independent checks before comparison.
Evidence: `Omuse-release-evidence/upstream-watch-2026-11-03`. Accessible metadata
and every release's assets were fully paginated; exact main/ref/configuration,
changed/new branch counts, tests/workflows/dependencies/docs/packaging inventories
are retained. Source review is targeted: 12 saved patches, selected implementation/
test hunks and 225 topical headings with selected excerpts. Most branch bodies,
discussions, bulk ATN integration/catalogue rows and denoise-plan details remain
unreviewed. Historic full-source reviewed heads stay unchanged. No app/upstream
code/tests, models, installers or providers executed; no runtime/dependency,
installation, publication or implemented-feature changes.

| Source | Fresh state and publication boundary |
| --- | --- |
| PhotoCraft | [`327c4cc8`](https://github.com/storytold/photocraft/tree/327c4cc82e737a3e0af7c147a477126d77525495): **196 commits / 242 paths**, 316 heads/21 tags since 2 November's capture. Public [0.19.0](https://github.com/storytold/photocraft/releases/tag/v0.19.0)/32 assets unchanged; main 267 commits later. Source contains 0.20/0.20.1 release-preparation commits, but no corresponding public release/tag was returned in this snapshot. All five selected references are merged unreleased code. |
| VectorCraft | [`11862f61`](https://github.com/storytold/vectorcraft/tree/11862f61198c8f62c0b22b6c9a331cc5950ac98d): **316 commits / 459 paths**, 464 heads/22 tags. [0.20.0](https://github.com/storytold/vectorcraft/releases/tag/v0.20.0)/29 assets unchanged; main 340 commits later. Selected swatch legend, presentation and command-discovery references are later main. |
| RAWmakase | [`8f82f89f`](https://github.com/pch/rawmakase/tree/8f82f89fe4ac24a52b32612b252dfe1693fa0870): **31 commits / 77 paths**, 4 heads/36 tags. Active heads changed **170 → 4**: 167 removed refs, one added, two changed/new heads inventoried; no administrative reason inferred and prior evidence preserved. [0.4.10](https://github.com/pch/rawmakase/releases/tag/v0.4.10)/23 assets unchanged; main 39 commits later. Catalogue/background-control/preset-pack references are merged unreleased code. AI Denoise is explicitly a **plan**, not built functionality. |
| OmaPhoto | Fresh [repository](https://github.com/ZacharyZhang-NY/OmaPhoto)/API still 404. Current source/collections unavailable; historic successful baselines retained. No repeated access alert. |
| Omastrator | Fresh [source](https://github.com/iretonsean/Omastrator)/API still 404. [Product](https://seanireton.com/omastrator) 0.3.2, [notes](https://seanireton.com/omastrator/releases) 0.3.6, fresh HEAD-only package filenames 0.3.6-1 and visible text unchanged. No package payload/source mapping/runtime qualification. |
| Tenzen | Fresh [metadata](https://tenzen.studio/api/v1/vector-studio/releases/latest) remains **0.1.22**. Product/journal pages 1–2/download/Linux, six legal pages and [792-entry Vector inventory](https://tenzen.studio/legal/notices/vector.json) unchanged. The tracked Capture article has different raw HTML but identical normalized visible text. No new Vector behavior, app-source publication or Linux/runtime qualification. |

Public release notes/assets and old tag refs remain unchanged. PhotoCraft core,
release and platform workflows were in progress and Sonar pending; Nix/packaging
passed. VectorCraft core CI/corpus passed, Sonar failed and release/platform work
remained incomplete. RAWmakase's current head is a `[skip ci]` plan document:
returned GPU-parity/triage observations do not establish regular core CI or Omuse
qualification. Live pagination is non-atomic. No new ongoing monitor failure.

### Ranked refinements of existing milestones

Earlier reliability, XML/PSD/feather memory, camera, language, nearest-brand-colour,
arrowhead and named-preset tasks retain their place; delivered 0.12 work stays closed.

| Priority / decision | Primary evidence and actual Omuse support | Concrete next step / benefit, effort, risk and fit |
| --- | --- | --- |
| **1 · Investigate V06/Q04 editable SVG paste** | PhotoCraft's later-main [SVG clipboard modes](https://github.com/storytold/photocraft/commit/a547bdcb309b3f06f45a07a60f2b6247abbeaf52) and [internal-copy precedence/fallback](https://github.com/storytold/photocraft/commit/f6e3eccab7a99d85c22e7663e90283a97664e656) connect clipboard provenance to explicit paste behavior. Omuse already imports bounded editable SVG files and rasterizes supported SVG, while `clipboard_ui.rs` exports PNG plus a private process-local layer token. No standard editable SVG clipboard route was found. | First establish Wayland/X11 SVG MIME access through the pinned GPUI backend. Route explicit **Paste as editable vector / Paste as pixels** through existing inert import and conversion-report paths on the shared canvas. Retain the private-token ownership rule; an unrelated or identical bitmap must not resurrect old layers. Qualify competing internal/SVG/PNG sources, absent MIME/bitmap, malformed/oversized/changed clipboard, forbidden resources, unsupported SVG conversion, stale page/selection and one Undo. Existing pre-DOM XML admission work is a prerequisite; do not add background clipboard polling, URL fetches, external shell helpers or silent flattening. **High interoperability benefit; medium backend/import effort; medium parser/provenance risk; strong fit without another window.** |
| **2 · Investigate P12/V03 editable brand palette board** | VectorCraft's later-main [swatch legend and tests](https://github.com/storytold/vectorcraft/commit/c823e7f5b21eb8aeca93078b7d76180fd297ac0a) make editable named chips/labels in one Undo; its global-swatch links are its own model. Omuse already has persistent named BrandKit colours, role-based application, 20 Create templates, editable text/shapes and page export, but no palette-board template/command was found. | Generate an optional new Create page from the active user's kit using existing text/shape primitives: named chips, resolved sRGB values/alpha labels, readable label contrast and bounded layout/pagination. Default to a saved snapshot, with explicit **Refresh from brand** plus preview/one Undo; do not invent implicit global paint links or reinterpret old artwork. Qualify empty/128-colour kits, long/Unicode names, translucent colours/background policy, source/kit switches, fonts, save/reopen and page export. Complements the existing nearest-brand-colour task rather than another library engine. **Medium–high campaign/handoff benefit; small–medium effort; low–medium layout/identity risk; excellent native template fit.** |
| **3 · Adopt measurement questions within Q02; investigate bounded scratch reuse** | PhotoCraft adds [Linux allocator tuning](https://github.com/storytold/photocraft/commit/5d9c57e60db966382abda2638d0ccbb7489d8ee7) and [large-buffer reuse](https://github.com/storytold/photocraft/commit/86ddfb72f766be906109bb935c7b17ab74814ea5). VectorCraft's [owned-buffer/progressive-frame path](https://github.com/storytold/vectorcraft/commit/601ab957e69f92f6c8bc8d9fec89fa9dc6c1fb8c) reduces CPU staging; this is not proof of eliminating driver/GPU transfers. Omuse already reuses unchanged Arc RenderImages, uses display tiles/halos, and has scratch/admission bounds. | Measure actual allocation/copy, composition/conversion, submission, CPU-heap/GPU residency and close-to-idle behavior before a change. Consider capped operation-owned scratch reuse, counted in retained-plus-concurrent-job peak budgets and evicted on cancellation/pressure. Preserve BGRA/alpha/halo conversion and byte/visual oracles; do not transplant egui buffer casts or glibc startup re-exec policy. If testing progressive presentation, require compatible document/page/view/profile keys, no displayed-frame regression and visible pending state. **Never relax revision/identity checks for Apply/Keep/save or hit-testing.** No Omuse freeze, leak, speed or memory reduction demonstrated. **High possible responsiveness benefit; medium–large effort; high lifetime/staleness risk; fits existing measurement-first work.** |

### RAW and other qualification boundaries

- RAWmakase's [versioned community-profile catalogue](https://github.com/pch/rawmakase/commit/79a7d44d49ff4cd931204129ea2fe9ae558cd8ef) checks per-profile size/digest, camera identity and declared individual terms; repository GPL labels are not automatically the DCP's licence. Reuse these requirements within the existing phase-5 profile investigation, not a new installer framework. Catalogue checks are not independent camera/colour quality. Omuse has no qualified DCP catalogue and its LibRaw path retains developed RGB; defer downloads until the existing calibrated-profile/input-stage pilot passes. No profile assets downloaded or adopted.
- Yesterday's inactive-window report now has an [unreleased background-logic implementation/tests](https://github.com/pch/rawmakase/commit/efc034be3b45387e33bdb91536a9af5650f59f00), separating control/results/autosave from drawing. This advances upstream evidence from report to source, not Omuse qualification. Extend existing worker focus/background and one-gesture Undo/recovery tests; do not copy an egui lifecycle method into GPUI.
- The [RawNIND AI Denoise document](https://github.com/pch/rawmakase/commit/8f82f89fe4ac24a52b32612b252dfe1693fa0870) says it is unbuilt. The pinned [author README](https://github.com/trougnouf/rawnind_jddc/blob/e80fb7b14dc440bba38c01f312fd3cc02deb566c/README.md), fetched fresh as text, declares dual GPL3/CC-BY-4.0 weights; this is not clearance for an unexamined checkpoint/export. Retain exact notices/attribution/conversion, dataset provenance, activation-memory, independent RAW-quality and input-stage gates. It requires mosaic/demosaic integration; it is not a drop-in model for Omuse's retained developed RGB. Add a deferred candidate to existing Detail/RAW research, no model download or new capability claim.
- TIFF YCbCr and AVIF high-bit-depth fixes are codec/corpus references, not a demonstrated Omuse defect; current codecs differ. ATN integration, alternate docking/toolbars and legacy-format expansion remain secondary; tablet qualification remains excluded. Open Save-As/loss reports refine existing preservation/dirty-state qualification, not a reason to reopen delivered save work or treat successful flattened export as a saved editable project.
- Swatch/font/recipe commands should remain discoverable through the existing shortcut search; upstream [artboard navigator command registration](https://github.com/storytold/vectorcraft/commit/8c0c8b1997031482b87a288e5797175c1562b129) refines the existing coverage audit. No second palette or window is needed.

Fresh roots remain PhotoCraft/VectorCraft **MIT OR Apache-2.0**, RAWmakase **MIT**;
current root manifests/notices and dependency/platform changes are saved. Per-model,
profile, font, colour-book and asset rights remain separate. No code, allocator
policy, backend/dependency update, profile, model, artwork or provider entitlement
adopted; no upstream tests, corpus or benchmark executed here.

## Daily review — 2 November 2026

Research only. Fresh independent checks covered all six sources before comparison.
Evidence: `Omuse-release-evidence/upstream-watch-2026-11-02`. All accessible live
collections and every release's assets were paginated. Exact main/ref/configuration,
changed/new branch counts, tests/workflows/dependencies/docs/packaging inventories
are retained. Source review is targeted: nine saved patches, selected
implementation/test hunks and 148 topical headings with selected body excerpts;
most full branches/discussions and integration hunks remain unreviewed. Historical
complete-source reviewed heads stay unchanged. No app/upstream code, tests,
models, installers or providers executed; no implementation, runtime/dependency,
installed-app or publication changes.

| Source | Fresh state and publication boundary |
| --- | --- |
| PhotoCraft | [`fab871da`](https://github.com/storytold/photocraft/tree/fab871dadb85e7422d0b7c872497ff485ae92da9): **97 commits / 114 paths**, 316 heads/21 tags since the 1 November capture. New [0.19.0](https://github.com/storytold/photocraft/releases/tag/v0.19.0), **32 assets**, tag `2df9f807`; main 71 commits later. Selected PSD admission/pattern/mask-row and preset-collision references are in the tag; editable arrow-line source is later main. |
| VectorCraft | [`639c9d6c`](https://github.com/storytold/vectorcraft/tree/639c9d6ce989dd638ba3488cc26e36d907022bcb): **89 commits / 197 paths**, 464 heads/22 tags. New [0.20.0](https://github.com/storytold/vectorcraft/releases/tag/v0.20.0), **29 assets**, tag `5628de96`; main 24 commits later. Nearest-swatch and expanded all-document export references are in the tag; selected clip-paste and recolour-row fixes are later main. |
| RAWmakase | [`6a990c45`](https://github.com/pch/rawmakase/tree/6a990c452280161082446d4774d5369c152626bb): **no default-branch commits/paths changed**; 170 heads/36 tags. [0.4.10](https://github.com/pch/rawmakase/releases/tag/v0.4.10) and its 23 assets unchanged; current main remains eight commits later. Fresh refs, complete metadata and the new inactive-window control report checked separately; no new source patch claimed. |
| OmaPhoto | Fresh [repository](https://github.com/ZacharyZhang-NY/OmaPhoto)/API still 404. Source/collections unavailable; historic successful baselines retained, no repeated access alert. |
| Omastrator | Fresh [source](https://github.com/iretonsean/Omastrator)/API still 404. [Product](https://seanireton.com/omastrator) 0.3.2, [notes](https://seanireton.com/omastrator/releases) 0.3.6, linked HEAD-only filenames 0.3.6-1 and visible text unchanged. No package payload, source mapping or runtime qualification. |
| Tenzen | [Advertised metadata](https://tenzen.studio/api/v1/vector-studio/releases/latest) stays **0.1.22**. Product/download/Linux, six legal pages and the [792-entry Vector inventory](https://tenzen.studio/legal/notices/vector.json) unchanged. Journal pagination shifts after a new [Capture article about maintainable demo sources](https://tenzen.studio/blog/product-demo-you-can-update/), fetched separately. This is editorial guidance, not a new Vector workflow, app repository or Linux/runtime qualification. |

Old release notes/assets and old tag refs remain unchanged. At capture,
PhotoCraft CI failed the Windows unit **Test** step (all 14 job records read);
Nix/docs passed and Sonar was running. VectorCraft CI/Affinity corpus passed but
Sonar failed. RAWmakase core CI/CodeQL passed with the previously observed
dependency-update failure. Failure causes remain unreviewed; no overall green CI
or Omuse qualification follows. Live pagination is non-atomic. No new ongoing
monitor access failure was found.

### Ranked refinements within the existing roadmap

Earlier reliability, XML, endpoint, feather/PSD-memory, diagnostics, camera,
language and named-preset tasks retain their place. Delivered 0.12 work stays closed.

| Priority / decision | Primary evidence and actual Omuse support | Concrete next step / benefit, effort, risk and fit |
| --- | --- | --- |
| **1 · Adopt admission/measurement design within existing Q04/Q06 PSD work** | PhotoCraft 0.19 adds [aggregate layer/mask preflight and tests](https://github.com/storytold/photocraft/commit/97a83f074f5407841a1444ee3f9be478ce03368b), [row-streamed user/real masks](https://github.com/storytold/photocraft/commit/5d815c5a4bf5da23534a9afe7aea1f38610d8ec4) and [pattern/multichannel accounting](https://github.com/storytold/photocraft/commit/209bce8d4671708364842ff0ff5cda76d3153fc3). Omuse already bounds files, layers, channels, dimensions and cumulative layer+mask pixels **before each layer's decode**. `psd.rs` still retains the input container and dense planes while making RGBA images/masks; its model differs from PhotoCraft's tile/float pipeline. | Extend the existing PSD-memory milestone with a whole-import forecast from already parsed records: retained input/tag buffers, final layer/mask owners, maximum sequential decode/conversion workspace and concurrent application owners. Use checked arithmetic and explicit required/allowed diagnostics before expensive decoding. Measure bounded row decoding/avoided duplicate mask planes against current full-output oracles, including outside/default/inverted coverage, compression failures, negative origins and cancellation. Keep current file/pixel contracts; do not copy a 2 GiB threshold or promise tile-sized final memory for dense destinations. **High stability benefit; medium measurement/preflight, larger decoder work; medium–high accounting/fidelity risk; fits current parser without replacing it.** |
| **2 · Investigate P12/V03: closest brand colour** | VectorCraft 0.20's [nearest-swatch implementation/tests](https://github.com/storytold/vectorcraft/commit/a76d9215da087a9577a525d4bdae9e174cd1a291) lists perceptual matches and applies mappings in one Undo. Omuse already has named `BrandKit.colors` (bounded to 128), role-based application and reference-colour matching; it has no user-facing nearest-brand-swatch lookup. Tracing's internal nearest palette search is a different operation. | Start with one chosen colour/fill and the active user's brand palette. Show a short ranked list with name, colour chip/value and a clearly defined perceptual metric; selection must be explicit before a reversible apply. Define working-space conversion, alpha/background policy, exact-match/tie order, empty/changed palettes, stale page/target, locked objects and one Undo. Reuse current inspector/picker/shortcut search and saved RGBA results; do not silently recolour photos. User-owned palettes only initially: no implied commercial colour-book licence, spot-ink equivalence or print proofing. **High campaign/content consistency value; small–medium effort; medium colour/target risk; strong fit without providers or a new library system.** |
| **3 · Investigate V03: retained editable line arrowheads** | PhotoCraft's later-main [arrow-line geometry and round-trip tests](https://github.com/storytold/photocraft/commit/24be8ea6e2b117929ad2f168382a379e0b07e64a) retain start/end choices and dimensions alongside fallback geometry. Omuse already draws lines/custom paths and has cap/join/dash styles; `StrokeOptions` has no marker recipe. Manual arrow artwork is possible, but there is no retained arrowhead control. | Begin with straight-line start/end heads in existing line/stroke controls, not another tool window. Specify finite dimensions, absolute versus stroke-relative units, short/zero-length and double-head overlap, transforms, hit bounds and one Undo. Preserve a validated editable recipe plus appearance geometry, with explicit model/version and export-outline behavior. Omuse rejects unknown `StrokeOptions` fields: do not inherit upstream's older-reader compatibility claim. Keep old projects exact; general SVG markers/curved-path heads need separate qualification. **Medium–high annotation/infographic value; medium–large model/UI effort; medium format/geometry risk; follows reliability and palette work.** |

### Do not copy upstream regressions or duplicate delivered work

- An open [PhotoCraft report #10745](https://github.com/storytold/photocraft/issues/10745) says its new fixed 2 GiB estimate refuses files opened previously. This is an unverified report, not an Omuse regression: the described approximately 1.5 GB/39-layer input is outside Omuse's current 512 MiB/cumulative-pixel contract. Use independently owned **within-contract** fixtures, inspect rejected-size diagnostics and preserve existing acceptance tests before changing estimates. No limit increase or measured improvement from this watch.
- [Preset import collisions](https://github.com/storytold/photocraft/commit/122e55a4a02d8b3aa8db10af818ccd32c4d0ce65) refine the already proposed V05 named-preset store: distinguish content identity from filename/group name, stage replacement and retain old settings on Cancel/failure. Do not introduce a second global preset manager.
- [All-document export completeness](https://github.com/storytold/vectorcraft/commit/6d6757c929b0b6a73e9489d10d972cd8e6a26f53) is a reference for current Create page/variant export: independently check all pages/resources, same-name collisions, unchanged active selection/path and failure/Cancel publication. Existing batch export stays delivered; a new all-open-photo workspace is deferred.
- [Clip-group Paste in Back](https://github.com/storytold/vectorcraft/commit/637229931f546f381c4c9299c90d96522d6cb9c7) and [row-local recolour sliders](https://github.com/storytold/vectorcraft/commit/46cb088eae5e4535cadcc01626d300ae0ff407ee) refine existing stack/isolation/colour holdouts. Omuse uses a different clipping model and lacks that multi-row recolour dialog; no identical bug established and no completed clipping task reopened.
- Direct tag checks now put 1 November's shared-tile accounting and language-shaping references in PhotoCraft 0.19/VectorCraft 0.20. Their existing Omuse tasks remain planned; publication is not implementation or qualification here. ATN engines, broad legacy-format/add-on work and tablet qualification remain secondary/excluded as documented. A closed CDR metadata row alone is not evidence of a merged/qualified Omuse reader.
- RAWmakase [issue #791](https://github.com/pch/rawmakase/issues/791) reports control/MCP expiry for an unfocused macOS window. No default-branch fix or Omuse reproduction was established. Treat foreground/background completion as a future existing-worker qualification case; do not transplant a foreign event-loop workaround or make new provider-capability claims.

Fresh roots remain PhotoCraft/VectorCraft **MIT OR Apache-2.0**, RAWmakase **MIT**;
exact manifests/notices are saved. No dependency, camera table, model, commercial
colour book, font, artwork or branding adopted. Geometry and palette designs can
reuse Omuse's existing primitives; source inspiration still requires attribution
and an exact dependency/asset-rights review before copying.

## Daily review — 1 November 2026

Research only. Fresh independent checks covered all six sources before comparison.
Evidence: `Omuse-release-evidence/upstream-watch-2026-11-01`. All accessible live
metadata and every release's assets were paginated. Exact main/ref/configuration,
changed/new branch counts, tests/workflows/dependencies/docs/packaging inventories
are retained. Review is targeted: 12 saved patches, selected implementation/test
hunks and 204 topical headings with selected body excerpts. Most full branch
implementations, discussions and bulk integration hunks remain unreviewed;
historic complete-source reviewed heads stay unchanged. No app/upstream code,
tests, models, installers or providers executed; no implementation/publication,
runtime/dependency or installed-app changes.

| Source | Fresh state and publication boundary |
| --- | --- |
| PhotoCraft | [`1f984bff`](https://github.com/storytold/photocraft/tree/1f984bffb3793a284f861e4b753fc5da1ac5214d): **207 commits / 332 paths**, 316 heads/20 tags since the 31 October capture. New [0.18.0](https://github.com/storytold/photocraft/releases/tag/v0.18.0), **32 assets**, tag `8a87a457`; main 205 commits later. The five selected TIFF/accounting/picker/XML references are later main, not this tag. Integration commit counts include older contributions, not 207 independent new features. |
| VectorCraft | [`5a9a14fd`](https://github.com/storytold/vectorcraft/tree/5a9a14fdbd5f566be5adb19a45decbbef1c22270): **358 commits / 492 paths**, 458 heads/21 tags. New [0.19.0](https://github.com/storytold/vectorcraft/releases/tag/v0.19.0), **29 assets**, tag `bcebabe3`; main 354 commits later. All six selected language/focus/save/sampling references are later main. Earlier named trace presets, slide-anchor and shared-edge source are present at the new tag, checked directly. They remain planned Omuse work. |
| RAWmakase | [`6a990c45`](https://github.com/pch/rawmakase/tree/6a990c452280161082446d4774d5369c152626bb): **2 commits / 2 paths**, 170 heads/36 tags. [0.4.10](https://github.com/pch/rawmakase/releases/tag/v0.4.10) and its 23 assets unchanged; main eight commits later. The selected JPEG EXIF-segment bound is merged unreleased code. |
| OmaPhoto | Fresh [repository](https://github.com/ZacharyZhang-NY/OmaPhoto)/API still 404. Current source/collections unavailable; historic successful baselines retained. Repeated failure, no repeated alert. |
| Omastrator | Fresh [source](https://github.com/iretonsean/Omastrator)/API still 404. [Product](https://seanireton.com/omastrator) 0.3.2, [notes](https://seanireton.com/omastrator/releases) 0.3.6, fresh HEAD-only package filenames 0.3.6-1 and visible text unchanged. No package payload, source mapping or runtime qualification. |
| Tenzen | Fresh [latest metadata](https://tenzen.studio/api/v1/vector-studio/releases/latest) stays **0.1.22**. Product, journal pages 1–2, download/Linux, all six legal pages and the [792-entry Vector inventory](https://tenzen.studio/legal/notices/vector.json) are unchanged. No new editing behavior, public app repository, installed-component evidence or Linux/runtime qualification established. |

All prior release notes/assets and old tag refs remain unchanged. At capture,
PhotoCraft CI/packaging runs were cancelled while Sonar succeeded. VectorCraft
CI/corpus were running and Sonar pending. RAWmakase core CI/CodeQL succeeded,
but a cargo dependency-update run failed; its cause was not investigated. These
remote observations are not an overall green-CI or Omuse qualification claim.
Pagination is live/non-atomic; issue/PR headings remain reports/proposals until
source inspected. No new ongoing monitor access failure was found.

### Ranked refinements of existing milestones

The existing XML-depth, endpoint, feather/PSD-memory, shared-drive save,
render-diagnostics, camera-reference, calibrated-lens and named-preset tasks retain
their place. Completed 0.12 save/removal/clipping work stays closed.

| Priority / decision | Primary evidence and actual Omuse support | Concrete next step / benefit, effort, risk and fit |
| --- | --- | --- |
| **1 · Adopt measurement design; investigate Q02/Q06 peak-memory accounting** | PhotoCraft's later-main [shared-tile drag estimator/tests](https://github.com/storytold/photocraft/commit/10e0ddc7856034014ba4007a4fab8f444bd98a83) accounts for shared tile identities and affected masks. Its [TIFF/cgroup admission refinement](https://github.com/storytold/photocraft/commit/c62c98700017ea7eb698aaf80f7115bc3a998050) distinguishes banded decode, hierarchical limits and reclaimable file cache. Omuse already has bounded jobs, conservative retained-owner accounting in `editor_resident_memory.rs`/`create_resident_memory.rs`, and Native16 tile identities. The current editor estimator deliberately counts shared snapshots repeatedly; this is conservative, not evidence of an OOM bug. No cgroup-aware advisory admission path was found in inspected source. | First measure retained owners, job inputs/results/scratch, copy-on-write detachments, concurrent/stopping jobs and backend buffers against current limits. Investigate deduplicating truly shared storage while separately reserving every possible new write; never simply subtract duplicate snapshots and raise limits. Extend the existing PSD/feather accounting milestone, not a new decoder. If adding Linux headroom advice, honour ancestors/unknown readings and keep hard operation caps; host RAM, reclaimable cache and swap are not guaranteed allocatable working memory. Qualify sparse/dense/shared Native16, undo histories, failures/cancel and memory-pressure cases in isolated processes before changing admission. **High stability/large-edit benefit; medium measurement, larger accounting effort; high underestimation risk; strong fit with existing tiles and admission. No capacity or speed gain measured.** |
| **2 · Investigate V04 language-aware text shaping** | VectorCraft's later-main [language setting and shaping tests](https://github.com/storytold/vectorcraft/commit/a85487ad39d7c8d0acb49372ab0509e9fa085406) carry a BCP 47 tag into the shaper and split runs when language differs; tests check an observable Turkish `locl` difference, not only JSON storage. Omuse already has text on paths, resolved fonts, saved outlines, limited rich runs and fallback checks. Its `TextOnPath` recipe has no language setting; the direct pinned usvg 0.46 shaping call inspected sets direction without an explicit language. Merely storing a tag or changing UI language would not wire this behavior. | Prove one text-on-path language setting reaches the actual shaping backend with a separately licensed font whose localized forms differ. Assess backend support before adding controls; do not assume `Options.languages` supplies per-run shaping. Use a bounded validated optional tag with the current unset behavior preserved, include it in shaping/cache identity, and retain old portable outlines/rendering. Qualify invalid/unknown tags, mixed language/script/font boundaries, curved text, Undo/reopen and SVG/PDF outlined-export agreement. Extend retained rich runs only within existing V04 scope. This is typography, not a spelling, translation or hyphenation claim. **Medium–high multilingual content benefit; medium–large backend/persistence effort; medium layout/migration risk; fits native controls after the proof.** |

### Smaller correctness and qualification refinements

- **Q04 picker transactions:** PhotoCraft's [document-affinity guard](https://github.com/storytold/photocraft/commit/7786c2247bc438805ea14531105caa7566c2dee2) and [preview/transform/refusal tests](https://github.com/storytold/photocraft/commit/caebe0ce8b51e3d1ac1488c88ce65c2a47732a81) are useful holdouts. Omuse already shares the `gpui-omarchy` presenter and its inline text picker checks entity identity. Extend page/source/target-switch, locked/deleted target, transform, Cancel, one-Undo and failed-commit/recent-colour tests. No equivalent defect was reproduced here; retain the current presenter/theme/focus/radius contract.
- **Q04 keyboard reachability:** VectorCraft's [focus tests](https://github.com/storytold/vectorcraft/commit/49cded55da071cdcce79a5398ed5b835aa4c0bb2) require reaching a known actionable control, not just any focus ID, while excluding backdrops and drag regions. Extend Omuse's existing shortcut/search/focus qualification with positive Tab/Shift-Tab targets, Escape and restored focus in native dialogs/inspectors. No foreign egui patch or new window is needed.
- **Save reliability stays delivered:** [Refusal-before-write feedback](https://github.com/storytold/vectorcraft/commit/78d801395a1491a1c1e429748c85bf8b55f74787) refines existing rejected-save tests; it does not establish a new Omuse save bug. [Timestamped-copy source/tests](https://github.com/storytold/vectorcraft/commit/916b60898a5f5de5179e37239d4637a829b0cc8d) are a lower-priority manual convenience reference. If later added, reuse the current staged writer and no-clobber publication; preserve active path/dirty/Undo state. Do not add scheduling or replace recovery.
- **Future metadata export only:** RAWmakase's [JPEG EXIF bound/tests](https://github.com/pch/rawmakase/commit/23504b9302e870a09310a9c11f6e2d68158a33d9) cannot be copied as an Omuse bug fix. Current `raster.rs::write_jpeg` writes ICC/DPI and does not insert source EXIF. Any later explicit metadata-preservation option needs segment-size admission, reported omission policy and privacy/GPS choices; preserve valid pixel/ICC output on error. No metadata feature added now.
- The [nested-SVG depth reference](https://github.com/storytold/photocraft/commit/752daed44b447bd9c9b82db8313b2ea135e97b26) refines the existing pre-DOM budget task. Omuse currently rejects nested SVG images: retain that restriction; only if future support is deliberately added should recursive inputs share one total budget. VectorCraft's eyedropper work is a different scene sampler, not proof of a bug in Omuse's raster/GPUI path.
- Direct tag checks reconcile 30–31 October's trace-preset/slide/shared-edge references with VectorCraft 0.19 publication. Source presence is not runtime qualification or Omuse implementation. Keep those existing recommendations open; do not duplicate or relabel them shipped here. Word/DOC placement, broad symbol/add-on and new platform work stays secondary to current photo/SVG/PSD/PDF quality; tablet qualification remains excluded.

Fresh source roots remain PhotoCraft/VectorCraft **MIT OR Apache-2.0**, RAWmakase
**MIT**. Exact dependency pins/notices are saved. Font fixtures, models, camera
tables, dictionaries and assets retain separate rights/provenance/cost gates;
prior Lensfun/UperNet reviews retain their dated limits. No source, fonts,
weights, assets, installer code, branding or provider entitlements adopted.

## Daily review — 31 October 2026

Research only. All six sources received fresh independent checks before comparison.
Evidence: `Omuse-release-evidence/upstream-watch-2026-10-31`. Accessible metadata
and every release's assets were paginated; exact main ranges, refs, changed/new
head counts, configuration, tests, workflow/dependency/documentation/packaging
inventories are retained. Review is targeted: 17 saved patches, selected
implementation/test hunks and 218 topical headings, with selected body excerpts;
most branch implementations, full discussions, bulk integration removals and
generated look/tone data remain unreviewed. Historic full-source reviewed heads
stay unchanged. No app/upstream tests, installers, models or providers executed;
no implementation, runtime/dependency/install or publication changes.

| Source | Fresh state / publication boundary |
| --- | --- |
| PhotoCraft | [`e7b7cf11`](https://github.com/storytold/photocraft/tree/e7b7cf11e34d820c72226a05edabd0b261ed7a7f): **589 commits / 479 paths**, 316 heads/19 tags since 30 October's captured main. [0.17.0](https://github.com/storytold/photocraft/releases/tag/v0.17.0) remains latest, 28 assets; main 912 commits later. Bulk integration explicitly removes 21 contributions: ancestry/commit count alone does not prove behavior remains in current source. All five selected references are later main. |
| VectorCraft | [`9b26bccd`](https://github.com/storytold/vectorcraft/tree/9b26bccd3f71d42a0824e7b79042ea19fded1465): **243 commits / 349 paths**, 433 heads/20 tags. [0.18.0](https://github.com/storytold/vectorcraft/releases/tag/v0.18.0) remains latest, 28 assets; main 750 commits later. The five selected node/shared-edge/SVG/mask/geometry references are later main. |
| RAWmakase | [`0c3d1f62`](https://github.com/pch/rawmakase/tree/0c3d1f62ab9dd8ba97960afa481e40832fdc685a): **31 commits / 189 paths**, 166 heads/36 tags. New [0.4.10](https://github.com/pch/rawmakase/releases/tag/v0.4.10), 23 metadata-only assets, tag `4c91c7d8`; main six commits later. Camera-JPEG view, fitted looks/provenance and the pinned sky-model reference are in the tag; selected Sony/Pentax framing and histogram-top refinements are later main. |
| OmaPhoto | Fresh [repository](https://github.com/ZacharyZhang-NY/OmaPhoto) and API still 404; current source/collections unavailable. Historic successful baselines retained; no repeated alert. |
| Omastrator | Fresh [source](https://github.com/iretonsean/Omastrator) and API still 404. [Product](https://seanireton.com/omastrator) 0.3.2, [notes](https://seanireton.com/omastrator/releases) 0.3.6, linked HEAD-only filenames 0.3.6-1 and visible text unchanged. No package payload/source mapping/runtime qualification. |
| Tenzen | [Advertised metadata](https://tenzen.studio/api/v1/vector-studio/releases/latest) advances **0.1.21 → 0.1.22**. Product/journal pages 1–2/download/Linux and five legal pages unchanged. [Notice page](https://tenzen.studio/legal/third-party-notices/) counts change; [Vector inventory](https://tenzen.studio/legal/notices/vector.json) adds four Hunspell en-AU/en-CA/en-GB/en-US records, **788 → 792**, with no old records changed/removed. This does not establish a tested spelling feature, installed-component set or public app source. |

Old release notes/assets remain unchanged. At capture, PhotoCraft and VectorCraft
CI/SonarCloud were in progress; PhotoCraft documentation and VectorCraft Affinity
corpus runs succeeded. RAWmakase head CI/CodeQL succeeded. These are remote
observations, not Omuse qualification. Pagination is live/non-atomic. Tenzen's
first inventory request returned 403; a fresh consistent-User-Agent retry returned
200, with both attempts retained. No ongoing new monitor failure established.

### Ranked additions within the existing roadmap

Earlier save/XML/feather/PSD/performance, named trace preset and calibrated-lens
tasks retain their place. Delivered Omuse 0.12 work stays closed.

| Decision / priority | Source evidence and actual Omuse support | Concrete next step / benefit, effort, risk, fit |
| --- | --- | --- |
| **1 · Investigate P02 / RAW phase 1: camera-JPEG reference** | RAWmakase's [view and tests](https://github.com/pch/rawmakase/commit/415fd06675e372f90856688c46ee2f054af24b21) fetch the embedded JPEG off-thread, label it separately, handle absent/stale results and follow the display profile. Omuse already has LibRaw development, retained source/Native16 and grade before/after; its current `raw_import.rs` binding has no thumbnail-extraction API and no camera-JPEG view was found. | Confirm a compatible bounded extraction route through the existing LibRaw adapter, then offer **Camera JPEG** alongside the existing comparison controls, with its own label and shortcut-search entry. Admit compressed bytes/dimensions before decoding, cap retained/uploaded pixels and memory, and reject stale source/page results. Upstream's 4096-edge UI resize happens after decoding and is not by itself an admission limit. Qualify owned/licensed RAWs with rotated/cropped/absent/large previews, ICC differences, cancellation and offline reopen. Treat it as camera-rendered reference, not unedited sensor truth or an aligned pixel oracle. **High everyday RAW benefit; medium effort; medium decoder/colour/framing risk; fits one shared canvas without replacing LibRaw.** |
| **2 · Investigate V01 precision cleanup: slide an anchor along a curve** | VectorCraft's [Slide Anchor/Corner Tool source and tests](https://github.com/storytold/vectorcraft/commit/c9dc4fa85705b4061d14fdde73db80c4cc832ad6) split at the new point and refit after removing the old anchor; the result reports deviation. Omuse already supports direct node/handle movement, exact insertion, corner/smooth, snapping, split/join and Simplify. No along-curve anchor slide was found. | Start with one interior anchor and an original-path overlay in the current Node inspector/tool. Bound and report geometric deviation; refuse a refit above tolerance rather than promise exact shape preservation. Cover forward/backward moves, closed-path seam/index, endpoints, tiny/degenerate curves, transforms, snapping, locked paths, Escape, one Undo and save/reopen. Add shared-border cleanup only after these geometry gates: upstream's [Shared Edge Merge](https://github.com/storytold/vectorcraft/commit/79f7b393e91ba6ae0c4326643ef5dfcb9b8d516a) can average or follow one path while retaining each contour; that differs from Omuse's fill union and complements existing V05 shared-trace-topology work. **Medium–high logo cleanup benefit; medium slide / large shared-border effort; medium–high geometry risk; native shared-canvas fit, no add-on framework required.** |
| **3 · Investigate later in RAW phase 5: per-photo appearance matching** | RAWmakase's [fit and held-out gates](https://github.com/pch/rawmakase/commit/60371ad1bc38fe4a2c6a124b7220f8ffb9d6adf7) and [matrix/profile provenance](https://github.com/pch/rawmakase/commit/6fdd3558ddac46da71d7791e697b97491a407212) distinguish missing colour data from a usable profile. Omuse already has versioned grades and retained `.cube` looks; it lacks this camera-JPEG fit and uses a different developed-RGB stage. | First retain/readably report source-colour provenance and qualify the reference view. Investigate an optional per-photo appearance suggestion on owned inputs, with held-out regions and explicit refusal for clipped, misaligned, insufficient-colour or unidentifiable cases. Same-photo tile agreement is not independent camera calibration, cross-scene generalisation or recovered detail. Keep recipe/content identity, explicit Keep/Undo, old project rendering and photographic rights; do not change defaults, port raw-stage formulas or call a fitted look a calibrated camera profile. **Potentially high photo benefit; large effort; high colour/overfit/migration risk; investigate after colour/reliability qualification.** |

### Engineering and rights refinements

- [Cancellation-test sensitivity](https://github.com/storytold/photocraft/commit/706186384a5e49592f73004a7a1a93194c3b2508) refines Q06: a test must fail when periodic inner-loop polling is disabled; an entry/final cancellation check is insufficient evidence. Use a bounded operation counter plus external timeout for Omuse's own loops. No mutation test was run here.
- [Hostile finite/nonfinite geometry](https://github.com/storytold/vectorcraft/commit/c9504597ea8adbc97b331aec2e1eaffe187b6a5f) refines existing geometry budgets. Omuse already rejects nonfinite/out-of-range parameters and bounds offsets. Extend subprocess-isolated holdouts to extreme finite values, transformed stroke scales, near-degenerate round joins, cancellation and unchanged-on-error. The foreign sweep-panic fix does not establish the same bug here; catching unwind cannot recover abort/OOM or replace admission limits.
- [Semantic SVG shape export](https://github.com/storytold/vectorcraft/commit/beb0ae651583729e93092366cd7ebce9dc82a610) is a V06 investigation, not an Omuse export defect: current editable export deliberately writes paths. Preserve primitive identity or prove exact eligibility before emitting rect/circle/ellipse/line; retain arbitrary cubics, metadata, transforms, rounded corners and fallback paths. Defer fuzzy primitive reconstruction and new format claims until round-trip tests.
- Mask-image failure and isolated-opacity fixes are interchange regression references, not proof of an identical Omuse defect. PhotoCraft's Shift Edge coverage remap is not interchangeable with geometric grow/shrink. Bulk integration and removal hunks remain partial review; do not turn their PR titles or removed features into adoption claims.
- **Defer packaging the new sky model.** RAWmakase's [sky implementation](https://github.com/pch/rawmakase/commit/1caaf4582f96e48389ecd3617232acffd71e2e9a) and [mirror pin follow-up](https://github.com/pch/rawmakase/commit/050bace4d77a2444d9052d1b3ed9f2c473a1383e) use a separately installed UperNet checkpoint with declared size 242,162,020 bytes. Current source fixes the earlier pending-upload URL; no model payload was fetched. Omuse already has experimental EfficientSAM guided masks and refinement. The [model card](https://huggingface.co/openmmlab/upernet-convnext-base/blob/main/README.md) declares MIT, while official [ADE20K image terms](https://ade20k.csail.mit.edu/terms/) restrict dataset image use to non-commercial research/education. Those facts do not settle derived-checkpoint commercial/redistribution rights. Resolve them, exact export provenance, activation memory/latency and independent sky/foliage quality before adopting; do not declare either automatic permission or a proven infringement.
- Fresh roots remain PhotoCraft/VectorCraft **MIT OR Apache-2.0**, RAWmakase **MIT**; shared Craft pins remain `92d392cf`. Exact dependencies/assets/fonts/fixtures/models retain separate rights and cost gates. Tenzen dictionary notices are asset metadata, not permission to copy proprietary application code. No source, weights, dictionaries, camera tables, branding or provider entitlements adopted.

## Daily review — 30 October 2026

Research only. Fresh independent checks covered all six sources before comparison.
Evidence: `Omuse-release-evidence/upstream-watch-2026-10-30`. All accessible
release/asset, issue/PR and captured-head workflow collections were paginated;
all refs, exact main ranges, changed/new head commit/path counts, configuration,
dependencies, documentation and packaging deltas are retained. Source review is
targeted: 18 saved patches with selected implementation/test hunks and 251 topical
headings triaged, with selected body excerpts; full discussions, most branch
implementations and large generated highlight tables remain unreviewed. Historic
full-source reviewed heads stay unchanged. No app/upstream tests, installers,
models or providers were executed. No runtime/dependency/install changes.

| Source | Fresh state and publication evidence |
| --- | --- |
| PhotoCraft | [`c5352f20`](https://github.com/storytold/photocraft/tree/c5352f204ece80268e5ca1661297378e9581eecc): **308 commits / 194 paths**, 315 heads/19 tags since the 29 October captured main. [0.17.0](https://github.com/storytold/photocraft/releases/tag/v0.17.0) remains latest, 28 assets, main 323 commits later. All five selected selection/retouch/denoise/autosave-test reference commits are later main, not this release. |
| VectorCraft | [`dfa2b217`](https://github.com/storytold/vectorcraft/tree/dfa2b2176ffa152089607cffb1a89d3671d2b243): **472 commits / 525 paths**, 410 heads/20 tags. [0.18.0](https://github.com/storytold/vectorcraft/releases/tag/v0.18.0) remains latest, 28 assets, main 507 commits later. Named trace presets, Average & Join, quoted CSS comment handling and the other selected references are merged later main, not this release. |
| RAWmakase | [`08193ba9`](https://github.com/pch/rawmakase/tree/08193ba9c54ba4ae66e36d602904eae7bd719238): **47 commits / 203 paths**, 161 heads/35 tags. New [0.4.9](https://github.com/pch/rawmakase/releases/tag/v0.4.9), 23 assets, tag `3ce84deb`; current main is one documentation commit later. All seven selected Lensfun/sky/highlight references are ancestors of the release tag. This establishes source inclusion, not Omuse or photographic qualification. |
| OmaPhoto | Fresh [repository](https://github.com/ZacharyZhang-NY/OmaPhoto) and API still 404. Current source/collections unavailable; historic successful baselines retained. Repeated access failure, no repeated alert. |
| Omastrator | Fresh [source](https://github.com/iretonsean/Omastrator) and API still 404. [Product](https://seanireton.com/omastrator) 0.3.2, [notes](https://seanireton.com/omastrator/releases) 0.3.6, fresh HEAD-only filenames 0.3.6-1 and visible text unchanged. No package payload/source mapping/runtime qualification. |
| Tenzen | [Latest-release metadata](https://tenzen.studio/api/v1/vector-studio/releases/latest) stays **0.1.21**. Fresh product, journal pages 1–2, download/Linux, six legal pages and the [788-entry Vector notice inventory](https://tenzen.studio/legal/notices/vector.json) are unchanged in visible text/component content. No new Vector editing behavior, public app repository or Linux/runtime qualification established. |

All previously captured release notes/assets remain unchanged. At capture,
PhotoCraft's two head workflows succeeded; VectorCraft's CI/SonarCloud were still
running and its Affinity corpus run succeeded. RAWmakase's current head is a
documentation `[skip ci]` commit with no returned head runs. Do not generalize
these observations to all upstream CI or Omuse qualification. Live pagination is
non-atomic; issue/PR descriptions remain reports/proposals until source checked.

### Useful refinements within existing milestones

The earlier XML-depth, explicit-endpoint, feather-memory, PSD-memory, shared-drive
save and measured-render tasks retain their priority. These two useful feature
gaps extend P03/RAW phase 5 and V05; they do not reopen delivered 0.12 work.

| Priority / decision | Primary evidence and actual Omuse support | Concrete next step / benefit, effort, risk and fit |
| --- | --- | --- |
| **1 · Investigate P03 / RAW phase 5: reproducible calibrated lens profiles** | RAWmakase 0.4.9 adds a Rust [Lensfun reader/evaluator and tests](https://github.com/pch/rawmakase/commit/f185b933425e7168d6ed10e639e3f3d985fabb70), [retained calibration/provenance](https://github.com/pch/rawmakase/commit/2ce591b299d6241f4d599bbc15fd830df5b9092f), [strict camera/crop/table matching](https://github.com/pch/rawmakase/commit/2e0b964ae120d89433cef29d5f6431a396ac367b) and [bounded/cancellable database installation](https://github.com/pch/rawmakase/commit/16a5d906b50da17e82e3fed3470fa30165cf1d16). Omuse already has LibRaw development, retained Native16 developed RGB and manual optics controls; it has no qualified measured camera/lens database. | First design one owned/licensed camera+lens pilot, checking distortion, lateral CA and vignetting against an independent reference. Bind camera/lens/crop/aspect/focal length and calibration version/content to each recipe; make ambiguity and missing coverage explicit. Preserve resolved calibration, attribution and evaluator identity in `.omuse` so database updates/removal cannot silently reinterpret old projects. Qualify optical axis/orientation, no folds or clipped framing, alpha/Native16, offline reopen/Undo and preview/export agreement. Keep profile offers optional in the existing inspector. XML admission/depth budgets precede parsing; any later download needs explicit user choice, bounded bytes/entries, staged cancellation and no downgrade. **High photo benefit; large effort; high geometry/colour/rights risk; strong fit after import/reliability gates.** |
| **2 · Adopt design within V05: save and reuse named trace settings** | VectorCraft's later-main [Manage Presets implementation/tests](https://github.com/storytold/vectorcraft/commit/c9853094d4161b662dade5a3a56c3c04f436a8aa) saves, renames and deletes user settings, protects built-ins and tracks changes. Omuse already has built-in Logo/Illustration/Photo options, full tracing controls, per-object persisted options/original and retrace; `image_trace_ui.rs::trace_preset` contains hard-coded recipes, not a user preset library. | Add a compact Save/Rename/Delete menu to the existing trace inspector, using current focus, shortcut search, validation and theme controls. Use a versioned bounded local preset store with atomic publication, reserved built-in names and clear Cancel/conflict behavior. Copy resolved options into each retained trace recipe: editing/deleting a global preset must leave existing `.omuse` artwork unchanged. Qualify restart, duplicate/invalid names, failed writes, source switches and stale jobs; preserve one Keep/Undo. **Medium repeat-work benefit; small–medium effort; low–medium persistence/focus risk; excellent fit without another window or catalog.** |

### Existing-task refinements and proposals not promoted

- VectorCraft's main-only [Average & Join corner/smooth choice](https://github.com/storytold/vectorcraft/commit/23ba6ae4c117ba9d4efea718823f052631d54191) refines the existing V01 explicit-endpoint proposal. Omuse already has explicit two-endpoint joining in its core and nearest-endpoint UI. Start with choosing two ends within one compound path; optionally meet at their midpoint with a specified corner/smooth result. Test all orientations, handles, transforms, untouched holes and one Undo. Cross-object joins require a separate style/transform contract, not an implied existing capability.
- Main-only [CSS comment markers inside strings](https://github.com/storytold/vectorcraft/commit/2b37302fe5f7570238836d2aee943843673bf815) extends the existing V06/Q04 quote-aware scanner task. Add escaped quotes and `/*`/`*/` inside quoted family/value holdouts; keep import inert and resource budgets unchanged. Do not build another permissive CSS parser.
- [Trace library colour staleness](https://github.com/storytold/vectorcraft/commit/2e54e882d6d35ea3afa2dc6504585f2e31bcb80f) is a future-input guard reference. Omuse already traces off-thread with bounded cancellation/generation/revision and Keep checks. Named presets or future palette inputs must be resolved into the job identity; no missing asynchronous trace capability is claimed.
- PhotoCraft's main-only [sparse selection outline](https://github.com/storytold/photocraft/commit/19cc32cb22ff62ed151533cef6e476a6bfa80b06) and [Select and Mask memory/modal guards](https://github.com/storytold/photocraft/commit/73bef48025e04ab448d091fbe152051dc7229774) are regression references. Omuse already retains off-grid thin islands/holes in `selection_outline.rs`, bounds outline work and rejects stale guided-mask results. Keep the existing qualification task; do not add a duplicate sparse-outline feature or a second mask workspace.
- [Avoiding duplicate retouch rasterization](https://github.com/storytold/photocraft/commit/82096cff3a98e2f93a04a983de8c95b19486693f) and [reused denoise guide moments](https://github.com/storytold/photocraft/commit/6b2ad6b620dae0f6cabbd22b3a12ade8d1f1542e) refine Q02 measurement questions. First locate repeated work and measure the actual Omuse backend. Different algorithms/cache lifetimes mean upstream speed claims cannot be transplanted. [Timeout-safe autosave tests](https://github.com/storytold/photocraft/commit/ce33b190902c0c5627d2e80368ac4e839604525c) suggest an external process timeout for blocked-write qualification; do not copy a leaked-worker test into runtime or call it a save fix here.
- RAWmakase's released [sky-under-foliage](https://github.com/pch/rawmakase/commit/cf9a50dd9adb264d18b4b1020b192871c4dce74c) and [highlight reconstruction](https://github.com/pch/rawmakase/commit/8665ebdafce2aa82fccf0b5937ea48cc7264ccc0) extend existing independently licensed photographic holdouts. The latter uses a different raw/linear stage and substantial fitted data; it is not a drop-in developed-RGB slider or proof that clipped detail can be recovered. No weights, models or generated coefficient tables were adopted.
- Clipboard retry and compound-hole fixes were read as backend-specific references; no identical GPUI clipboard or Omuse eraser defect established. PDF/fonts/working-profile and PSD/network-save headings add cases to existing interchange/reliability triage, not verified fixes or new implementation milestones. Catalog export/burst stacking and GNOME/egui title-bar work are deferred; retain Omuse's shared Rust/GPUI canvas and `gpui-omarchy` themes.

### Rights and integration boundary

Fresh root notices remain PhotoCraft/VectorCraft **MIT OR Apache-2.0**, RAWmakase
**MIT**; both Craft manifests pin shared dependencies at `92d392cf`. Review exact
dependency/fixture/font/asset/model rights before reuse. Lensfun's official
[database licence](https://github.com/lensfun/lensfun/blob/master/data/COPYING.CC_BY-SA_3.0)
is **CC BY-SA 3.0**, distinct from its library's
[LGPL 3 licence](https://github.com/lensfun/lensfun/blob/master/COPYING.LESSER)
and from RAWmakase's MIT code. On-request download does not remove attribution,
adapted-data or redistribution obligations; review project-embedded calibration
and database-rights implications before distributing data. Upstream's accepted
risk is not Omuse clearance. A pure Rust evaluator still needs dependency and
independent numerical/corpus qualification. No database/archive was downloaded,
no code or branding copied, and no subscription/provider capability inferred.

## Daily review — 29 October 2026

Research only. Fresh independent checks covered all six sources before comparison.
Evidence: `Omuse-release-evidence/upstream-watch-2026-10-29`. Accessible metadata
collections and every release's assets were paginated; exact main ranges, refs,
changed/new branch counts, workflows, dependencies, documentation and packaging
deltas are retained. Source review is targeted: 15 saved patches, selected tests
and 120 new/closed/content-revised topical headings/excerpts, not every branch,
large generated coefficient table or complete discussion. Historic full-source
reviewed heads stay unchanged. No upstream/application tests or code, installers,
models or providers were executed; no runtime/dependency/install changes.

| Source | Fresh state and publication evidence |
| --- | --- |
| PhotoCraft | [`69b8fd9c`](https://github.com/storytold/photocraft/tree/69b8fd9c14b276b07c5d5d2cc88bba08dc4474bc): **85 commits / 380 paths**, 314 heads/19 tags. New [0.17.0](https://github.com/storytold/photocraft/releases/tag/v0.17.0), 28 assets, tag `b8c3f3aa`; captured main is 15 commits later. Typed render reasons and baseline policy are released; selected frame-stage/checked-damage work is later main. The tag has `render_path.rs` but no `frame_stages.rs`, checked directly. |
| VectorCraft | [`5fd2282b`](https://github.com/storytold/vectorcraft/tree/5fd2282b79b519078995bccb7356a00a5553c863): **37 commits / 467 paths**, 409 heads/20 tags. New [0.18.0](https://github.com/storytold/vectorcraft/releases/tag/v0.18.0), 28 assets, tag `68b68a30`; main is 35 commits later. Most current changes are strict-Clippy refactors; later main removes experimental Windows 7 support and fixes a deterministic PDF comparison. |
| RAWmakase | [`82446031`](https://github.com/pch/rawmakase/tree/824460317378be717e663e701b8359f3c4520a84): **37 commits / 166 paths**, 153 heads/34 tags. New [0.4.7](https://github.com/pch/rawmakase/releases/tag/v0.4.7) and [0.4.8](https://github.com/pch/rawmakase/releases/tag/v0.4.8), 23 assets each; latest tag `bc306992`, main 2 commits later. Loupe/minimap and initial histogram-based tone are released; per-level texture/four-fit tone refinement is later main. |
| OmaPhoto | Fresh [repository](https://github.com/ZacharyZhang-NY/OmaPhoto) and API still 404. Source/collections unavailable; historic successful baselines retained. Repeated failure, no repeated alert. |
| Omastrator | Fresh [source](https://github.com/iretonsean/Omastrator) and API still 404. [Product](https://seanireton.com/omastrator) 0.3.2, [notes](https://seanireton.com/omastrator/releases) 0.3.6 and fresh linked HEAD-only filenames 0.3.6-1 remain; visible text unchanged. No package download/source mapping/runtime qualification. |
| Tenzen | [Latest-release JSON](https://tenzen.studio/api/v1/vector-studio/releases/latest) advances **0.1.20 → 0.1.21**. Product/download/Linux pages add commercial-use/privacy/notices links; journal pages 1–2 unchanged. Newly followed first-party legal pages and a 788-entry Vector component inventory are recorded separately below. No new Vector editing behavior, public app repository or desktop/Linux qualification established. |

Previously recorded release notes/assets are unchanged. All captured-head CI now
reports success; yesterday's PhotoCraft Windows integration failure remains a
dated observation, not a current failure or an Omuse qualification result.
Collections are live/non-atomic; issue reports and open PRs remain reports/proposals.

### Useful additions within existing milestones

The 28 October XML-depth, explicit-endpoint, selection-feather and PSD-memory tasks
retain their place. These additions refine the existing performance, navigation
and photo-quality work rather than reopening delivered 0.12 behavior.

| Priority / decision | Primary source and actual Omuse support | Concrete next step / benefit, effort, risk and fit |
| --- | --- | --- |
| **1 · Adopt measurement design within Q02/Q06: explain slow work** | PhotoCraft has released [typed render-path reasons](https://github.com/storytold/photocraft/commit/dfdfb503394ddbab8e4c55d57f5a6b99e101e677), plus main-only [bounded frame-stage records](https://github.com/storytold/photocraft/commit/5c94fb207400e4e65ac3df37398f0ce473e34e62) and [checked changed-tile damage](https://github.com/storytold/photocraft/commit/2119158a5efa5a88eb7c174c313c3a837d5c4940). Omuse already compares display-tile pixels, reuses unchanged RenderImages, expands regional updates through a halo and has a regional-conversion benchmark. Its `update_region` contract still requires a complete damage hint. No corresponding bounded end-to-end stage record was found in the inspected paths; no identical missed-damage bug or speedup was demonstrated. | First add local opt-in bounded timings for input/job wait, CPU composition, conversion and tile submission, tied to source/revision and operation. Distinguish CPU composition, GPU presentation/submission and genuinely measured GPU/present timing; GPUI drawing is not proof of GPU photo effects. Extend existing display tests with a full-frame oracle after clipped/group effects, mask Undo and moved extents. Keep user data/paths/prompts out of diagnostics. **High speed/stability value; medium effort; low–medium measurement/privacy risk; fits existing tiles and reviewed-diagnostics plan.** |
| **2 · Investigate shared-canvas detail navigation: loupe and compact overview** | RAWmakase 0.4.8's [magnifier/minimap implementation and tests](https://github.com/pch/rawmakase/commit/6b48430831dcc66047dc330b63e251ea9ac293ee) uses bounded independent region rendering, reuse margins and stale-photo cleanup. Omuse already has zoom/pan/Fit, plus bounded native-layer pixel crops for removal review (`advanced_ui.rs::removal_detail_rect`). That is not a general canvas loupe or minimap. | Reuse bounded detail/cached-tile primitives for an optional lens while the composition remains fitted, and an unobtrusive viewport overview when zoomed. Label rendered-canvas versus native-layer pixels accurately; use proper display/source transforms and DPI. Qualify edge crops, rotations, 8/16-bit presentation, mask/brush modes, keyboard conflicts, page/source switches, stale jobs and memory/cancellation. Never present an enlarged Fit thumbnail as native detail. Keep one window and the existing shortcut search. **High practical inspection value; medium; medium input/geometry/render risk.** |
| **3 · Investigate P02/RAW tone quality: content-aware shadow/highlight corpus** | RAWmakase releases [histogram/texture-conditioned tone rules](https://github.com/pch/rawmakase/commit/a18f09cd37ac91d67b09a00aba3cbfff1ce4f753); later main adds [per-level texture and four-fit averaging](https://github.com/pch/rawmakase/commit/6bcf70ca41265dc80432f6f4cc18ac47452021c2). These are fitted small networks/tables, not a simple transferable slider formula. Omuse already has versioned monotonic SmoothV1 shadow/highlight controls, Native16 developed-RGB evaluation and an automatic neutral estimate. It lacks this scene-dependent tone rule. No Omuse photographic advantage was measured. | Add independently owned/licensed backlit portraits, smooth dark walls, textured shadows, bright skies and clipped tops to the existing tone corpus. Compare detail already present in source, noise, halos, neutral colour and monotonicity before proposing a new opt-in recipe version. Any scene statistics must be bounded, source/profile/mask/revision-specific and consistent between preview, Apply, export and reopen; retain current recipes exactly. Review fitted-data provenance/rights, inference/working-memory cost and CPU/reference agreement before reusing any weights. **High possible photo benefit; large; high colour/appearance/provenance risk; investigate after reliability work.** |

### Engineering refinements and deduplication

- PhotoCraft's [trustworthy baseline metadata](https://github.com/storytold/photocraft/commit/9335daaf41d6aa063c7b0eedc1ac894016a009c9) and [refusal of a baseline when any run fails](https://github.com/storytold/photocraft/commit/f342dba86ed2f94145679ad59ad4401f74185d53) refine Q02 qualification: exact source/build/hardware/backend/dimensions, warm/cold scope, repeat/tail results, explicit missing/failed rows and contention. Keep old Omuse measurements immutable and candidate-scoped; do not copy upstream timings into a claimed Omuse improvement.
- VectorCraft's released [nonzero filtered-test guard](https://github.com/storytold/vectorcraft/commit/9997ff021503e4f323f084fb7e64618d209d0126) catches a moved test module that silently ran zero tests. Its later [fixed-date PDF test](https://github.com/storytold/vectorcraft/commit/12414aa9f67f3c55a30e690eb130a5fc9da2933a) separates metadata nondeterminism from drawing equivalence. Add equivalent guard requirements to existing targeted qualification; no Omuse zero-test incident or PDF defect asserted.
- RAWmakase's released [parallel prediction cancellation/zero-bit refusal](https://github.com/pch/rawmakase/commit/4fe565724805502135eced2879820984cd1bc146) is a decoder-budget reference. Omuse delegates camera decoding to dynamic LibRaw; no progress/cancel hook is present in the inspected `raw_import.rs` adapter. Audit the actual import UI/worker cancellation contract and establish a bounded admission/stop test before promising interruptible decoding. Do not port a foreign Huffman implementation or replace LibRaw from this finding.
- [Batch Auto Settings/presets](https://github.com/pch/rawmakase/commit/e37f76c8a79538af2cd47bf099b19b4c3527388c), folder stacks and catalog import extend upstream library workflows. Omuse already has content variants, recipes and optional future catalog work; defer a catalog/stacks subsystem while core editing is being qualified. No calendars or scheduling.
- [Duplicate profile-name handling](https://github.com/pch/rawmakase/commit/ecd5567941e534582b702708931411ced8dbd3b7) refines existing profile-provenance requirements: distinguish file/content identity from a display name. Omuse has no qualified DCP library to which this exact bug applies.
- Exact ancestry now puts yesterday's XML preflight, windowed feather, PSD streaming and explicit-endpoint reference commits in PhotoCraft 0.17/VectorCraft 0.18, and earlier mask-overlay/SMB work in RAWmakase 0.4.8. They remain the same **planned Omuse** tasks; upstream publication does not implement them here.
- Config/workflow/dependency/NOTICE/platform-packaging deltas were inspected, including Flatpak network permission for upstream update checks, FreeBSD target selection and removal of VectorCraft's experimental Windows 7 lane. No Omuse packaging/installer was rechecked or altered as a substitute for research. Root licences remain PhotoCraft/VectorCraft **MIT OR Apache-2.0**, RAWmakase **MIT**; exact external dependency, fitted-data, model, font, fixture and asset rights still need review before reuse. No code, weights, branding, assets or provider entitlement adopted.

### Tenzen: new first-party legal evidence, still a website watch

Fresh [commercial-use](https://tenzen.studio/legal/commercial-use/),
[privacy/data handling](https://tenzen.studio/legal/privacy/) and
[third-party notice](https://tenzen.studio/legal/third-party-notices/) pages describe
local desktop editing, optional cloud/feedback flows and proprietary-app
redistribution limits. These are published statements, not inspected runtime or
a legal audit. The linked [Vector component inventory](https://tenzen.studio/legal/notices/vector.json)
lists 788 entries and is dated 27 October; it is not proof of the exact installed
0.1.21 component set or publication of Tenzen's application source. No public
app repository was established. Model-license notes on Photon and macOS codec
notes on Capture are other products and do not establish an Omuse/Vector issue.
Omuse already has dependency notices, optional provider disclosure and local-only
controls; use the clearer separation of local/remote/support data as documentation
inspiration, without copying proprietary text or treating asset notices as app
source permission. No new Vector editing feature was established from the footer
or version change.

## Daily review — 28 October 2026

Research only. All six sources received fresh independent checks before source
comparison. Evidence: `Omuse-release-evidence/upstream-watch-2026-10-28`.
Complete accessible paginated metadata, exact refs/main/config inventories and
targeted implementation/test hunks from 18 saved patches were inspected. This is
not a full review of every branch, older refreshed issue or discussion. Historic
complete-source baselines remain unchanged. No upstream/application tests, code,
installers, models or providers were executed, and no runtime change was made.

| Source | Fresh evidence since 27 October |
| --- | --- |
| PhotoCraft | [`eb6c1abf`](https://github.com/storytold/photocraft/tree/eb6c1abf75c60dda13a3de0aa4e7bdd5f4c43915): **375 commits / 357 paths**, 314 heads/18 tags. Latest stays [0.16.0](https://github.com/storytold/photocraft/releases/tag/v0.16.0), 28 assets; captured main is 1,109 commits after tag. Selected XML, selection, PSD and retouch changes below are **merged unreleased**. |
| VectorCraft | [`54c4f826`](https://github.com/storytold/vectorcraft/tree/54c4f82638f0dc55120becb41264b11af73e765d): **51 commits / 98 paths**, 409 heads/19 tags. Latest stays [0.17.0](https://github.com/storytold/vectorcraft/releases/tag/v0.17.0), 28 assets; main is 509 commits later. Explicit endpoints, generated IDs and proxy budgets are **merged unreleased**. |
| RAWmakase | [`80d3bed3`](https://github.com/pch/rawmakase/tree/80d3bed3963c1d345bb11f861132763986d1dcd5): **59 commits / 131 paths**, 142 heads/32 tags. Latest stays [0.4.6](https://github.com/pch/rawmakase/releases/tag/v0.4.6), 23 assets; main is 97 commits later. Overlay-choice, wider LUT spaces, embedded XMP and share cleanup changes are **merged unreleased**. |
| OmaPhoto | Fresh [repository](https://github.com/ZacharyZhang-NY/OmaPhoto) and API still 404. Current source/collections unavailable; successful baselines retained. Repeated failure, no repeated alert. |
| Omastrator | Fresh [repository](https://github.com/iretonsean/Omastrator) and API still 404. [Product](https://seanireton.com/omastrator) 0.3.2, [notes](https://seanireton.com/omastrator/releases) 0.3.6 and linked HEAD-only filenames 0.3.6-1 remain; visible text unchanged. Source mapping/runtime unverified. |
| Tenzen | [First-party release metadata](https://tenzen.studio/api/v1/vector-studio/releases/latest) advances **0.1.19 → 0.1.20**, with the same advertised six platform/architecture targets. Product, journal pages 1–2, download and Linux visible text unchanged. No attributable new Vector feature notes or published source link established; no payload/runtime/Linux qualification. |

All releases and each release's assets were paginated; prior notes/assets are
unchanged. All refs, exact main ranges, changed/new branch counts, open issues/PRs,
closed updates since 26 October overlap and captured-head workflows are retained.
Metadata is non-atomic; refreshed old issue headings and reports are not verified
defects. PhotoCraft's captured [CI run](https://github.com/storytold/photocraft/actions/runs/40591065884)
fails the Windows integration Test step; job metadata was inspected, cause not
diagnosed. Other captured CI is successful. No remote result qualifies Omuse.

### Ranked remaining work within existing milestones

| Priority / decision | Actual source and Omuse boundary | Next step / benefit, effort, risk and fit |
| --- | --- | --- |
| **1 · Investigate Q06/V06: reject excessive XML depth before DOM parsing** | PhotoCraft's [XML preflight and regression source](https://github.com/storytold/photocraft/commit/027bfb30ed95c0e3df9ddbe21bc640eb9f51e888) is now merged. Omuse `xmp_preset.rs` caps input at 256 KiB/2,048 nodes and later rejects depth above 16; editable SVG caps 12,000 nodes and later rejects above 48. Both depth checks follow DOM construction. Current pinned `roxmltree 0.21.1` tokenizer statically recurses `parse_element → parse_content → parse_element`; a post-parse depth rule cannot prevent that descent. No Omuse crash or exploit was executed. | First add isolated subprocess/small-stack holdouts for deep XMP and editable SVG, including comments, CDATA, quoted attributes, BOM, malformed XML and the existing DTD refusal. Design a bounded non-recursive token/depth preflight before the first recursive parse; preserve exact existing acceptance/limits, error handling, Review/Keep and source identity. Audit other import call sites before claiming complete coverage. **High stability value; small–medium; medium parser-compatibility risk; native import fit.** |
| **2 · Investigate V01: choose the second endpoint explicitly** | VectorCraft's [explicit endpoint precedence](https://github.com/storytold/vectorcraft/commit/1ffc04506c24899046db48c63e25ff650066a404) and [compound nearest-pair tests](https://github.com/storytold/vectorcraft/commit/44044d93baf10d1595ceb217a1c0a7f3fedfcd8d) are source-backed references. Omuse already splits/joins compound paths; `vector_edit::join` accepts two explicit endpoints and preserves unrelated subpaths. Current `vector_topology_action` takes one selected endpoint and chooses `nearest_endpoint`, so user-directed pairing is the UI gap. | Add an explicit second-endpoint choice/preview on the existing canvas, initially within one compound object; retain Nearest as a clearly named fallback. Test all end orientations, coincidence/closure, handles, untouched holes/contours, transformed objects, Escape, one-step Undo and project/SVG/PDF output. Cross-object joins need a separate style/transform policy; no extra vector window. **High drawing-control value; medium; medium geometry/focus risk.** |
| **3 · Investigate Q02: window selection feather work** | PhotoCraft's [windowed tool feather implementation/tests](https://github.com/storytold/photocraft/commit/55b8df82fc74f01bfa24cef45599c603e6121dd0) preserve full-canvas fractional coverage while reducing temporary work. Omuse `Editor::feather_selection` currently clones the full selection into GrayImage and synchronously blurs the full canvas. Its dense 8-bit selection representation and image blur kernel differ from upstream's tiled/f32 model. No Omuse latency or memory improvement was measured. | Benchmark bounded small selections on large eligible canvases, then compare a support-expanded region to the current full-image oracle. Preserve Gaussian support/border policy, fractional origins, mask bytes or a documented tolerance, Add/Subtract/Intersect, complement/empty/full masks and untouched pixels. Any background job must capture selection/document revision, cancel and reject stale results. Keep full-work limits and old appearance. **High potential responsiveness benefit; medium; medium edge/quantization risk; shared-canvas fit.** |
| **4 · Investigate Q04/Q02, defer decoder replacement: PSD memory** | PhotoCraft's [read-at/banded PSD source and tests](https://github.com/storytold/photocraft/commit/4915f0970e3e1356839d606b45bd97b709c70c78) and [direct plane writing](https://github.com/storytold/photocraft/commit/b23eabf60cb1fd02d43ae2db2398e68d3d61f3e5) avoid extra full buffers. Omuse already preflights headers, limits 8-bit files to 512 MiB and 16-bit inputs to 64 MiB, bounds export work and reports conversions. Its importer still reads an admitted file into a Vec, and it lacks the upstream tile-backed architecture. | Measure a licensed/synthetic layered corpus under current caps first: I/O, encoded buffers, merged/layer planes and peak memory, with short reads, truncation, RLE/ZIP and cancellation. Design bounded read-at/banded decoding only where measurements justify it; keep limits, ICC/masks/16-bit preservation and no partial successful open after read failure. Upstream timings are not Omuse gains. **High for larger files; large implementation effort; high format/ownership risk.** |

### Deduplication, qualification refinements and rights

- The previous SMB save task stays one task. RAWmakase now [copies metadata through the created handle](https://github.com/pch/rawmakase/commit/cae4eedaa31c132c8a09a9ee20c7060541fa5a87) and [leaves uncertain share copies for manual cleanup](https://github.com/pch/rawmakase/commit/3a2b308ff3c5160a5e3fc58b9c077346a2932d5c), rather than removing a name another client may replace. Extend eventual two-client save/copy/cleanup holdouts; do not transplant catalog deletion into Omuse's package saver or claim a reproduced local failure.
- RAWmakase's [discard revalidation](https://github.com/pch/rawmakase/commit/c6fb2469b91d8e0c68e205d1851db230c48601fe) is a Q06 stale-dialog pattern: file reappearance or another modal must not discard now-saveable work. Omuse's existing dirty/Retry/Save Copy/source fences remain; no catalog relinker is added.
- [Preserving a mask overlay choice](https://github.com/pch/rawmakase/commit/d4cf81563ab3eb39765ca25c380a1237b24aa02a) addresses yesterday's user report in later main. Omuse already has independent mask inspection and guided review; these differ from upstream parametric masking. Retain the explicit user choice in future P04 mask UX, not a second editor.
- [Waiting Remove strokes retaining brush settings](https://github.com/storytold/photocraft/commit/b0b100643bb880923a664b3c9226468c2b70178e) is a regression reference. Omuse already stores a captured Brush in active Stroke and tests retouch job/source changes; no identical pending-batch bug established. Extend holdouts if batching is added.
- [Linear SVG definition IDs](https://github.com/storytold/vectorcraft/commit/19d4adb39c4033672b7365e460c5952a9ca8c5bc) does not imply the same quadratic search in Omuse: its gradient/clip IDs derive from validated object IDs. Keep deterministic/collision and large-export holdouts; do not port an unused prefix allocator or quote upstream speedups.
- Linked-image [header/decoder budgeting](https://github.com/storytold/vectorcraft/commit/6213302260b998172c51f4958b60428e16e4da83) and whole-number shape counts refine future proxy/command tests. Omuse's imported images are embedded/bounded and star/polygon controls already have integer bounds. No new linked external-image permission is proposed.
- [Display P3/Rec.2020 RGB-table support](https://github.com/pch/rawmakase/commit/a183006b6ee81878d9b900651952033b3aee06b6) refines existing RAW phase 5 colour-space/provenance work; keep 0.12 encoded-sRGB looks exact. [Embedded CR3 XMP](https://github.com/pch/rawmakase/commit/dc56b88574dffef06b911b8bfb6eaf04a628e564) adds future metadata-precedence corpus cases, not calibrated camera appearance or full Adobe settings parity.
- Dependency/workflow/platform-packaging deltas were captured, including shared `craft-libs@92d392cf`, NOTICE/asset changes and per-user/architecture installer policies. External widget implementation and every installer-policy test were not independently qualified. This watch did not recheck Omuse's Windows installer.
- PhotoCraft/VectorCraft roots remain **MIT OR Apache-2.0**; RAWmakase **MIT**. Exact dependency revisions/notices and fixture/font/model/asset/profile rights need review before copying. Omastrator/Tenzen website claims grant no source/asset reuse permission. No source, dependency, branding, asset, model or new provider entitlement adopted.
- Existing 0.12 save/removal/clipping/LUT/gradient/font/shortcut/Native16/XMP/guided-mask deliveries remain closed at their recorded scope. Previous live-baseline, joined-script, reviewed-diagnostics, JPEG and tiny-logo proposals remain single roadmap tasks.

## Daily review — 27 October 2026

Research only. All six sources received fresh independent checks before comparison.
Complete accessible metadata and targeted source/test review are recorded under
`Omuse-release-evidence/upstream-watch-2026-10-27`; all historic complete-source
reviewed heads remain unchanged. Current Omuse source, tests and release evidence
were compared statically. No upstream or Omuse application tests, installers,
models or providers were run; no runtime changes or new performance claims.

| Source | Fresh evidence since 26 October |
| --- | --- |
| PhotoCraft | [`d42f9da9`](https://github.com/storytold/photocraft/tree/d42f9da94a421980d7130c63ca2953e47802cfbe): **318 commits / 1,063 paths**, 313 heads/18 tags. Latest remains [0.16.0](https://github.com/storytold/photocraft/releases/tag/v0.16.0), 28 assets; captured main is 734 commits later. Much of the delta moves modules/tests; targeted new font validation, clipboard ownership and future-workspace retention inspected. |
| VectorCraft | [`eb0e99a5`](https://github.com/storytold/vectorcraft/tree/eb0e99a5531cd6eca6222d149442c2f5ac0b3977): **387 commits / 1,043 paths**, 401 heads/19 tags. Latest stays [0.17.0](https://github.com/storytold/vectorcraft/releases/tag/v0.17.0), 28 assets; main is 458 commits later. Joined-script outlines, CSS parsing, undo ownership, tracing and aggregate image budgeting inspected below; these selected changes are **merged unreleased**. |
| RAWmakase | [`40701bf6`](https://github.com/pch/rawmakase/tree/40701bf69a215a7f26d4270f01248b4e7560b779): **86 commits / 176 paths**, 130 heads/32 tags. New [0.4.6](https://github.com/pch/rawmakase/releases/tag/v0.4.6), tag `151fdf86`, has 23 assets; main is 38 commits later. Crash diagnostics, mask pin movement and LUT-space selection are released; the selected SMB/copy-handle and camera-metadata follow-ups are later main code. |
| OmaPhoto | Fresh [repository](https://github.com/ZacharyZhang-NY/OmaPhoto) and API still 404. Current collections/source unavailable; historical baseline retained. Repeated failure, no new alert. |
| Omastrator | Fresh [source](https://github.com/iretonsean/Omastrator) and API still 404. [Product](https://seanireton.com/omastrator) stays 0.3.2; [notes](https://seanireton.com/omastrator/releases) 0.3.6; linked HEAD-only filenames 0.3.6-1. Visible text unchanged; source mapping and runtime remain unverified. |
| Tenzen | [First-party release metadata](https://tenzen.studio/api/v1/vector-studio/releases/latest) advances **0.1.18 → 0.1.19** with the same advertised six platform/architecture targets. [Product](https://tenzen.studio/vector/), [journal](https://tenzen.studio/blog/) pages 1–2, download and Linux visible text are unchanged. No attributable new Vector feature notes or published source link established. No download/runtime/Linux qualification. |

All releases and each release's asset metadata were paginated, including older
identities/notes; no previously recorded note or asset changed. All refs, exact
main ranges, changed/new branch counts, open issues/PRs and recently changed
closed issues/PRs (25 October overlap), captured-head workflows and configuration
deltas are retained. Collections are live/non-atomic. Full branch implementations,
large mechanical moves and complete discussion bodies are not exhaustively reviewed.

### Ranked next steps, deduplicated into the existing roadmap

| Priority / decision | Source and actual Omuse boundary | Concrete next step / benefit, effort, risk and fit |
| --- | --- | --- |
| **1 · Adopt qualification within Q06: shared-drive publication safety** | RAWmakase's unreleased [Linux SMB exclusive-rename refusal](https://github.com/pch/rawmakase/commit/ae01f1ec206ae1054bc2edbb4fa9d32e14ded46b) and [copy-through-created-handle tests](https://github.com/pch/rawmakase/commit/ad92fa9e47635b9641c1512b23732a4e6fc14093) identify a filesystem contract worth checking. Its two-mount race result is an **upstream report**, not an Omuse reproduction. Omuse already stages/syncs complete packages, guards identity/access metadata, preserves rollback/recovery and uses Linux `RENAME_EXCHANGE`/`RENAME_NOREPLACE`; there is no explicit CIFS capability gate in these publication functions. Local fault tests do not establish remote server semantics. | Qualify a disposable SMB share using two clients/mounts: competing destination creation/replacement, disconnect, reopen and Retry/Save Copy; retain both originals and exact bytes. Specify a fail-closed outcome where required atomicity/identity/durability cannot be established, with a local-copy path. Do not blanket-disable local saves or transplant catalog file moves into project saving. **Very high data-integrity benefit; medium initial fixture work; high policy risk; fits current save/recovery design.** |
| **2 · Investigate within V06/Q04: bounded SVG declaration tokenization** | VectorCraft's [quote/parenthesis-aware CSS splitting and tests](https://github.com/storytold/vectorcraft/commit/29a98b750ac90e530d6bd03b45ea56b8cae2ca72) replace naïve semicolon splitting. Omuse `vector_svg_scene.rs` likewise splits inline declarations in validation, property lookup and hidden-style retention. A quoted semicolon in an otherwise supported font-family can be mistaken for a property boundary; this is a static compatibility gap, not an executed import failure. Existing external-resource/script/compositing restrictions remain intentional. | Add independent cases for quoted/escaped semicolons, local gradient URLs, malformed quoting and hidden groups. If confirmed, use one bounded declaration scanner across all three paths, preserving original values and existing resource/attribute allowlists. Require unchanged geometry/styles/save/reopen and clean refusal of unsupported input. **Medium compatibility benefit; small–medium; medium parser risk; strong native interchange fit.** |
| **3 · Investigate within Q06/support: useful local crash diagnostics** | RAWmakase 0.4.6 has [bounded panic records](https://github.com/pch/rawmakase/commit/e62bf3e6ebfaf679af098044028142e105e805f2), [serialized rotation under simultaneous panics](https://github.com/pch/rawmakase/commit/fb6c877a2999897b81117a6f4998ac6a547c3df3) and [whole-field path/login withholding](https://github.com/pch/rawmakase/commit/2d936615642c1f752a08df99b45e413078b76b30). Omuse already has owner-locked recovery and caught worker failures; its current main/UI lacks an equivalent app-owned crash-record plus reviewed Copy Diagnostics flow. Recovery must stay separate from reporting. | Design a capped local record and **preview/copy** report containing version/source, renderer/backend, bounded job state and capability facts. Whitelist/redact before sharing; exclude artwork, prompts, filenames, credentials, login and provider output. No automatic upload or issue creation. Qualify concurrent rotation, denied/full disk, poisoned/reentrant paths and next-launch behavior. Distinguish unwind panics from abort/OOM/native crashes; never continue an inconsistent session. **High public-support benefit; medium; medium privacy/lifecycle risk; GPUI integration needs its own design.** |
| **4 · Investigate within V04/Q04: joined-script text on curves** | VectorCraft's [bounded bending and regression source](https://github.com/storytold/vectorcraft/commit/e56aa356b5fa187596427177981de8017dbc8b03) keeps cursive joins connected. Omuse already retains live curved text, resolved fonts and portable outlines; its usvg path uses rotated clusters and has no explicit joined-outline deformation. No Omuse visual defect or improvement was measured. Upstream Arabic tests may return early without a suitable installed font. | Extend existing typography qualification with independently licensed Arabic and another joining script, straight/tight/reversed/transformed guides, combining marks, Latin controls and actual font identities. Establish the gap visually before adopting deformation. Any change needs bounded work/cancellation, explicit versioned interpretation, Keep/Undo, guide edit/reflow, old-project stability and SVG/PDF outline agreement. **High for multilingual logos; medium–large; high shaping/geometry risk; shared-canvas fit.** |

### Other findings and earlier work

- Extend the existing tiny-logo tracing corpus with [cut-edge mapping after the rare-colour budget fills](https://github.com/storytold/vectorcraft/commit/5d2a9099f167ea81837f1736fb0c824ad620f41e), not a new tracing rewrite or an unmeasured speed claim.
- [Canceled undo-scope journal ownership](https://github.com/storytold/vectorcraft/commit/389dce727d3704b7d040a097035ac56fca79cf96) and [cross-document batch steps](https://github.com/storytold/vectorcraft/commit/056274f5d6e6503d446dd5287de239f0626f70d8) refine Q06 holdouts. Omuse does not share this journal-index implementation; test dialog/gesture/assistant cancellation against unrelated page/document edits rather than declaring the same bug.
- PhotoCraft's [selected-face validation](https://github.com/storytold/photocraft/commit/f632ef06cb80c392c72cb2073acadbafc9c5c528) and [fallback-cache cases](https://github.com/storytold/photocraft/commit/3f2229b9adfe252101fd8330b2f8b09a48d7f2a9) refine Q04's existing TTC/missing-font coverage. Omuse's fontdb/usvg/GPUI path differs; no egui font-registration patch or new font bundle proposed.
- [Preserving newer workspace JSON](https://github.com/storytold/photocraft/commit/9258857660b681cb0f91191dad0c6829dead7f1e) is a forward-compatibility pattern. Omuse has simple preference fields, not this docking schema; defer custom docking, retain unknown/newer-data cases when versioning preferences. [Floating-panel clipboard ownership](https://github.com/storytold/photocraft/commit/3154f079bb8059a9c70490f159a2f2f7649a9568) is a focus-test reference, not a reason to add another vector window.
- RAWmakase 0.4.6's [pin movement](https://github.com/pch/rawmakase/commit/1ef61ac29150a584ac7cfc6c0a395f1da677ba7c) is inspiration for future parametric local-adjustment masks. Omuse already moves layer masks/content and has range/guided masks; these are different models. Preserve source identity, one-gesture Undo and stationary range/AI masks; defer a second mask editor.
- [Adobe RGB/ProPhoto LUT interpretation](https://github.com/pch/rawmakase/commit/a0067706244b96820d836b8eaaab00aa19ca78f3) refines RAW phase 5, not the delivered encoded-sRGB `.cube` feature. Space/encoding must be retained in recipe identity and conversion/order independently qualified before wider-gamut looks; existing sRGB projects stay exact.
- Yesterday's live-baseline proposal remains open. The previously unreleased Fujifilm scale follow-up is now in 0.4.6 (verified ancestry); camera-coefficient qualification stays the same planned task. Delivered 0.12 save/removal/clipping/LUT/gradient/font/shortcut/XMP/Native16/guided-mask work stays closed at its documented scope.
- Root licences remain PhotoCraft/VectorCraft **MIT OR Apache-2.0**, RAWmakase **MIT**. PhotoCraft's shared dependencies move to `craft-libs@495e5971`; exact external licences/notices and font/model/fixture rights still need audit before copying. Omastrator/Tenzen website claims establish no source/asset reuse permission. No dependencies, provider entitlement or redistributed assets were added.

## Daily review — 26 October 2026

Fresh checks completed independently for all six sources before comparison.
This is research against **released Omuse 0.12**, runtime `9c684cae`: all 505
qualified Rust source/manifest files still match. No upstream code, app tests,
installer payloads, models or providers were executed, and no publication or
installed-app change was made. Earlier review dates and measurements stay intact.

| Source | Fresh captured identity and meaningful delta |
| --- | --- |
| PhotoCraft | Main [`cece50d5`](https://github.com/storytold/photocraft/tree/cece50d513fdf114c60ffb2b82e3be67e59eab2e), **418 commits / 477 paths** since `c65b5d25`; 308 heads/18 tags. New [0.16.0](https://github.com/storytold/photocraft/releases/tag/v0.16.0) has 28 assets, tag `b1794c6e`; main is 416 commits beyond it. Yesterday's JPEG fallback/error work is now **released**, verified by ancestry. New TIFF extra-plane/font-read work inspected below is **merged unreleased**. |
| VectorCraft | Main [`4ddd0332`](https://github.com/storytold/vectorcraft/tree/4ddd0332cf1d587ee56e972fd54892fb5022f1d1), **72 commits / 241 paths**; 395 heads/19 tags. New [0.17.0](https://github.com/storytold/vectorcraft/releases/tag/v0.17.0), 28 assets, tag `43313f94`; main is 71 commits beyond it. Earlier trace/keymap work is now released. The direct live type-path anchor edit inspected here is **merged unreleased**, not a 0.17 guarantee. |
| RAWmakase | Main [`433ce600`](https://github.com/pch/rawmakase/tree/433ce6000cb72b44ceaa51557c6fd4f7b68c7a78), **49 commits / 102 paths**; 113 heads/31 tags. New [0.4.5](https://github.com/pch/rawmakase/releases/tag/v0.4.5), 23 assets, tag `ca6f2023`; main is 8 commits beyond it. Camera-supplied lens corrections and mask-rename fencing are released. A later Fujifilm distortion-scale correction and decode baselines are merged after the tag; keep these source states separate. |
| Tenzen Vector | Fresh first-party product/download/Linux text and [latest metadata](https://tenzen.studio/api/v1/vector-studio/releases/latest) remain **0.1.18**. [Journal](https://tenzen.studio/blog/) adds 25 October's [Capture release-video storyboard article](https://tenzen.studio/blog/release-note-to-product-video/), shifting an older post to page 2. This is presentation advice, not a new Vector feature or desktop qualification. No linked public source or attributable Vector changelog established. |
| OmaPhoto / Omastrator | Fresh public repository page/API still 404; preserve prior successful source baselines and do not call current source unchanged. Omastrator product/release text remains unchanged: 0.3.2 product label/0.3.6 notes; fresh linked package **HEAD** filenames remain 0.3.6-1. Package bodies, source mapping and runtime remain unverified. Repeated access failures are not a new alert. |

All accessible release metadata and **68 release-asset collections** were
paginated, alongside every open issue/PR, recently closed updates overlapping
from 24 October and workflows on each captured main. Source coverage includes all
advertised refs, exact main commit/path/tree/configuration inventories and changed/
new branch counts. Source/test review is targeted: 12 saved commit patches and
selected code/test hunks, not all 477/241/102 changed paths or full discussions.
Live collections are non-atomic. Historical complete-source reviewed heads stay
unchanged; metadata inspection is not a complete code-review baseline.

### Ranked remaining opportunities

| Rank / decision | Primary source/tests and actual Omuse boundary | Next implementation or qualification step | Benefit · effort · integration risk / fit |
| --- | --- | --- | --- |
| **1 · Investigate within V04: edit a live text baseline directly** | VectorCraft's [direct anchor drag with text reflow](https://github.com/storytold/vectorcraft/commit/ec97ee2c80ab3427fbb3fbf89dacd4a6c7b226cb) includes document/world transform validation, bounds rollback and engine/tool tests. Omuse already retains `TextOnPath.guide`, editable text/font/tracking/offset/alignment, Replace guide and portable glyph outlines. But selection forces live path text into Select mode and node/topology edits require conversion; the remaining gap is editing the **guide**, keeping text live. | Reuse the existing text recipe/shaping transaction for an explicit **Edit baseline** mode on the shared canvas. Keep world/local transforms, handles, offsets and original guide stable; coalesce/cancel reflow, fence source/font changes and keep the existing 512-character/512-guide-anchor budgets. Qualify transformed guides, missing fonts, Escape after earlier edits, one-gesture Undo, save/reopen and SVG/PDF outline agreement. Preserve older recipe interpretation; version new retained data only if needed. No new vector window or claim that live curved text is absent. | High for logos/posters/social content · medium · medium shaping/focus/history risk · strong GPUI/shared-canvas fit. |
| **2 · Investigate within RAW phase 5: camera-supplied lens correction provenance** | RAWmakase [embedded Olympus/Panasonic correction extraction](https://github.com/pch/rawmakase/commit/af35e257cbc4f236f0ee6034c37830177945f392), [optical-centre/framing source and tests](https://github.com/pch/rawmakase/commit/52da1bf3e4c2ff10a802ad57720c428b5ee605e8), plus the **unreleased** [Fujifilm scale follow-up](https://github.com/pch/rawmakase/commit/c4d4fe823e51a2f3a75d2c493df18ab3c70c202a). Omuse has LibRaw development, retained 16-bit developed RGB and manual optics; no camera MakerNote coefficient pipeline or calibrated correction claim. | Refine the existing calibrated-profile milestone, not a new RAW decoder rewrite. First define bounded extraction, camera/lens/crop/optical-axis units and hashed provenance; qualify one independently licensed/owned camera family with untouched source, orientation/default crop, no-fold sampling, CA/green framing, alpha and save/reopen. Keep opt-in/versioned recipes and generic existing grades unchanged. Establish per-camera agreement independently before expanding; upstream's Lightroom comparisons are not Omuse evidence. Do not redistribute Adobe profiles or camera reference files without rights. | High for camera photographs · large · high geometry/colour/provenance risk · native recipe fit, but extraction/order needs its own design. |
| **3 · Adopt qualification patterns within Q04/Q06, not unproven fixes** | PhotoCraft's [TIFF extra-sample allocation/reporting tests](https://github.com/storytold/photocraft/commit/f71c8b4680a9053426fa7e854b96c1450a1ab074) separate drawable pixels from optional planes and report dropped extras. RAWmakase [Escape/history-targeted rename fencing](https://github.com/pch/rawmakase/commit/e08e82b434451225224283fd0b404abade5dd2cc) now ships in 0.4.5. Omuse already applies decoder limits/retained precision and dialog/source/Undo guards; no identical defect was reproduced. | Add small generated TIFF cases for extra planes/reserved ExtraSamples values and a constrained budget; require clean refusal or explicit conversion loss, exact retained 16-bit/alpha where accepted and no silent metadata discard. Extend current rename lifecycle holdouts for Enter, Escape, blur, Undo/preset/object replacement and late completion so the wrong target cannot inherit a name. Inspect GPUI's actual input ownership before copying egui fixes. Keep this in existing quality work. | High trust benefit · small–medium · low test-only / medium fallback-policy risk · fits existing source and native UI guards. |

### Publication updates, deduplication and engineering notes

- **Yesterday's recommendations remain single roadmap items:** JPEG/arithmetic
  input/error taxonomy is still an Omuse gap, but its upstream reference is now
  PhotoCraft 0.16.0. Earlier tiny-logo/transparent-edge tracing and shared keymap/
  `.kys` references now ship in VectorCraft 0.17.0. Publication does not implement
  them in Omuse or justify copying permissive-code dependencies without audit.
- Omuse already uses analytical Shape Builder segment crossing and narrow-region
  regressions. The [trace kept-anchor accounting change](https://github.com/storytold/vectorcraft/commit/2fedb4c2549612cf3d781f85c1966df63f5ff4ac)
  refines existing V05/Q02 budgets; do not weaken raw-work/contour limits when
  counting retained anchors. No speed or trace-quality result was measured here.
- PhotoCraft's [recovery listing key deduplication](https://github.com/storytold/photocraft/commit/b0622d20cadd7e994a51ce2f48e415efbbdec24f)
  is now released. Omuse returns one locked-owner-aware candidate, not that
  bundle-plus-sidecar listing; retain conversion/concurrent discovery holdouts
  rather than inventing an identical duplicate-list defect.
- VectorCraft's [same-name ICC profile reload](https://github.com/storytold/vectorcraft/commit/83600d33356046d34d60125d7a0c7acec83cbd5a)
  is merged unreleased. Omuse opens actual profile bytes through LittleCMS and
  has no equivalent name-keyed direct CMYK transform cache. Record content/
  generation identity if such caching is later added; this is not a current bug.
- [SVG font-read caching](https://github.com/storytold/photocraft/commit/fb1d95902d568a7d689757d5f7a9ccfa6ec7e865)
  is a profiling reference. Omuse's font database/shaping path differs; no
  per-glyph I/O defect or measurable gain is established. Remaining mask-target,
  GPU composite, DNG/JPEGXL and cache changes need their own inspected contracts.
- All old release notes/assets retain their observed identities. Current captured
  upstream CI runs report success; those remote statuses and checked-in tests
  are not executed Omuse qualification. Workflow/manifests/NOTICE/packaging deltas
  were captured, including dependency pins and target-specific signing/build
  changes. No installer or certificate workflow was adopted.

### Licensing and cost

Fresh roots remain **MIT OR Apache-2.0** for PhotoCraft/VectorCraft and **MIT** for
RAWmakase. Any selected source reuse still needs exact-revision notices and a
separate audit of transitive crates, fonts, coefficients, model/reference-file
redistribution and patent/profile constraints where applicable. Prefer small
native adapters and authored fixtures, not an egui/wgpu or alternate decoder
stack. Camera-owned coefficients are a possible route without Adobe profile
assets, not permission to redistribute every RAW/profile. Tenzen establishes no
public source licence; Omastrator's current site retains all-rights-reserved
limits. No subscription entitlement follows from any integration.

Evidence: `Omuse-release-evidence/upstream-watch-2026-10-26/` (machine-local).
These are proposed roadmap/qualification steps; 0.12 runtime and installation
stay unchanged. Older dated reviews below retain their original findings.

## Daily review — 25 October 2026

All six sources received fresh checks before comparisons. This is research and
roadmap maintenance against **released Omuse 0.12**, runtime `9c684cae`, not an
installer/release task. The 505 Rust source/manifest files match the existing
release identity; this watch executed no upstream code, app tests, installers,
models or providers and made no publication or installation changes.

| Source | Fresh evidence and coverage |
| --- | --- |
| PhotoCraft | Captured main [`c65b5d25`](https://github.com/storytold/photocraft/tree/c65b5d25d3cfee71ecdb96b6549721e0deac8840): 71 commits / 87 paths since `1c3db2e5`; 305 heads / 17 tags. Latest published **0.15.1** and its notes/assets are unchanged; main is 477 commits beyond its tag. JPEG, mask and live-dab work below is **merged unreleased**, not part of 0.15.1. |
| VectorCraft | Captured main [`8bf090b2`](https://github.com/storytold/vectorcraft/tree/8bf090b25389b48aa6f9d7415de57c9ce7ccf8cb): 196 commits / 257 paths since `4c82749b`; 391 heads / 18 tags. Published **0.16.0** and all old notes/assets unchanged; main is 492 commits beyond its tag. New trace/keymap source below is **merged unreleased**. |
| RAWmakase | New [**0.4.4**](https://github.com/pch/rawmakase/releases/tag/v0.4.4), 23 assets; tag resolves to captured main `1fbd8024`. Four commits / 26 paths since `6c60222a`; 96 heads / 30 tags. Its new source adds modal/focus handling and macOS menus; the release also promotes earlier lens-profile fixes. Calibrated lens profiles are not Omuse's current manual optics model. Open mask-rename PR630 remains a proposal, not part of this release. |
| Tenzen Vector | Fresh first-party [latest metadata](https://tenzen.studio/api/v1/vector-studio/releases/latest) advances **0.1.17 → 0.1.18**. Product/download navigation adds separate Folio Studio; the [Linux guide](https://tenzen.studio/install/linux/) adds **Capture-specific** experimental Wayland/portal notes. Vector workflow text and journal pages 1–2 remain unchanged. No attributable Vector feature changelog or linked public source established; no package/runtime qualification. |
| OmaPhoto / Omastrator | Fresh repository page/API checks still 404. Preserve prior successful source baselines; do not call current source unchanged. Omastrator's first-party product/release text is unchanged: product **0.3.2**, notes **0.3.6**, fresh linked download **HEAD** filenames **0.3.6-1**. No package body downloaded or source mapping established. Repeated failures require no repeat alert. |

Complete accessible metadata was paginated: releases plus **65 release-asset
collections**, every open issue/PR and closed updates overlapping from 23 October,
and workflows on each captured head. All advertised refs, exact main commit/path/
tree/configuration inventories and changed-branch counts were captured. Source
review is targeted: twelve saved commit patches, selected grid/keymap hunks,
current licences/manifests/notices, not every branch implementation or discussion.
Collections are live/non-atomic; issue collections include PR issue rows, and
body excerpts are triage evidence. Historical fully reviewed heads stay unchanged.

### Most valuable next work — deduplicated against 0.12

| Rank / decision | Primary implementation and test evidence | Omuse now / remaining gap / concrete next step | Benefit · effort · risk · fit |
| --- | --- | --- | --- |
| **1 · Investigate within V05/Q02: small-logo tracing fidelity** | VectorCraft [two-pixel bar palette recovery](https://github.com/storytold/vectorcraft/commit/465ddfded9bce50efc5c1a73e34b7b21a609c7b7) and [semi-transparent cut-edge classification](https://github.com/storytold/vectorcraft/commit/389bb4d79099148facbaba8294846471244f5b1b) include narrow-colour and separated-outline regression source. | Omuse already has bounded Color/Gray/Mono tracing, straight-alpha weighted sampling, ignored hidden RGB, holes, rare-colour handling and retained options. It has no named Flat Logo/edge-matte policy; general alpha tests do not qualify tiny shaded edge slivers or two-pixel accents after downsampling. Extend the existing corpus with authored one/two-pixel coloured bars, dark anti-aliased cutouts, deliberately different translucent outlines, transparent gaps and 1×/downsampled inputs. Compare rendered colour/topology/alpha, anchor counts and cancellation first. Only add an opt-in, versioned policy if Omuse-specific results justify it; preserve old saved retraces. No observed Omuse failure or measured gain is claimed. | High for logos/social graphics · small corpus, medium algorithm work · medium colour/detail loss risk · strong shared-canvas fit. |
| **2 · Investigate within Q04/RAW interoperability: uncommon JPEG input and honest errors** | PhotoCraft's [12-bit/arithmetic decoder dispatch](https://github.com/storytold/photocraft/commit/7cf4e6eca06340a82b6928108f7df8eebd9eec61), [unsupported-versus-damaged classification](https://github.com/storytold/photocraft/commit/ae368d5a615f161f0122780a51bc9148d55e1bbb) and [no-scan-data rejection test](https://github.com/storytold/photocraft/commit/3d0c176e80eb1e8a03aedb391549cee59b21418b). Captured main pins `craft-jpeg` at `6e7f2851`. | Omuse's `document.rs::decode` already admits/colour-converts genuine 16-bit decoder output with limits, orientation and retained sources. Current `image 0.25.10`/`zune-jpeg 0.5.15` is statically confirmed to reject non-eight-bit SOF via SofError; no equivalent fallback is integrated. First obtain independently licensed baseline/progressive/arithmetic/12-bit/lossless/truncated fixtures and classify support/errors. If useful, review the exact external decoder's licence/maintenance/budgets before a bounded fallback, preserve ICC/EXIF/orientation and define exact 12→16-bit mapping. Unsupported precision must not be called corruption. This is static gap analysis, not an executed decoder trial. | Medium, higher for precision/exchange users · small fixture/error work, medium decoder integration · high untrusted-input/precision risk · extends existing native source path. |
| **3 · Investigate the existing optional keyboard-set milestone** | VectorCraft's [shared keymap and `.kys` review/application tests](https://github.com/storytold/vectorcraft/commit/8bf090b25389b48aa6f9d7415de57c9ce7ccf8cb) cover working/default starts, ambiguous names, platform chord aliases and displaced bindings. `.kys` import itself predates this refactor. | Omuse 0.12 already has search/execute/record, owner-aware atomic reassignment, Cancel, stale and persistence guards. Named sets/`.kys` remain the existing optional roadmap item, not a newly missing conflict UI. Start with user-owned format variants and a bounded preview-only importer: mapped/unknown/ambiguous/reserved rows, explicit Cmd/Ctrl/Alt decisions and one reviewed atomic apply. Do not copy upstream's later-row-wins policy or assume every Adobe format is equivalent. Preserve Omarchy Super/Linux console reservations and editor focus. | Medium for migration/keyboard users · medium · medium persistence/reservation risk · native GPUI adapter, no egui dependency. |

### Already present, shipped, or outside the current gap

- **Shape Builder narrow-region dragging:** upstream's [segment-crossing fix](https://github.com/storytold/vectorcraft/commit/3b0f626a4f4106e865fed85ee29673338d6965c9) is already represented by Omuse `vector_builder.rs::hit_test_segment`, `vector_builder_ui.rs::builder_pointer` and `fast_drag_hits_narrow_regions_in_traversal_order`. Do not recommend adding it again. Upstream's grid index is only a profiling reference; Omuse has different 2–8-source limits and work budgets. No speedup is measured here.
- **Mask anti-aliasing:** PhotoCraft's [uniform-run shortcut](https://github.com/storytold/photocraft/commit/6719f1813e84e96129fc31676cc945d51be0e736) preserves its own 3×3 rule. Omuse uses different model resampling/refinement; do not substitute that rule or quote upstream timings. Investigate only after profiling the actual Omuse edge stage.
- **RAWmakase modal polish:** [long confirmation footer tests](https://github.com/pch/rawmakase/commit/55433c9389f6363d275cc12e89854965a8258c0c) and [Preferences double-click fencing](https://github.com/pch/rawmakase/commit/a6a30248bb23904c316690b6e6126e5484652be5) are useful bounded-window test patterns. Omuse already has scroll/footer and modal/focus guards; add only long-message/double-click holdouts to existing Q01/Q06 if coverage is incomplete. Catalog syncing and macOS menus are not current product additions.
- **0.12 closures:** published/unconfirmed save outcomes, retained recovery/access policy, removal Fit/100%, clipping target polish, embedded looks, gradients/Simplify/contacts, fonts/shortcut conflicts, inert SVG leaf metadata, Native16, reviewed XMP and experimental guided masks have shipped. Earlier dated recommendations are historical. Keep remaining photographic seams/matting, calibrated profiles, Dehaze holdouts and broader interchange work; do not reopen delivered UI tasks.
- **Proposals:** open whole-memory-budget, JPEG XL, web storage, extended trace presets/preview and mask-rename issues/PRs are not merged or tested behavior. Web hosting, social scheduling, tablets and new provider entitlement remain outside this run.
- **Engineering/CI:** current root/configuration diffs include pinned `craft-jpeg`/`craft-keymap`, CLI man/completion packaging and VectorCraft print/Windows7 workflow changes. PhotoCraft's captured-head CI succeeds while Apple-GPU perf and FreeBSD-x86 jobs fail; RAWmakase release/CI pass while a Dependabot run fails. These statuses establish neither a cause nor Omuse readiness/performance.

### Licensing and integration cost

Current PhotoCraft/VectorCraft roots declare **MIT OR Apache-2.0**; RAWmakase
is **MIT**. Retain exact-revision copyright/licence/NOTICE obligations before
reuse. External `craft-jpeg` and `craft-keymap` licences, dependencies and update
policy require separate review; workspace permission is not proof for every
asset/model/fixture. Prefer independently authored tests and small GPUI adapters;
bring no egui/wgpu application stack across. Tenzen establishes no public source
licence and Omastrator retains all-rights-reserved notices. Import no commercial
profiles, fonts, models or reference media merely because a product uses them.

Evidence: `Omuse-release-evidence/upstream-watch-2026-10-25/` (machine-local).
No runtime, dependency, installer, release-note, publication or installed-app
change was made by this watch. Proposed work belongs to the roadmap below.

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

**Earlier implementation follow-through — 25 October 2026:** the user separately
authorized the ranked backlog. Save/recovery, removal inspection, clipping,
embedded looks, gradient quality, Simplify, contact snapping, shortcuts, inert
SVG metadata and font audition are integrated in the development tree and under
qualification. Retained Native16 Camera Raw, reviewed XMP intent and optional
local click/box masking are integrated too; their numerical, native and
photographic evidence remains separate. See [the implementation record](editor-quality-implementation.md)
for exact states and limits. The dated research snapshots below retain their
original findings; upstream publication is not evidence that Omuse shipped them.

Historical research snapshot: **24 October 2026**. Earlier dated sections below
remain historical evidence. Recommendations remain planned unless the release closure above identifies their bounded shipped implementation; the independent
18 October vector development has its own local qualification record. No
upstream application/test/installer or live provider was executed in this watch.
Omuse stays native Rust/GPUI with gpui-omarchy themes, a shared photo/vector
canvas and reversible `.omuse` edits.

## New findings — 24 October

All six sources received fresh independent checks before comparison. Repository
inventories below start at the 23 October captured heads; targeted source review
is separate from full metadata coverage and from executable qualification.

| Source | Current source and publication evidence |
| --- | --- |
| PhotoCraft | Main `1c3db2e5c35a4f8c544011e57c8026ccb9741926`: 472 additional commits / 425 paths, 305 heads / 17 tags. New [0.15.1](https://github.com/storytold/photocraft/releases/tag/v0.15.1), 28 assets, tag `60c87b9884fdae0e464614d482a3bc435cbbc578`. Captured main is 406 commits beyond that release. The save-durability fix below is **merged unreleased**. |
| VectorCraft | Main `4c82749b08575cec1e6a0fe2e2bca1ef157151e7`: 284 commits / 502 paths, 391 heads / 18 tags. [0.16.0](https://github.com/storytold/vectorcraft/releases/tag/v0.16.0) remains latest, with unchanged release-note/asset fingerprints. Main is 296 commits beyond the tag. The reviewed SVG metadata and rendering fixes are **merged unreleased**. |
| RAWmakase | Main `6c60222a927ec54cea9bb11624615b3d2baa6aa9`: 46 commits / 99 paths, 88 heads / 29 tags. New [0.4.3](https://github.com/pch/rawmakase/releases/tag/v0.4.3), 23 assets, tag `290858a498ac8b7db7a68fc8cc2666b9dce8f274`; main is 12 commits beyond it. Yesterday's cube-look integration and grouped menu are now **released**, confirmed by Git ancestry. This changes their upstream publication status, not Omuse's planned implementation status. |
| Tenzen Vector | [First-party metadata](https://tenzen.studio/api/v1/vector-studio/releases/latest) advances **0.1.16 → 0.1.17**. Normalized visible product, journal pages 1–2, download and Linux text is unchanged. No attributable Vector feature changelog or linked public source is established. Version metadata is not desktop qualification. |
| OmaPhoto / Omastrator | Both public repository pages and APIs still return 404; retain historical successful baselines without claiming unchanged source. Omastrator product/release visible text is unchanged: product **0.3.2**, notes **0.3.6**, fresh download HEAD filenames **0.3.6-1**. This repeated repository failure needs no repeat alert. |

All prior release-note and asset identity/name/size/digest/update fingerprints
match; no old release disappeared. Asset metadata is fully paginated, but no
package payload or installer was downloaded. Live collection snapshots are
not atomic across requests. The prior late-observed VectorCraft 0.16.0 tag is
included in the comparison baseline, rather than counted as new again.

### Ranked additions and refinements

| Priority / decision | Primary source evidence and actual Omuse gap | Benefit, effort, integration risk and next step |
| --- | --- | --- |
| **1 · Adopt the outcome model within Q06: distinguish publication from confirmed durability** | PhotoCraft's unreleased [directory-flush handling](https://github.com/storytold/photocraft/commit/0b779b4fecf6ebbdf93956689a116989c6c872e1) tests genuine flush failure, unsupported flush, retained prior objects and retry. Omuse already flushes staged image/manifest files and directories before exchanging the `.omuse` package. In `document.rs`, however, the final parent `sync_path` result is explicitly discarded and `Ok(())` returned. Existing vector export has separate Prepared/Published states and reports its finishing flush error. | High data-confidence benefit; medium effort, medium–high save/recovery/quit risk; strong native fit. Introduce an explicit **published, durability unconfirmed** outcome for project saves: report that the complete new package is visible, preserve recovery/dirty state appropriately, and offer retry or Save a Copy. Fault-inject real I/O failure versus unsupported directory sync, pre-publication failure and retry on Linux/Windows. Verify old/new package contents, saved-path/revision fencing, recovery retention and quit behavior. Do not turn a post-commit error into an assertion that nothing was saved, or roll back/delete the published document blindly. No live disk-loss or power-failure reproduction was performed. |
| **2 · Investigate V06: bounded, inert SVG application metadata** | VectorCraft's unreleased [foreign-attribute round trip](https://github.com/storytold/vectorcraft/commit/8906abf30d288429310202dda3d10df2fd200828) carries namespace/name/value data with objects and tests namespace collisions, native reopening, copying and escaping. It caps per-element attribute count and value length. Omuse already exchanges supported geometry, paints, names, grouping and reports conversions; `scene_preflight` rejects foreign namespaced attributes except `xml:space`, and the editable scene model has no foreign-attribute payload. Otherwise useful SVGs carrying inert cutter/plotter/editor metadata can therefore be refused. | Medium interoperability value; medium effort and medium–high admission/schema/export risk. First classify real independently licensed files and define a narrow inert metadata allowlist; retain scripts, events, external resources and foreign elements as refused. If justified, add per-value, per-object and document-wide budgets, versioned `.omuse` persistence, stable copy/group behavior, escaped XML and collision-safe namespace allocation. Test import→edit→save/reopen→export→reimport without changing artwork or enabling resource resolution. Do not adopt upstream's broader script/interactivity handling, treat all unfamiliar attributes as harmless, or promise Inkscape/Illustrator round-trip parity. |
| **3 · Extend RAW phases 1/2/5 and P02 acceptance: LUT amount and tone-stage composition** | RAWmakase 0.4.3 releases yesterday's look integration plus [over-100% blend clipping](https://github.com/pch/rawmakase/commit/4373b4b6aeb1f1ab9b8ece15a65997a30bcdea35), and [tone-consistent Dehaze airlight](https://github.com/pch/rawmakase/commit/24336fd7fa52b032df917c2aea3f43b3e2291bb6), including CPU/GPU and tone/mask regression source. The final Dehaze patch explicitly removes broader reconstruction changes after photographic regressions. Omuse's Dehaze is currently a different contrast/luminance/saturation operation; it has no equivalent measured airlight model, and `.cube` import remains planned. | High practical colour-quality value; small–medium corpus work initially, larger implementation later; high colour/precision risk if copied. Extend the planned LUT contract with 0/100/150/200% and encoding/gamut-policy tests, shaper/domain/order/approximation reports and portable table identity. Add independent hazy bright-sky/edge/negative-highlight/exposure-mask holdouts and compare preview/Apply/export/reopen under versioned recipes. Separate invariant tests from photographic judgement. Do not copy proprietary Camera Raw references or adopt clipping/airlight formulas into a different pipeline; no new quality or speed result was measured for Omuse. |

### Other source findings and deduplication

- PhotoCraft 0.15.1 [checks ICC identity by bytes after hash lookup](https://github.com/storytold/photocraft/commit/92262d595030e75f70be32631b51dbe00c1d1eb9),
  with forced-collision tests. Omuse's current ICC conversion opens the actual
  retained profile bytes through LittleCMS and creates a transform; no equivalent
  hash-only transform cache was found. Record byte equality as a requirement for
  future caching, not a current confirmed collision defect.
- PhotoCraft's unreleased [Photoshop 2026 Light-layer preservation](https://github.com/storytold/photocraft/commit/80e83e0aa8084c26f39afeac92fffa07e02a3ef4)
  distinguishes a `brit`/`CgEd` Light descriptor from legacy Brightness/Contrast
  and retains unsupported source data with warnings. Omuse already refuses
  unsupported `brit` adjustments rather than silently interpreting them as a
  supported filter; its separate 16-bit merged route requires a genuine cached
  composite and documents conversion. Extend Q04 fixtures with this discriminator
  and explicit refusal/conversion reporting. Lossless opaque PSD-descriptor
  round-trip is a larger deferred interchange decision, not a small dependency fix.
- VectorCraft's unreleased [trace bounds](https://github.com/storytold/vectorcraft/commit/2541fd8efd95ebe6e9605b446b34da9a3fef2ca8)
  concern mosaic/centerline/grouping routes. Omuse's Colour/Gray/B&W trace already
  has working-pixel, contour, simplification, scene and cancellation budgets;
  those other routes are not present. Keep aggregate arithmetic/adversarial
  fixtures in existing Q02/Q06 rather than duplicating tools or claiming the
  same bug. Its [object-bounds mask rendering](https://github.com/storytold/vectorcraft/commit/4331eba12e8fcade18297fcea21271acc3272d0e)
  is a profiling reference for our existing mask work, without an Omuse speedup.
- VectorCraft's missing-font artboard-save fix addresses bounds-filtered object
  collection. Omuse's native save serializes its admitted layers/scenes and curve
  text retains saved outlines; no matching bounds-filtered save was found.
  Broader font fallback and portability qualification remains open.
- RAWmakase's unreleased [zoom-profile normalization](https://github.com/pch/rawmakase/commit/b44be8a4f40eae35b77fde67eeba8b288d8a30e5)
  adds interpolation/orientation/order and CPU/GPU source tests. Keep those
  acceptance cases in the existing camera/lens-profile work; Omuse does not yet
  have its automatic imported-LCP adapter. Some upstream hardware tests are
  explicitly ignored unless a supported compute adapter is supplied.
- PhotoCraft's Liquify tap reuse and bounded completed-render buffers are useful
  Q02 implementation references, but Omuse has a different warp model and work
  bounds. Profile before selecting an optimization; do not reuse upstream timing
  claims or tune away the existing cancellation/protection contract.
- The 23 October gradient/dither, LUT and contact-snapping investigations remain
  planned. Prior clipping target actions, actual-pixel removal inspection,
  protected/frozen warp tests, DNG corpus and font audition remain open. No
  recommendation is marked implemented in Omuse because an upstream shipped it.

### Scope, licensing and qualification

Evidence: `Omuse-release-evidence/upstream-watch-2026-10-24`. Captured all
advertised refs and exact main commit/path/tree/configuration deltas, with
complete accessible releases/assets/open/recent issue/PR pagination. Closed
updates overlap from 22 October. Topic triage covers recent titles and selected
excerpts; implementation/test review covers targeted hunks from eleven saved
patches, current root licences/notices/manifests, and workflow/dependency/docs/
packaging deltas. Most branches, remaining hunks and full discussions remain
unreviewed. Historical full-source baselines and backlog stay separate.

PhotoCraft captured-main CI and Windows ARM64 pass; its macOS GPU nightly
benchmark and FreeBSD build/test jobs fail, and SonarCloud is cancelled. Its
0.15.1 tag's captured release/CI/packaging jobs pass. VectorCraft captured-main
Linux gate fails, while Windows ARM64, FreeBSD and Affinity corpus runs pass.
RAWmakase captured main has successful CodeQL/workflow checks; its 0.4.3 tag's
CI/packaging/release runs pass. Job/step metadata identifies these scopes but
does not establish failure root causes, complete portability, or Omuse
qualification. No upstream jobs were rerun.

Craft source remains MIT OR Apache-2.0 with NOTICE obligations; brands, fonts,
icons and other material have separate terms. RAWmakase source remains MIT;
that does not grant permission to copy proprietary references, empirical camera
tables or commercial LUTs. Omastrator retains its all-rights-reserved site notice;
Tenzen has no established linked public source/copying permission. No source,
dependencies, model/asset library or provider capability was adopted here.

The current Omuse input manifest is compared with the 18 October local
qualification record separately. This watch runs no application or upstream
tests, native journeys, benchmarks, installers or live providers. It publishes
no commits/releases and changes no installed app. CHANGELOG and immutable
published notes remain untouched; proposals belong in the roadmap.


## New findings — 23 October

All six sources received fresh independent checks before comparison. Exact
source inventories are incremental from the 22 October captured heads, not
claims that every newly merged line or active branch has been reviewed.

| Source | Fresh source and publication evidence |
| --- | --- |
| PhotoCraft | Main `ff4738810134d7f7e68b49f2e4f231b686282ff3`: 1,156 commits / 761 paths, 303 heads / 16 tags. New [0.13.0](https://github.com/storytold/photocraft/releases/tag/v0.13.0) and [0.14.0](https://github.com/storytold/photocraft/releases/tag/v0.14.0); latest equals captured main and lists 28 assets. |
| VectorCraft | Main `95a495e5631c08e949a7fbd23793be3dd7273e97`: 222 commits / 316 paths, 373 heads / 17 initially advertised tags. New [0.15.0](https://github.com/storytold/vectorcraft/releases/tag/v0.15.0) and [0.16.0](https://github.com/storytold/vectorcraft/releases/tag/v0.16.0); latest tag `10190753ef356ce8de7592626bcb99fd69db467c` was fetched separately after appearing between the ref/release snapshots, making 18 observed tags. Captured main is 12 commits beyond that tag; latest lists 28 assets. |
| RAWmakase | Main `8f1d0d97319c435fe971e7e7de11661617590a19`: 33 commits / 79 paths, 80 heads / 28 tags. [0.4.2](https://github.com/pch/rawmakase/releases/tag/v0.4.2) remains latest; main is 33 commits beyond its tag. The new LUT/profile work below is **unreleased**. |
| Tenzen Vector | [First-party release metadata](https://tenzen.studio/api/v1/vector-studio/releases/latest) advances **0.1.15 → 0.1.16**. Product, journal pages 1–2, download and Linux pages have identical normalized visible text to yesterday. No attributable Vector feature changelog or linked public source was established; metadata is not desktop qualification. |
| OmaPhoto / Omastrator | Both public repository pages and APIs still return 404. Preserve historical successful baselines; this repeated access failure is not a new alert or evidence of unchanged source. Omastrator's product/release pages have unchanged visible text: product **0.3.2**, notes **0.3.6**, fresh download HEAD filenames **0.3.6-1**. No package payload was downloaded. |

All previously captured release-note and asset identity/size/digest/update
fingerprints match, with no removed releases. Read-only release asset pagination
does not verify the downloaded package or its contents. Collection snapshots
are live and paginated, but not atomic across requests.

### Ranked additions to existing workstreams

| Priority / decision | Primary evidence and actual Omuse gap | User benefit, effort, risk and concrete next step |
| --- | --- | --- |
| **1 · Investigate V03/V06/V07: perceptual gradients and optional banding control** | VectorCraft's released [OKLab gradient method](https://github.com/storytold/vectorcraft/commit/2bad6468213df3250963f69a5d6488af2868725e) and [deterministic fill dithering](https://github.com/storytold/vectorcraft/commit/cc1a660a6d0338396fed8188331cda5392f14646) include legacy-default, colour-ramp, serialized-method and SVG/PDF tests. Upstream exports these special paints as images. Omuse already has editable linear/radial gradients, spread, transforms and direct handles, but `GradientFill` has no interpolation or dither setting; its shader uses the existing tiny-skia gradient route. | High value for polished backgrounds/brand artwork; medium–large effort, medium–high saved-appearance/export risk. First define a versioned opt-in method with old files rendering identically. Independently evaluate saturated/neutral ramps, alpha, repeats, transforms, clipped artwork, zoom and retained precision. Decide whether export uses bounded extra stops or an explicit raster conversion, expose that in compatibility reports, and test save/reopen/Undo plus independent SVG/PDF rendering. Dither is a separate opt-in investigation, with deterministic noise and memory/resolution budgets. Do not silently rasterize all gradients or adopt upstream colour tests as ours. |
| **2 · Investigate RAW phase 5 / P02: portable `.cube` creative looks** | RAWmakase's unreleased [cube-to-profile integration](https://github.com/pch/rawmakase/commit/1a18f670b70a596abe26febe8203bc00d6d5b70e) embeds the RGB table in the recipe, defines the sRGB/clipping contract and tests identity/zero amount. Its [grouped profile menu](https://github.com/pch/rawmakase/commit/af8718a478f8bfd24a4b6ed43f918223d7dbf18b) preserves group metadata separately. Omuse has versioned colour recipes, presets and retained 16-bit paths; no imported `.cube` look stage was found in current Rust source. This extends existing preset/profile migration rather than proposing another camera decoder. | High practical photographic/content value; medium–large effort, high colour/precision/migration risk. Design a bounded 1D/3D parser and explicit input encoding/domain/order/interpolation/amount contract. Embed the user's table and content identity in `.omuse`, with reversible preview/Keep/Undo and source licensing/provenance. Start with independently authored identity, channel-swap, domain, malformed/nonfinite and oversized fixtures; qualify 8/16-bit, alpha, preview/full export, cancellation and reopen. Do not assume a creative LUT replaces an ICC camera/display profile, copy empirical camera tables or bundle commercial LUTs. |
| **3 · Investigate V01: tangent/perpendicular construction snapping** | VectorCraft's released [contact snapping](https://github.com/storytold/vectorcraft/commit/8bf7ffe39deefa7f0b2c3fee7fddf4faade0d338) adds line/curve contact candidates and saved preferences, with bounded target/degenerate/busy-scene tests. Its perpendicular path deliberately rejects curved targets in the reviewed tests. Omuse's `vector_snap.rs` already caches immutable-source anchors, grid and guides with candidate limits; it has no corresponding contact resolver. | Medium benefit for precise logos/illustration; medium effort, medium geometry/gesture risk. Extend existing snapping optionally on the shared canvas, with visible contact guides and deterministic precedence. Specify exact eligible gestures/targets; test transformed/isolated objects, near-zero tangents, zoom, ties, cancellation and query caps. Keep ordinary snapping and modifier constraints stable; do not claim arbitrary curve-to-curve constraints from upstream's narrower implementation. |
| **4 · Adopt acceptance ideas within Q02/Q04/Q06, not duplicate tools** | PhotoCraft's released [embedded raster header admission](https://github.com/storytold/photocraft/commit/fcdb572cd61a4e1336451468298d3170f2b78852) and [single bounded SVGZ expansion](https://github.com/storytold/photocraft/commit/ef4e13dc2d8cc65d570cb2c13d1ae34648ddf317), plus VectorCraft's released [shared nested-image limits](https://github.com/storytold/vectorcraft/commit/997dd8d2bdcf28448825f6236576b85671c86d02), are useful adversarial fixture references. Omuse already parses bounded expanded UTF-8 through `from_str`, disables external resolution, checks embedded raster dimensions/allocation and a cumulative 25 MP budget, and refuses nested SVG images; editable SVG refuses image elements entirely. | High stability value, small–medium qualification effort, low initial integration risk. Extend the existing admission matrix with double-gzip, many embedded-image totals, MIME/header disagreement and every raster/editable entry point. Review fixtures and refusal before widening formats. This source inspection establishes existing safeguards, not freshly executed regression results or a confirmed Omuse vulnerability. |

### Engineering follow-through and deduplication

- VectorCraft's released [geometry-chain budget](https://github.com/storytold/vectorcraft/commit/54c8a7f2bd06aea32e4a469727d557c7323bf9f1)
  and unreleased [shared brush-output budget](https://github.com/storytold/vectorcraft/commit/674a485145141278fb43662c55ffe68845c65da9)
  reinforce Q02's aggregate-work requirement. Omuse already preflights repeat
  source-count × copy-count, anchors, subpaths and serialized bytes, then validates
  the complete scene. Reuse that pattern for any future stacked effects/brushes;
  do not present the upstream pipeline's multiplicative growth as an Omuse defect.
- PhotoCraft's released [atomic-write permissions refinement](https://github.com/storytold/photocraft/commit/2bcf409ad342ea36024c2365e3754334defb7b8c)
  keeps user documents subject to umask while making recovery internals private.
  Add that distinction to the existing replacement-save metadata acceptance,
  including regular-file/nonblocking sidecar admission. Its flat-file helper
  still does not settle Omuse's staged `.omuse` directory ACL/xattr policy.
- PhotoCraft's released [Color Balance precomputation](https://github.com/storytold/photocraft/commit/aab9cdc04590f8512478722a529ea01fc7070122)
  hoists its curve constants out of pixel loops. Omuse's current Color Balance
  is a simpler channel shift and already uses LUTs for Levels/Curves, so no
  comparable expensive per-pixel curve calculation or speedup was established.
  Its cubic Liquify footprint fix also targets a different field/sampling model.
- VectorCraft's dashed single-paint opacity shortcut has a pixel-equivalence
  test, but does not justify folding multi-paint or overlapping group opacity
  in Omuse. Defer a rendering optimization until measured and proven equivalent.
- Yesterday's clipping target actions, actual-pixel removal inspection,
  freeze/protection tests, DNG corpus and narrow font audition remain planned.
  No earlier recommendation is marked shipped by upstream publication.

### Coverage, licensing and qualification boundary

Evidence: `Omuse-release-evidence/upstream-watch-2026-10-23`. All advertised
refs, main commit/path/tree/configuration deltas, complete release assets and
open/recently changed issue/PR collections were captured. Closed updates overlap
from 21 October. Metadata titles/excerpts received topic triage; sixteen selected
implementation/test patches, root manifests/licences/notices and workflow,
dependency, documentation and packaging changes received targeted review.
Most branch implementations, full discussions and remaining hunks are unreviewed;
historical full-source `reviewedHead` values and backlogs remain separate.

PhotoCraft's captured-main CI and release runs now report success; yesterday's
failed Windows run remains historical. VectorCraft's 0.16.0 release run reports
success, with Windows ARM64, Affinity corpus and FreeBSD runs cancelled at that
tag; captured main has only a successful SonarCloud run in this snapshot.
RAWmakase's captured-main CI is cancelled and CodeQL successful; several triage
automation runs fail. None of these statuses qualifies Omuse or establishes
runtime/photographic performance. Both Craft releases drop FreeBSD aarch64 due
to their stated CI limit; that is outside our Linux/Windows target decision.

Craft source remains MIT OR Apache-2.0 with retained NOTICE obligations and
separate brand/font/icon material; RAWmakase source is MIT. Source permission
does not settle third-party LUT/model/font/codec/reference redistribution.
Omastrator retains an all-rights-reserved site notice; no Tenzen public source
mapping or copying permission was established. Prefer independent native
implementation, review transitive costs before any dependency adoption, and
do not infer provider/subscription entitlement.

This watch changes research documents only. The 18 October 291-input Omuse
source manifest is checked separately; no application tests, native journeys,
benchmarks, upstream code, installers or live providers were executed. Installed
and published Omuse remain unchanged, as do immutable notes and CHANGELOG.


## New findings — 22 October

All **six sources** received fresh independent checks before comparison.
The three accessible repositories have new releases and substantial source
changes. OmaPhoto and Omastrator's repository page/API still return 404, so their
historical source baselines remain unchanged. This repeated access failure is
not a new notification and does not establish that their source is unchanged.

| Source / captured main | Exact incremental inventory since 19 October | Published state at capture |
| --- | --- | --- |
| PhotoCraft `78b46b1a9911b9366f673e653043cfdd1a6d4177` | 1,424 commits / 556 changed paths; 300 heads / 14 tags | New [0.11.1](https://github.com/storytold/photocraft/releases/tag/v0.11.1) and [0.12.0](https://github.com/storytold/photocraft/releases/tag/v0.12.0); latest has 28 assets. Main is 687 commits beyond latest tag `6a2d027ee2e7ca12afd248544ed2262b0fa078dd`. |
| VectorCraft `5013189fd36cb0c62a8368784e1750c52d3f66aa` | 724 commits / 542 paths; 371 heads / 16 tags | New [0.14.0](https://github.com/storytold/vectorcraft/releases/tag/v0.14.0), 28 assets. Main is 471 commits beyond tag `ad0566943ab9741e6356bbc9b53c3cc09895068d`. |
| RAWmakase `99c749ccda644d6f789dcc9064850345f31c50e3` | 156 commits / 410 paths; 68 heads / 28 tags | New [0.4.0](https://github.com/pch/rawmakase/releases/tag/v0.4.0), [0.4.1](https://github.com/pch/rawmakase/releases/tag/v0.4.1), [0.4.2](https://github.com/pch/rawmakase/releases/tag/v0.4.2). Latest has 23 assets and its tag equals captured main. |
| Tenzen Vector Studio | [First-party metadata](https://tenzen.studio/api/v1/vector-studio/releases/latest) advances **0.1.13 → 0.1.15** | Product/download/Linux pages change navigation and launcher presentation; journal pages 1–2 are unchanged. No attributable Vector feature changelog or public source link established. Metadata is not an installed runtime check. |
| Omastrator website | [Product page](https://seanireton.com/omastrator) label says **0.3.2**; [release notes](https://seanireton.com/omastrator/releases) reach **0.3.6** | HEAD responses on both linked architecture downloads identify `omastrator-beta-0.3.6-1` filenames. No package payload was read and its source mapping is unknown. The current all-rights-reserved notice remains. |

All previously recorded release-note and asset identity/size/digest/update
fingerprints match; no old release disappeared. Asset metadata was paginated;
package bytes and package contents were not verified or downloaded.

**Publication correction:** RAWmakase [#526](https://github.com/pch/rawmakase/pull/526)
merged on 19 October as `8d27bd61a895d13ecb496c097874ae75e8eed5e5` and is in
0.4.0. The 19 October description as an *unmerged proposal* is now historical.
The new releases replace LibRaw/Little CMS and change decoding, colour and
framing contracts; that does not make replacing Omuse's decoder approved or
qualified. Current upstream colour documentation still discloses raised-black
LUT-profile differences against its monitor-transform gate. Independent fixture,
provenance and saved-edit compatibility decisions remain necessary.

### Ranked follow-ups

| Priority / decision | Primary evidence and actual Omuse gap | Effort / risk / next step |
| --- | --- | --- |
| **1 · Adopt design within V01: direct mask/content edit actions** | VectorCraft's unreleased [Properties actions](https://github.com/storytold/vectorcraft/commit/f19b33c21931afaba935f5b02b372cf98883e964) select a clipping mask or its contents, with tests for one clip group, empty contents and mixed selections. Omuse already retains editable clips, mask nodes, scoped isolation and Undo. Its inspector labels Mask/Clipped, but grouped rows require Ctrl-click to select one member; `vector_clip_ui.rs` exposes Make/Release rather than an explicit target switch. | Small–medium / low–medium focus/selection risk / strong seamless-canvas fit. Add contextual **Edit mask / Edit contents** through existing selection and Nodes/Move paths, with command search and keyboard focus. Verify eligibility, empty/multiple contents, isolation, Undo, save/reopen and native use. Combine with the existing planned visible-group-bounds work; keep full geometry available for direct content editing. |
| **2 · Adopt qualification and UX within P07/Q06: inspect removal at actual pixels before Apply** | PhotoCraft 0.12.0 [forces full-resolution Content-Aware Fill computation](https://github.com/storytold/photocraft/commit/2cdc8cb73df08e82866fb4d28727675940a151ae), because downsampled patch search changes the answer. Omuse already computes Controlled Removal on the retained source and composites the prepared result **before** display downsampling. The remaining issue is inspection: `advanced_ui.rs::pro_thumbnail` reduces the displayed preview to at most 540×210, limiting seam/detail judgement. This is not evidence that Omuse computes removal on a reduced source. | Medium / medium preview coordinates, memory and cancellation risk / high practical photo value. Provide a bounded 100% detail/region view or temporary shared-canvas preview before Apply. Test preview versus kept/exported pixels on thin objects, gradients and texture, with sampling restrictions, stale-result checks, cancellation and exact protected pixels. Existing missing-donor refusal tests already cover the upstream empty-sampling fix; do not duplicate a removal tool or weaken refusal. |
| **3 · Investigate within RAW phases 1/2/5: broaden the DNG corpus before changing decoders** | Released RAWmakase [OpcodeList3 per-channel gain maps](https://github.com/pch/rawmakase/commit/f0899e0246700c759132527bac249efba2a5c23d) include area/plane/warp-order checks and CPU/GPU test cases; [JPEG XL DNG tiles](https://github.com/pch/rawmakase/commit/0b2f4cb50d60f6a2b09e0d101b1d43686d10af99) add bounded decode, integer/float fixtures, oversized-tile refusal and cancellation between tiles. Omuse's adapter still uses LibRaw C processing; no explicit application-side OpcodeList3/JXL path was found. The exact underlying LibRaw behavior on these files was not tested. | Medium corpus work, large codec work / high colour, memory, format/provenance and migration risk / useful phone/drone/HDR coverage. Add independently licensed phone linear DNG, monochrome, merged HDR/panorama and drone gain-map cases. Establish the exact current decoder's result/refusal, retained precision, lens shading, frame/spot alignment, malformed input and memory/cancel behavior first. Keep LibRaw and saved output contracts until a narrow change earns evidence; do not import empirical camera tables or proprietary references by assumption. |
| **4 · Extend P07/Q06: frozen/protected warp boundary invariants** | PhotoCraft's unreleased [freeze-edge repair](https://github.com/storytold/photocraft/commit/45ed3ccb2e18ba9e04256459ac720b3d02f52009) prevents interpolation from moving frozen mappings after an adjacent stroke. Omuse's `apply_warp` instead attenuates destination displacement with a freeze mask and blends protected pixels with immutable originals; it has no equivalent mutable lattice. Its frozen-original contract differs from upstream's retain-an-earlier-warp contract. | Small independent fixtures / low initial risk, medium if sampling changes / strong stability fit. Specify the intended behavior, then test sharp/soft freeze boundaries, transparent edges, successive pins, full protection and cancel, including preview/Apply/Undo/reopen. Do not port a cubic-lattice patch into a different algorithm or claim an Omuse defect without reproduction. |
| **5 · Investigate a small typography audition, defer the full design system** | Omastrator's website-only 0.3.0 notes describe comparing fonts on a user's headline and draft-based design-system editing. These are published claims without source/runtime verification. Omuse's `inline_font_ui.rs` already has reversible live previews on the captured UTF-8 selection, hover and keyboard choice; a multi-font side-by-side audition is the narrower potential improvement. | Medium / medium font fallback, selection/history and layout risk / useful branded-content fit. Prototype an optional comparison of a few installed fonts on the user's actual text, preserving a single Keep/Undo action and existing canvas/picker. Qualify Unicode/fallback, line wrapping, text selection and theme/focus. Do not copy proprietary source/assets, bundle fonts without terms, create a separate vector workspace or treat a complete token/component system as adopted. |

### Engineering references and deduplication

- VectorCraft's unreleased [revision-keyed preview bounds](https://github.com/storytold/vectorcraft/commit/9f3147104286e446d60c9a6a4bc1192d0ce20740)
  avoids repeated geometry-effect measurement during unchanged pointer movement.
  Extend Q02 profiling around Omuse's planned visible bounds, with revision,
  selection, isolation and relevant view state in any cache key. Current Omuse
  bounds are simpler; no measured native slowdown or projected speedup follows.
- PhotoCraft's unreleased [finished-composite cap recheck](https://github.com/storytold/photocraft/commit/bbcc832103c4367be3c01ffac2cd1839cf2c0e50)
  handles a memory preference reduced while a worker runs. Omuse has fixed work
  budgets and stale-job admission, not that dynamic preference. Keep the
  check-at-publication lesson in Q02; do not invent a current preference bug.
- VectorCraft 0.14.0's [Simplify preview and options](https://github.com/storytold/vectorcraft/commit/926ca62952f595206a10db7bd0e17960850478e0)
  reinforces the existing V05 corner/original-overlay plan. Omuse already has
  background Simplify, tolerance and reversible application. This is not a new
  missing Simplify tool. Previous destination-metadata, rare-colour/Noise/shared
  trace-edge, numeric-input and target-switch acceptance tasks remain planned.
- All six direct-vector additions from 18 October remain locally tested
  development work, with [their own qualification](tenzen-adoption.md).
  The current 291 source/build/Cargo input hashes match that record. This watch
  ran no new application tests or native interaction and changed no application
  code, installed app, public source or published release.

### Coverage and integration limits — 22 October

| Repository | Open issues including PRs | Closed issues updated since 18 October | Open PRs | Closed PRs updated since 18 October |
| --- | ---: | ---: | ---: | ---: |
| PhotoCraft | 2,921 | 1,129 | 1,164 | 527 |
| VectorCraft | 783 | 528 | 240 | 411 |
| RAWmakase | 27 | 56 | 9 | 35 |

All advertised heads/tags were fetched and compared. All release/per-release
asset and open/recent issue/PR collections were paginated with deduplicated IDs;
these are live, non-atomic captures. Recent titles received keyword triage,
selected labelled body excerpts and eight exact source/test patches were read,
and complete incremental commit/path/tree/configuration inventories retained.
Most branch code, remaining source hunks and full discussion threads remain
unreviewed; historical source baselines and review backlog were not advanced.

Root manifests/licences/notices and dependency/workflow/packaging deltas were
inspected. PhotoCraft/VectorCraft retain MIT OR Apache-2.0 with separate asset
terms; RAWmakase retains MIT while adding/removing codec/native dependencies.
The current RAW pipeline and new codecs do not settle reference-data provenance,
redistribution or compatibility. No code/models/assets/dependencies were adopted.
Craft shared automation continues to reference moving `@main`; do not copy that
into Omuse's pinned release path. RAW packaging removes LibRaw/Little CMS and
adds update metadata; existing Omuse installation is not missing because another
project adds self-update plumbing.

Captured-main workflow metadata reports RAWmakase CI/CodeQL/release success.
PhotoCraft's current-main CI reports a Windows integration test-job failure;
this is not a claim about its earlier release tag. VectorCraft's captured runs
are not evidence of a successful general application build. These are upstream
GitHub statuses, not tests executed here. No performance or camera-quality
comparison was measured.

Private evidence is under `Omuse-release-evidence/upstream-watch-2026-10-22`:
per-page requests, hashes, ref/source/release deltas, selected patches, first-party
HTML/text diffs and HEAD metadata. No installer/package payload was read,
upstream code executed, provider called, or publishing performed.

## New findings — 19 October

All **six** sources received fresh checks before comparison. PhotoCraft and
VectorCraft have new releases. RAWmakase's main and release are unchanged since
17 October, but an important decoder rewrite is open as a separate PR.
OmaPhoto and Omastrator's public repository pages/APIs still return 404; their
historical source baselines are retained. Omastrator's visible website and
release text match the previous capture (download 0.2.4); only the release-page
HTML representation hash changed. No new source mapping or reuse permission
was established.

| Source / captured main | Incremental source inventory since 17 October | Publication at capture |
| --- | --- | --- |
| PhotoCraft `4d4de453058759d944731722c3e7c5f9524cf27a` | 263 commits, 306 changed paths; 295 heads / 12 tags | New [0.10.0](https://github.com/storytold/photocraft/releases/tag/v0.10.0), 26 assets; main is 227 commits beyond tag `8407d9ccb125af52944fca9d228383459f94aaef` |
| VectorCraft `a466625c8987550635cda951ebf36e08e1e80a56` | 684 commits, 607 changed paths; 366 heads / 15 tags | New [0.13.1](https://github.com/storytold/vectorcraft/releases/tag/v0.13.1), 26 assets; main is 207 commits beyond tag `904f0fe5227bd987d55319e89a38b4b8f046998c` |
| RAWmakase `7c3c81ab4bf6cac93c5f501b2cc9673ada1c3b37` | No main changes; four added heads | [0.3.3](https://github.com/pch/rawmakase/releases/tag/v0.3.3) unchanged, 22 assets; main remains five commits beyond its tag |
| Tenzen Vector Studio | First successful direct HTML/hash baseline; product workflow claims consistent with 18 October | Its [first-party metadata](https://tenzen.studio/api/v1/vector-studio/releases/latest) advertises **0.1.13**, with macOS/Windows and Linux x64/ARM64 Flatpak/AppImage targets. Previous version identity was unknown, so this does not establish a newly released version. |

All previously captured release-note and asset identity/size/digest/update
fingerprints match; no prior release disappeared. Asset **metadata** was read,
not package bytes. Complete open/recent collections were recovered through the
connected GitHub GET reader after anonymous REST rate limiting; original failed
attempts remain in the evidence packet. This was a recovered transport limit,
not a reason to replace missing pages with cached data.

### Ranked adoption and qualification work

| Priority / decision | Source evidence and actual Omuse gap | Effort / risk / concrete next step |
| --- | --- | --- |
| **1 · Investigate within Q04/Q06: preserve destination filesystem metadata** | PhotoCraft's unreleased [replacement-save change](https://github.com/storytold/photocraft/commit/8c1244981911217896ad29e5b8bba290470c86b7) carries permission bits, extended attributes and platform-specific replacement metadata, with failure tests. Its Linux ACL omission is explicit; it is not a complete policy to copy. Omuse `document.rs::save_checked` stages a new directory and exchanges it over the old `.omuse` package; durable publication and save-identity checks already exist. The inspected staging path does not carry destination directory permissions/ACLs/xattrs. No live data-loss or access-control failure was reproduced. | Small independent fixture work, medium platform implementation / medium filesystem and recovery risk / strong stability fit. Define the intended policy separately for `.omuse` directory roots and flat exports. Qualify restrictive directory modes, default/access ACLs, `user.*` attributes, read-only targets, symlink refusal, failed publication and two writers. Require original content/recovery behavior and no silent broadening of access; decide which metadata-copy failures must refuse publication. Do not copy a regular-file replacement helper into the package writer. |
| **2 · Investigate within V01/Q06: visible bounds for selected clipping groups** | VectorCraft 0.13.1 [limits whole-group overlays to the clipping silhouette while retaining full paths for directly selected contents](https://github.com/storytold/vectorcraft/commit/8ee5f96da5035fc11c0361a7aacb5cdf269a84d1), and [adds clipping-aware marquee tests](https://github.com/storytold/vectorcraft/commit/e09038041fba58a01ff055bcc3bf6e381691f3fb). Omuse's new clipping renderer and point hit-test respect masks, but `vector_selection_ui.rs::object_bounds` and `update_scene_marquee` use complete transformed paths. Its marquee is containment-based, unlike upstream's touch selection, so the upstream false-positive example is not an Omuse reproduction. | Medium / medium selection, grouping and transform-pivot risk / strong seamless-canvas fit. Specify whole-group visible bounds versus explicit content/node editing, retaining full editable geometry for the latter. Add huge-hidden-art, holes, transformed masks, isolation, Ctrl-click, marquee, zoom, repeat-transform and Undo fixtures. Keep containment semantics unless explicitly changed. This extends the locally tested clipping feature; it does not mean clipping is absent. |
| **3 · Adopt qualification within V05: preserve small deliberate colours in tracing** | VectorCraft 0.13.1 [protects connected rare flat colours from palette fitting and Noise](https://github.com/storytold/vectorcraft/commit/1e06c82800e3241e365307d5a18e34de1806b13c), with independent code-drawn stems, pale highlights, antialiasing and scattered-speck controls. Omuse already scans all visible pixels into colour bins and seeds a fixed requested palette using distance weighted by square-root frequency, then refines it. It does not have upstream's Automatic-colour-count route, so importing that heuristic would change a different contract. | Small fixture work, medium possible algorithm work / medium palette, topology and retrace compatibility risk / high logo/content value. First measure rare-stem/highlight retention against equal-area random noise at several requested palette sizes, scales and Noise values. Extend existing shared-boundary/Noise/corner work. Change the algorithm only after a demonstrated gap, with cancellation/work budgets and versioned retrace behavior. |
| **4 · Extend Q06/Q02 acceptance: target changes and exactly-once preview work** | PhotoCraft's unreleased [queued-removal target identity](https://github.com/storytold/photocraft/commit/fdd4ca7cbcf33fdb2c20044134453fb24fdac015) guards Enter before the next frame, and its [inline-preview repair](https://github.com/storytold/photocraft/commit/5095babf89216f0cc9f5fa7e0e048859cd2b6a31) removes duplicate composition/upload. Omuse already captures the selected layer/revision in Controlled Removal, rejects stale results and has a single admitted background-operation slot for retouch; it does not expose that deferred Remove-stroke queue. No corresponding duplicate upload was established. | Small targeted tests / low–medium focus and lifecycle risk / useful hardening. Exercise preview → target/mask/document switch → immediate Apply/Enter, late completion, cancel and next operation; assert no edit to a different target. Instrument composition/upload counts only on an identified Omuse preview path before optimizing. Upstream timing and architecture are not an Omuse speed estimate. |
| **5 · Investigate evidence; defer decoder replacement** | RAWmakase [PR #526](https://github.com/pch/rawmakase/pull/526), branch `t3code/own-raw-decoders` at `183e09fddc96a9e2c6ad007ce3d1019ed04455e6`, is **unmerged**: 95 commits / 226 paths beyond captured main. Its [decoder entry points](https://github.com/pch/rawmakase/blob/183e09fddc96a9e2c6ad007ce3d1019ed04455e6/crates/rawmakase-raw/src/lib.rs) separate header, preview and cancellable sensor decode; the Nikon codec checks cancellation around precinct/stage work. Its [colour contract](https://github.com/pch/rawmakase/blob/183e09fddc96a9e2c6ad007ce3d1019ed04455e6/docs/color-pipeline.md) explicitly leaves the dense monitor-transform gate unmet in some raised-black LUT samples, and the PR discloses provenance decisions. Omuse still uses LibRaw and its own retained precision/project contracts. | Small evidence tracking; very large integration / high colour, camera, edit-compatibility, codec and provenance risk. Preserve the current decoder. Investigate independent licensed RAW/colour holdouts, decode facts versus rendering quality, malformed/cancel/memory limits, migration of crop/levels and monitor transforms. Do not adopt camera tables, proprietary references or decoder code until provenance/redistribution and acceptance gates are resolved. Upstream self-reported dataset agreement is not independent Omuse qualification. |

### Existing features, packaging and watch boundaries

The six Tenzen-inspired workflows were independently implemented and locally
tested on **18 October**: direct gradients, nested isolation, repeated transforms,
editable clipping, compatibility reports and star/polygon/fill-stroke controls.
The 291 current Rust/build/Cargo source hashes match that qualification's
manifest. See [the exact record](tenzen-adoption.md) and
[illustrated guide](user-guide/vector-controls.md). These are development-only;
the installed/public 0.11.0 release is unchanged. Outline view, Bézier editing,
SVG reports and existing photo/AI workflows must not be recommended as new gaps.
Editable AI/PDF/EPS import remains separate planned/unsupported work.

Tenzen's [journal](https://tenzen.studio/blog/) and its second index page were
read; recent posts concern Capture/demo presentation, not a newly established
vector capability. The linked [Linux guide](https://tenzen.studio/install/linux/)
advertises Ubuntu 24.04 testing and manual package updates. Neither this nor a
website demonstration proves Omarchy runtime behavior. No public source
repository or source-reuse licence was established. The latest-release endpoint
was discovered from linked first-party JavaScript **read as text**; JavaScript,
install helpers and packages were not executed.

PhotoCraft/VectorCraft source licences remain MIT OR Apache-2.0 with separate
asset/branding terms. RAWmakase's inspected source is MIT; decoder/reference
provenance remains a separate condition. Both Craft repositories add dependency
update automation and pinned `craft-docpath`; flatpak manifests add host-print
CUPS access and VectorCraft updates native packaging. PhotoCraft's Linux CI now
explicitly runs its otherwise ignored adversarial command test. These are
engineering references, not a reason to import egui, broader sandbox permissions,
or dependencies into Omuse. Root licences/notices and configuration deltas were
read; complete transitive/asset licensing was not audited.

### Collection coverage — 19 October

| Repository | Open issues including PRs | Closed issues updated since 16 October | Open PRs | Closed PRs updated since 16 October |
| --- | ---: | ---: | ---: | ---: |
| PhotoCraft | 2,893 | 458 | 1,105 | 259 |
| VectorCraft | 663 | 497 | 203 | 386 |
| RAWmakase | 33 | 19 | 10 | 14 |

All release and per-release asset collections were paginated; all advertised
heads/tags were fetched and compared. Changed/new branch heads and source trees,
commit/path inventories, manifests/locks, workflows, dependencies and packaging
deltas are recorded. Six selected commit patches and the decoder branch's API,
codec entry, manifest, licence and documentation were inspected. Recent titles received keyword triage and selected labelled excerpts were
inspected; most branch implementations, complete
comment threads and remaining source hunks remain unreviewed. Historical
source baselines were **not** advanced. Exact-head workflow observations
include PhotoCraft CI success, RAWmakase CI/CodeQL success alongside failed
triage/dependency automation, and VectorCraft dependency jobs with mixed results;
no general VectorCraft build-success claim follows from those records.

Private evidence: `Omuse-release-evidence/upstream-watch-2026-10-19`, including
original failed requests, recovered pages, source/ref/release deltas and hashes.
No application tests, upstream program, installer, live provider, benchmark,
publication or installed-app replacement occurred in this research run.

## New findings — 17 October

All five sources received fresh live checks. OmaPhoto and Omastrator again
returned public-page/API 404; their reviewed source baselines are retained.
Omastrator's first-party website and release-page hashes still match 16 October
(download 0.2.4, stale FAQ, restrictive current licence notice). These failures
are unchanged and do not warrant another access-failure notification.

| Repository / captured main | Exact incremental delta | Published state |
| --- | --- | --- |
| PhotoCraft `132257912a0159ab5d8cbde2d9a6b901f472acb9` | 57 commits, 151 paths; 291 heads, 11 tags | v0.9.0 unchanged, 26 assets; main is 261 commits later |
| VectorCraft `8bc65329286dc1b84aa392997bb205613c3e96cb` | 126 commits, 219 paths; 347 heads, 14 tags | New [v0.12.0](https://github.com/storytold/vectorcraft/releases/tag/v0.12.0), 26 assets; tag matches captured main |
| RAWmakase `7c3c81ab4bf6cac93c5f501b2cc9673ada1c3b37` | 47 commits, 87 paths; 34 heads, 25 tags | New [v0.3.3](https://github.com/pch/rawmakase/releases/tag/v0.3.3), 22 assets, tag `bbf6730d81c8785bf337d8b02849a75ae3e3cfa2`; main is five commits later |

All previously captured release notes and asset metadata match; no prior release
or asset disappeared. Packages were not downloaded or executed. Yesterday's
PhotoCraft portal-save PR #6151 is now merged but unreleased; VectorCraft's
CSV-overflow PR #2318 and earlier shared trace-edge fixes are in 0.12.0;
RAWmakase's disk-cache preference #511 is in 0.3.3. This changes upstream
publication status, not Omuse implementation or qualification.

| Priority / decision | Source evidence and actual Omuse gap | Effort / risk / concrete next step |
| --- | --- | --- |
| **1 · Investigate within V05: controllable path simplification** | VectorCraft 0.12.0 [adds corner threshold, straight-line conversion and original-path overlay](https://github.com/storytold/vectorcraft/commit/917dcdeeef9b4ccdedf0621c37da4bead32c3c2d), with modal preview/undo tests. Omuse `vector_geometry_ui.rs` already has tolerance, background processing, anchor counts and Keep/Undo; `VectorCommand::Simplify` exposes only tolerance. The remaining improvement is explicit corner control and an original overlay, not a new Simplify tool. | Medium / medium geometry and history risk / strong vector-editing fit. First add a bounded, theme-aware overlay from the immutable starting draft; then version additional options. Use logo corners, curved lettering and transformed paths; require one Keep/Undo, no repeated degradation as sliders change, stale-result rejection and an overlay work cap. Straight-line conversion is optional, not a default. |
| **2 · Adopt qualification within Q06: numeric-input admission** | PhotoCraft's unreleased [numeric event guard](https://github.com/storytold/photocraft/commit/8a4ed48354fb893034938e299b9ec61db20d09f9) filters large paste/text/IME events before layout and rejects overlong accumulated values before parsing. Omuse's inspected dimension/detail input construction uses generic `InputState`; finite/range checks occur later. No equivalent GPUI event-boundary guarantee or failing native journey was established here. | Small for tests, medium if shared input changes / medium focus and IME risk / strong stability fit. Inspect the pinned native input implementation, then qualify large single-event and accumulated input, Unicode/IME, Tab+paste, undo and ordinary document text. Apply any limit only to numeric fields; don't truncate valid artwork text or silently reinterpret an invalid number. |
| **3 · Extend V05/Q06: predictable trace Noise** | VectorCraft 0.12.0 [merges whole regions in increasing area order](https://github.com/storytold/vectorcraft/commit/05b160b32edb750ce8e68a9cc5ff925723934c99). Its tests check that higher Noise never splits an earlier merged region, including transparent barriers. Omuse `image_trace.rs::suppress_speckles` instead computes replacements from one original partition and applies them afterward. The implementations differ; an Omuse failure has not been reproduced. | Small fixture work, medium algorithm change / medium topology and compatibility risk / strong fit. Add an independent connected-component oracle across increasing thresholds, nested islands, transparency and palette permutations. Decide/document intended hole removal separately. Preserve old retrace semantics unless a new algorithm is explicitly versioned; measure memory/cancel limits before changing it. |
| **4 · Investigate within RAW phases 1/5: camera-specific decoding qualification** | RAWmakase 0.3.3 [adds an experimental Nikon High Efficiency decoder](https://github.com/pch/rawmakase/commit/e9e90a31c84f46b2219ce418fa9d18da1d08aeb9) and [rejects unsupported precision/invalid coefficient lengths and retried-unpack failures](https://github.com/pch/rawmakase/commit/63744f28847abdba8adac9498db5d185bdacf661). Its later [X-Trans edge correction](https://github.com/pch/rawmakase/commit/83e0cfe8bb04d5410c517901b3e9aea2ef11905c) is **not** in 0.3.3. Omuse uses LibRaw's C API, not this custom native bridge. | Medium corpus work; large decoder integration / high colour, ABI, maintenance and format-licensing risk / useful camera coverage. Establish installed-LibRaw behavior on licensed Nikon HE/HE-star, Fuji fine-detail and Canon reduced-RAW/high-ISO fixtures first. Preserve explicit refusal, source pixels and camera metadata. Investigate a narrow decoder only after independent sample comparisons, malformed-input/cancellation checks and codec/patent/redistribution review. Do not advertise upstream sample accuracy or timings as Omuse results. |

**Deduplicated findings and engineering lessons:**

- PhotoCraft's [damaged PSD merged-preview recovery](https://github.com/storytold/photocraft/commit/3cb3580a46ba080d7ce4a037efc0a921724bd939)
  preserves intact layers without weakening limit errors. Omuse's 8-bit RGB
  layered importer already reads layers independently of the merged image;
  its 16-bit path intentionally requires a valid merged image. Add relevant
  corruption fixtures under Q04, but do not describe layer recovery as wholly
  absent or broaden supported colour modes by implication.
- PhotoCraft's [local-tone optimisation](https://github.com/storytold/photocraft/commit/54a4782849e9571b4d6f7bdd6744674d76c4857a)
  avoids repeated boundary calculations and tiny parallel jobs, with reference
  comparisons on odd/even/tiny planes. Omuse's current tone operator is not that
  Laplacian pyramid. Retain the reference-equivalence technique in Q02; its
  reported 1.9× gain is not an Omuse speed estimate or reason to replace the operator.
- RAWmakase's [mixed readable/HDR profile import](https://github.com/pch/rawmakase/commit/7c3c81ab4bf6cac93c5f501b2cc9673ada1c3b37)
  skips unsupported files and reports reasons; it is after 0.3.3. Extend the
  existing planned profile-interchange acceptance with per-file outcomes,
  without silently changing the target profile or bundling proprietary assets.
- Existing Omuse grid/radial repetition, image tracing, CSV/image bindings,
  export workflows and colour controls remain implemented. Upstream batch
  export, contextual Trace buttons and new styles alone do not justify
  duplicate features. Earlier removal, save-failure and shortcut-conflict
  recommendations remain planned; nothing in this research ships them.

**Open proposals and engineering coverage:** exact branch diffs captured and
targeted hunks read for PhotoCraft [#6050](https://github.com/storytold/photocraft/pull/6050)
(adapter-limit negotiation), VectorCraft [#2574](https://github.com/storytold/vectorcraft/pull/2574)
(live SVG text placement for justification/Mojikumi) and RAWmakase
[#510](https://github.com/pch/rawmakase/pull/510) (WebP/AVIF/JPEG XL input).
All are unmerged at capture. These are research leads, not adopted fixes.
The codec proposal brings substantial new decoder dependencies; familiar
extensions alone do not establish retained precision, HDR or animation support.

PhotoCraft's lockfile dependency set is unchanged; CI splits test workloads and
adds cache/variant jobs. VectorCraft's lockfile changes are workspace version
bumps, with shared CI and portable packaging changes. RAWmakase's lockfile
changes only its app version, while manifests consolidate image-format features.
Root licence/notice blobs were captured and checked for changes: PhotoCraft and
VectorCraft retain dual MIT/Apache source licensing and separate asset terms;
RAWmakase retains MIT. PhotoCraft adds a separate BSD-3-Clause notice for
libfacedetection network/weights; its source licence alone does not cover every
asset. No code, assets, models or dependencies were adopted.

**Coverage and limits:** all 11/14/25 releases and their asset pages, all current
open issues including PRs (2,511/649/27), open PRs (972/219/6), and closed entries
updated since 16 October (issues 117/86/19; PRs 71/69/14) were paginated and
captured. Collections are mutable, not an atomic snapshot; bodies are excerpts
and comments are not exhaustively reviewed. VectorCraft's large connector
responses failed serialization; remaining collections completed through fresh
public API requests. No cached response replaced a failed check.

All advertised heads/tags, incremental commit/path inventories and current trees
were captured. Source, tests, dependencies, docs and packaging received targeted
inspection, not every hunk or every branch. Historical reviewed baselines and
prior unreviewed work remain retained. At capture, PhotoCraft CI was pending;
VectorCraft's six returned exact-head workflow runs succeeded; RAWmakase main
CI/CodeQL succeeded, with separate triage failures. These are reported upstream
statuses, not tests run here. Omuse comparison source remains `2da646e`, with
existing research-only working changes preserved. Evidence:
`Omuse-release-evidence/upstream-watch-2026-10-17`.

## Previous findings — 16 October

All five sources received fresh checks. PhotoCraft, VectorCraft and RAWmakase
were accessible; OmaPhoto and Omastrator again returned public page/API 404.
Omastrator's website and release page are byte-identical to 15 October: download
0.2.4, an older FAQ version and the same all-rights-reserved notice. The failed
source checks do not establish that those repositories have no changes.

| Repository / captured main | Exact delta from 15 October | Published state |
| --- | --- | --- |
| PhotoCraft `b630d7cb9aeb2a79ab5224ebf6e8266f1d858873` | 78 commits, 202 paths; 290 heads, 11 tags | v0.9.0 unchanged, 26 assets; main is 204 commits later |
| VectorCraft `8770d2a96c276ec01c55f052078f71d0f528b42e` | 448 commits, 438 paths; 346 heads, 13 tags | v0.11.0 unchanged, 24 assets; all today's selected changes are unreleased |
| RAWmakase `cc613aabccd7770c5286a261777089c57ff8695f` | 77 commits, 137 paths; 30 heads, 24 tags | New [v0.3.2](https://github.com/pch/rawmakase/releases/tag/v0.3.2), 22 assets, tag `449eebdcf985577ecb425a3144103e27aee43cb0`; main is six commits later |

Older release notes and asset IDs, names, sizes, digests and update times are
unchanged; none disappeared. Assets were compared as metadata, not downloaded
or executed. RAWmakase 0.3.2 adds editing of rendered photos and preview work;
Omuse already edits JPEG/PNG/TIFF and has sampled Camera Raw drafts, so neither
is recommended as a missing feature.

| Priority / decision | Evidence and actual Omuse gap | Effort / risk / next step |
| --- | --- | --- |
| **1 · Adopt qualification within P07/Q06: thin-object removal** | PhotoCraft's unreleased [thin-hole fill change](https://github.com/storytold/photocraft/commit/cb8ed7620e3e8499b75d4b2f574027e4f628147b) measures thickness rather than long bounding boxes, retains surroundings around disconnected pieces and tests coiled strings with halos. Omuse's `retouch/texture.rs` uses bounded immutable donors and no multiscale solver; Context and Texture already exist. The remaining task is independent wire/halo/grain quality evidence, not copying this pyramid patch. | Small for fixtures; medium for algorithm work / low then medium risk. Add licensed or original wires on sky/wall gradients, detached small objects and grain controls. Measure low-frequency colour error and ghosts, inspect at 100%, preserve every protected pixel, cancellation and Keep/Undo; keep existing recipes stable. |
| **2 · Investigate: guided shortcut conflict resolution** | PhotoCraft's unreleased [conflict UI and tests](https://github.com/storytold/photocraft/commit/3cd0f6c954952aaf1e4b5f9db4bb344ae0b86b20) offer explicit reassignment and navigation to the displaced command, with stale-conflict invalidation. Omuse `shortcuts.rs::assign` safely rejects a collision and names its current owner; recording, search/execute, persistence and reserved-key validation already exist. | Small–medium / medium focus and persistence risk. Keep rejection as default; add a deliberate Reassign action and a link to the other command, committed atomically with cancel/reset and stale-state tests. Preserve Omarchy Super and Linux console reservations. Named sets and Photoshop `.kys` exchange remain optional later work. |
| **3 · Adopt acceptance rules within RAW phase 5: source-aware presets** | RAWmakase 0.3.2 [preserves target white balance/profile across RAW and rendered files](https://github.com/pch/rawmakase/commit/d32fa6c329737266c33146a53817073738a75f18), including [profile baseline exposure](https://github.com/pch/rawmakase/commit/096c2df45c62a1b3f6f068dbc18767a715f0accb). Omuse already separates RAW `DevelopSettings` Kelvin/as-shot gains from relative Camera Raw grading. Full camera-profile/XMP preset interchange remains planned; there is no reproduced equivalent cross-source preset defect. | Medium / medium colour and migration risk. Before adding interchange, tag source kind and preserve target camera/profile calibration. Report skipped white balance/profile fields; test RAW→JPEG, JPEG→RAW, same-kind transfer and versioned save/reopen against frozen references. Do not promise Lightroom-equivalent colour. |
| **4 · Extend V05/Q06: trace corners and closed shared edges** | VectorCraft's unreleased [near-junction corner fix](https://github.com/storytold/vectorcraft/commit/56df5969f586a374fb548336e53a682220f5645b) and [closed-boundary regressions](https://github.com/storytold/vectorcraft/commit/210b98e9027a19c8fe1f30b14069c0b96c31fab3) sharpen the existing shared-edge recommendation. Omuse still fits components independently in `image_trace.rs`; it already provides editable tracing and detail/point controls. | Small for fixtures; medium–large for shared topology / medium risk. Add junctions one/two pixels from corners under rotation and palette permutations, nested islands/rings and reversed closed curves. Measure seams, holes, anchors, cancellation and runtime before changing topology. |

**Useful engineering lessons, with existing work deduplicated:**

- RAWmakase's [running-versus-replaced preview requests](https://github.com/pch/rawmakase/commit/6d53683241c0d8d5ab9afbd17bb83e9d3e269a53)
  regression holds one worker through 30 slider changes. Omuse already keeps
  one active and one queued camera request, exact source/dialog identities and
  a bounded sampled cache. Its stale-result rejection has a different contract.
  Extend Q02 with sustained-drag first-feedback/settled-latency measurements;
  do not permit stale pixels to become Apply, or claim the upstream GPU speedup.
- VectorCraft's [multiline CSV fix](https://github.com/storytold/vectorcraft/commit/192a671d4f88628707983a66d0e9842c6f7a516f)
  and image-variable work are already represented by Omuse's quoted-field
  parser, resource-ID image bindings, bounds preservation and preflight.
  Its open [overflow-report proposal #2318](https://github.com/storytold/vectorcraft/pull/2318)
  was read as a proposal; Omuse already fits/checks bound text. Do not create
  duplicate bulk-creation or external-file-path features.
- VectorCraft's [alpha-mask correction](https://github.com/storytold/vectorcraft/commit/789a151ff92982740a1766acb6ea51646811ce92)
  is relevant to future Q04 SVG interchange. Omuse's editable SVG path rejects
  unsupported masks rather than approximating them as luminance. Preserve that
  refusal until explicit semantics are supported. Add dark/half-transparent
  mask fixtures when extending it; upstream still warns for image-containing
  alpha masks, so it is not a complete solution to copy.
- PhotoCraft's stored smart-filter read admission is now merged, as is
  VectorCraft's shared PDF migration; yesterday's named branches must no longer
  be described as unmerged current work. RAWmakase's Homebrew audit change also
  reached main. Read-boundary tests and parser bounds are useful patterns,
  not proof of an equivalent Omuse vulnerability.

**Proposals, packaging and dependencies:** exact unmerged diffs inspected for
PhotoCraft [#6151](https://github.com/storytold/photocraft/pull/6151) (Linux portal
chosen-format/overwrite handling), VectorCraft #2318 and RAWmakase
[#511](https://github.com/pch/rawmakase/pull/511) (a configurable decoded-image
**disk** cache, not a RAM budget). Keep these as research leads. PhotoCraft's
nextest/timeout changes and wasm size tuning are not a measured Omuse speedup.
VectorCraft's new `craft-pdf` and patched PDF dependencies are pinned to
`ca50d63b773c99f96e75c77ce5a1d21e7c9cda0d`; do not import the whole stack without
format-contract, licence and provenance review. PhotoCraft updates `ruzstd` to
0.9.1; Omuse's current lockfile has no `ruzstd` package. RAWmakase separates Mac
notarization jobs; this does not create new Omuse platform work.

Source licences/notices were rechecked: PhotoCraft/VectorCraft are MIT-or-Apache-2.0
with separate brand/font/asset terms; RAWmakase is MIT with separately licensed
dependencies/profiles/models. Omastrator's current permissions remain unverified
beyond its restrictive website notice. No code, assets or dependencies adopted.

**Coverage and limits:** all 11/13/24 release collections and every release's
asset pages were retrieved. Open issues (including PRs): 2,122/469/32; open PRs:
817/120/8. Closed issues updated since 15 October: 239/244/13; closed PRs:
140/199/10 (PhotoCraft/VectorCraft/RAWmakase). Collections were fully paginated
and deduplicated; this is not an atomic snapshot or exhaustive comment review.
All advertised heads/tags, exact incremental logs/path inventories and trees
were captured. Source/test review was targeted; historical reviewed baselines
and older unreviewed source backlog remain unchanged. Initial thin-pack fetches
failed; a full refetch succeeded before any current-source claims.

At capture, PhotoCraft exact-head CI was queued; VectorCraft's Affinity corpus
passed, FreeBSD was running and Windows ARM64 queued. RAWmakase main CI/CodeQL
passed; the v0.3.2 [release run](https://github.com/pch/rawmakase/actions/runs/38709352456)
and tag CI/packaging checks passed. These are upstream reports, not local runs.
Evidence is in `Omuse-release-evidence/upstream-watch-2026-10-16`.

## Previous findings — 15 October

**Omastrator's licensing assumptions changed.** Its newly inspected
[first-party release page](https://seanireton.com/omastrator/releases) states
“all rights reserved” for beta 6 and says it is no longer MIT licensed.
The website now offers **0.2.4**, while its FAQ still mentions 0.2.3 beta.
The public source remains unavailable; neither package/source equivalence nor
current source permissions can be verified. Continue independent UX research;
do not copy current code or assets under an assumed MIT licence. Earlier
Omuse canvas features were independently implemented. This does not determine
the rights attached to any particular historical source revision.

| Current source capture | Delta from 14 October inspected head | Latest public release |
| --- | --- | --- |
| PhotoCraft `7bb10a77591c14bc426155594b904e2b45ab5159` | 172 commits / 350 paths; 283 branches, 11 tags | [v0.9.0](https://github.com/storytold/photocraft/releases/tag/v0.9.0), 26 assets; captured main is 126 commits later |
| VectorCraft `0a33cff3f6e2a1e9e672f4c3816f58cd8d3d032e` | 83 commits / 144 paths; 345 branches, 13 tags | [v0.11.0](https://github.com/storytold/vectorcraft/releases/tag/v0.11.0), 24 assets; tag matches captured main |
| RAWmakase `1e4239dfa1ac28021e8cedc7e3b0d9a6f4057801` | 41 commits / 78 paths; 26 branches, 23 tags | [v0.3.1](https://github.com/pch/rawmakase/releases/tag/v0.3.1), 22 assets; tag matches captured main |

All older release notes and asset IDs/names/sizes/digests/update times match
the 14 October metadata capture. No asset disappeared. PhotoCraft's earlier
smooth-gradient and inner segmentation-cancellation fixes are now in v0.9.0;
VectorCraft's shared trace edges and gesture cancellation are now in v0.11.0.
Those publication changes do not implement or qualify the corresponding Omuse
roadmap work.

| Rank among new work / decision | Existing Omuse behavior and precise remaining gap | Effort / risk / next step |
| --- | --- | --- |
| **1 · Adopt as planned: persistent save/export failure presentation** | VectorCraft [reports failed writes in a retained message](https://github.com/storytold/vectorcraft/commit/e802ea8438910216b813c248e453c139e39ddd78), including a regression that preserves the active dialog and dirty document. Omuse already protects dirty state and destination conflicts; `create_ui.rs::save_content_background` reports ordinary failures through `status`, opening Unsaved only for a pending destructive action. Photo export failures also use `status`. A later status update can replace that information. | Small–medium / medium focus risk. Add a document-bound, dismissible error with destination/reason and deliberate Retry/Save As, preserving any active dialog. First test read-only/full-disk/locked-target failures, an intervening tool action and multiple windows. Keep newer edits dirty and old destination bytes intact. No failing GUI journey was executed here. Extends Q06 and save lifecycle work. |
| **2 · Adopt qualification cases within existing AI/MCP roadmap** | VectorCraft [withdraws timed-out queued requests](https://github.com/storytold/vectorcraft/commit/ea30e411e716fe24db0c7a0642223ae10ca1770d); RAWmakase [handles cancellation overtaking a remote request](https://github.com/pch/rawmakase/commit/f10bfd2d5d5548e9dd17c8ddbf31bca3db271844). Omuse already has cooperative cancellation, stale-source gates, explicit Keep and `OutcomeUnknown`; it has neither of these exact upstream queues. | Small for local fake-provider cases / low; medium for a future protocol. Test cancel before dispatch, after execution starts and just as completion arrives. Distinguish withdrawn work from unknown completion; never retry automatically or apply a late draft. Do not add a remote inference server or claim a current cancellation bug. Extends RAW phase 3/Q06. |
| **3 · Investigate within RAW phase 5: crop-coordinate compatibility** | RAWmakase [versions old versus new preset crop coordinates](https://github.com/pch/rawmakase/commit/589f1f9128799d2520d1b7f5185bff87db11f338) and [maps camera aspect crops](https://github.com/pch/rawmakase/commit/80c2ee5995592ebd6cb6320a5c1144964e9385fe). Omuse already uses LibRaw framing and versioned native recipes; Lightroom/XMP crop exchange is still planned. | Medium / medium migration risk. Before extending XMP, freeze portrait/landscape, flipped and in-camera aspect fixtures; record source sensor versus displayed coordinates and preserve old recipe meaning. Camera-specific upstream calibration claims are not independent Omuse evidence. |

**Reviewed and deduplicated:** PhotoCraft's [history allocation correction](https://github.com/storytold/photocraft/commit/dbfe8ba412e9b9951cae1db84dd6d669c24cb992)
is merged after v0.9.0; Omuse already counts shared image/mask allocations,
advanced source/result tiles, raw bytes, filter-node storage and vector scenes.
Its [sidecarless recovery](https://github.com/storytold/photocraft/commit/ed7df56a2455375240959bae6e5273a71d858d84)
is in v0.9.0; Omuse discovers recovery packages directly from manifests and
ownership locks. VectorCraft's [save-copy fallback](https://github.com/storytold/vectorcraft/commit/2e6b925793e898f424fbebba11743191edc821aa)
addresses a different publication path: Omuse already stages native packages
and retains/rolls back the old Windows directory. These are useful regression
patterns, not evidence that those capabilities are missing.

PhotoCraft's Windows adapter ranking fix is wgpu-specific; do not port it into
GPUI or infer hardware compatibility. VectorCraft's CSS-selector and PDF
hardening uses its own parsers; Omuse's SVG paths use usvg and PDF import has a
different contract. Carry complexity/depth/size adversarial fixtures into Q04
when extending interchange, rather than copying unrelated parser patches.

RAWmakase updates rustls 0.23.45 → 0.23.46 for the new
[RustSec advisories](https://rustsec.org/advisories/RUSTSEC-2026-0346.html).
Omuse's lockfile contains 0.23.45 and `cargo tree --target all` reaches it through
`gpui-kit-assets` / `gpui-pre-reqwest`. However, offline locked normal-dependency
graphs for **both supported Linux x86_64 and Windows x86_64** contain no rustls
edge. This is a lockfile maintenance lead, not a demonstrated affected shipped
TLS path. Verify enabled target/features before the next dependency refresh;
do not equate a lockfile match with an exploitable application.

**Coverage:** all 11/13/23 release collections and each release's assets were
paginated; all heads/tags fetched. Open issues including PRs: 1,815 / 436 / 33;
open PRs: 678 / 170 / 8. Closed issues updated since 14 October: 279 / 88 / 23;
closed PRs: 191 / 48 / 14 (PhotoCraft / VectorCraft / RAWmakase). The cutoff
overlaps the previous capture. This is live pagination, not an atomic snapshot.
Current source review includes exact incremental inventories, selected
implementation/test hunks, dependencies, workflows, packaging and one active
branch diff per accessible repo. Older source-review backlog remains retained;
**historical reviewed source heads are not advanced**. Source licences remain
MIT-or-Apache-2.0 for PhotoCraft/VectorCraft and MIT for RAWmakase, subject to
existing per-file/asset/dependency gates.

Exact-head CI at capture: PhotoCraft queued; VectorCraft release, Affinity corpus,
FreeBSD and Windows ARM64 success; RAWmakase CI success. RAWmakase's release
workflow is marked failed, but its [38-job record](https://github.com/pch/rawmakase/actions/runs/38574062114)
shows package publication/readback passed and only Homebrew audit/install failed;
a later Homebrew publication run passed. These are upstream reports, not local
execution. Active branches for PhotoCraft smart-filter file admission,
VectorCraft shared PDF parsing and RAWmakase Homebrew audit were inspected as
**unmerged proposals**, not adopted implementation. OmaPhoto/Omastrator access
failures repeat unchanged and are not re-notified.

Current evidence: `Omuse-release-evidence/upstream-watch-2026-10-15`.
The independent watches retain the previous capture, new collection hashes,
source identities, publication membership and failed-attempt history.

## Previous findings — 14 October

| Repository | Live source inspected | Published release | Coverage and limits |
| --- | --- | --- | --- |
| [PhotoCraft](https://github.com/storytold/photocraft) | `99e1138877e6aa7e856c6883b415e708d042fc59` | [v0.8.2](https://github.com/storytold/photocraft/releases/tag/v0.8.2), 26 assets | Historical `7722172…` → captured main: 1,001 commits, 1,029 changed paths; 277 branches, 10 tags. Main is 396 commits beyond the release. |
| [VectorCraft](https://github.com/storytold/vectorcraft) | `b45ceb94278512315d828ab30a6c67928f990298` | [v0.10.0](https://github.com/storytold/vectorcraft/releases/tag/v0.10.0), 24 assets | Historical `9f65919…` → captured main: 1,116 commits, 719 changed paths; 332 branches, 12 tags. Main is 499 commits beyond the release. |
| [RAWmakase](https://github.com/pch/rawmakase) | `e8335b45e871bc4bd19814b9c9c7b50785d542be` | [v0.3.0](https://github.com/pch/rawmakase/releases/tag/v0.3.0), 22 assets | Historical `e64044c…` → captured main: 267 commits, 376 changed paths; 18 branches, 22 tags. Main is five commits beyond the release. |
| [OmaPhoto](https://github.com/ZacharyZhang-NY/OmaPhoto) | Unavailable: public page and API return 404 | Current state unknown | Retain `4c7d98b…` / v1.4.5 and the 5 October successful metadata check. Repeated access failure, not evidence of no changes. |
| [Omastrator](https://github.com/iretonsean/Omastrator) | Unavailable: public page/API return 404; Git fetch fails | Current source/release state unknown | Retain the explicitly partial `235f058…` baseline. Its [first-party page](https://seanireton.com/omastrator) now advertises **0.2.3 beta 6**, packages `0.2.3_beta.6-1`. Package/source mapping remains unverified. |

All three accessible repositories have a new release relative to the **partial
12 October capture**. Older release notes and asset identities/digests in that
capture are unchanged; current asset collections were separately paginated.
This compares metadata, not downloaded package bytes. Omastrator's website
identity must not be assigned to its old public source or v0.1.0 release.

## Ranked next work

| Rank / decision | Benefit and exact remaining Omuse gap | Effort / integration risk | Primary evidence and next step |
| --- | --- | --- | --- |
| **1 · Investigate: unsupported NEF refusal** | Avoid displaying plausible-looking corruption as a successfully developed photo. Omuse already imports RAW with size/dimension bounds and retains 16-bit sources. Its `raw_import.rs` checks LibRaw return codes but has no explicit Nikon High Efficiency/JPEG XS admission check. Both platform asset builders pin LibRaw 0.22.2. This establishes a relevant test gap, **not a reproduced Omuse defect**. | Small–medium / medium: Omuse uses the C API, while the upstream guard uses C++ decoder internals. | RAWmakase's [guard and synthetic Z5_2/Z8 tests](https://github.com/pch/rawmakase/commit/2710af07c5203a6c57a9ec84255aa57c56dee7be) are included in v0.3.0. Next: an Omuse-owned unsupported-HE fixture plus supported lossless control, exercised with the exact Linux/Windows libraries. Verify actionable refusal and unchanged document/history before deciding the adapter implementation. Extends RAW roadmap phases 1/5. |
| **2 · Adopt qualification: smooth-background removal** | Better skies, walls and product backgrounds. Omuse already has Context and Texture removal, source restrictions, bounded background work and exact outside-mask preservation. Its Texture method copies original donor pixels; it does **not** use the upstream gain/bias fitting, so their patch is not a direct fix for ours. Smooth-gradient colour continuity needs its own evidence. | Small for fixtures; medium for any algorithm change / low initially, medium if reconstruction changes. | PhotoCraft's [flat-patch correction and gradient regression](https://github.com/storytold/photocraft/commit/09db9f14247d65389f8e0712a552e386c41429e8) are merged after v0.8.2. Next: independent sky/wall gradients, low noise, textured controls and thin-object examples across both Omuse methods; score colour/seams and inspect at 100%, alongside Keep/Undo/protected-pixel checks. Extends P07/Q06, without promising that a quality issue has been reproduced. |
| **3 · Investigate: shared trace boundaries** | Cleaner editable logos without gaps or overlaps between adjacent colours. Omuse already traces colour/gray/B&W with presets, point budgets, curves, holes, retained originals and retracing. `image_trace.rs::trace_regions` walks and fits each component separately; it does not construct one shared fitted edge for neighbouring regions. | Medium–large / medium: topology, corner preservation, point budgets and cancellation must stay consistent. | VectorCraft's [shared-edge fitting and reversed-cubic regression](https://github.com/storytold/vectorcraft/commit/20ec49b2e7216dbc189dcb6ab87441db5a6c7d0c) are merged after v0.10.0. Next: touching two-colour discs, three-way junctions, holes and anti-aliased logos; measure seams, overlap, anchors and time before changing the fitter. Add shared edge identities if the fixtures demonstrate a benefit. Extends V05/Q06; upstream benchmark numbers are not Omuse results. |
| **4 · Adopt a design/qualification task: cancel only the current vector drag** | Escape during a point/handle drag should restore that gesture without discarding earlier draft edits. Omuse already offers complete vector draft cancellation; `ui.rs` routes Escape to `cancel_vector_canvas`, which discards the draft. A separate gesture-level rollback is the specific proposed usability improvement. | Medium / medium: preserve prior draft changes, selection and pointer capture. | VectorCraft's [drag cancellation and release-after-Escape test](https://github.com/storytold/vectorcraft/commit/e80cc9b49b9dd7672064523c2f83ae45ac98ffdf) are merged after v0.10.0. Next: define Escape during drag versus while idle; test point, handle, segment and object movement, then subsequent pointer-up, Keep, Undo and save/reopen. Extend V01 rather than adding a second vector workspace. |
| **5 · Adopt qualification design: RAW fingerprints and colour gates** | Catch wrong decodes, highlight clipping and colour drift before release. Omuse has pinned LibRaw fixtures, retained precision, Smooth V1 and bounded photo qualification; optional external cases and narrow samples do not establish broad camera quality. | Medium / low–medium: fixture licensing, deterministic native libraries and reference costs. | RAWmakase's [decode fingerprints](https://github.com/pch/rawmakase/commit/dc72ae0c3c59d8a6b75c8824d1af3d139eea1365), [colour acceptance rules](https://github.com/pch/rawmakase/commit/b20d6435551cd4d27cf64250ca2e55ac973c39ce) and [corpus separation](https://github.com/pch/rawmakase/blob/e8335b45e871bc4bd19814b9c9c7b50785d542be/tests/corpus/README.md) are in v0.3.0. Next: an Omuse manifest of licensed files and hashes, decode identity separate from render quality, frozen regression thresholds, independent holdouts and an explicit failed/missing/inconclusive result. Never silently pass absent fixtures or re-bless degraded output. Deduplicates RAW phases 1/2 and Q06. |

## Smaller correctness and engineering leads

- **PSD parser guard — retain as a targeted dependency audit, not an urgent
  confirmed app bug.** PhotoCraft's [over-budget ZIP parse guard](https://github.com/storytold/photocraft/commit/0fb4bbf1dbf25a56bd1e11e412747bc2a07559fe)
  is in v0.8.2. Omuse's vendored parser predates it, but its caller checks 3/4
  channels, 16-bit RGB, 64 MiB input and 16 MP **before** parsing. Those bounds
  prevent this particular enormous merged-layout route. Preserve and test
  caller bounds; review layer/container cases before a narrowly pinned vendor
  update. Do not blindly merge the entire upstream parser.
- **Rendering and cancellation — investigate within Q02.** PhotoCraft adds
  [peak RAW allocation estimates and bounded AHD scratch](https://github.com/storytold/photocraft/commit/876bb8e2815f2a76e798594c4db3a4ee17f75554)
  and [cancellation inside segmentation min-cuts](https://github.com/storytold/photocraft/commit/25a82978b21eea95900cb01d321780a0da7db589).
  VectorCraft [invalidates cached live objects when fonts, patterns, symbols
  or colour settings change](https://github.com/storytold/vectorcraft/commit/6504dc7da2d23fb085bfd258d5525192350bba65).
  Omuse already cancels stale preview jobs and bounds work. Next audit inner
  cancellation latency, simultaneous source/result/scratch memory and cache
  dependency identities before adding regional caches. No speed claim follows
  from these upstream changes or GPUI texture presentation.
- **Active proposals are not shipped features.** PhotoCraft [#5349](https://github.com/storytold/photocraft/pull/5349)
  adds shortcut-set/conflict workflows; VectorCraft [#1849](https://github.com/storytold/vectorcraft/pull/1849)
  experiments with radial-gradient tracing. Their captured branches are not
  ancestors of captured main. Omuse already has shortcut recording/search and
  configurable tracing; monitor the specific interchange/gradient gaps rather
  than recommending those existing features again. RAWmakase's separate
  `t3code/systematic-camera-calibration-audit` branch remains an unmerged
  measurement report, not independently reproduced camera parity.

## Already shipped; integration and licence boundaries

The old first three Omastrator recommendations—contextual canvas actions,
bounded retained auto-layout and AI comparison—**shipped in Omuse 0.11.0**.
See [release qualification](release-0110-qualification.md). A subsequent
[live Codex generation/removal journey](ai-live-0110-qualification.md) supplies
bounded real-provider evidence; it does not qualify every agent or Windows AI.
The [Windows installer](windows-installer.md) is also published and has native
lifecycle checks. Neither is missing simply because an upstream app mentions it.
General nested layout, richer component/token systems and wider hardware/clean
Windows desktop qualification remain separate work. Browser deployment stays
deferred; calendars, social scheduling/publishing and tablets remain out of scope.

PhotoCraft and VectorCraft's actual manifests and licence files say **MIT OR
Apache-2.0**; their notices exclude ArtCraft branding and list separately
licensed fonts/icons. New shared `craft-ui`/`craft-print` git dependencies and
egui rendering are not a GPUI/Omarchy UI replacement. PhotoCraft's release
workflow delegates to a moving external `@main`; copying that would weaken
Omuse's pinned release process. VectorCraft adds 3D/script-check crates and
changes geometry dependencies; importing an application workspace is excessive
for a bounded algorithm. RAWmakase is MIT but uses separately licensed native
libraries, profiles/data and optional models. Its corpus labels CC0 downloads
separately from private Adobe references; verify each file's rights before
redistribution and do not bundle proprietary profiles. Its engine migration
fences old edits; Omuse must preserve its own native-project compatibility.
No code, models, branding, assets or new dependencies were adopted in this run.

## Collection and review coverage

All advertised head/tag refs were fetched into private bare mirrors. Historical
start SHAs come from the existing roadmaps, not a newly invented baseline.
All release and per-release asset pages were retrieved. Open issue and PR
collections, plus closed entries **updated since 10 October**, were paginated
to exhaustion/cutoff. Issue counts include PRs:

| Repository | Open issues incl. PRs | Recently updated closed issues incl. PRs | Open PRs | Recently updated closed PRs |
| --- | ---: | ---: | ---: | ---: |
| PhotoCraft | 1,526 | 2,181 | 584 | 1,270 |
| VectorCraft | 301 | 793 | 80 | 564 |
| RAWmakase | 39 | 255 | 9 | 238 |

These are deduplicated live pagination captures, not atomic snapshots. Metadata
and title/body excerpts were triaged; all comments were not read. Full commit
logs, trees and exact changed-path inventories cover the range; implementation
and test-hunk inspection was targeted, **not every changed line or branch**.
The historical reviewed source baselines remain intact, with current inspected
heads and successful metadata captures recorded separately. Retain the source
backlog on the next run. Independent records:
[PhotoCraft](photocraft-watch.json), [VectorCraft](vectorcraft-watch.json),
[RAWmakase](rawmakase-watch.json), [OmaPhoto](omaphoto-watch.json),
[Omastrator](omastrator-watch.json).

Exact-head workflow metadata showed PhotoCraft CI success, RAWmakase CI and
packaging success, and VectorCraft FreeBSD/Windows ARM64 runs queued at capture.
Those are upstream GitHub statuses, not tests executed here or Omuse proof.
RAWmakase's hardware GPU workflow explicitly runs ignored parity tests weekly
on a Metal runner and does not gate PRs. No GPU parity is inferred for this host.
Evidence, pagination requests, hashes, selected patches, current blobs and
dependency/packaging diffs are retained privately under
`Omuse-release-evidence/upstream-watch-2026-10-14`.
