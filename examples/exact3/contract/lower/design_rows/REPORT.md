# Retained design rows

The [audit response](AUDIT-RESPONSE.md) covers F1 through F4.
At 4806319a41 the complete files are control_roles.rs and
theme/inherit.rs. No file moved up a rung or changed status.
The shared Design and Folding work advances theme/rows.rs, which
remains partial until the outstanding providers below are available.

| Highest rung | Rust files | Physical lines |
|---|---:|---:|
| 0, 1, 2 and 4 | 0 | 0 |
| 3 complete | 2 | 1,126 |
| 3 partial | 1 | 1,211 |
| Total | 3 | 2,337 |

## Shared interfaces

* cl_rows_preview builds a Forma source book for the design name
  and synthetic declarations, materializes a candidate, reads sealed
  refusal records and renumbers survivors on retry. cl_rows_folded
  uses checked Design and Folding handles for dependency traversal.
  The handles live for a single call. A typed Design and detached
  Folding omit the original source book and private fold tables.
  Rust supplies profiles, unchanged declarations, check_design,
  binding and the independent lazy prior context. The parent lists
  the missing checker in [NEEDS.md](../NEEDS.md).
* K reads a File projected to the styles namespace. It indexes authored
  Attr and Expr uses, selects raw declarations and suppresses explicit
  overrides. The conditional class pairing callback remains external.
* K interns all Ty forms during grouping. The checked scope walk
  handles nested lets without allocating VM slots. K unifies ternary
  arms and supplies Unknown on mismatch. The supplemental test covers
  441 ordered type pairs. Root names, opaque scope pushes and member
  lookup still need the live checked providers.
* K looks up bound measures and declared families, dispatches style
  checks and writes selected diagnostics and origins. Rust still
  supplies family parsing, value and token checks, text substitution
  and file observations.
* The K-only lifecycle test exercises checked regions and retained
  scan tickets. The Rust query does not lend a job or scan owner.
  It retains syntax, typing, fonts and the quiet binding across calls.
  The parent still lists row diagnostic and font checks and declared
  icon and font identities as open.
  [NOTES.md](NOTES.md) specifies the missing inputs for the lead.

## Verification

The [evidence](evidence.json) records compiler 3214567e49a7, Exact3 fa6a2bcc0b30
and rustc 1.100.1 (20ddd0171 2026-11-25). Both K modules also built from an empty cache
without Rust. Lean certified 2,867/4,792 sites and left 1,925
runtime checks. Seven base files matched snapshot 007.

* 111 reference tests reproduced 707 vectors.
  751 tests passed on optimized native, ASan/UBSan and Pilot.
  Node passed 747 group Wasm tests.
* The overlay matched every passing test name in contract-lower
  (205) and exact-core-eval (25). The supplemental
  retained query matched the original Rust output byte for byte.
* The check caught all 42 skipped calls. Of these, 35 failed
  the test directly and 7 needed the completion check.
  All 42 answer-preserving replays passed the witness and failed
  the completion check. All 42 post-call errors failed the witness.
  All 14 replacements of successful K answers with refusals failed
  their witnesses with the completed call still recorded.
  The parent lower suite reached cl_rows_preview and cl_rows_folded.
  For both entries the retained-query test failed directly on either
  a skip or a replacement.
* The original fold loop and K preview path agreed on 2,048 requests.
  Both paths admitted 1,940 requests and refused 108. The successful
  requests dropped 1,773 expressions. Comparisons include the returned fold and
  ordered surviving expressions.
* 1,000,000 generated comparisons at seed 71 covered 594,612
  invalid UTF-8 inputs and all 256 byte tags. Seven native stress
  tests passed, including 65,536 nested type bindings, a 65,536-message
  batch and a 100,000-name cycle.
* All 65 deliberate mutations failed on all three arms. The two
  changed files rejected 16 of 16 sampled changes with zero timeouts.
  The other fifteen files retain their historical results and pins.
  Across those separate runs 130/136 were refused.
  [Six equivalent changes](mutation-survivors.tsv) have written proofs.
* An archive of 4806319a41 ran on Linux x86-64 without KPORT or
  LANE_ROOT. Names, modes and contents of 68,754 files had identical
  SHA-256 before and after the check and benchmark, d453297671796728afcadf29277fcebedef6522cb7056f8b3254b6fc67c5f1b6.
  macOS arm64 was unavailable.

## Shared checks and timing

The parent coverage audit passed for 186 paths. Its ledger counts
2,340 newline segments here. The physical counts are 575, 551 and
1,211 in ledger order. The repository passed 22 regression tests,
budgets, issue format and reference validation.

The [joined run](joined.json) at 4806319a41 used 593 files.
Lean certified 33,083 of 52,728 sites. The scratch installation includes
expressions/visits.lsrk and the assets group's document.rs. The
unmodified parent runner passed 205 lower tests, 177 exact-engine-origin
tests, 25 exact-core-eval tests, 110 CLI tests and 12 termination tests.
Separate runs passed all three ignored width tests and both ignored
sessions. Another 25 probes passed. See the [suite totals](oracle/joined-suites.tsv)
and [staging details](BLOCKERS.md). No shared source was edited.

The audit measured 16.8 s for adapter packing against 62 ms in Rust at
20,000 elements. The new comparison recorded 57.00 ms packing,
147.65 ms in Rust and 11.44 ms for K and the comparison.
These shared-host timings vary with system load.

Seven paired batches of 200,000 plain places took a median 4.900 ms
in Rust and 5.972 ms in K. Combined peak RSS was 122,956 KiB.
This measures one ABI operation. See [raw pairs](oracle/bench.log)
and [research notes](research.md).
