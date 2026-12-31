# Omuse 0.17.3 qualification

31 December 2026 · Linux x86_64 and experimental unsigned Windows x64 pre-release.

[Runtime b5cd29b](https://github.com/Sugata-Software/Omuse/commit/b5cd29bedf5fbbdca7742ec7df93651fe7565f87) passed [Linux and Windows validation](https://github.com/Sugata-Software/Omuse/actions/runs/52905055288).
Both [portable packages](https://github.com/Sugata-Software/Omuse/actions/runs/52905055205) passed archive, licence notice, runtime and editing checks.
The locally rebuilt [manifest](releases/downloads/v0.17.3.json) matched the workflow artifact byte for byte.

## Document controls

All 78 targeted tests passed on Linux. Seven tab tests covered independent edits, the final tab, Welcome, closing a background tab, leaving the artboard overview, quitting with several clean or unsaved documents and saving before close. A saved project reopened with its edited layer intact. Cancelling the save kept the document open.

The packaged Linux executable on an isolated 1440 × 900 Wayland desktop exercised Ctrl+W, the Welcome screen, opening the file dialog, creating a document, closing its tab and quitting with Ctrl+Q. Cancelling Quit stops at the current document. Tabs already closed stay closed.

## Windows Setup

[Windows Server 2025](https://github.com/Sugata-Software/Omuse/actions/runs/52907782163) passed all 17 [lifecycle checks](releases/installers/v0.17.3.json), including upgrade from 0.17.2, repair, downgrade refusal and uninstall. Setup includes Poppler. In the installed app, the tab close button returned to Welcome. The Open document button led to the native file picker. Tests with only System32 on PATH covered offline PDF and Illustrator import after upgrade and repair, plus opening an Illustrator sample through the native picker.

These checks do not cover all keyboard layouts, interactive Windows 10/11 installations or SmartScreen prompts. Linux and the portable Windows ZIP require separate Poppler tools. See the [artwork limits](vector-studio-0170.md).

## Publication

[Omuse 0.17.3](https://github.com/Sugata-Software/Omuse/releases/tag/v0.17.3)
was published on 31 December 2026. The [source tag](https://github.com/Sugata-Software/Omuse/actions/runs/52908875396)
matches the tested runtime. Anonymous downloads of all seven assets from the
[archive](https://github.com/Sugata-Software/Omuse/actions/runs/52908980996)
and [installer](https://github.com/Sugata-Software/Omuse/actions/runs/52909151685)
workflows matched the reviewed files byte for byte. All three downloads linked
from [Sugata](https://sugata.com.au/#omuse) were verified on the Tape Edition.
