# Grid integration report

Keep shipping Rust. The experimental overlay replaces eight source files
and seventeen helpers in geometry. The [published assignments](GROUPS.tsv)
still cover 22 distinct paths under twelve groups. Names, tracks, place,
sizing, lanes and support have reached native rung 3. Geometry remains with the
lead. The other five groups are open for the coordinator.

| Highest rung | Source files | Test files |
|---|---|---|
| 3 | 8 complete, 5,260 lines | 4 replayed, 1,166 lines |
| 2 | 1 partial, 992 lines | 0 |
| 1 | 0 | 0 |
| 0 | 7 untouched, 6,419 lines | 2 untouched, 1,867 lines |

[Coverage](coverage.csv) counts newlines at the Rust pin. The 22 files
have 15,704 newlines. Each file's count in the assignment was one higher.
The [study](research.md) records measurements and unresolved comparisons.

## Checks

The [combined check](evidence.json) passed from a clean archive of
85a06f3cb on compiler 2f0700f0, rustc 1.100.1 and Exact3 fa6a2bcc.
The aggregate evidence matched the earlier run at b8c675e16 byte for byte.
The seven replays passed 1,061 tests on each of three builds and rejected
284 fixed mutations. The source and coverage audit passed. The earlier
run at 0e1102dd5 spanned two compiler pins and was discarded.

The [joined adapter](oracle/handoffs.json) installs named lines, style,
repeat, placement, tracks, sizing, lanes and simple inline support together.
All 65 unmodified grid tests passed including the normally ignored case
and all three empty-baseline cases. Block passed 192 and ignored 21.
Of two ignored cases rerun separately, cancellation passed. Incremental
reuse failed on uncached seed 1 on both implementations. The
[tree dumps](tracks/oracle/uncached-seed-1.txt) were identical.

* All 30 shared records passed across calls in both directions. All
  198 fields matched on optimized native, sanitized native, Pilot and
  Wasm. The joined archive had 2,195 sites approved by Lean and 993 residual. The release
  libraries and lanes owner also built with no Rust source checkout.
* Names passed 45 tests with 594 operations, 14 fixed mutations, 64
  owner cycles, 21 adapter probes, 23,800 additional native comparisons,
  127 Wasm identifiers and a three-arm arena refusal check.
* Geometry passed 10,372 comparisons on optimized native, forced
  sanitizers, Pilot and Wasm. The 449 retained style cases are rechecked
  against pinned Rust. The native adapter reproduced all 3,046 rows.
  The checks rejected all 45 fixed mutations.
* Placement passed 472 tests including 69 traces covering 5,492 steps
  and two allocation refusals. The native owner passed 243 sequences.
  The portable subset covers 227 Wasm cases. The native and Pilot
  replay rejected 36 fixed mutations. In a [separate comparison](place/oracle/stress.json),
  both implementations agreed through 478,914 calls on 4,096 trees.
* Tracks passed 230 tests over 7,543 vectors, with 70 fixed mutations
  rejected. Sizing covers 81 tests including 64 axes with 3,885 steps,
  8 width sequences and 57 fixed mutations. The native sizing adapter
  also reproduced the 64 axis traces. The bounded Wasm checks passed
  229 tracks tests and 64 sizing axes.
* Grid lanes passed 100 tests on each arm, including six state traces,
  plus six generated owner sequences and 14 fixed faults. All 2,111
  distinct Rust helper calls matched on Wasm too. The [joined comparison](lanes/oracle/mixed.json)
  matched 512 additional trees at two budgets. The owner passed a
  second check after adding a retry following refusal.
* Support passed 111 tests over 2,487 rows on all three builds. Wasm ran
  2,452 rows. All 48 fixed faults were refused. The live adapter matched
  2,396 placement and sizing rows, 56 pool cases and 35 release traces.
* Extended checks passed 233 tracks and 96 sizing tests, 124 spread
  transactions and 96 sizing owner sequences. [Lead samples](oracle/mutation-sample.tsv)
  and [provider samples](oracle/provider-mutation-sample.tsv) rejected
  196 of 200 changes across 50 files. Four were [equivalent](mutation-survivors.tsv).

Repository checks passed 22 cap tests, issue formatting and 1,673
references across 271 LLP documents.

## Remaining work and blockers

* Geometry constructors still need live constraint and style projections.
  The [first tree experiment](oracle/baselines/natural-loans/README.md)
  replayed the visited prefix after every loan. The
  [second version](oracle/baselines/natural-loans/resumed/README.md)
  retained its traversal stack and read the hint first. Its measured
  walk took 5.2 times the Rust time and its item check 3.4 times.
  A separate [missing-root test](oracle/baselines/natural-loans/resumed/root-case.lsrk)
  caught a mutation that survived the initial sample. All 23 geometry
  tests in that experiment then passed on three builds, and the rerun
  rejected all four sampled faults. The main adapter keeps these calls
  in Rust. Support uses a read-only accessor for two private ratio words.
* Position, lane_updates, patch, simple and frame remain open.
  These seven source files await their own ports. The two broader
  test files still use Rust for uncovered behavior. The whole crate
  has not reached rung 3.
* The merged tracks adapter includes all 7,543 vectors. The sizing
  script now includes core_power before percentage. Newer API
  lengths use five base snapshot 005 modules instead. A scratch build
  verified that order. The standalone manifests must change together
  before another dependency update. See [lead notes](LEAD-NOTES.md).
* The Wasm runtime lacks LaserArena. Names storage, placement, lanes and
  support holds remain native. Tracks and sizing use bounded storage
  in their Wasm harnesses. Plain records now cross files
  by value on all four targets. Edited and nested records and owner
  libraries still require joining sources.
* Owner handles lack the Rust cross-thread traits. The adapter has
  bounded slice lengths, copies results into Rust frame slots and
  cannot propagate every private allocation failure. It checks five
  live vector capacities. The K session releases its own hold storage.
* In 15 paired samples the [joined grid solve](oracle/joined-solve.csv)
  was 35.91% slower at the median, with ranks 4 and 12 of +33.11%
  and +38.53%. Median peak RSS was 3,883,008 bytes for Rust and
  3,964,928 bytes for K. The [one-credit lanes solve](oracle/lane-resume.csv)
  was 144.86% slower and [full-budget lanes](oracle/lane-cold.csv)
  26.14% slower. [Smaller temporary arrays](oracle/baselines/small-lanes/direct.csv)
  had an inconclusive effect. These results rule out adoption.

The lane brief excludes reviewers and remote commands. No panel ran.
