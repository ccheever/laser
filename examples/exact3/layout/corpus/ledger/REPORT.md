# Corpus ledger handoff

The branch covers the six assigned paths at rung 2. No row advanced
after the shared-type update. Main and shape were already complete.
Four rows retain live work or unexecuted inputs. Rung 3 is blocked.

| Highest rung | Complete source | Partial source | Partial test | Total |
|---|---:|---:|---:|---:|
| 2 | 2 files, 121 lines | 3 files, 1,719 lines | 1 file, 146 lines | 6 files, 1,986 lines |

Rungs 1, 3 and 4 have zero rows as their highest rung. No test file is
fully replayed. See coverage.csv for each path.

## Shared types

* ledger.rs now uses shared readings, captures, node visitors, digest
  projection and consistency, distinct keys, outcomes and counts. K
  sequences verification, floor checks and atomic refresh. The adapter
  still iterates the live captures, retains storage and calls the solver.
* reduce.rs now uses shared nodes, edit visitors, witnesses, reduced
  candidates, clusters and session requests. Rust retains the live
  child, measured trees and frame lists, performs the outer solve loop
  and publishes the cluster file.
* reduce_tests.rs exercises K through three offline tests. The fourth
  requires a real browser, pinned font and shifted live geometry.
* representatives.rs now uses the shared declaration map and HTML
  reader. It calls the K reading classifier for frames and fragments.
  Rust still drives the per-row calls to capture and engine, converts
  seed text and formats rejected readings.
* main.rs uses the shared file controller. shape.rs consumes the styles
  declaration printer. The two rows have independent checks for
  dependence on the returned answers.

## Differential and integration evidence

The driver compares 392 committed Rust observations. All 490 tests
passed on native O3, ASan/UBSan and Pilot, and 490 passed in Wasm.
Lean reported 2,627 approved and 1,241 residual sites for the native
library and 3,472 approved and 1,304 residual sites for the Wasm replay.
All 49 named faults failed tests. The separate seed-1 kmutate sample
refused 39 of 42 mutations with three equivalent survivors documented
in mutation-survivors.tsv. All 24 individual forwarder substitutions
were caught. Eleven original offline test bodies passed. Five read-only
CLI comparisons matched the stock exit codes and diagnostic bytes.
Replacing each of the parser, dispatch and exit results changed the
compiled command's observable result. Replacing the returned cluster
key with an empty prefix failed the original Rust assertion for
`block[](block[width:1%])/1:width-1` as expected.

The native checks compared 19,000 trees, 405 candidate sets, 14
declaration tables, 18 stored cluster rows, 65,536 run and verdict
probes and eight million generated inputs across eight families.
The parent joined check ran from a scratch copy. All 16 groups joined
in 167 sources with 28 imported records. Both builds reported 9,756
approved and 3,479 residual sites. The shared suite passed 47 tests
on each of the three backends and 47 in Wasm.

The connected library reported 4,809 approved and 2,207 residual sites
on each target. The corpus trace visited 51 K symbols, including the
digest projection. The final group check exited successfully because
it verifies exact agreement with stock, including the failure below.

The paired strata benchmark included tree packing. Five pairs gave
medians of 31.56 ms in Rust and 166.99 ms through K. Both arms peaked
at 106,752 KiB RSS. See bench.json for the raw observations.

## Blockers

The corpus binary has zero Cargo dependents. The supplementary parity
package only visits the box page adapter. No rung 3 credit is claimed.
The engine still needs live job, registry, shaping and fragment owners
from the Exact3 providers in ../NEEDS.md. The shared capture constructor
requires a 64-byte held-out digest where the producer emits 32. The
browser transport does not separate spawn, ready, write, read and wait
errors. The parent integrated_code also needs the canonical shared
sources listed in NOTES.md. The group and aggregate builds include them.
R9 does not cover every outer loop, R11 sampling leaves live browser
inputs untested and R12 remains open for large transfers and infallible
Rust staging allocations. See research.md for the precise limits.

Stock and adapted Cargo each returned 101 on the corpus. Each passed
304 tests, including all 16 nonignored group tests, failed one and
ignored 130. Both parity runs passed 161, failed zero and ignored 39.
The failure was controls::paragraph_edges::paragraph_edges_match_the_browser.
The fixtures were left unchanged.

```
controls-paragraph-line-edges-differing.tsv is not the list the controls give; refresh it with EXACT_CONTROLS_REFRESH=1 and read the change
not kept: 8 rows
nested 2 space continues false Rtl BreakSpaces 30px	1 pieces 3 2
nested 2 space continues false Rtl BreakSpaces 40px	1 pieces 3 2
nested 2 space continues false Rtl BreakSpaces 50px	1 pieces 3 2
nested 2 space continues false Rtl BreakSpaces 80px	1 pieces 3 2
nested 3 space continues false Rtl BreakSpaces 30px	1 pieces 3 2
nested 3 space continues false Rtl BreakSpaces 40px	1 pieces 3 2
nested 3 space continues false Rtl BreakSpaces 50px	1 pieces 3 2
nested 3 space continues false Rtl BreakSpaces 80px	1 pieces 3 2
kept and gone: 0 rows
```

The explicit ignored browser run failed before it could exercise the
live reduction. The browser test requires the pinned browser and Ahem.

```
error: Set EXACT_WPT_DIR to the pinned web-platform-tests checkout
called `Result::unwrap()` on an `Err` value: "browser exited before replying; see its diagnostic"
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 432 filtered out
```

The first repository gate timed out under load.

```
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
```

Running the prescribed components separately passed caps, all 22 caps
tests, issue format and ref-check with 337 LLP documents, 2,371
references and zero errors or unchecked references. A subsequent full
`npm run check` passed in 51.51 seconds.

## Corrected check failures

The first projection test used a read-only prefix as a writable output.
The compiler emitted `[LSR0105] argument projected of lc_ledger_hook:
expected MutSlice[i32], found Slice[i32]`. A separate short array covers
the same boundary. A check started against the previous library saw
`error[E0425]: cannot find function lc_ledger_hook in module k` after
the adapter changed. Its results are excluded from the final evidence.
A preliminary refusal injection left a stale comparison offset and
panicked with `start byte index 3 is out of bounds for string of length 0`.
Clearing the payload along with the changed tag fixed the injection.
All 24 controls then rejected substitution of the original answer.
