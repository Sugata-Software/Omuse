# Omuse 0.14.1 qualification

**29 December 2026** · [Omuse 0.14.1](https://github.com/Sugata-Software/Omuse/releases/tag/v0.14.1) was published as a pre-release.
Windows x64 remains experimental and unsigned.

## Publication

The [source workflow](https://github.com/Sugata-Software/Omuse/actions/runs/52486684516)
tagged the tested runtime. The [archive publisher](https://github.com/Sugata-Software/Omuse/actions/runs/52486834258)
and [Setup publisher](https://github.com/Sugata-Software/Omuse/actions/runs/52487046478)
attached seven files. All seven matched the reviewed files byte for byte
when downloaded without signing in. The [Sugata Tape Edition](https://sugata.com.au/#omuse)
links to the verified Linux archive, Windows installer and portable ZIP.

## Runtime and packages

- [Public runtime](https://github.com/Sugata-Software/Omuse/commit/81b70838ce9f9f1e2fb46cc79c263b8b8fc33deb) · [validation](https://github.com/Sugata-Software/Omuse/actions/runs/52467160485)
- [Portable builds](https://github.com/Sugata-Software/Omuse/actions/runs/52467160456) · [archive manifest](releases/downloads/v0.14.1.json)
- [Windows installer and native picker](https://github.com/Sugata-Software/Omuse/actions/runs/52471396309) · [Setup receipt](releases/installers/v0.14.1.json)

Linux passed 1,969 standard tests and Windows passed 1,925. All nine optional
Linux checks passed with local models and fixtures configured. Additional
checks covered Canon and Nikon RAW files, layered and unsupported PSD samples
and 80 editable template variants. Live provider behavior was not requalified.

## Opening documents and launching

The hosted Windows Server 2025 test opened the folder picker, cancelled it,
then used Browse files. It confirmed a PNG was visible in the native file
list and opened that file in the editor. A separate UI test verified image
and project dimensions after opening a PNG and an editable project.

Fast launches target 750 ms of visibility plus a 220 ms fade. Loading
counts toward the hold. Tests covered click and key dismissal, reduced
motion, cancellation and keyboard focus. These timings are not a guarantee
of total startup time.

## Installation and compatibility

Windows Setup passed 14 checks including upgrade from 0.14.0, repair,
downgrade refusal, uninstall and preservation of projects and settings.
The Windows desktop and each of three virtual Linux display settings passed
24 editor checks. Physical Windows 10/11, SmartScreen and mixed-DPI behavior
remain unverified.

An isolated Linux installation moved from 0.14.0 to 0.14.1, rolled back
and returned to 0.14.1. Each stage passed its editing journey and produced
pixel-identical exports for all 40 reference projects. The original projects,
profile sentinels and normal installation stayed unchanged. Project formats
and optional model requirements are unchanged.
