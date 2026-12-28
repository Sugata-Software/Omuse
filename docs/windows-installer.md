# Install Omuse on Windows

**[Download Omuse 0.13.0 Setup](https://github.com/Sugata-Software/Omuse/releases/download/v0.13.0/omuse-0.13.0-windows-x86_64-setup.exe)**
— 20.3 MB (20,340,993 bytes), Windows x64, unsigned experimental.
[Checksums](https://github.com/Sugata-Software/Omuse/releases/download/v0.13.0/omuse-0.13.0-windows-x86_64-setup.exe.sha256) ·
[Portable ZIP](https://github.com/Sugata-Software/Omuse/releases/download/v0.13.0/omuse-0.13.0-windows-x86_64.zip)

The 0.13 setup wizard passed all 14 automated native lifecycle checks on
28 December 2026. Windows remains unsigned experimental.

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

The 0.13.0 setup wraps the **exact published, reviewed Windows
ZIP** from public source
[`67b40502da6bc222ddd1bd554ba444dd342b3daa`](https://github.com/Sugata-Software/Omuse/commit/67b40502da6bc222ddd1bd554ba444dd342b3daa).
The reviewed ZIP SHA-256 is
`94120c441a3188692baefe4d83ffde271a36a1975264fc071c46481b54801bf0`;
its packaged executable SHA-256 is
`43846d29db35d96fb2f8e6d2184cec51172571173254f6d865dfac0c03483486`.
The setup builder verifies that declaration before compilation. It does not
rebuild the application or change its release tag.

The Windows workflow built old/current installers and checked actual install,
0.12 → 0.13 upgrade, same-version repair, downgrade refusal, shortcut targets,
Add/Remove Programs registration, installed editing journey, DLL loading,
uninstall and preservation of project/profile sentinels. The reviewed receipt
binds the compiler, installer, portable archive and native smoke hashes to
the exact packaging commit and CI run. Windows Server CI does not establish
interactive Windows 10/11, clean standard-user, SmartScreen or live AI behavior.

[Native Windows build 52252042838](https://github.com/Sugata-Software/Omuse/actions/runs/52252042838),
attempt 1, passed all 14 lifecycle checks. The
[reviewed receipt](releases/installers/v0.13.0.json) binds the 20,340,993-byte
`omuse-0.13.0-windows-x86_64-setup.exe`, SHA-256
`91e89e84e57db834cf6b146f07e53f178cacc767ada205f7f3870cfa52b7d6c6`,
to the exact portable payload, pinned Inno Setup 6.7.1 compiler and native smoke
receipt. [Publication 52256717381](https://github.com/Sugata-Software/Omuse/actions/runs/52256717381)
succeeded. Anonymous downloads of all seven release files matched their reviewed
sizes and SHA-256 hashes; setup receipt and checksum bytes matched exactly.
The runtime tag, numbered notes and original archive assets remain unchanged.
See the [previous installer receipt](releases/installers/v0.12.0.json) for 0.12.0.

Publication is a separate, explicit step after reviewing the generated receipt
under `docs/releases/installers/vX.Y.Z.json`. It adds the installer, its receipt
and checksums to the existing release without replacing the ZIP, prior checksums,
notes, tag or other assets.

Local packaging on Windows with Inno Setup 6 and Python:

```powershell
./scripts/package-windows-installer.ps1 -Version 0.13.0 -Output candidate
```

The builder downloads only the declared portable release; `-Archive PATH` uses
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
