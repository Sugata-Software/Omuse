# Editor quality implementation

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

## Historical development checkpoint — before release qualification

User-authorized implementation started 24 October 2026. This was development
work in the shared Rust/GPUI editor. Existing working-tree changes and installed
0.11.0 are preserved. Research records remain historical; implementation and
executed qualification are tracked separately here and in the project guide.

Development instructions: [illustrated editor quality guide](user-guide/editor-quality.md).

**Development result at that checkpoint:** final 504-input candidate passed1,878 tests with zero failures
at four test workers. Eight optional checks were ignored in that run; the two
actual-model checks and independent Poppler check also passed explicitly.
The Linux development bundle passed all checksums/licence verification. This
is local development qualification, separate from installed/public 0.11.0.

## Delivery order

| Work | Development result | Qualification limits |
| --- | --- | --- |
| Save reliability and access rules | Confirmed/unconfirmed outcomes, recovery/dirty/close fencing, Linux permissions/ACLs/xattrs and retained copies passed filesystem/fault tests | Physical power loss, different-principal policy and Windows ACLs unqualified |
| Object-removal review | Actual-pixel Fit/100%, pinned pan/Center/Refresh, stale guards, native Apply/Undo/Redo, protected photo pixels and144retained-word blend cases checked | Photographic curb/fabric seams remain; no universal reconstruction claim |
| Clipping targets and Escape | Mask/content targeting, bounds, hidden-mask overlays and gesture/history regressions passed | Final release Cua pointer/keyboard checks now pass; broader device coverage remains unqualified |
| Portable embedded cube looks | Bounded parsing,1D/3D/shaper/domain,8/16-bit/alpha, replay/save/version and GPUI checks passed | Not a camera/display/HDR profile; parser cancellation is bounded rather than instantaneous |
| Gradients and fill dither | Legacy/perceptual/dither render, saved semantics, bounded SVG/PDF and independent Poppler checks passed | Other viewers and print appearance unqualified |
| Trace/Simplify finishing | Immutable previews, corners/original overlay/reset and topology/rare-detail budgets checked | Broader independently licensed artwork corpus remains useful |
| Shortcut ownership/Reassign | Reserved/stale/cancel/persistence and atomic reassignment checks passed | OS shortcut collisions and physical keyboard layouts unqualified |
| Tangent/perpendicular Pen contacts | Geometry, precedence, transforms/isolation, degeneracy and bounded-work GPUI tests passed | Supported straight Pen gestures only; no general geometric constraint claim |
| Inert SVG metadata | Narrow import/save/copy/export and escaping/namespace/budget tests passed | Not arbitrary metadata or complete Illustrator/Inkscape interchange |
| Installed-font audition | Three actual-font cards, Unicode/fallback, reversible commit and atlas cleanup checked | Not every installed font/script or physical keyboard layout |
| Native16 and XMP intent | Analytic word/alpha tests, actual Canon/Nikon RAW preservation/grade/save/Undo and bounded XMP transactions passed | Already-developed RGB; approximate preset intent, no calibrated camera/lens/Adobe/HDR/GPU claim |
| Local click/box masks | Actual pinned CPU inference/cache/termination, native review/Keep/Undo/save/reopen and selection/cancel passed | Experimental quality; manual refinement, no model-negative labels or general matting claim |
| Combined qualification |1,878 passed/0 failed/8 ignored across 89 targets at 4 test workers;504 inputs unchanged | Default-parallel run had one 2second mock-startup miss; isolated and bounded reruns passed. Public/installed 0.11.0 unchanged |

No paid/live-provider calls, upstream application/installer execution, release
publication or replacement of the installed application occurred. Optional
licensed model weights were explicitly downloaded and executed locally.
The final results below distinguish actual checks from broader open qualification.

## Qualification checkpoint — 25 October 2026

The frozen 24 October source checkpoint (302 recorded inputs) passed **580
core-library tests**. The UI suite reported **492 passes, 13 failures and two
ignored checks**; Cargo stopped before integration suites. Source identities
and full output are retained in the private `editor-quality-2026-10-24`
evidence directory. These counts describe that checkpoint, not the repaired
candidate.

The failure review found real stale-removal refresh, mask-row selection,
font-atlas cleanup problems. Repairs also corrected test
fixtures and semantic comparison of deliberately compatible scene versions.
The follow-up run passed 587 core tests and 505 UI tests, with three UI failures
and 14 gradient fixture/export failures. A clean-profile startup retest passed:
its failure came from reading existing recovery data. Removal fixtures now
distinguish insufficient donors from a current successful review. The PDF
export and remaining gradient checks are being repaired; native inspection
has started. A fresh isolated-profile combined run remains pending.
No new release or installed application upgrade is claimed.

