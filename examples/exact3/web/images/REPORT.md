# Images handoff

The five assigned paths total 2,934 Rust lines. K owns image decoding,
layout policy, media generation, source traversal, asset hashing and
cache ordering. The parent supplies plan facts, payload buffers and
path handles. Rust executes the filesystem requests that K issues.
Both original test files stay in Rust.

| Rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 4 | 0 | 0 | Reserved for the coordinator |
| 3 | 0 | 0 | Full suites have outstanding failures |
| 2 | 3 | 2,174 | assets, img_dims and media complete |
| 1 | 2 | 760 | image_hint_tests and root-assets replayed |
| 0 | 0 | 0 | No untouched paths |

## Verification

The [audit response](AUDIT-RESPONSE.md) covers F1 through F5.
[Evidence](evidence.json) records compiler 335a4d45 and Rust 1.100.1.
The initial ./check.sh exposed a duplicate archive link and gaps in
the mutation tests. I corrected them, reran ./check.sh full and docs,
and repeated ./check.sh vectors from a clean archive of 7f48781c77
with fresh build and compiler caches. The two vector runs agreed on
every field apart from elapsed time. The final ./check.sh evidence
rechecked the surviving mutations and wrote both failing suites.
The overall result remains exit 1.

- Three stock harvest tests passed. Optimized native, ASan/UBSan and
  Pilot passed 102 image tests and 14 helper tests on 2,626 vector
  rows. Wasm matched all 1,089 headers. Both release builds and the
  replay passed with RUST_TREE unset and the system linker on Linux.
- Rust and K agreed on six million generated inputs including 23
  header panics. The collection cases also checked 3,431,020 positive
  cache lookups and one million misses.
- Seven wide headers matched around 4 GiB. K matched the pinned sha2
  digest on 4 GiB plus 57 bytes. The ABI still requires bounded slices.
- Two malformed SVGs with a greater-than sign at an attribute name
  make Rust loop. K terminates. These cases are separate progress tests.
- All 47 named faults failed after a passing control. Across 11
  implementation files, 427 of 440 sampled mutations were refused,
  including four rechecked against additional tests. [Individual
  reasons](mutation-survivors.tsv) cover the 13 equivalent samples.
- Native and Wasm each had 1,293 Lean approvals and 709 residual checks
  for images and 733 approvals and 240 residual checks for the helper
  library. Residual runtime checks remain enabled.
- All 11 focused tests and five root cases passed. Ten unit cases
  including all four hint tests and all five root cases called K.
  With four additional probes the bypass guard caught all 40 skipped
  bindings. In 18 cases only the missing trace exposed the bypass.
  Bypassing the hint validator failed the invalid-input test itself.
- Five alternating optimized pairs measured 91.7 ms median Rust and
  374.4 ms K per 2,178,000 headers. Median peak child RSS was 10,752 KiB
  for each. The benchmark covers header decoding only.

## Integration blockers

| Linked package | Passed | Failed | Ignored |
|---|---:|---:|---:|
| [exact-static-web](oracle/failures/exact-static-web.txt) | 1,034 | 50 | 250 |
| [exact-session-verify](oracle/failures/exact-session-verify.txt) | 114 | 6 | 16 |

All failures matched the stock controls by name and panic location.
Web results cover the library, 86 integration targets and rustdoc.
Failures include the missing pinned esbuild, refused sockets, changed
byte ceilings, digests and fixture anchors, missing route records and
retired syntax. The dependent failures involve Notes fixtures, counts,
an unlisted static and retired syntax. Its passing web witness called K
six times. Neither suite needed a storage or rustdoc retry. The linked
workspaces are disposable. No original tests or sibling files changed.

The seven-group build exported all 38 image functions on both targets
and passed 189 embed calls. The 42-group assembly has 34 conflicts in
sibling declarations. The reduced list reimports styles through css
and has nine conflicts. The controls excluding images gave the same
diagnostics. See [join details](NOTES.md) and the lane's BLOCKERS.md.
Darwin linkage was unavailable for verification. Windows identity has
synthetic coverage only.
