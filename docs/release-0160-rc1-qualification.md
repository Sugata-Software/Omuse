# Omuse 0.16.0 qualification

[Omuse 0.16.0](https://github.com/Sugata-Software/Omuse/releases/tag/v0.16.0)
was published on 30 December 2026 as a Linux x86_64 pre-release with
unsigned experimental Windows x64 packages.

## Publication

The [source publisher](https://github.com/Sugata-Software/Omuse/actions/runs/52645201820)
tagged [the tested RC1 runtime](https://github.com/Sugata-Software/Omuse/commit/24d8877ad3474640fc5eaa3442667c55add22e6d).
The [archive publisher](https://github.com/Sugata-Software/Omuse/actions/runs/52645346324)
and [Setup publisher](https://github.com/Sugata-Software/Omuse/actions/runs/52645535952)
attached seven files. The public downloads matched all seven reviewed files
byte for byte. The [Sugata Tape Edition](https://sugata.com.au/#omuse) links
to the verified Linux archive, Windows Setup and portable ZIP.

## Source and packages

- [Application validation](https://github.com/Sugata-Software/Omuse/actions/runs/52548648848)
  passed 1,992 tests on Linux and 1,948 on Windows. Each platform excluded
  11 optional tests. These totals exclude dependency contract suites.
- [The project guide](https://github.com/Sugata-Software/Omuse/actions/runs/52548648861)
  passed its consistency check.
- [Download builds](https://github.com/Sugata-Software/Omuse/actions/runs/52548648759)
  passed Linux and Windows archive integrity, startup, editing, runtime
  library, install and rollback checks with zero dependency notice findings.
  Rebuilding the manifest from both archives and smoke reports reproduced
  it byte for byte. Its SHA-256 is
  `5618dafd06b6c0aadfe251884fe0af34722d11236e015d5b39522d2e40f26521`.
- [Windows Setup](https://github.com/Sugata-Software/Omuse/actions/runs/52553948471)
  used the portable ZIP from that build. All 14 lifecycle checks passed, including upgrade from 0.15.0,
  repair, downgrade refusal and uninstall. Windows Server 2025 passed 24
  scripted editor checks. The project picker selected folders and the file
  picker listed and opened a PNG. The reviewed Setup executable matches the
  installer receipt.

## Desktop and project checks

The packaged Linux executable passed 24 scripted checks at each of
1440 × 900, 1920 × 1080 and 1920 × 1200 at 150% scale. In an isolated
installation, the same 40 projects opened and exported after installing
0.15.0, upgrading to 0.16.0, rolling back and returning to 0.16.0.
All 160 decoded outputs matched their reference pixels. The original
projects, profile markers and normal installation were preserved.

Additional pointer and keyboard checks used isolated Wayland sessions on
CMachine with software rendering. These are bounded interactions with the
packaged application.

- At 1920 × 1200, adding a 1280 × 720 photo to a 640 × 480 page expanded
  the canvas. The exported PNG matched the full-size reference at every
  pixel. After Undo, choosing **Keep cropped** triggered the export warning.
  Expanding from that dialog restored both people in the picture.
- A three-page project retained square and landscape proportions in Phone
  preview after switching pages.
- At 1920 × 1080, the entire opened photo was visible. Drawing and closing a
  path, editing a handle with Alt+Right and holding the shortcut still
  allowed command search. The native save dialog produced an SVG with a
  closed cubic path. librsvg rendered it at 1280 × 720. LibreOffice Draw
  imported it as an image and produced a one-page PDF. This verifies visual
  exchange only. Preserve the Omuse project for future edits.
- The earlier prolonged input stall did not recur in three runs. In an
  isolated 1920 × 1080 session after compilation, the first captured frame
  showing command search after held Alt+Right arrived about 5.6 seconds
  after the shortcut was sent on RC1 and 3.8 seconds on 0.15.0. Both used
  four software renderer threads. RC1 was slower in this pair. One sample
  each cannot establish a regression or predict accelerated desktop timing.
  Tests verify that a delayed Wayland repeat skips missed ticks. The
  original stall's cause remains uncertain.

## CMachine checks

The optimized Linux build passed 1,990 standard checks in the original
invocation. The two Wayland timing checks were added after Cargo had
discovered its test targets and passed in a separate locked invocation.
This brings the total to 1,992, matching the hosted Linux suite.

The editing, auto-layout and motion journeys passed. All 80 editable
template variants preserved native text and pixels. The Create workflow
produced a six-page PDF and a 1080 × 1350 H.264 carousel.

All 11 optional checks passed separately. They include guided mask
cancellation and worker reuse, local portrait and repair models, the
offline Studio worker, 12 MP history, preview and raster benchmarks, and
two Poppler PDF pixel tests. These exercises verify the named fixtures
and operations. Benchmark timings under contention are unsuitable for a
performance claim.

The initial local suite used the previously installed LibRaw library.
With RC1’s bundled library, both Canon CR2 and Nikon NEF passed exposure,
embedded 16-bit master and redevelopment checks after removal of the
external test copy. Layered PSD import and unsupported-input rejection
passed in both runs.

The acceptance examples exercised tracing, a 4096 × 4096 vector
scene, photo and vector exchange, JPEG and textured 16-bit inputs, a
repair comparison and motion exports. FFprobe found H.264 video, AAC
audio and a selectable subtitle track in the soft-subtitle output.


## Limits

The export warning uses visible layer rectangles. Transparent margins may
trigger it and motion or effects can extend beyond those rectangles.
The installer does not convert saved projects during rollback. Some 0.15.0
features require format 21. Keep a copy for earlier editors.

Live subscriptions, physical Windows desktops, pen pressure, calibrated
displays and physical print output were outside this pass. No AI quality
or graphics performance guarantee follows from these checks.
