# url dependency advisory — 23 November 2026

## Development follow-up · 27 December 2026

The local 0.13.0-dev branch updates only the two external packages `url`
(2.5.9) and `form_urlencoded` (1.2.3). The lockfile has one entry for each
and both cached crate archives match the recorded SHA-256 checksums. The
locked offline Linux tree resolves url 2.5.9 and the development build passes.
Installed and public builds are unchanged. Platform and packaged regression
checks remain open.

## Original November finding

Status: **confirmed dependency-version match; runtime exposure unverified; no
upgrade performed**. This is a read-only upstream-watch finding, not a deployed
fix or an exploit test.

[RUSTSEC-2026-0592](https://rustsec.org/advisories/RUSTSEC-2026-0592.html), alias
GHSA-hrj5-67jp-wqp9, identifies unbounded nested-URL recursion in `Url::origin()`
and `url::quirks::origin()` through url 2.5.8. The advisory specifies 2.5.9 or
later as patched. Its stated failure is process termination from stack exhaustion;
ordinary panic recovery is not a mitigation. No exploit was run here.

## Checkout evidence

- Checkout HEAD: `2da646e044f46366109d0f8664e3402764325a56`.
- `rust/Cargo.lock` is modified, SHA-256
  `84737248753c1802cc1f2ebc06c15d7f9fd48c0acbdc11aad7688b34edd47c09`.
  The committed HEAD lockfile has SHA-256
  `a4891c5d500c94c341dd6725c3aa4c8de7a3e7d20f22beeb4a05e4eaac76f785`.
  Both resolve one crates.io `url` copy, **2.5.8**. `rust/Cargo.toml` is also
  modified; existing work was preserved.
- Immediate parents in the lock graph are `gpui-pre 0.3.6`,
  `gpui-pre-linux 0.3.6`, `gpui-pre-http-client 0.3.6` and
  `gpui-pre-reqwest 0.12.15`. The first two are local path patches; the latter
  two are registry crates. Inspected normal/target manifests allow 2.x patch
  updates (`2.2`/`2.4` constraints); no exact 2.5.8 pin or inspected parent
  constraint requiring a major upgrade was found.
- No direct affected-function call was identified in Omuse or those four
  immediate parent source trees. This bounded static search does **not** prove
  unreachability: feature/target paths, further dependencies and the installed
  artifact's resolved version remain unverified. The lock includes target,
  optional and build resolutions; package presence is not an enabled-path proof.
- Full parent manifests/digests, origin-call search and first-party advisory
  bytes/hash are in the private evidence directory
  `Omuse-release-evidence/upstream-watch-2026-11-23`, principally
  `url-advisory-local-inventory.json` and `rustsec-url-advisory.json`.

## Recommended next change and qualification

Plan a narrow lockfile refresh to patched url, avoiding unrelated dependency
movement. A parent upgrade appears unnecessary from inspected constraints;
confirm the actual resolver result and all relevant platform/feature copies.
No package manager, project script, build, exploit, provider or installation
was invoked for this assessment.

Before the next candidate release, verify the resulting version/checksum graph,
run required Linux/Windows checks and relevant URL/HTTP/file-dialog regressions,
and use an isolated patched-dependency regression for the advisory. Record
exact tested source/package identities. A checkout update must not be described
as fixing installed/public artifacts until they are rebuilt and qualified.
No publication-age rule was found in the scoped repository guidance/workflow/
manifest search; replacement publication timestamp was not independently checked.
No merge or release is authorized by the recurring research run.

RAWmakase's [lockfile fix](https://github.com/pch/rawmakase/commit/49a661c610a9711321881b0e785626e767764d7a)
is **later than published 0.7.2**; that tag still resolves url 2.5.8. Its patch
also moves form_urlencoded. This is a reference, not permission to copy the
whole lockfile or imply Omuse uses its fastframe parent chain.
