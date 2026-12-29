# Omuse 0.15.0 qualification

**29 December 2026** · [Omuse 0.15.0](https://github.com/Sugata-Software/Omuse/releases/tag/v0.15.0)
was published as a pre-release. Windows x64 remains experimental and unsigned.

## Publication

The [source publisher](https://github.com/Sugata-Software/Omuse/actions/runs/52512360230)
tagged the tested RC3 runtime. The [archive publisher](https://github.com/Sugata-Software/Omuse/actions/runs/52512521161)
and [Setup publisher](https://github.com/Sugata-Software/Omuse/actions/runs/52512736140)
attached seven files. Public downloads matched the reviewed files byte for
byte. The [Sugata Tape Edition](https://sugata.com.au/#omuse) links to the
verified Linux archive, Windows Setup and portable ZIP.

## Source and checks

[RC1](https://github.com/Sugata-Software/Omuse/actions/runs/52495594034)
failed the all-target build because a tracing example omitted the new
Clean scan setting.
[RC2](https://github.com/Sugata-Software/Omuse/actions/runs/52496416390)
fixed that example and exposed a second failure. The native AI verification
check rejected a valid round trip from a plain v7 vector scene to its v5
on-disk representation. [RC3](https://github.com/Sugata-Software/Omuse/commit/07d78b43eae298917cd3c998b64f9b64dab69b6c)
shares the writer’s version selection with that check. Tests cover plain
scenes, v6 SVG metadata, lost labels, geometry changes and v7 conic fills.
Only RC3 supplies the downloads.

- [Validation](https://github.com/Sugata-Software/Omuse/actions/runs/52499171445)
  passed 1,981 standard tests on Linux and 1,937 on Windows.
- [Portable builds](https://github.com/Sugata-Software/Omuse/actions/runs/52499171387)
  passed both package checks. Rebuilding the [manifest](releases/downloads/v0.15.0.json)
  from the downloaded archives and smoke reports reproduced it byte for byte.
- [Windows Setup](https://github.com/Sugata-Software/Omuse/actions/runs/52506144210)
  wraps the same portable binary. The [receipt](releases/installers/v0.15.0.json)
  records the installer hash and all 14 lifecycle checks.

The locked optimized Linux suite independently passed 1,981 standard
tests. All 11 optional tests passed with the local models, 12 MP history
case, raster and preview benchmarks, and Poppler PDF comparisons enabled.
The tests included Canon CR2, Nikon NEF, layered and unsupported PSD files,
four tracing examples, the editing and motion journeys, auto-layout and
80 editable template variants. Timing under load is unsuitable for a speed
claim. See the [earlier development checks](studio-015-validation.md) for
their separate measurements.

## Local portrait tools

The optional models stay outside the packages. The Linux worker performed
16 mask runs across the [astronaut](https://github.com/scikit-image/scikit-image/blob/v0.22.0/skimage/data/astronaut.png),
[Grace Hopper](https://github.com/matplotlib/matplotlib/blob/v3.10.0/lib/matplotlib/mpl-data/sample_data/grace_hopper.jpg),
[two people on the sideline](https://github.com/ultralytics/yolov5/blob/v7.0/data/images/zidane.jpg)
and [football](https://github.com/opencv/opencv/blob/4.12.0/samples/data/messi5.jpg).
The person, face skin and clothing probes scored at least 167 of 255.
All sampled backgrounds scored zero. Hair varied from 66 on the grey-haired
portrait to 255. These are point checks. Review fine hair and overlapping
subjects before keeping a mask.

For each of five images, a red disc covered part of the original scene.
The repair retained the antialiased selection alpha exactly. Mean absolute
RGB error inside the fully selected area fell from 93–146 to 1.44–21.07
on a 0–255 scale. The busy sideline scene had the largest residual error.
These controlled patches do not measure the quality of removing arbitrary
objects. Removal remains a beta tool.

A separate [Windows Server 2025 run](https://github.com/Sugata-Software/Omuse/actions/runs/52497012141)
installed the optional runtime and weights in Git Bash. It exercised RC2's
isolated Python worker on Grace Hopper. The worker and model setup
script are byte-identical in RC3. The four foreground samples matched
Linux (255 person, 66 hair, 255 face and 226 clothing), background samples
were zero and the repair error was 8.38. This tests the worker independently
of the Windows editor. No live provider was requalified.

## Camera Raw and colour

Two 768 × 768 centre crops from a Canon 450D CR2 and Nikon D90 NEF
were developed at 16 bits. Separate High ISO, Fine edges and red-curve
edits retained intermediate 16-bit values, preserved alpha and survived
lossless PNG round trips. The red curve preserved green and blue exactly.

For a repeatable noise check, the two developed photos and four mask fixtures
received deterministic independent channel noise between −24 and +24.
High ISO reduced mean absolute RGB error on all six, from 11.14–12.24
to 5.77–6.42. Fine edges increased mean green-channel contrast on existing
horizontal differences of at least 24 levels on each clean photo. The byte
and retained-word paths both passed. These tests use simulated noise. A sensor
noise study remains open. No physical printer, calibrated proof or display was tested.

## Installation and compatibility

The [first installer run](https://github.com/Sugata-Software/Omuse/actions/runs/52505672347)
passed Setup and the editor checks. The native picker driver clicked Import
at the old Open coordinate in the compact header. The repeat changed the
driver coordinate and branch trigger only. It used the same reviewed ZIP.

Windows Setup covered fresh install, upgrade from 0.14.1, repair, downgrade
refusal, uninstall and profile preservation. The hosted desktop passed
24 editor checks. The native picker opened a PNG after switching from the
folder picker to Browse files. Windows 10/11 hardware, SmartScreen and
mixed-DPI behaviour remain unverified.

The packaged Linux editor passed 24 checks at each virtual Wayland setting
(1024 × 768, 1440 × 900 and 1920 × 1200 at 150%). An isolated installation
went from 0.14.1 to RC3, back to 0.14.1 and forward to RC3. All four stages
passed the editing journey and matched the reference pixels for 40 projects.
The original projects, profile sentinels and normal installation stayed intact.

**Back up the whole project folder before using new retained features.**
Conic gradients, Clean scan settings and adaptive Camera Raw detail can
require [format 21](project-format.md). Omuse 0.14.1 reads through format 20.
Rolling back the application leaves project files in their saved format.
