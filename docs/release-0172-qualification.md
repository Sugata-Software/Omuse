# Omuse 0.17.2 qualification

31 December 2026 · Linux x86_64 and experimental unsigned Windows x64 pre-release.

[Runtime 2951109](https://github.com/Sugata-Software/Omuse/commit/29511090cc976fba82b0b86851f40110ffc4a4e3) passed [Linux and Windows validation](https://github.com/Sugata-Software/Omuse/actions/runs/52880484765).
Both [portable packages](https://github.com/Sugata-Software/Omuse/actions/runs/52880484711) passed archive, notice, runtime and editing checks.
The locally rebuilt [manifest](releases/downloads/v0.17.2.json) matched the workflow artifact byte for byte.

## Illustrator and PDF

Linux checks covered a 52-board PDF-compatible Illustrator file with 51 editable boards and one embedded image. A mixed design retained three vector and two pixel layers. All 53 native project renders matched after reopening. Page sizes were checked after PDF export. The 0.17.1 Linux build also rendered the saved projects identically. Five additional files covered 22 artboards. A generated set of 256 small artboards passed save, reopen and export. The application tests covered placing artboard 52, undo, rejecting artboard 53 in a 52-board document and guarding unsaved work.

## Windows Setup

[Windows Server 2025](https://github.com/Sugata-Software/Omuse/actions/runs/52883260934) passed all 17 [lifecycle checks](releases/installers/v0.17.2.json), including upgrade from 0.17.1, repair, downgrade refusal and uninstall. With only System32 on PATH, installed Omuse opened a generated 52-artboard AI file and a single-page PDF after upgrade and repair. The native picker opened a seven-page Illustrator sample. The first page rendered visible artwork at 509 × 450 pixels without changing the source.

These checks do not cover every Illustrator feature, interactive Windows 10/11 installations or SmartScreen prompts. Linux and the portable Windows ZIP require separate Poppler tools. See [artwork limits](vector-studio-0170.md).

## Publication

[Omuse 0.17.2](https://github.com/Sugata-Software/Omuse/releases/tag/v0.17.2)
was published on 31 December 2026. The [source tag](https://github.com/Sugata-Software/Omuse/actions/runs/52884030157)
matches the tested runtime. Anonymous downloads of all seven assets from the
[archive](https://github.com/Sugata-Software/Omuse/actions/runs/52884133458)
and [installer](https://github.com/Sugata-Software/Omuse/actions/runs/52884309995)
workflows matched the reviewed files byte for byte. All three downloads linked
from [Sugata](https://sugata.com.au/#omuse) were verified on the Tape Edition.
