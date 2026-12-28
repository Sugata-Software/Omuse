# Omuse 0.13.0 Studio qualification and publication

**28 December 2026** · [Public pre-release](https://github.com/Sugata-Software/Omuse/releases/tag/v0.13.0)
from the final RC2 runtime. [Versioned notes](releases/v0.13.0.md) ·
[Downloads](downloadable-releases.md)

[Runtime source](https://github.com/Sugata-Software/Omuse/commit/67b40502da6bc222ddd1bd554ba444dd342b3daa) ·
[Linux and Windows validation](https://github.com/Sugata-Software/Omuse/actions/runs/52247848201) ·
[Candidate packages](https://github.com/Sugata-Software/Omuse/actions/runs/52247848197) ·
[Earlier RC1 record](release-0130-qualification.md)

## What changed

RC1 built an editable document and rendered its layers for each card when
opening Design. RC2 decodes 20 bundled thumbnails in a background job and
builds the editable page only when selected. After changing template artwork,
run `cargo run --release --locked --example render_template_previews` from
`rust/` and review the generated files with the template change.

An input test on [the first RC2 build](https://github.com/Sugata-Software/Omuse/commit/88929d0144d4d40a170b6c34d2baadf736b07d8d)
found that adding a page left keyboard focus outside the editor.
Alt+Page Up had no effect until another editor control took focus. The new
regression failed on that revision. The click handler now returns focus to
the editor. The test verifies the two-page collection and switches both ways
immediately after the click. On the downloaded Linux build, adding Editorial
Quote and pressing Alt+Page Up then Alt+Page Down changed the active window
title from Editorial Quote to Page 1 and back without an intervening click.

## Validation and compatibility

The optimized local Linux suite and Linux CI each reported **1,934 passed**.
Windows CI reported **1,891 passed**. Each had zero failures and eight ignored
cases. Counts exclude the separate dependency helpers. The local suite verified
775 input hashes and exercised editing, six-page Create exports, 80 template
variants and four layout fixtures. The optimized Linux test executable was
`faddeab416cf389d70eddea4aa1d873e57a007100a40296e4df339243851d6e4`.
Five of the eight ignored tests are manual timing benchmarks.

The extra Linux runs included six RAW cases with Canon 450D CR2 and Nikon D90
NEF inputs. They covered exposure, retaining 16-bit samples and redeveloping
after removal of a disposable source. A layered PSD reopened and an unsupported
32-bit RGB PSD was refused. Poppler independently rendered the dithered PDF
case. Two local EfficientSAM-Ti checks covered point and box prompts, reuse,
cancellation and recovery. These eleven executions are separate from suite
totals. The guided mask pack is optional. No external AI service was tested.

The isolated Linux installer test used the published 0.12.0 archive and
the downloaded RC2 archive. Each active generation passed the editing journey
and binary hash check. The original installation, installed generation files,
profile sentinels and copies of the input projects were unchanged.

| Installed generation | Matching PNG exports | Safe refusals |
| --- | ---: | ---: |
| 0.12.0 | 37 | 3 |
| Upgrade to RC2 | 40 | 0 |
| Roll back to 0.12.0 | 37 | 3 |
| Restore RC2 | 40 | 0 |

Every export matched its reader-test reference in decoded RGBA pixels.
The separate optimized reader run also passed 154 exports and six refusals.
0.12.0 cannot open projects that require [format 20](project-format.md).
It left no partial output. RC2 rejected all three test copies with the version
artificially lowered. Keep an older-format copy when planning to roll back.

## Gallery and desktop checks

Each of the three downloaded Linux display runs passed 24 native checks.
The runs covered 1024 × 768, 1440 × 900 and 1280 × 800 logical pixels at
150% scaling. The scaled probe waited for all 20 gallery images. An earlier
compact test could not open its compositor because the temporary socket path
exceeded the operating system limit. Using a short private runtime directory
resolved it on two consecutive local runs and on the package. No source change
was needed. A separate pointer journey checked Portrait, Square, Wide and All,
then added a template, switched pages and searched for a command.

The input harness used two private Sway outputs with software rendering.
It opened Create, moved the window between 1440 × 900 at 100% and 1920 × 1200
at 150%, then opened Design. Timing ran from pointer release to a captured
frame containing the expected cream and gold pixels in the first two cards.
Screen sampling and compositing add overhead. These observations describe
this machine and do not predict timing on a physical GPU or on Windows.

The order was RC1, RC2, RC2, RC1 with a fresh profile each time. The first
two cards appeared in **154 and 128 ms** on RC2 and **2,162 and 4,258 ms** on RC1.
These are four samples from the two downloaded packages. Under concurrent
build load a separate RC2 run took 909 ms.

All 20 bundled previews matched a fresh render pixel for pixel. Across three
optimized passes the CPU time to decode all 20 was 11.4–16.6 ms. The historical
RC1 probe took 16.07–17.38 seconds to build and render all 20. These isolated
CPU measurements exclude screen presentation.

## Reviewed downloads

The reconstructed manifest matched the CI artifact byte for byte. SHA-256
`2b1f9aa5438aca11d210b0ee639aada2b1474b566dde073871ccaa8e64d00310`.
Each archive passed nine automated checks. The inventories covered 621 Linux
and 423 Windows dependencies with zero notice findings.

| Unsigned archive | Bytes | SHA-256 |
| --- | ---: | --- |
| Linux x86_64 | 39,124,248 | `01f7590d3fcc58fc4581213d1b3ff854abe49d21c14026853f758d8b0ea6c9b4` |
| Windows x64 | 27,403,624 | `94120c441a3188692baefe4d83ffde271a36a1975264fc071c46481b54801bf0` |

## Windows Setup

[Packaging source](https://github.com/Sugata-Software/Omuse/commit/9be487c7335d188c1bb8cbc897a195a3bf286f88) ·
[Windows Server 2025 run](https://github.com/Sugata-Software/Omuse/actions/runs/52252042838)

The isolated packaging branch wrapped the reviewed ZIP with Inno Setup 6.7.1.
All 14 native checks passed, including fresh installation, upgrade from the
0.12.0 payload, repair, downgrade refusal, both shortcuts, editing, runtime
loading, uninstall and preservation of profile and project sentinels.
A separate run of the same payload opened a 1024 × 697 GPUI window, passed
24 checks and loaded all 20 gallery images. The downloaded setup, receipt
and hashes matched the reviewed payload. The unsigned installer is 20,340,993
bytes with SHA-256
`91e89e84e57db834cf6b146f07e53f178cacc767ada205f7f3870cfa52b7d6c6`.
Setup uses the normal Omuse application identity. Running it upgrades an
existing per-user installation.

## Publication

[Source and notes](https://github.com/Sugata-Software/Omuse/actions/runs/52256377200) ·
[Application archives](https://github.com/Sugata-Software/Omuse/actions/runs/52256485745) ·
[Windows installer](https://github.com/Sugata-Software/Omuse/actions/runs/52256717381)

The public tag and source installer select `67b40502da6bc222ddd1bd554ba444dd342b3daa`.
The published notes matched the reviewed file. All seven assets were fetched
anonymously and matched the recorded sizes and SHA-256 digests. The manifest,
installer receipt and both checksum files matched byte for byte. Adding Setup
preserved the original four download asset IDs.

## Release boundary

Windows 10/11 user sessions, physical mixed-DPI displays, standard-user
installation prompts and SmartScreen behavior remain unverified. The
installer is unsigned. Windows remains experimental. The automated tests used a hosted Windows Server 2025 desktop.
