# Omuse 0.14.0 RC1 qualification

**29 December 2026** · [Omuse 0.14.0](https://github.com/Sugata-Software/Omuse/releases/tag/v0.14.0)
was published from RC1 as a pre-release. Windows x64 is unsigned and experimental.

## Publication

The [source release](https://github.com/Sugata-Software/Omuse/actions/runs/52462577865)
created the tag at the tested runtime. The published body matched the
[reviewed notes](releases/v0.14.0.md). The source installer selects the same revision.
The [archive workflow](https://github.com/Sugata-Software/Omuse/actions/runs/52462689125)
attached the two archives, manifest and checksums. The
[Setup workflow](https://github.com/Sugata-Software/Omuse/actions/runs/52462873728)
added the installer, its receipt and checksums without replacing those files.
Anonymous downloads of all seven assets matched the reviewed files byte for byte.
The [Sugata Omuse page](https://sugata.com.au/#omuse) links to all three packages.

[Runtime dfe3bb9](https://github.com/Sugata-Software/Omuse/commit/dfe3bb9e818969474f28f93b4a6d957bf6d06eb0) ·
[Source validation](https://github.com/Sugata-Software/Omuse/actions/runs/52457124925) ·
[Package build](https://github.com/Sugata-Software/Omuse/actions/runs/52457124915) ·
[Setup, desktop and offline worker](https://github.com/Sugata-Software/Omuse/actions/runs/52461327408)

## Results

| Check | Result |
| --- | --- |
| Linux x86_64 CI | 1,964 passed, 0 failed, 9 ignored by default |
| Windows x64 CI | 1,920 passed, 0 failed, 9 ignored by default |
| Optimized Linux build, same runtime files | 1,964 standard and 9 optional passed, 1,973 distinct cases |
| Additional automation | 129 installer, bundle, release, license and harness checks plus 20 parser dependency tests |
| Packaged Linux editor | 24 checks at each of 1440 × 900, 1024 × 768 and 1920 × 1200 at 150% in isolated Wayland sessions |
| Windows Server 2025 | 14 Setup lifecycle checks and 24 editor checks with a 1024 × 697 viewport |

Counts exclude reruns on other fixtures. The nine optional Linux cases used
the Guided Mask model, the Studio worker, a 12 MP history workload, Poppler
and benchmark fixtures. They do not establish equivalent Windows coverage
or a speed guarantee. Real Canon CR2 and Nikon NEF files exercised development,
embedded 16-bit masters and reopening without the external image. RGB PSD
checks included two and nine layers. An unsupported CMYK fixture was rejected.

## Projects and templates

The [development checks](studio-014-validation.md) found 15 template variants
with spacing, overlap or guide notices. RC1 adjusts the default text boxes on
eight designs. The catalog test now fails on any preflight notice. All 80
variants across 20 templates preserved native text and rendered pixels on
reopen, with zero notices. All 20 shipped gallery previews matched fresh
renders. Different fonts and user edits can still change text layout.

All four automatic layout fixtures reopened exactly. The motion journey
produced 26 frames at 1080 × 1350 in both H.264 MP4 and GIF. The editing
journey exercised painting, undo, redo, save, reopen, gradients, adjustments
and PNG, JPEG, WebP and TIFF export.

The Linux migration test used the reviewed 0.13.0 and 0.14.0 archives in a
disposable prefix. All 40 project copies matched their reference RGBA exports
at every stage, including a first install, upgrade, rollback and return to
0.14.0. All 160 comparisons passed. The source projects, profile sentinels
and normal installation stayed intact. Single canvases retain formats 10–20
and collections retain version 2. Keep the full project directory when
backing up or moving work.

## AI and media

- Standard Arch launchers and default Omarchy dispatchers now resolve to
  the native Codex and Claude executables with identity and account checks.
  Custom dispatchers require explicit setup.
- Live Linux subscription checks using the Omuse qualification example passed
  structured assistant requests on Codex CLI 0.180.0 and Claude Code 2.1.358.
  Codex also generated and edited PNG images from bounded test inputs. Both
  results measured 1254 × 1254. The requested generation size was 256 × 256.
  Inspect output size and detail before use. The tests used no direct API
  fallback. Grok and live Windows providers remain unqualified.
- Fresh optional model installations on Linux and Windows Server passed
  original-size restoration, 2× enlargement, left and right relighting,
  depth map and subtitle worker checks on a template and synthetic speech.
  These checks establish execution, dimensions, lighting differences and
  timed output containing a known word. The [earlier photo and audio review](studio-014-validation.md)
  records the separate tuning samples and limitations. Learned details,
  relative depth and transcripts require review. The models are separate
  downloads.
- [Panorama and HDR](user-guide/studio-014.md#stitch-a-panorama-or-merge-an-hdr-bracket)
  cover adjacent translations and exposure brackets. Rotation, parallax,
  ghosting and broad photographic quality remain outside these checks.

## Reviewed files

Both archive smoke receipts passed nine checks including archive integrity,
native library loading and installation. License inventory review reported
zero notice findings for 621 Linux and 424 Windows dependencies. The archive
manifest reconstructed from both archives and smoke receipts matched the
CI artifact byte for byte.

| Candidate | Bytes | SHA-256 |
| --- | ---: | --- |
| Linux x86_64 archive | 39,231,364 | `32b261438873b19789e7abe9caecfbaf00c6a75c358d462415aac530fa6348f1` |
| Windows x64 ZIP | 27,557,543 | `a1b064d7b1eae20b99b1e488b715135ac83c5c7fc1a64d8d59fdae0f5ca58f5d` |
| Windows x64 Setup | 20,432,244 | `a10185d4c819b21691527711bfcaa396b1da2e03ab92492825bd1655e8f44bb0` |

[Installer source](https://github.com/Sugata-Software/Omuse/commit/b3f376494295924edf711ca14b610fa17dbc0b45)
used Inno Setup 6.7.1 and the verified portable payload. The installer
receipt binds Setup to the same executable, ZIP and lifecycle checks. Tests
included upgrading from 0.13.0, repair, refusing a downgrade, shortcuts,
uninstall and preserving project and profile data. Both checksum lists and
both JSON declarations were verified alongside the three packages.

A hosted Windows desktop does not cover physical Windows 10/11, SmartScreen,
clean standard-user prompts, tablets or mixed-DPI monitors. These remain
open for broader support. No stable or signed release is claimed.