The first-ten working source was preserved as a 933-file private checkpoint before
Native16 integration. Selective native format 19 guards and explicit frozen/
protected byte-warp preservation are integrated. All-test type checks passed
before the latest save fallback refinements; 23 isolated Camera Raw numerical
module tests passed, separately from full application qualification.

Native inspection verified the licensed photo, tool selection and command palette.
Cua generic drag/text timed out waiting for virtual X input devices; the
background drag and keyboard did not visibly register. Those interactions are
not counted as native passes. The isolated candidate was closed; normal installed
Omuse and user data were not replaced.

Optional local masking remains an isolated draft while heavy preparation,
corrupt-pack repair, aggregate memory and exact displayed-mask gates are repaired.
Preset import has isolated parser/provenance tests, but no activated UI claim.

## Additional scoped checks

- The offline all-features dependency inventory recorded 621 packages and zero
  review findings. This includes optional dependencies and is not the number
  linked into the release executable.
- An isolated PDF probe executed seven tests against the image-enabled
  converter and current PDF module. Poppler rendered actual dithered content;
  at 4× rasterization, authored pixel centres differed by at most one channel
  level. At 72 DPI, 80 boundary pixels differed (maximum 23 levels) due to clip-edge
  antialiasing. This is bounded renderer evidence, not whole-app or general PDF
  appearance parity.
- Independent subject-mask tests exposed disabled bitmap coverage being reused.
  The fix skips disabled bitmaps and preserves the separate live clipping link.
  The live-clip fixture prevents revealing previously clipped pixels.

## Expanded integration checkpoint — 25 October 2026

The 361-input checkpoint completed **1,766 passes, three failures and six ignored
checks** across 82 targets. All 600 core tests passed. The UI target had 516
passes, one failure and two ignored checks. The failures were an error-message
expectation and two new native-photo fixtures; those expectations are repaired.
All 12 corrected native-photo integration checks subsequently passed against the
same compiled library. This does not yet qualify the expanded source below.

Native16 neutral-stage optimization, aggregate Create resident-memory admission,
reviewed XMP import and optional guided masking are now integrated and pass
all-test compilation. Expanded runtime and native journeys are pending. The
native harness passed 24 scripted checks; the removal panel's original harness
fixture had no eligible donors, so a positive-preview fixture has been added
rather than counting that refusal as a successful removal review.

An independent Linux save probe found a release blocker: replacement changed
private directory/file modes from 0700/0600 to 0755/0644 and changed shared-folder
permissions. A metadata-preserving publication repair is under independent
review, including owner/group, visible extended attributes, access/default ACLs,
new-child inheritance, private staging and concurrent-change refusal. Windows
ACL preservation has not been qualified. Content durability alone is insufficient.

The optional model ran genuine positive-click/box/cache and runtime-termination
probes on authored input. That is runtime evidence, not photographic segmentation
quality. Its larger UI flow still needs licensed-photo inspection, explicit pack
acquisition/repair, reviewed-candidate Keep/save/reopen and measured cancellation.
No model weights are bundled or committed; the author licence/model card are
included by both development package recipes. Those packaging edits are not a
claim of a Windows build or installer test.

An 8 MP complex Native16 grade peaked around 514 MiB and took 27 seconds while
compilation was active. A subsequent neutral-stage optimization passed 25 isolated
checks and 1,395 old/new comparisons; some neutral-stage-heavy 1 MP jobs improved,
while a captured full pipeline was essentially unchanged. Final application
measurements remain pending; these are not general speed claims.

## Save access-policy gate

The seven-file save repair is now integrated. It creates a private outer staging
wrapper, applies bounded fd-based no-follow ownership/mode/visible-xattr and
access/default-ACL preservation to recognized generated counterparts, seeds
inheritance before new children, and verifies the old package again before
publication. Create preserves page/component policies during legacy layout
upgrade without copying unrelated files. Both rename parents are flushed.
Unconfirmed publication retains the previous private payload and its exact policy.

Independent review found and repaired one read-only-directory disposal leak.
Only expired, non-retained private wrapper directories gain owner disposal
access; published destinations and retained/unconfirmed backups are not relaxed.
Seven adversarial fixtures and the independent 77-test source-module harness
passed. Central expanded runtime qualification is still pending. Visible xattrs
are bounded; hidden privileged attributes/inode flags/timestamps and Windows ACLs
are not covered. Different-principal ownership and ACL behaviour remain
unqualified. Private-wrapper disposal uses Linux `/proc/self/fd`.

The actual optional pack downloader completed a 41,365,489-byte pinned download
and full verification in an isolated profile (Confirmed, about 11 seconds).
Natural-photo CPU probes were also executed, exposing an adapter correction:
model logits are segmentation scores, not alpha opacity. The default now follows
the author's zero-logit binary boundary; bounded bilinear source upsampling
provides editable edge coverage. Prior soft-mask photographic/stress outputs are
retained as pre-correction evidence and do not qualify the corrected output.

