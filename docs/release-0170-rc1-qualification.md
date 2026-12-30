# Omuse 0.17.0 RC1 qualification

> **Historical RC1 report.** The [RC2 retest](release-0170-rc2-qualification.md)
> covers the sizing and text fixes, batch exports and PDF-compatible
> Illustrator opening. The findings below apply to RC1.

**Publication on hold.** The [follow-up design review](vector-preflight-0170.md)
found SVG sizing and direct text entry issues after the checks below passed.
The public release remains 0.16.0. Linux x86_64 is the primary target. Windows
x64 is experimental and unsigned.

## Tested source and packages

- [Candidate 8b00c50](https://github.com/Sugata-Software/Omuse/commit/8b00c5083a78a9f917304d4474a707bd4571a3d3)
  matches the local Rust, scripts and application validation workflows.
- [Linux and Windows validation](https://github.com/Sugata-Software/Omuse/actions/runs/52664923716)
  passed **2,006** Linux and **1,962** Windows application tests.
  The Linux suite skipped 12 optional tests, and Windows skipped 12.
  The earlier build exposed a test assuming a free drag with smart guides
  enabled. Separate checks now verify the exact free drag, snapping of
  the whole selection and the Alt bypass. No runtime change was needed.
- [Download builds](https://github.com/Sugata-Software/Omuse/actions/runs/52664923605)
  passed both package checks with zero dependency notice findings.
  Reassembling the manifest from the archives and smoke receipts reproduced
  it byte for byte. Its SHA-256 is `e25f9bd113b1d42d3b01e773a8919cfca693e1704dbccb51ac09632042eb0894`.
- [Windows Setup](https://github.com/Sugata-Software/Omuse/actions/runs/52670604621)
  used the reviewed portable ZIP. The installer passed 14 lifecycle checks,
  including upgrade from 0.16.0, repair, downgrade refusal and removal.
  The hosted desktop passed 24 checks and the separate file and project
  picker exercise. The Setup receipt and all seven staged release files
  match their reviewed hashes. The offline source declaration and release
  notes passed rehearsal with the candidate pin in an isolated directory.

## CMachine

The optimized local suite passed 2,006 standard tests and all 12 optional
tests. Two offline Studio tests initially lacked their local image and audio
fixtures. The complete optional suite passed with the fixtures in place.
The editing, Create, motion, 80-template and auto-layout exercises passed.
The vector identity, trace, 4096 × 4096 scene and photo/vector examples
also passed. Photo and AI work this cycle was limited to regression checks.

The Linux package passed 24 scripted desktop checks at each of 1440 × 900,
1920 × 1080 and 1920 × 1200 at 150% scale. With an isolated installation,
40 older projects exported matching reference pixels on 0.16.0, after
upgrade, after rollback and after returning to 0.17.0. These 160 exports
left the originals intact. Rolling the app back cannot convert new projects
for an older editor. Back up the entire .omuse folder before editing.

## Vector workflows

- The Bloom identity example produced five vector-only PDF pages, including
  two 90 × 55 mm card sides and an A4 flyer. The largest mean absolute RGB
  difference between an independently rendered page and the corresponding
  SVG on white was 0.42% of full scale.
- On the packaged Linux desktop at 1920 × 1080, the test opened the PDF,
  double-clicked the flower, moved one petal ten pixels left and saved a
  new project. It reopened the project and exported all five artboards. Comparing stored
  geometry against a separate untouched import found one translated path
  among 225 objects. The source PDF was unchanged. The exported PDF had
  no bitmap objects and page dimensions stayed within 0.1 mm of the design.
- With Poppler missing, the app identified the missing tool. Invalid files,
  a source over 64 MiB, 35 pages, an image-only page and a six-page file
  ending in an unsupported image were rejected without partial output.
- All 16 regular SVG desktop icons tested exported. A symlink was refused
  and its regular target opened. Against librsvg, the 16 × 16 symbolic icon
  differed most at 2.55% mean absolute RGB difference. The other 15 were
  below 0.4%. Small marks merit visual inspection.
- A 4000 × 3000 SVG with 950 circles produced identical decoded pixels
  across three command-line PNG exports. Median time was 2.23 s. Four
  switches into Artboards and back measured median times of 308 ms and
  371 ms to the first visibly changed screenshot. The first pair took
  1.10 s and 1.36 s. These headless software-rendering samples include
  input and screenshot overhead and do not measure interactive frame rate.

## Boundaries

See the [vector design guide](vector-studio-0170.md). Optional vector PDF
opening requires external Poppler tools. The PDF editing exercise ran on
Linux. Native Illustrator input, live PDF type recovery, physical printing,
CMYK separations and PDF/X remain outside the tested scope. The Windows
checks used a hosted desktop. No physical Windows workstation, calibrated
display, pressure tablet or live AI provider was qualified here.
