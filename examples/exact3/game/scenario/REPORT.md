# Scenario ownership on Update 7

K now reads and stores more of the scenario directly. Five files
still depend on Rust for part of their public behavior. No coverage
row moved up a rung. The compiler and host boundaries are listed below.

| Highest rung | Files | Rust lines | Coverage |
|---|---:|---:|---|
| 4 | 0 | 0 | None |
| 3 | 19 | 4,145 | 10 complete including the example (1,984 lines) and 9 replayed tests (2,161 lines) |
| 2 | 5 | 2,202 | drive, report, run, run/types, start |
| 1 | 0 | 0 | None |
| 0 | 1 | 43 | lib.rs |
| Total | 25 | 6,390 | Newline counts from wc -l |

[The audit response](AUDIT-RESPONSE.md) maps the findings to checks.
[Coverage](coverage.csv) identifies each remaining Rust responsibility.
Only the coordinator assigns rung 4.

## What moved

| Rust file | Work transferred to K |
|---|---|
| run.rs | Anchor boxes and names, duplicate player lookup, preflight over stored operands, tick iteration and confirmation arithmetic |
| run/types.rs | Two ScStored directories and a shared byte pool with u64 ranges for all 19 authored variants |
| report.rs | Ordered pin positions, ticks and hashes up to public report publication |
| drive.rs | Selection of operation, duration and rollback input count directly from the stored rows |
| start.rs | One-pass content visit with u64 blob ranges and 64 KiB byte loans |

The compiler checks the operations against the shared record module.
The generated ABI uses the same declarations in a single source join.
The Rust facade in lib.rs consists of module declarations and reexports.
The facade probe still fails.

## Verification

Before editing, I ran the source-only build, full check and benchmark on
the merged baseline. The final build with RUST_TREE unset, default check,
sweep receipt check, benchmark and repository-wide npm run check passed.
All 490 vendored files are byte-identical to their sources at the merge.
The full comparison ran on macOS arm64 with Laser
3214567e49a7c269f30b969994aa3e2fde1541a2, Rust 1.100.1 and Exact3
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. No Linux rerun is claimed.

* Both native64 and wasm32 approved 1,424 Lean sites and retained 694
  runtime checks. The previous totals were 1,412 and 651. The
  [research notes](research.md) explain the additional checks.
* Optimized native, ASan/UBSan, Pilot and Wasm each passed 127 tests.
  These include 761 fixed vectors in 47 batches and 80 private tests.
  Harvesting passed 75 checks and supplied 93 report frames.
* One million generated inputs per entry matched Rust for drive decoding,
  history names and command parsing. The respective refusal counts were
  663,210, 855,862 and 794,455. The check also compared 4,105 float
  displays and 99 variations of view and anchor parameters.
* Four independent combinations of overflow checks and debug assertions
  matched Rust on 48 clock cases and 16 ordered signed-zero pairs. This
  probe covers the arithmetic and visible effect prefix in isolation.
* The stock and overlaid suites each passed 68 scenario and 19 playtest
  checks. All 59 scenario integration cases, eight unit tests and two
  playtest cases returned through K. The compile-fail doctest has no
  runtime call. Twelve CLI comparisons agreed on status, streams and files.
* All 162 K bodies ran and their individual early returns were detected.
  All 117 distinct native bindings rejected both a missing call and
  a discarded scalar result. The drivers covered 106 test, 58 public
  probe and 19 CLI bindings with overlap. The scalar substitution uses
  a Rust replay of a successful run. K still supplies edits to borrowed
  arrays. Stock Rust comparisons and projected source checks run separately.
* The Wasm example matched pins and refusal text across 1,000 accepted
  and 1,000 refused drives per version. Memory stayed at 1,245,184 bytes.
  All four substitutions of the stock expression after a K call were
  detected. The counter bypass, leaked release and unchecked allocation
  were detected too. Node ran the upstream assertions.
* All 195 [named mutations](oracle/controls.json) failed named Wasm tests
  after 48 passing group controls. The combined control passed 142 tests
  per path. The changed-file sweep rejected 375 of 378 faults in 11
  files. The other 12 files retain 467 historical trials under their
  original pins. Across both sets, 829 of 845 faults were rejected,
  16 have [equivalence notes](mutation-survivors.tsv) and none timed out.
  See [per-file receipts](mutation-evidence.json) and [run evidence](evidence.json).

The repository check passed 22 cap tests and checked 2,375 references
across 337 LLP documents. Four refreshed vendor files have extra final
blank lines. They retain the exact upstream bytes. The Rust reference
and compiler were left unchanged. No branch was pushed.

## Remaining ownership

The lane's BLOCKERS.md and repro/ contain the source ranges, probes
and diagnostics. These estimates charge each mixed range in full.

| Source | Affected lines | Capability held by Rust |
|---|---:|---|
| drive.rs | 27/301 | Public Data, including nested and evolving records, for Drive, DriveInput, DrivePin and DriveHash |
| lib.rs | 43/43 | Public reexports and target gates |
| report.rs | 118/447 | Independently mutable typed line, pin and journal collections |
| run.rs | 157/760 | Registered Game, Sim and Renderer resources and live effects |
| run/types.rs | 255/463 | Standalone cloneable constructors and arbitrary predicates |
| start.rs | 98/231 | Mutable start graph with caller-defined schemas |

Further work depends on the Rust-facing type and callback support above
and on the registered game and renderer implementations in the peer ports.

## Measurements and remaining limits

All ten [paired history samples](oracle/bench.txt) produced the same
checksum. For 600,000 lookups K took 8.862–11.957 ms and Rust took
0.605–0.859 ms. Combined peak RSS was 2,129,920 bytes. The K path
includes ABI validation and UTF-8 checks.

For 64,000 distinct causes, K made 1,916,946 comparisons and answered
every event. Recording and reporting took 25.56 and 22.46 ms in K,
25.98 and 14.06 ms in Rust. These are single measurements on a shared
machine. Repeated events with one cause can rescan the same bucket.

The new byte pools support chunked fields. Other paths still use u32
loans. The four-word feedback tree layout bounds distinct response keys
at 1,073,741,822. Multi-gigabyte policy and action frames have not been
demonstrated. The generated wide-offset cases exercise arithmetic
without allocating those buffers. This pass makes no new whole-crate
parity claim.
