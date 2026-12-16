# Window cases report

The lane owns six Rust test files and no production bodies. The evidence
uses Exact3 fa6a2bcc, K 3214567e and rustc 1.100.1. The authoritative
group files are in examples/exact3/engine/core-plan/window_cases.

| Highest rung | Status | Files | Physical Rust lines |
|---|---|---:|---:|
| 2 | replayed | 1 | 510 |
| 2 | partial | 5 | 3,946 |
| 0, 1, 3 or 4 | none | 0 | 0 |

Only eager_lists.rs has whole-file credit. The other five rows include
the full physical lengths of partially exercised files. They add no
whole-file credit. The group ledger covers all 4,456 assigned lines
and passes the parent's 115-path check.

* All 91 distinct Rust cases ran through the native adapter. There were
  79 default passes and 27 AppKit configuration passes, with 15 in
  common. The AppKit cfg ran on Linux. All 3,232 default and 663 AppKit
  events matched in order within each case.
* All 162 list and 16 index tests passed in optimized native, sanitizer,
  Pilot and Node wasm32. The 245 plan requests produced 162 distinct
  inputs with 2,835 ordered replies. The 9,907 window requests include
  56 added probes and 3,084 distinct input and reply pairs overall.
  The largest index had 1,001,000 rows.
* Lean verified both suites. Plans had 801 approved and 600 residual
  sites. Windows had 442 approved and 626 residual. The checks refused
  all ten K edits and all three native call bypasses.
* The original and adapted suites matched all 489 outcomes. In each,
  exact-core-plan had 457 passes and one failure. Its real dependent
  exact-core-cost had 25 passes and six ignored. The original census
  mismatch remains a hard failure. See BLOCKERS.md for the panic.
* Seven pairs of 36,000 compact queries matched. Median K query time
  was 1.91 times Rust. Both process peaks were 1,536 KiB. These are
  shared-host measurements including the native boundary.

The check stages were run separately and consolidated from their logs
and completed reports. The full command retains the nonzero census
result. No test, pinned fixture, shared declaration or production
source changed. Completing the five partial files requires mounted
windows, row publication and data delivery from the responsible
groups. Rung 3 also needs an upstream resolution of the census.
