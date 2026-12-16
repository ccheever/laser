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

The source row has 671 lines. K directs submit, check and admission,
Git templates and parsing, union preservation, package lookup, refusal
classification and ordering, gate verification, cleanup, qualification
layout and publication. README.md identifies the Rust-owned state.

## Verification

[Evidence](evidence.json) records the compiler, Rust and Exact3 pins,
commands, comparisons, survivors and case names. The group check
completed with matching baseline failures. The shared record and
combined-archive runs were executed separately during this check and
their results incorporated into the evidence. The driver now includes
both on a full run.

* Native and Wasm Lean builds each reported 1,393 approved and 831
  residual sites. The seven-group graph had 6,897 approved and 6,471
  residual per target. The record test covered 89 records and 503
  fields on three arms and Wasm.
* 116 tests passed on optimized native, sanitized native and Pilot.
  All 61 fixed vectors passed in standalone and joined Wasm. Both
  seeded native comparison loops completed 1,000,000 iterations each.
* Of 96 mutations across eight files, 93 were refused and three were
  equivalent. All 15 disabled queue binding controls failed their
  selected tests as required.
* All 34 library cases passed in stock, observer, separate archives
  and joined archive. Every joined case entered at least one K binding.
  The same 13 of 40 receipt cases passed in all four runs. The joined
  archive matched the observer on all 78 queue and 55 gate projections.
  The package totals are 47 passes and 27 failures within this ledger.
* The baseline uses seven pairs of 800,000 classifier calls. Median
  Rust and K elapsed times were 1,136,958 and 1,211,000 ns. Peak
  process RSS was 1,703,936 and 1,720,320 bytes respectively.

The repository check passed, including 22 of 22 check tests and zero
reference errors. The final quick rerun reproduced all differential
counts.

## What remains

* The original receipt target exits 101 with
  `test result: FAILED. 13 passed; 27 failed`. The first cold landing
  cannot reach the warm timing checks. Twenty-six failures show
  `sh: bun: command not found`. One saved-verdict assertion reports
  left 0 and right 1. See oracle/receipt-failures.txt. A rerun needs
  the stock fixture tools.
* Gate has no K producer in this checkout. Integrate its report at
  continuations 32 and 33. The adapter still holds variable payloads,
  runs callback loops, interprets some failures, measures durations
  and serializes nested values. This prevents complete source ownership.
* The lead check on a scratch copy stops before tests with
  `AssertionError: ('inventory', 'rows in both ledgers')`. The lead
  must reconcile placeholders when merging group coverage.
* Locked offline Cargo metadata lists zero real dependents of exact-loop.
  The binary cannot satisfy the dependent condition. Rung 3 is unclaimed.

The lane root contains copies of REPORT.md and BLOCKERS.md. The committed
copies, ledger, harness, measurements and evidence live under
examples/exact3/loop/queue.
