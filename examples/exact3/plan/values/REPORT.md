# Plan values handoff after independent audit

All four assigned files are complete at native rung 3. The independent
audit confirmed those rows. Count them only in plan/values/coverage.csv.
See AUDIT-RESPONSE.md for G1 through G6 and BLOCKERS.md for the lead
handoff and compiler diagnostics. Keep shipping Rust.

| Highest evidence rung | Files | Rust lines |
| --- | ---: | ---: |
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 4 | 1684 |
| 4 | 0 | 0 |

The Rust wc -l counts are 85 for mismatch, 223 for page, 344 for shared
and 1032 for value. No separate Rust test files were assigned.

## Reproduction

The checked sources came from a clean archive of 50e066b87 on
lane/plan-values after merging d45a2a5d3. The machine ran macOS arm64
with compiler 378c10b8 and rustc 1.100.1. Both runs used fresh targets
and caches. The audit's earlier Linux run predates these changes.

* ./check.sh build passed with the Rust tree unset. The full check
  regenerated 5062 Rust vectors in 12 sets and matched the fixtures.
  Each of native optimized, native ASan/UBSan and Pilot passed 75 tests.
  Node matched all 290 Wasm page cases. All 53 targeted faults failed
  their intended tests.
* Lean approved 158/213 sites on each page target, 482/647 for wire
  and 1038/1408 for each standalone and imported full build. The 55,
  165 and 370 residual checks respectively stay enabled. The owner
  library also built. The native replay reached all 162 group functions.
* Offline locked release Cargo passed 164 unchanged exact-plan tests,
  three unchanged exact-plan-observe tests and three bridge tests.
  The dependent recorded a successful K projection. Two existing link
  tests require unstripped binaries and one allocation test requires a
  change to the contiguous collection body. Those three remain ignored.
* The first mutation run was stopped after one free-list mutant stalled.
  The corrected check reran all 21 files, rejected 695 of 709 edits and
  matched the remaining 14 to documented equivalent changes. There were
  no timeouts. The separate visit check applies only to mutation replay.
* npm run check passed the 22 repository tests, budgets, issue format
  and LLP references. See evidence.json for build commands, digests,
  call counts and mutation totals.

## Ownership and blockers

The generated K session owns slots, allocation, references, identity
and release. Rust callers borrow immutable host views bounded by K.
The public Rust enum, Rc option representation, mirrors and synchronous
thread transport remain in the test ABI. The plan types, fields, names
and list maxima come from the Rust Plan. K applies the limits and
chooses the mismatch.

* The lead must remove four duplicate rows from plan/coverage.csv
  and its generator. Only the group CSV is authoritative under R6.
* Freestanding wasm32 lacks the arena runtime. Shared values, codec
  and mismatch require native builds. See repro/arena_wasm.lsrk.
* The compiler cannot lend persistent arena slices or generate the
  owner on an imported record graph. Immutable mirrors and a standalone
  owner join preserve the native contract. Neither blocks a native row.

The earlier 15-pair measurements found median K / shipping Rust time
ratios of 1.61 for page background, 2.96 for round trip, 2.40 for
mismatch and 5.59 for direct shared strings. The threaded adapter took
113.03 ms per 256 operations at the median. The wire fixture used 4672
logical storage bytes for K and 3152 for Rust before buffers and rounding.
Peak memory and equivalent Rust arena timings remain unmeasured.
The audit fixes do not establish parity. See research.md and the
paired CSVs under oracle/ for uncertainty, exclusions and previous runs.

The ownerbench rerun using Cargo's recorded artifacts took a median
0.481 ms for 8192 direct operations (3.98 times shipping Rust) and
15.269 ms for 256 projected operations. The adapter is highly sensitive
to scheduling. See the two owner CSVs ending in _response.csv.
