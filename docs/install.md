# Install Omuse

**On Windows?** Use the [Windows setup wizard](windows-installer.md) for a
normal installation with Start menu shortcuts and uninstall support.

The Linux installer supports **Omarchy / Arch Linux on x86_64**.
Run this in a terminal as your regular desktop user:

```sh
curl -fsSL https://raw.githubusercontent.com/Sugata-Software/Omuse/main/install.sh | bash
```

Open **Omuse** in your application launcher when installation completes. For a
terminal launch, use `~/.local/bin/omuse`. You can [read the installer](../install.sh)
first, or download and inspect it before running `bash install.sh`.

## What happens

1. The installer checks the platform and installs missing system build/media
   packages through pacman. Only this step uses sudo, and pacman shows its usual
   confirmation unless you explicitly pass `--yes`.
2. It downloads the tested source revision from Sugata Software's public GitHub
   repository and uses the pinned Rust toolchain. A matching installed compiler
   is reused. If needed, Rust is installed for the user without replacing distro
   Rust or editing shell startup files.
3. It builds the editor locally, then fetches checksum-pinned Camera RAW and
   local subject-selection assets. Image editing and these local tools need no
   AI subscription or API key.
4. It stages the complete application, runs an editing self-test with isolated
   settings and synthetic artwork, and only then activates the installation.
5. It adds the Omuse command, desktop entry, icons and maintenance command.

The first build is substantial: allow time and about **12 GB of free disk
space**. Two build jobs are used by default. Later installs reuse Cargo outputs
and verified runtime assets. A stable source cache avoids unnecessary recompilation;
updates refuse to overwrite local edits in that cache. This installer **builds
from source**. Reviewed application archives have a separate
[download and installation guide](downloadable-releases.md).

## Tested source channel

### Current source channel — 0.14.1

