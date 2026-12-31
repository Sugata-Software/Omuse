# Install Omuse on Windows

**[Download Omuse 0.17.3 Setup](https://github.com/Sugata-Software/Omuse/releases/download/v0.17.3/omuse-0.17.3-windows-x86_64-setup.exe)**
— 217.1 MB (217,128,220 bytes), Windows x64, unsigned experimental.
[Checksums](https://github.com/Sugata-Software/Omuse/releases/download/v0.17.3/omuse-0.17.3-windows-x86_64-setup.exe.sha256) ·
[Portable ZIP](https://github.com/Sugata-Software/Omuse/releases/download/v0.17.3/omuse-0.17.3-windows-x86_64.zip)

The 0.17.3 setup wizard passed all 17 automated native lifecycle checks on
31 December 2026. Windows remains unsigned experimental.

## Open Illustrator and PDF files

Close Omuse, run Setup, then launch Omuse from
Start and choose **Open → Browse files**. Setup includes Poppler for PDF and
PDF-compatible Illustrator files, even during silent installation. It works
offline and leaves PATH alone. Run the same installer again to repair missing
tools. Uninstall removes Omuse's copy and leaves other installations alone.

For `.ai` files, Illustrator's **Create PDF Compatible File** option must have
been enabled when saving. For private or legacy artwork, export SVG or save a
PDF-compatible copy from Illustrator. Keep the original.

**Import** places a numbered artboard in the current document. **Open all
artboards** loads the full collection. See the [limits and artwork guide](vector-studio-0170.md).

**Older Setup versions through 0.17.0 and portable ZIPs** require separate tools. If Open reports
a missing `pdftotext.exe`, `pdfinfo.exe` or `pdftocairo.exe`, save your work
and close Omuse. Run this in a regular Windows Terminal window.

```powershell
winget install --id oschwartz10612.Poppler --exact --source winget --scope user
```

Start Omuse again from the Start menu and reopen the artwork. If your
company manages software installation, ask IT to provide all three tools
on PATH. Run `where.exe pdfinfo pdftotext pdftocairo` in a new terminal to
check which files Windows finds. If necessary, sign out and back in to
refresh PATH. Omuse reads the PDF content of Illustrator files. Keep the
original and save edits in a separate Omuse project.

## Setup experience

The installer targets Windows 10/11 on Intel/AMD x64. It installs for your
account under `%LOCALAPPDATA%\Programs\Omuse`, adds a Start menu shortcut and
offers an optional desktop shortcut. The complete application, Camera RAW
library and licence notices stay together. Rust and Visual Studio are not
required, and Omuse setup does not request administrator rights or change your
PATH.

1. Save your work and close Omuse before installing an update.
2. Run the versioned `omuse-X.Y.Z-windows-x86_64-setup.exe` from our GitHub release.
3. Follow the setup wizard, then open **Omuse** from Start.

Windows builds remain **experimental and unsigned**. SmartScreen may identify
an unknown publisher. Check that the download came from
`github.com/Sugata-Software/Omuse`; the accompanying `.sha256` file lets you verify
the installer with PowerShell's `Get-FileHash -Algorithm SHA256`.

## Updates, repair and uninstall

Run the newer installer to update the same installation. Running the same
version again repairs missing packaged files. Setup does not force-close the
editor; save and close it first. An older installer refuses to overwrite a
newer registered version.

Use **Settings → Apps → Omuse → Uninstall** (under Installed apps or Apps & features) to remove the app
and its shortcuts. Projects, `%APPDATA%\omuse` settings and
`%LOCALAPPDATA%\omuse` recovery/data remain. Uninstall does not downgrade project
formats. If you need an older app, retain separate compatible project copies.

Existing portable copies remain separate: installing setup does not delete
their folders. Close the portable app before launching the installed one.

## Optional features

| Feature | Additional setup |
| --- | --- |
| Local subject selection | Microsoft's [Visual C++ Redistributable (x64)](https://aka.ms/vs/17/release/vc_redist.x64.exe); its installer may request administrator permission. |
| Guided subject mask — experimental | Download the optional guided-mask model explicitly from Omuse's guided-mask controls, then review its separate size, checksum, licence and provenance. The weights are not bundled in the portable ZIP or setup installer. |
| MP4 / GIF export | FFmpeg and ffprobe on PATH, for example `winget install Gyan.FFmpeg`. |
| Ask Omuse | The official Codex CLI or native Claude Code CLI, signed in, then **Ask Omuse → Connections**. Test the operation you intend to use. |

Omuse setup does not install these separate tools, download the optional guided
model or connect provider accounts.

## Keep a compatible project master

Keep a separate copy of the entire editable project before using
edge-connected trace settings or retained SVG accessibility metadata. They
require [format 20](project-format.md). Omuse 0.12.0 cannot open those
projects. Export PNG or TIFF for an older app when it only needs the image.
Installing or removing Omuse leaves the project format unchanged.

## Build and verification

For 0.17.3, the packaging script verifies the portable ZIP first and stages
the separate [MSYS2 UCRT64 Poppler tools](https://packages.msys2.org/packages/mingw-w64-ucrt-x86_64-poppler)
under `tools/poppler`. The packaging machine needs Python 3.11+, curl and
7-Zip on PATH, plus the Windows SDK x64 manifest tool. [The lock file](../packaging/windows/poppler.lock.json) pins
every package, included source archive and the staged file inventory by SHA-256.
The SDK then embeds [a UTF-8 manifest](../packaging/windows/poppler.manifest)
in each helper so accented Windows installation paths work on Windows 10
1903 and later. This leaves system language settings alone.
Setup includes the three commands, their DLLs, font configuration, character
maps, licences and corresponding source archives. See `tools/poppler/README.txt`.
The portable ZIP remains unchanged by this step.

[Windows run 52907782163](https://github.com/Sugata-Software/Omuse/actions/runs/52907782163)
tested a clean install, upgrade from 0.17.2, repair and removal. The file
picker opened a real Illustrator sample with only System32 on PATH.
[Setup receipt](releases/installers/v0.17.3.json) · [Qualification](release-0173-qualification.md)

### Published 0.17.0

The installer wraps the [reviewed portable ZIP](releases/downloads/v0.17.0.json)
from [runtime `cfdeb90cd0`](https://github.com/Sugata-Software/Omuse/commit/cfdeb90cd01f2d4e9a7c8d81bf9e03b15145cb51). The build verifies
the ZIP and its executable before compiling Setup with Inno Setup 6.7.1.

[Windows run 52689185386](https://github.com/Sugata-Software/Omuse/actions/runs/52689185386) passed 14 lifecycle checks
including upgrade from 0.16.0, repair, downgrade refusal and uninstall.
The hosted desktop also passed 24 editor checks. Physical Windows 10/11,
standard-user prompts, SmartScreen and live providers remain unqualified.

The native Windows picker test listed and opened PNG and PDF-compatible Illustrator files using **Browse files**.
**Project folder** opened the folder selector separately.

In 0.17.0, Illustrator import needs Poppler installed separately. Make sure
`pdfinfo`, `pdftocairo` and `pdftotext` are on PATH before opening Omuse.
See the [artboard guide](vector-studio-0170.md) for compatibility limits.

The [published Setup files](https://github.com/Sugata-Software/Omuse/actions/runs/52691178548)
matched the reviewed installer, checksums and receipt after download.
The [reviewed receipt](releases/installers/v0.17.0.json) records the
20,676,226-byte Setup file and its SHA-256 digest
`0caa864e24255d96212fb5e723d0e4a850a54708b120f80e71b567456e2a33b1`. See the
[previous installer receipt](releases/installers/v0.16.0.json) for 0.16.0.

Publication is a separate, explicit step after reviewing the generated receipt
under `docs/releases/installers/vX.Y.Z.json`. It adds the installer, its receipt
and checksums to the existing release without replacing the ZIP, prior checksums,
notes, tag or other assets.

Local packaging on Windows with Inno Setup 6 and Python:

```powershell
./scripts/package-windows-installer.ps1 -Version 0.17.3 -Output candidate
```

The builder downloads the verified portable release and pinned Poppler packages.
`-Archive PATH` uses
an already downloaded copy with the same mandatory verification. Use a fresh
output directory. The native lifecycle test deliberately requires an isolated
Windows CI account because it exercises real user shortcuts and uninstall
registration.

## Historical 0.11.0 measured result

The [native Windows run](https://github.com/Sugata-Software/Omuse/actions/runs/38193823269)
passed all 14 lifecycle checks, including fresh installs of both versions and
0.10 to 0.11 upgrade. The [reviewed receipt](releases/installers/v0.11.0.json)
records the 19,563,421-byte installer and exact compiler, payload and test hashes.
[Publication run 38196166372](https://github.com/Sugata-Software/Omuse/actions/runs/38196166372)
succeeded. Anonymous downloads of the installer, receipt and checksum file
matched the reviewed bytes exactly. The original release assets retain their
IDs, sizes and hashes, and the release notes and runtime tag are unchanged.
