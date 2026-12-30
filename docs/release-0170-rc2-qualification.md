# Omuse 0.17.0 qualification

[Omuse 0.17.0 — One design, many artboards](https://github.com/Sugata-Software/Omuse/releases/tag/v0.17.0)
was published on 30 December 2026 as a Linux x86_64 pre-release.
Windows x64 is experimental and unsigned.

## Publication

The [source publisher](https://github.com/Sugata-Software/Omuse/actions/runs/52690898209)
tagged the tested RC2 runtime. The [archive publisher](https://github.com/Sugata-Software/Omuse/actions/runs/52690995181)
and [Setup publisher](https://github.com/Sugata-Software/Omuse/actions/runs/52691178548)
attached seven files. All seven public files matched the reviewed copies byte for byte.
The [Sugata Tape Edition](https://sugata.com.au/#omuse) links to the three
verified packages and the [vector guide](vector-studio-0170.md).

## Candidate and repeatable checks

- [Runtime cfdeb90](https://github.com/Sugata-Software/Omuse/commit/cfdeb90cd01f2d4e9a7c8d81bf9e03b15145cb51) includes the batch name fix.
  The first RC2 build protected an existing file but could leave earlier
  exports in place. It was superseded before publication. The earlier
  [RC1 findings](vector-preflight-0170.md) describe the original failures.
- [Validation](https://github.com/Sugata-Software/Omuse/actions/runs/52683436094) passed 2,011
  Linux and 1,967 Windows application tests. The main runs skipped
  12 and 12 respectively. Counts exclude dependency contracts.
  The local optimized Linux run also passed 2,011 application tests.
  Two optional tests initially lacked the local image and audio fixtures.
  With those files restored, all 12 optional tests passed. A focused rerun
  covered 23 tests with the candidate runtime libraries. These extra checks
  overlap the main suite. No live provider was exercised.
- [Download builds](https://github.com/Sugata-Software/Omuse/actions/runs/52683435965) produced Linux and
  Windows packages with zero notice findings. Independent assembly from the
  packages and receipts reproduced the download manifest byte for byte.
- [Windows installer](https://github.com/Sugata-Software/Omuse/actions/runs/52689185386) used
  [packaging fae6548](https://github.com/Sugata-Software/Omuse/commit/fae6548c511c99c4924ae079761138690582049d) and the verified ZIP.
  The hosted Windows desktop passed 24 editor checks
  and 14 Setup lifecycle checks including upgrade from 0.16.0. The native
  picker showed and opened PNG and Illustrator files. With a separately
  installed copy of Poppler, command-line export of the Go file produced a
  509 × 450 PNG with visible artwork and preserved the input hash.
  The initial Windows driver expected a filename for a multi-page import.
  The rerun checked the active page title against the same editor binary.

## Illustrator compatibility

- Five real PDF-compatible AI samples came from CNCF (two CNI marks), Go,
  Kubernetes mentoring and Rust team artwork. The Linux package opened all
  five. The optimized [acceptance example](../rust/examples/illustrator_proof.rs)
  saved and reopened all 22 boards. Page identities, composite pixels,
  physical sizes and vector object counts matched. Twenty boards contained
  editable paths. Two complex boards opened as clearly labelled pixels.
- Against separate pdftoppm renders on white, median per-board mean absolute
  RGB difference was 0.15% and the maximum was 0.68% rounded up. Both
  renderers use Poppler. PDF export preserved page sizes within 0.1 point.
  These checks measure this sample set and do not prove native Illustrator
  rendering or colour equivalence.
- On a 1920 × 1080 isolated Linux desktop, the second Go artboard was edited
  and saved as a new project. The five paths of the selected group moved down
  by ten pixels. The six other scenes and all five source files were unchanged.
  Negative checks covered a private-only notice, legacy PostScript, invalid
  data and missing tools.
- Install Poppler separately. Illustrator opening needs pdfinfo, pdftocairo
  and pdftotext on PATH. Only the saved PDF content is available. No native
  AI output or recovery of Illustrator layers, linked assets, type or effects.
  Keep original sources. Use .omuse for editable work and PDF or SVG for
  exchange. Ordinary PDF opening rejects unsupported pages.

## Packaged Linux desktop

- The verified executable completed 24 checks at each of three display
  settings (1440 × 900, 1920 × 1080 and 1920 × 1200 at 150%).
  In a separate install prefix, 40 projects exported at each of
  four stages covering 0.16.0, upgrade, rollback and re-upgrade.
- In the six-board exercise, double-clicking inside a letter accepted
  immediate typing. Escape cancelled it. Paste, apply, undo and redo worked.
  A duplicate moved to third position. A shared fill changed across boards.
  Save and reopen preserved wording, order and colours.
- The 90 × 55 mm external SVG exported at 90 × 55 mm in PDF. The native
  card and 210 × 297 mm flyer matched in the ordered six-page PDF and
  in separate SVGs measured using librsvg at 96 DPI. The PDF contained
  no bitmap objects. Six SVGs reopened and 18 PNGs matched their exact
  pixel targets at 1×, 2× and 3×. The native save dialog needed a
  second confirmation for the shared prefix in our automated run. After
  confirming, the batch completed. The largest mean absolute RGB difference
  from the native render was below 0.6% for the six reopened SVGs and six
  1× PNGs on white.
- Pathfinder subtraction, undo, redo and SVG reopen retained a transparent
  cutout. A conflicting last output name stopped a desktop batch before
  earlier outputs appeared. Automated tests cover late conflicts for both
  SVG and PNG. A concurrent file creation or I/O error during publication
  can still interrupt a batch after some files have been written.
- A separate five-page PDF edit changed one path among 225 objects. The
  input remained unchanged. Unsupported and excessive PDF samples were
  refused. No physical Windows workstation, customer Illustrator library,
  calibrated print, CMYK separations or PDF/X was tested. The six-board
  interactive sequence ran on Linux. Windows coverage was automated.

## Published file SHA-256 values

```text
12d879c59a45d9842805b99eed9f00c321c6877ad69717c8e741a28e04e2e899  omuse-0.17.0-SHA256SUMS
7f0f90e33374000081b8d187124c04fc97f858767afd08b3bd00cc04f04399b4  omuse-0.17.0-downloads.json
050111fd0038a0eaeb17b26d0ab6cdc284fc5e6b01075a9cd3d522ad04dc5378  omuse-0.17.0-linux-x86_64.tar.gz
2009a141f784f00f3d5705bb8765811944af66e16f7772f66172def3dc56b495  omuse-0.17.0-windows-installer.json
0caa864e24255d96212fb5e723d0e4a850a54708b120f80e71b567456e2a33b1  omuse-0.17.0-windows-x86_64-setup.exe
ad2878d7142b4bec5c55a3b805b0ceeb7df6602d2db0fe4f714119ff09cf1cfa  omuse-0.17.0-windows-x86_64-setup.exe.sha256
82e49a1642e913671480229b650fe14a9df350dc5bd067e11f7d3371b487e854  omuse-0.17.0-windows-x86_64.zip
```