The installer selects [Omuse 0.14.1 Studio](https://github.com/Sugata-Software/Omuse/commit/81b70838ce9f9f1e2fb46cc79c263b8b8fc33deb).
See the [release notes](releases/v0.14.1.md) and
[upgrade tests](release-0141-rc1-qualification.md). The Linux archive passed
an isolated 0.14.0 upgrade, rollback and second upgrade. Windows Setup
passed all 14 lifecycle checks on Windows Server 2025.

Keep a separate copy of the entire project directory before using features
that require [format 20](project-format.md). Rolling back the application
leaves existing projects in their saved format.

### Historical 0.12.0 source and installed qualification

The 0.12.0 installer selected tested public runtime
[`9c684cae4a4ccdb763d036b65adc440cc61419c2`](https://github.com/Sugata-Software/Omuse/commit/9c684cae4a4ccdb763d036b65adc440cc61419c2).
[Validation 40161067985](https://github.com/Sugata-Software/Omuse/actions/runs/40161067985)
passed 1,881 Linux and 1,838 Windows application cases, zero failures and eight
ignored on each platform. Optional external-file early returns and 20 dependency
helper tests per platform are counted separately. This pin applied to the 0.12.0 release.

Both exact archives pass their package/native-runner checks. The Linux archive
also passes 24 scripted native checks on each of Wayland and XWayland. Actual
0.11 → 0.12 → rollback → forward isolated generations pass four editing
journeys, 134 exact exports and 14 safe old-reader refusals. Public archives passed anonymous exact readback. The normal installed upgrade
preserved existing profiles and complete prior generations and passed 24 scripted
native Wayland checks. These are separate gates recorded in the
[0.12 qualification](release-0120-qualification.md). Windows remains unsigned
experimental. New retained features can require project formats 16–19; rolling
back the app does not convert projects. Keep a separate master and exchange copy.

### Historical 0.11.0 source and installed qualification

The source declaration for this release is [Omuse 0.11.0](releases/v0.11.0.md).
Its Git tag identifies the tested runtime; the normal curl command follows the
current tested channel and may advance to later qualified releases. Publication
status and public asset verification are tracked in the
[0.11 release qualification](release-0110-qualification.md).

The release installer selects commit
[`e72bccdcef066cb6ab60a99faa9d7609de86c2e4`](https://github.com/Sugata-Software/Omuse/commit/e72bccdcef066cb6ab60a99faa9d7609de86c2e4).
It fetches that exact revision and checks the checkout before building.
The [Linux and Windows workflow](https://github.com/Sugata-Software/Omuse/actions/runs/38130013300)
is tied to that source. Its Linux suite reports **1,599 application passes**,
zero failures and five ignored manual benchmarks. The qualification record
separately identifies Windows results and the package checks. Optional
external-file tests can return early when their inputs are absent: three RAW
and two PSD cases did so in this CI configuration, separately from the five
ignored benchmarks. Suite counts are not fresh live-provider or comprehensive
external-file qualification.

Both exact packages passed their archive and native runner checks. The Linux
package also passed 24 scripted checks on each of Wayland and XWayland, plus
direct interaction with retained layout, immediate Undo and local AI review.
A separate 0.10 → 0.11 → rollback → forward journey preserved both complete
installations and profile bytes, with 62 exact pixel comparisons and six safe
old-reader refusals. Windows remains unsigned experimental; Windows Server CI
does not qualify interactive Windows 10/11. Prior release measurements retain
their own [historical evidence](release-0100-qualification.md).

All new projects use `.omuse`. Opening an older project does not rewrite it.
Ordinary canvases use format 10; flat legacy vector scenes use 11, grouped
scenes 12, gradient/advanced-stroke scenes 13 and curved text 14. **0.7.0 cannot
read formats 12–14 or the reference-colour recipe.** Use **Save As** to retain an
older original before adding new features. App rollback does not downgrade
artwork. Collection schema v2 remains separate and requires 0.5.0 or later.

Omuse 0.8 can display cached **ContextualV1** removal results from 0.9, but
editing or resaving that recipe in 0.8 can discard its algorithm choice.
Keep the 0.9 original and rasterize a separate copy before backward editing.
See the [removal compatibility guide](user-guide/retouch-and-controls.md#keep-new-removal-recipes-safe-when-trying-an-older-version).

New 0.10 **Texture** removal and **SmoothV1** tone recipes require a reader
that understands their versions. An older build can refuse the containing
project. Keep the editable original and rasterize a separate copy in the newer
build before backward editing. Ordinary Camera Raw Apply produces raster pixels.

New 0.11 **retained layout** requires native format 15, including photo-only
frames. Omuse 0.10 and older refuse those projects. Preserve the retained master,
then **Auto layout → Release rules** and **Save As** a separate copy for backward
editing. Remaining content retains its own format requirements. See the
[illustrated layout guide](user-guide/canvas-workflows.md).

No new cloud AI request was sent for this editing release; earlier provider
receipts keep their own runtime identities. Local subject-model checks do not
establish general cutout quality. Start with the [user manual](user-guide/README.md).

The curl command downloads `install.sh` from `main`, so changes to the installer
script take effect immediately. The application checkout is pinned separately:
application-source changes on `main` are not built until the pin advances.
Maintainers advance `omuse_release_revision`
in `install.sh` only after the new public runtime commit passes its automated and
applicable desktop checks. A failed fetch or revision mismatch preserves the
installed application. Developers can explicitly select their own checkout with
`--source`; that path bypasses the tested source channel.

The installation receipt is `~/.local/opt/omuse/current/SOURCE-REVISION`.
It records the application source, even when the installer or documentation has
a newer commit. This is a source selection guarantee, not a claim of reproducible
binary output across different machines.

## Update, rollback and remove

Run the same curl command to install the latest tested revision. A failed build
or self-test leaves the installed application active. Updates keep the previous executable and its
matching runtime assets together, so rollback does not mix library versions:

```sh
~/.local/bin/omuse-manage rollback
```

Close and reopen Omuse to use the restored version. Rollback can be repeated to
switch back. The first installation has no previous version to restore.

Remove the installed application:

```sh
~/.local/bin/omuse-manage uninstall
```

Uninstall preserves projects, settings, recovery data and build caches. It
removes tracked launchers/icons only if their contents still match the install
manifest; locally modified files are reported and kept. An older flat Omuse
installation is copied into a rollback generation during the first upgrade;
its original support files may remain after uninstall. Other applications are
not removed.

## Locations and options

The default prefix is `~/.local`. The launcher is `bin/omuse`; app generations
live under `opt/omuse/releases/`. The `current` and `previous` links select
complete installations. Build outputs, runtime downloads and timestamped logs
are under `${XDG_CACHE_HOME:-~/.cache}/omuse/installer/`. Old generations stay
available until uninstall so running applications can retain their own assets.

For another prefix or a lower-memory build:

```sh
curl -fsSL https://raw.githubusercontent.com/Sugata-Software/Omuse/main/install.sh | bash -s -- --prefix "$HOME/Apps/Omuse" --jobs 1
```

A custom prefix's desktop entries may be outside your desktop's normal search
path; launch its `bin/omuse` directly. Maintenance commands use that same prefix.
The default prefix provides normal per-user desktop integration.

Use `--help` to inspect all options. `--no-deps` skips pacman when prerequisites
are already present; it is also the manual path for other Linux distributions,
which need separate qualification. `--no-runtime-assets` installs only the core
editor without Camera RAW or local subject tools. `--source /path/to/Omuse`
builds an existing checkout. `--yes` accepts pacman's package prompts but does
not bypass sudo authentication. The installer never refreshes package databases
alone or performs a system upgrade.

`CARGO_BUILD_JOBS`, absolute `CARGO_TARGET_DIR`, `OMUSE_INSTALL_PREFIX` and
`OMUSE_RUNTIME_DIR` overrides are available for development. Settings and
recovery remain in the [normal XDG locations](../README.md#projects-and-user-data).

## If installation stops

The installer prints the failed step and its log location. Rerun the same
command after correcting the cause; cached source dependencies are reused.
If pacman reports stale mirrors, update your Arch system through your normal
system-update workflow, then retry. If a compiler is killed for lack of memory,
close memory-intensive applications and retry with `--jobs 1`.

A successful headless self-test does not establish graphics-driver or display
compatibility. For a window that fails to open, run `~/.local/bin/omuse` from a
terminal and include the error, source revision, GPU and session type in a
[bug report](https://github.com/Sugata-Software/Omuse/issues/new/choose). Review
logs for personal information before sharing them.

Developers can use the [Linux build guide](../rust/README.md) and
[offline bundle guide](rust-bundle.md). The remaining release gates are tracked
in [public release readiness](public-release-readiness.md).
