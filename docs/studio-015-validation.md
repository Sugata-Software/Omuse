# Omuse 0.15.0 development checks

29 December 2026 · Local Linux x86_64 · Unoptimized Rust and GPUI builds

These checks cover the [development features](user-guide/studio-015.md).
They do not qualify a release candidate. Omuse 0.14.1 remains the public version.

## Evidence

- The locked `ui-test` build passed 675 standard library tests and 697
  standard tests across 88 integration targets.
- Selected desktop suites covered Studio navigation, recent history, local
  previews, Camera Raw, tracing, vector paint and handles, and workflow
  dialogs. The 87 standard cases passed. A new mask persistence test first
  used a transient ID. After it was corrected to look up the ID assigned on
  insertion, the test verified the exact reopened mask bytes and undo.
- Two additional desktop cases used installed local models. The existing
  restoration, enlargement, depth, lighting and transcription check passed.
  The new check exercised four portrait masks and a repair on the
  [scikit-image astronaut fixture](https://github.com/scikit-image/scikit-image/blob/v0.22.0/skimage/data/astronaut.png).
  The test checked foreground samples, backdrop exclusion, preservation
  of the source under the editable mask and the repair layer's alpha.
- In a separate synthetic check, LaMa reconstructed an opaque rectangular
  obstruction over a constant colour with a mean absolute channel error
  of 0.94 on a 0–255 scale. Repair coverage matched the soft selection.
  Empty and full-canvas selections were rejected.
- Two optional Poppler comparisons rendered clipped gradients to PDF and
  sampled each source pixel centre at 4× resolution. Both conic and dithered
  examples had maximum channel error 1 with no samples exceeding tolerance
  3 across 9,216 channels per example. The PNG workflow also verified
  16-bit output, the selected ICC bytes and 11,811 pixels per metre at 300 ppi.
- The standalone editor passed the editing journey and 24 native checks
  on a 1440 × 900 virtual Wayland display. The first run reached the
  10-second editable-preview timeout under concurrent load. The same
  executable passed on retry with the same application deadlines. Its
  SHA-256 was `d968a295f80c82dc4f0dc07d66abc919e2bb426154b259a04889a8778110fb24`.

## Remaining qualification

The wider desktop suite, optimized builds, Windows, physical displays,
printer output and a larger range of portraits, high-ISO shots and removal
scenes remain unverified for this version. Timing under concurrent load is
unsuitable for a speed claim. The local model files are optional and external
to Omuse. Check distribution terms before bundling any weights.
