# Grid integration report

Keep shipping Rust. The experimental overlay replaces nine source files
and seventeen helpers in geometry. The [published assignments](GROUPS.tsv)
still cover 22 distinct paths under twelve groups. Names, tracks, place,
sizing, lanes, support and lane_updates have reached native rung 3.
Geometry remains with the lead. Four groups are open for the coordinator.

| Highest rung | Source files | Test files |
|---|---|---|
| 3 | 9 complete, 6,555 lines | 4 replayed, 1,166 lines |
| 2 | 1 partial, 992 lines | 0 |
| 1 | 0 | 0 |
| 0 | 6 untouched, 5,124 lines | 2 untouched, 1,867 lines |

[Coverage](coverage.csv) counts newlines at the Rust pin. The 22 files
have 15,704 newlines. Each file's count in the assignment was one higher.
The [study](research.md) records measurements and unresolved comparisons.

## Checks

The [combined check](evidence.json) passed from a clean archive of
d77d595b7 on compiler 2f0700f0, rustc 1.100.1 and Exact3 fa6a2bcc.
Across eight groups, 1,220 tests passed on each of three builds.
The checks rejected all 334 fixed mutations. The source, evidence
and coverage audit passed. A separate full incremental replay with
the stronger movement assertions in eb8f00125 produced the same
evidence. The [previous archive](oracle/baselines/pre-updates/evidence.json)
covers seven groups. An earlier run at 0e1102dd5 spanned two compiler
pins and was discarded.

The [joined adapter](oracle/handoffs.json) installs named lines, style,
repeat, placement, tracks, sizing, lanes, simple inline support and
incremental lane updates together.
All 65 unmodified grid tests passed including the normally ignored case
and all three empty-baseline cases. Block passed 192 and ignored 21.
Of two ignored cases rerun separately, cancellation passed. Incremental
reuse failed on uncached seed 1 on both implementations. The
[tree dumps](tracks/oracle/uncached-seed-1.txt) were identical.

* All 30 shared records passed across calls in both directions. All
  198 fields matched on optimized native, sanitized native, Pilot and
  Wasm. The joined archive had 2,550 sites approved by Lean and
  1,191 residual. The joined and incremental release libraries also
  built with no Rust source checkout.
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
* [Incremental lanes](lane_updates/evidence.json) passed 159 tests per
  arm, including 31 continuation traces. All 2,437 differential rows
  and 31 traces also passed on Wasm. The tests rejected 50 fixed
  faults after adding a check of the first child's proof. The initial
  append attempt failed at fragment.rs line 715. Ending the arena read
  before retaining the prefix fixed that borrow conflict. For both
  append and resize the section and joined benchmarks each compared
  528 published trees, child-question counts and budget charges.
* Extended checks passed 233 tracks and 96 sizing tests, 124 spread
  transactions and 96 sizing owner sequences. [Lead samples](oracle/mutation-sample.tsv)
  and [provider samples](oracle/provider-mutation-sample.tsv) rejected
  211 of 216 changes across 54 files. Five were [equivalent](mutation-survivors.tsv).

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
* Position, patch, simple and frame remain open.
  These six source files await their own ports. The two broader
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
  was 37.04% slower at the median, with ranks 4 and 12 of +31.51%
  and +41.70%. Median peak RSS was 3,833,856 bytes for Rust and
  3,964,928 bytes for K. The [one-credit lanes solve](oracle/lane-resume.csv)
  was 138.48% slower and [full-budget lanes](oracle/lane-cold.csv)
  20.51% slower. [Joined append](lane_updates/oracle/joined-append.csv)
  took 28.91% longer and [resize](lane_updates/oracle/joined-resize.csv)
  33.69% longer. [Smaller temporary arrays](oracle/baselines/small-lanes/direct.csv)
  had an inconclusive effect. A [separate lookup study](oracle/baselines/epoch/README.md)
  removed 10,887 redundant reads. The measured change in resize time
  spanned both gains and losses. These results rule out adoption.

The lane brief excludes reviewers and remote commands. No panel ran.
