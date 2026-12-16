# Corpus ledger handoff

The branch covers all six assigned paths at rung 2. No row advanced
during the compiler rerun. Main and shape were already complete.
Four rows retain live work or unexecuted inputs. Rung 3 is blocked.

| Highest rung | Complete source | Partial source | Partial test | Total |
|---|---:|---:|---:|---:|
| 2 | 2 files, 121 lines | 3 files, 1,719 lines | 1 file, 146 lines | 6 files, 1,986 lines |

Rungs 1, 3 and 4 have zero rows as their highest rung. No test file is
fully replayed. See coverage.csv for each path.

## What moved into K

The [coverage table](coverage.csv) records the remaining calls for each path.
The [reproductions](README.md#reproductions) isolate the four open rows.

| Rust path | New K work | Still outside this group |
|---|---|---|
| ledger.rs | Assemble four spans, offsets, outcome and strata for each observation. Retain the diagnostic prefix across corpora and roll it back on a failed read. Render malformed seeds, refresh errors and temporary extensions. | The host supplies OS errors, process and file handles, live capture iteration, read_for and backing vectors. |
| reduce.rs | Find the effective formatting parent through contents nodes. Return the stable witness ID, both displays, edge and signed change. | The adapter still drives live solver calls and the browser child. It retains candidate documents and frame lists and publishes the file. |
| representatives.rs | Scan comments, CRLF and bare CR lines, parse u64 after HTML, compact rendered frames and quote rejected readings. | The host retains the loop, converts the Chrome field to the capture iterator, calls parse_frames and read_for and retains the returned data. |
| reduce_tests.rs | Three original offline cases exercise the K-backed reducer. A separate K reproduction verifies the failed ready transition. | The fourth test needs live browser geometry and the engine's seeded shift. |
| shape.rs and main.rs | Previously complete. Full key generation, dispatch and exit status still have independent answer substitution checks. | Process arguments, output, exit and calls to the selected siblings stay with the host. |

## Checks

The full pre-edit run reproduced the evidence at 2576b813ba byte for
byte with the selected compiler. Its pin was
`3214567e49a7c269f30b969994aa3e2fde1541a2`, identical to the one
recorded before the rerun. Reruns used the pinned Rust 1.100.1 and
locked offline Cargo. Each coverage edit had a full group run before
commit. The ledger and representative adapters share the diagnostic formatter.

| Checkpoint | Tests per backend including Wasm | Named faults refused | Public entry substitutions refused |
|---|---:|---:|---:|
| Unchanged baseline | 490 | 49 | 24 |
| Ledger observations and rollback | 494 | 51 | 26 |
| Witness traversal | 497 | 52 | 27 |
| Diagnostic formatting | 501 | 57 | 30 |
| Representative rows | 504 | 60 | 33 |

The default group command checks exact agreement with stock, including
the failure below. All 392 reharvested Rust observations agreed with
the committed bytes. The last run passed native O3, ASan/UBSan, Pilot
and Wasm. Native Lean approved 2,808 sites and retained 1,300
runtime checks. Wasm replay approved 3,971 and retained 1,363.
The connected library reported 4,990 approved and 2,266 residual
on each target. Corpus tests visited 56 K symbols.

The final three module samples refused 116 of 120 seeded faults with
zero timeouts. The ledger module refused 37, the reducer 40 and the
representative module 39. The four equivalent changes are explained in
[mutation-survivors.tsv](mutation-survivors.tsv). Each sample has its
own input hashes. The 39 refusals and three equivalent changes from the
unchanged files remain separate historical results.

The generated comparison covered 19,000 trees, observations, witness
contexts and compact frame lists, 405 candidate sets, 14 declaration
tables, 18 stored representatives and 65,536 run and verdict probes.
A million iterations each covered command selection, differences, row
fields, floors, edits, UTF-8, HTML, cluster grammar, line scanning,
seed conversion and temporary extensions. Debug formatting also covered
all 1,112,064 Unicode scalars. No production function in this group
takes a floating-point parameter.

Eleven offline Rust bodies passed. Five read-only CLI comparisons
matched exit codes and diagnostic bytes. Substituting parser, dispatch,
exit or cluster-key results changed the compiled command or failed the
original Rust assertion. 24 vendored base files matched the newest
published snapshot by content.

The scratch parent check joined 16 groups in 170 sources with 28
imported records. Both builds reported 9,937 approved and 3,538
residual sites. The shared suite passed 47 tests on each of the four backends.

The initial strata timing baseline includes tree packing. Five pairs
gave medians of 31.56 ms in Rust and 166.99 ms through K. Both arms
peaked at 106,752 KiB RSS. See [bench.json](bench.json) for the raw
observations. These timings predate the latest changes.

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

A previous repository gate timed out under load.

```
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
```

Running the prescribed components separately passed caps, all 22 caps
tests, issue format and ref-check with 337 LLP documents, 2,371
references and zero errors or unchecked references. The final `npm run check` passed
in 19.02 seconds with all 22 caps cases, issue format and 2,371
references across 337 LLP documents.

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
The original 24 controls then rejected substitution of the Rust
answer. The current gate checks 33 entries.

An initial representative mutation changed the offset shift and
stalled on a comment. I stopped that individual native process and
put a plain line first. The rerun caught this fault directly and
finished without timeouts. The first short-escape test also inspected
a buffer after subsequent calls had overwritten it. The unchanged
copy failed and no mutations were seeded. The corrected test inspects
the completed write immediately. The current sweep results come from
the corrected runs only.
