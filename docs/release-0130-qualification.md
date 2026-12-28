# Omuse 0.13.0 Studio RC1

**28 December 2026 · Engineering checks passed.** RC1 is ready for interactive
desktop and installer testing. The public release, installer pin and downloads
remain at **0.12.0**.

[Runtime source](https://github.com/Sugata-Software/Omuse/commit/ac24e439a78039f896cf7d46045dc6a83018ed41) ·
[Linux and Windows validation](https://github.com/Sugata-Software/Omuse/actions/runs/52236840587) ·
[Candidate archives and manifest](https://github.com/Sugata-Software/Omuse/actions/runs/52236840665)

## Tested revision

- Commit `ac24e439a78039f896cf7d46045dc6a83018ed41`, tree
  `9495684199c1bc45384f6c6c2d6258462593296f`, package version 0.13.0.
  This qualification record follows the tested commit. Keep any eventual
  release tag tied to the exact verified runtime.
- The local optimized Linux suite used Rust 1.100.1, locked dependencies
  and isolated profiles. All 753 recorded source and script hashes matched
  after testing. The local UI-test executable SHA-256 was
  `dd3ded63ee4ea27047c2a06c03eceaa3e6c34c85db7bbd7491849edd39b6a2ed`.
- The local suite and the Linux CI suite each reported **1,933 passed**.
  Windows CI reported **1,890 passed**. All three runs had zero failures and
  eight ignored tests. CI used Rust 1.98.0 and ran 20 additional dependency
  helper cases per platform. Counts exclude those helpers.
- The editing journey covered painting, undo, redo, save, reopen, gradients,
  adjustments and PNG, JPEG, WebP and TIFF export. Create produced six pages,
  PNG, PDF, MP4 and GIF output. All 80 editable template variants and four
  retained layout fixtures passed. CI also exercised interrupted collection
  saves. These tests establish specific workflows, not universal format fidelity.

## Additional fixture checks

The default suite can report success for optional cases without fixture inputs.
Explicit Linux reruns used the same optimized test executables. Counts below
are separate from the totals above.

- Canon 450D CR2 and Nikon D90 NEF each passed exposure control, retained
  16-bit import and redevelopment after deletion of a disposable source copy.
- A layered 8-bit Omuse PSD export reopened successfully. A synthetic 32-bit
  RGB PSD was refused. These are bounded exchange tests.
- Three normally ignored tests passed when run explicitly. Poppler independently
  rendered the clipped and dithered PDF case. The two guided mask tests used a
  verified local EfficientSAM-Ti pack to check point and box prediction,
  reuse, cancellation and worker recovery. The other five ignored cases are
  manual benchmarks. Model weights are separate from the candidate archives.

## Project compatibility

The optimized reader and the installed 0.12.0 reader alternated on isolated
copies in four passes. The 37 earlier fixtures included synthetic legacy
headers, prior qualification projects and a retained RAW master. The three
new cases covered SVG accessibility metadata, a nested edge-connected trace
and a Create collection with a format 20 page.

| Pass | Reader | Successful exports | Explicit refusals |
| --- | --- | ---: | ---: |
| Baseline | 0.12.0 | 37 | 3 |
| Upgrade | RC1 | 40 | 0 |
| Rollback | 0.12.0 | 37 | 3 |
| Second upgrade | RC1 | 40 | 0 |

All 154 exports matched the expected dimensions and decoded RGBA pixels
across passes. Each of the six format 20 refusals left no export. RC1 also
rejected all three copies with their manifest versions lowered to 19.
Input contents, modes, ownership and isolated profile sentinels stayed intact.
This checks project readers. It does not establish application upgrade safety
or compatibility with every historical writer. Keep copies of projects using
[format 20](project-format.md) when moving between versions.

## Desktop and performance observations

The corrected local build passed all 24 scripted native checks twice at
1440 × 900 and once at 1024 × 768. The downloaded Linux executable also
passed all 24 at 1440 × 900. The harness waited for window readiness and
splash dismissal. The editable 16-bit preview completed within its 10-second
deadline in each run, resolving the earlier debug timeout for these builds.

At 1440 × 900 the two RC1 runs reached editor readiness 2.37–3.26 seconds
after the startup view began. Splash dismissal took 3.08–3.69 seconds.
Sampled peak application memory across the editing journey was 286–288 MiB.
The two 0.12.0 control runs reached readiness in 1.43–3.13 seconds and used
272–273 MiB. The short alternating series used headless Wayland and software
rendering. It is too small for a general startup speed claim.

**Gallery latency deserves attention during RC2.** Three serial CPU passes
through 20 templates took 16.07–17.38 seconds per pass. Rendering the first
two cards took 0.87–2.83 seconds. The probe included document creation,
compositing and thumbnail reduction. It excluded UI scheduling, GPU display
and time spent interacting with the editor. Thumbnails appear progressively.
Check perceived responsiveness when opening the gallery and changing filters
before deciding whether to change the renderer.

## Candidate packages

Both archive builds and their platform smoke checks passed on attempt 1.
Local verification reconstructed the generated manifest byte for byte from
the two archives and receipts. Manifest SHA-256
`3340de6d1b48323e8d0d22f24be1572dc06579adaf6ff3b4e891c08f0bfd590c`.

| Archive | Bytes | SHA-256 |
| --- | ---: | --- |
| Linux x86_64 | 38,992,552 | `8bd11915771302331f327def3808e8ab0714d42283599d467eaa2c8d621c7afc` |
| Windows x64 ZIP | 27,276,564 | `3f02e71ce87ae18143cad464d105682fc1d0e68591c94604035e2f6ccd871de2` |

The Linux and Windows inventories contained 621 and 423 dependencies
respectively, with zero notice findings. Each had one url 2.5.9 and one
form_urlencoded 1.2.3. The Linux archive passed an additional isolated host
installation, editing, runtime loading, same-candidate replacement, rollback
and profile preservation check. Windows Server 2025 tested portable folders.
Both packages remain unsigned. Neither test performed a 0.12.0 installer upgrade.

## Initial failures and corrections

[Initial source](https://github.com/Sugata-Software/Omuse/commit/9cc95d1d390c9f598e18faa3b56df83605065c95) ·
[Initial validation](https://github.com/Sugata-Software/Omuse/actions/runs/52228575322) ·
[Initial package builds](https://github.com/Sugata-Software/Omuse/actions/runs/52228575279)

The first Linux run passed 1,930 tests, failed three and ignored eight.
Both CI platforms reported the same failures. Manifest assembly correctly
stopped. The 121 offline release tooling tests passed on this initial revision.
The corrected revision restored 44 px Ask Omuse tiles, tightened short-window
Hue Range spacing and sized the scrolling layer list to include effect rows
and drop targets. All 17 focused tests passed with their original assertions
before the full rerun.

## Remaining release work

Exercise actual 0.12.0 upgrades and rollback, Windows Setup, interactive
Windows 10/11 editing, keyboard navigation and mixed-DPI scaling. Verify
provider capabilities separately before making live AI claims. Follow the
[release policy](releases/README.md) for notes, exact version pins, publication
and anonymous download verification. A code change requires fresh validation.
