# Apple tool prebuilt

The port is experimental. All eight paths are accounted for. No entire
production file qualifies for replacement. Shipping Rust stays in place.

| Highest rung | Files | Rust lines | Scope |
| --- | ---: | ---: | --- |
| 0 | 3 | 1,514 | Original tests whose complete behavior has yet to reach K |
| 1 | 4 | 1,630 | Three partial production files and one linked specimen test |
| 2 | 1 | 39 | All warm-stage cases, including the four original refusals |
| 3 and 4 | 0 | 0 | No integrated or independent acceptance |
| Total | 8 | 3,183 | See coverage.csv for the eight paths |

## Checks

The recorded checks ran in stages. The full default script assembles
the same checks from scratch. A clean uninterrupted run of the full
script has not been verified. It preserves the failing reference and
linked suite outputs in evidence.json and exits nonzero on failure.

* Native archive Lean approved 800 of 1,105 sites. The 513-source join
  approved 17,102 of 26,743 on both native and Wasm. All 340 probes
  passed on native O3, forced checks with ASan and UBSan, Pilot and
  Wasm. The joined plan and registry probes passed 404 comparisons
  each on native and Wasm. These are repeated executions of the same
  cases. Twenty-four native pack traces matched the original Rust
  paths, remaining filesystem contents and service calls.
* The seed 17 sample refused 33 of 36 faults across 12 production
  files and the stage fixture. The three equivalent changes are
  explained in mutation-survivors.tsv. Two earlier hook survivors in
  oracle/hooks-before.tsv were caught by new observations and retested.
  This sample does not establish full mutation coverage.
* Original Rust prebuilt tests passed 31 with 4 ignored, including
  ten device-input tests outside this group. The final linked focused
  run passed 21 with 4 ignored. The separate SDK run passed all 3
  key, selector and module-cache cases. The dependent exact-macos
  library passed 13 with 1 ignored. The resident integration targets
  passed 3 with 4 ignored in their ordinary run. Counts overlap.
* All four ignored prebuilt cases passed separately. Three are the SDK
  checks above. The fourth rebuilt after a scratch Swift change,
  restored the original host and caught executable corruption. The
  separate bundle-sharing test passed after stamping the app plans.
* The separate resident_development_bytes case passed after the
  simulator catalogue staged all 50 archives. Its resident preparation
  calls K through the linked overlay. Rust owns the release and
  development product builders. The two live launches remain ignored.
* The linked tool library passed 423, failed 1, ignored 43 and
  filtered 1. The filtered case signals PID 1. The Swift ceiling
  failure reproduced with the original Rust bodies. The failing
  output is “Swift has 23066 lines, ceiling 23000; reduce its source”.
  The full tool, dependent and resident results precede the final
  ledger change. The pack comparisons, focused and SDK runs use
  the final overlay.
* Four repository runs passed the seven budget categories,
  22 regression tests and issue validation, then printed
  “LLP references and metadata: spawnSync python3 ETIMEDOUT” and
  “Gate exceeded its 60-second budget.” Running python3 -B ref-check
  separately passed 337 documents and 2,475 references with no errors
  or unchecked references.

## Earlier failures and corrections

The first benchmark encountered private Rust visibility (E0603).
The harness now includes the unchanged private function at the call
site. The first contract harvest hit “&exact_plan::Rows<BindingsRow>
is not an iterator” (E0277). Using its iter method fixed it. The first
linked digest returned “expected &[u8], found &KeyBytes” (E0308).
The adapter now exposes the binary digest in addition to the hex text.
The first pack harness reported “can't find crate for exact_apple_stamp”
(E0463). The harness now supplies dependency search paths from the
pinned Cargo build. The initial mutation setup reported “the command
does not pass on the unchanged copy” and seeded nothing. It now uses
the parent providers in the original checkout and writes to scratch.
The narrow K join and arena syntax errors are in BLOCKERS.md.

## Handoff

Use order and the lead graph. See NOTES.md for the symbols dependency
and BLOCKERS.md for missing providers and the two live simulator
cases. The next integration step is to supply the resident compile
and verification handles, then replace the remaining discovery,
preparation, product and publication paths. The commit-40 benchmark
has paired samples and memory costs in bench.json and research.md.
Control noise and missing integrated measurements leave parity open.
The lane forbids reviewers. All three design seats remain open.
