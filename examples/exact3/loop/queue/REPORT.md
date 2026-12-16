# Exact-loop queue handoff

This lane stops at partial coverage. The seven assigned files account
for 3,984 pinned Rust lines. No shared declarations or other group files
changed. The branch is lane/loop-g-queue.

| Rung | Files | Rust lines | Evidence |
|---|---:|---:|---|
| 0 | 3 | 2,288 | Receipt, timing and preview inputs stop early. |
| 1 | 0 | 0 | |
| 2 | 4 | 1,696 | Partial queue source and three replayed library test files. |
| 3 | 0 | 0 | Blocked. |
| 4 | 0 | 0 | Reserved for the coordinator. |

The 671-line source row is still partial. This revision moved three
ordered lists, denial promotion, replay deduplication, failure prefixes,
merge exit interpretation, concurrent timing selection, phase storage,
duration conversion and queue-owned qualification fields into K.
The queue lends a nested row array to its phase helper. K owns row and
pool contents between effects, with the host supplying capacity.
See README.md for the protocol and [BLOCKERS.md](BLOCKERS.md) for
the capabilities still missing by file.

## Verification

[The pre-edit check](oracle/before-payload.json) recorded the same
compiler as the previous run. It passed 116 three-arm tests, recorded
1,393 approved and 831 residual sites per target, and reproduced the
same 27 stock receipt failures.

[The final check](evidence.json) passed the group comparison. It
requires matching stock failures by name. No row was raised.

* Native and Wasm Lean builds each reported 1,735 approved sites
  and 1,066 residual. The joined seven-group graph had 6,973 approved
  and 6,522 residual per target. The shared probe checked 89 records
  and 503 fields on all three arms and Wasm.
* All 123 tests passed on native optimized, native with sanitizers
  and Pilot. All 61 fixed vectors passed in standalone and joined
  Wasm. Three seeded comparisons completed 1,000,000 iterations each.
* All 34 unmodified library cases passed in stock, observer, adapter
  and joined runs. Each run passed 13 of 40 receipt tests, for 47
  passes and 27 failures in the seven-file ledger. The joined archive
  matched the stock observer on 78 queue and 55 gate projections.
* All 20 disabled bindings and all four Rust-answer substitutions were
  refused. The first revised run stopped at the timing selector because
  the original refusal fixture never reached it. The added Git witness
  checks two concurrent appends against the original check_union.
* The payload sweep rejected 39 of 40 faults. The survivor treats
  an impossible zero-length number as a capacity error. Together with
  the eight unchanged files this yields 132 refused and four documented
  equivalences out of 136 faults.
* The three [receipt reproductions](repro/results.json) passed on all
  three arms. The repository check passed with 22 of 22 check tests.

The seven alternating pairs of 800,000 classifier calls have median
times of 1,128,292 ns in Rust and 1,230,791 ns through K. Peak RSS was
1,720,320 bytes in each process.

## What remains

* The original receipt target exits 101 with
  `test result: FAILED. 13 passed; 27 failed`. The first cold landing
  cannot reach the warm timing checks. Twenty-six failures show
  `sh: bun: command not found`. One saved-verdict assertion reports
  left 0 and right 1. See oracle/receipt-failures.txt. A rerun needs
  the stock fixture tools.
* Gate has no K producer in this checkout. Integrate its report at
  continuations 32 and 33. Rust still holds Git and path objects,
  runs callback loops, interprets some failures, reads clocks and
  serializes GateReport, BudgetMiss and Cost. QueueVerdict and Cleanup
  retain their Rust serde derives. A contiguous pool is limited to u32.
  This prevents complete source ownership.
* The lead check on a scratch copy stops before tests with
  `AssertionError: ('inventory', 'rows in both ledgers')`. The lead
  must reconcile placeholders when merging group coverage.
* Locked offline Cargo metadata lists zero real dependents of exact-loop.
  The binary cannot satisfy the dependent condition. Rung 3 is unclaimed.

The lane root contains copies of REPORT.md and BLOCKERS.md. The committed
copies, ledger, harness, measurements and evidence live under
examples/exact3/loop/queue.