## Combined candidate frozen

The expanded release-mode suite is running against **502 recorded source,
fixture, asset, licence and Cargo inputs**, with isolated configuration/data/state.
Both default and `ui-test` all-test compilation passed before this run. No source
changes are being applied during compilation. Six complementary adversarial save
fixtures are retained permanently alongside the authored metadata suite.

Guided Keep now consumes the exact worker-created raw composite and display
surface, with proof/source/dimension guards and normal recovery bookkeeping.
Candidate miniatures are bounded and built by the worker; model rankings are
under Details and explicitly uncalibrated. The corrected natural portrait with
two positive marks selects the person but leaves collar holes; box options also
need manual refinement. This is useful editable guidance, not qualified matting.
Six corrected CPU-only inference/preparation runs on a 3072×2560 upscale peaked
at 667,488 KiB, excluding GUI/compositor/history/proof. The input is an upscale of
a licensed 512px NASA portrait, not an original 8 MP camera photograph. Timing was
under concurrent compilation and is not a release benchmark. An independent
larger 8/16 MP ownership probe exceeded 1 GiB; admission estimates are not hard RSS
limits. Full document memory remains a separate qualification gate.

## Expanded runtime result and repairs

The frozen 502-input release run completed **1,868 passes, two failures and eight
ignored checks across 87 targets**; all inputs still matched. Core:645 passed,
two optional model checks ignored. UI:538 passed, two failed, two ignored.
All integration targets passed, including Native16, XMP, guided preservation,
Linux save policy, gradient/PDF and the first-ten editing regressions.

The guided click failure was a real event bug: the canvas's mouse-up-out handler
invalidated the prepared review before the inspector Keep callback. It now
ignores releases without an actual guided left-button gesture. The original
click/keyboard-Undo/save-reopen test and all 14 guided UI tests passed in a linked
outside diagnostic. Model completion status is no longer left at Running.
The recovery test pause moved after metadata finalization so its deleted-stage
fixture again exercises actual exchange ENOENT. All23recovery tests passed with
unchanged original fingerprint/pixels/cleanup/retry assertions. These repairs
are integrated; final combined runtime is pending.

Two explicit compiled CPU model tests then passed with the actual pinned pack;
real RunOptions termination returned in about0.109 seconds on the authored small
fixture, followed by successful worker reuse. This is not a general cancellation
latency guarantee. The explicit Poppler comparison also passed: source-pixel
centres at 4× differed by at most one channel level.

The actual native guided-photo journey passed positive and box inference,
painted-result fencing, exact mask Keep/Undo/Redo/save/reopen, selection Undo and
cancel without late mutation. Cua captured the real candidate and verified the
removal Fit→100% detail action through accessibility. Pointer drag/text/scroll
backend effects remain unverified. The removal harness passed25scripted checks,
including a genuine current successful preview. These do not establish
photographic reconstruction quality.

Real CC0Canon4290×2856 and Nikon4310×2868 sources passed Native16 RGB grading,
retained sub-byte source/original RAW preservation, one Undo/Redo and exact
saved source/result/RAW reopening. Isolated whole-process peaks were878,136 and
857,596 KiB; simple grade times were4.20/4.17 seconds on this host. These are not
calibrated camera/profile, end-to-end UI or comparative benchmarks. The Canon
probe exposed an admission accounting defect: after one grade, duplicate
Editor/document/history charging refused the next preview. A disjoint-owner
adapter is being prepared while retaining the2GiBpolicy and job/render reserves.

Two permanent removal blend regressions independently qualified144 parameterized
jobs: soft target/allowed coverage, partial/one-word/zero alpha, feather confidence,
three spaces where applicable, exact protected/source words and a one-word
associated-alpha oracle tolerance. No removal algorithm change was required.

## Final candidate — 504 frozen inputs

Final release-mode qualification is running after the remaining repairs. The
native-photo gate now owns active Editor accounting exactly once, including
Undo/Redo/pending owners, and receives only outside Create/checkpoint context.
Legacy admission APIs retain their earlier accounting. The same 2GiBcap and all
kernel/render/capture reserves remain. The new API passed27focused checks and
actual Canon original/graded/Undo/Redo admission; it no longer serializes ignored
legacy metadata during admission. Larger histories can still be refused safely.

Removal review pins Fit/100%, four pan arrows, Center, crop information and
Refresh outside the scrollable images. Twenty-one focused advanced UI checks
passed, including800×600reachability, actual pan/Center, valid resized/cropped
masters and external-Arc atlas cleanup. The current retained-state invariant
requires equal source/result dimensions; the new use of actual result/texture
sizes is defensive consistency, not proof of a previously reachable stretch bug.
The deferred texture release repairs the borrowed-window cleanup pattern.

