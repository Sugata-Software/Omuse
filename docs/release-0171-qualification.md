# Omuse 0.17.1 qualification

30 December 2026 · Experimental, unsigned Windows x64 and Linux x86_64 pre-release.

[Runtime f991f8a](https://github.com/Sugata-Software/Omuse/commit/f991f8a3e8e6cb6c5175df0faa36c4bfbbaabbb0)
passed [Linux and Windows validation](https://github.com/Sugata-Software/Omuse/actions/runs/52724789824).
Both [portable packages](https://github.com/Sugata-Software/Omuse/actions/runs/52724789838)
passed archive integrity, dependency notice, editing, runtime loading, same-version
reinstall, rollback and profile checks. The rebuilt [manifest](releases/downloads/v0.17.1.json)
matched the workflow output exactly.

[Windows Setup](https://github.com/Sugata-Software/Omuse/actions/runs/52730504647)
passed all 17 [lifecycle checks](releases/installers/v0.17.1.json) on Windows Server 2025.
Tests opened PDF and PDF-compatible Illustrator inputs on fresh install, upgrade
from 0.17.0 and repair with only System32 on PATH. Removing pdftotext.exe
interrupted import as expected. Running Setup again restored it. The three
helpers use UTF-8 manifests for installation paths containing accented characters.

The native file picker opened a seven-page Illustrator logo sample. The first
artboard rendered visible artwork at 509 × 450 pixels and the original hash
was unchanged. A separate Linux check covered five files and 22 artboards.
These checks do not cover all Illustrator features, physical Windows 10/11
machines, SmartScreen or standard-user prompts. Linux and portable Windows
users need external Poppler tools. See [import limits](vector-studio-0170.md).

## Publication

[Omuse 0.17.1](https://github.com/Sugata-Software/Omuse/releases/tag/v0.17.1)
was published on 30 December 2026. The [source tag](https://github.com/Sugata-Software/Omuse/actions/runs/52748919699)
matches the tested runtime. Anonymous downloads of all seven files from the
[archive](https://github.com/Sugata-Software/Omuse/actions/runs/52749066526)
and [installer](https://github.com/Sugata-Software/Omuse/actions/runs/52749328992)
workflows matched the reviewed files byte for byte. All three downloads linked
from [Sugata](https://sugata.com.au/#omuse) were verified on the Tape Edition.