## Final qualified checkpoint

The unchanged 504-input candidate passed **1,878 tests, zero failures and eight
ignored checks across 89 targets**, with four test workers (45.06 seconds after
compilation). Its preceding default-parallel run had1,877passes and one existing
mock assistant startup-deadline failure. That exact test passed immediately by
itself; the full bounded rerun passed without changing source or relaxing its
assertions. This concurrency-sensitive fixture result is retained, not erased.
Default and UI-test all-test compilation passed.

The final compiled optional-model tests passed with real weights/runtime, including
RunOptions termination (~0.108 seconds on the small authored probe) and fresh-token
reuse. Independent Poppler pixels passed again. The final native removal harness
passed25scripted checks, and actual Cua accessibility actions verified Fit→100%,
right pan X 151→311, Center → 151, Apply, Undo restoring the pink source/one layer,
and Redo restoring the editable result/retained hidden original. Physical pointer,
keyboard and scroll backend delivery remain outside that evidence.

Final native guided-photo checks passed real positive/box inference, actually
painted-result fencing, editable Keep, exact saved masks/source pixels, Undo/Redo,
selection Undo and cancellation without late mutation. Cua also switched Option 2
and restored Option 1, with actual canvas changes and corrected ready status.
One first cold harness capture fitted at 2%; a longer inspection rerun displayed
117% correctly. Startup-harness Fit ordering is not a general native layout or
matting qualification. The illustrated manual shows real UI captures with input
credits and clear synthetic-versus-photo scope.

The final 12 MP Canon and Nikon probes again preserved exact RAW/source/result,
one Undo/Redo and saved recipe. Original/after-grade/Undo/Redo admission all
passed under the unchanged2GiBcap. Those concurrent qualification runs are not
speed comparisons. The final authored 8MP P3 full spatial/detail/optics/geometry
stress grade took10.39 seconds, whole process20.71 seconds, peak526,252 KiB
(~514 MiB), with captured native sampling, retained source Arc and Undo/Redo.
The earlier27 second under-compilation measurement is not a controlled baseline.

The local dirty-tree Linux archive contains47 entries, with exact candidate binary,
all checksums and author licence/model card verified. Optional EfficientSAM
weights are not bundled. Its SHA-256 is
`089ab8aa973552397372f063603d0af0ae2e6d66953cd7c63975670dabe440c5`.
The offline notice inventory recorded621 dependencies and zero review findings;
that is not a vulnerability scan. Windows package edits, broader hardware,
physical input and public release/installation remain unqualified here.

Five existing optional external RAW/PSD checks returned early without their
fixture environment variables in the combined run; their runner passes are not
external-decoder qualification. The separate actual Canon/Nikon RAW work above
provides its own exact-source evidence. The final real-photo removal helper was
also rebuilt against the final library and rerun: all three successful outputs
matched prior pixel hashes, retained 249,904/256,052 protected pixels exactly and
were deterministic. Context still refuses the large car target; curb/fabric
quality limits remain unchanged.

A normal launcher with isolated preferences/recovery opened the licensed Canon
PNG outside `--ui-smoke`; Cua verified the actual image and Fit 65% → 119%. The
normal installed launcher/current generation remained unchanged. All test Cua
sessions were ended; the shared driver service was left running.

Reproduce the qualified combined concurrency on this host with:

```sh
cargo test --offline --locked --manifest-path rust/Cargo.toml --release \
  --features ui-test --lib --bins --tests --no-fail-fast -- --test-threads=4
```

Use isolated XDG configuration/data/state for native acceptance. Optional model
and external fixture checks need explicit trusted paths; never run paid/live
provider tests as part of the ordinary suite. The two-second mock startup miss
and cold native-harness Fit ordering remain test-harness follow-ups; neither is
hidden by changing production timeouts or a photographic quality claim.

##0.12.0 release qualification in progress —25October2026

Native foreground Cua now verifies settled keyboard/text and held drag input. Ctrl+K, filtering, Escape/Enter, recording/applying/executing a custom shortcut, brush drag, Undo, SaveAs and Ctrl+S overwrite passed in isolated profiles. Export after saved Undo matches original photo pixels exactly. The actual0.11→0.12→rollback→forward run passed134exports and14safe refusals across37fixtures;4editing self-tests and97cross-phase pixel comparisons passed. This local-source evidence does not qualify future public bundles or installed generations.

Native mask-node dragging/Undo passed, but Editcontents ordinary drag reselects the entire clipping group. Publication is held for a focused selection-preservation correction and pointer-path regression. Exact public candidateCI/package workflows are running;0.11 remains installed/published.
