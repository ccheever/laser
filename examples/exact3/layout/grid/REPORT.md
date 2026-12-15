# Grid integration report

Keep shipping Rust. The experimental overlay replaces seven source files
and seventeen helpers in geometry. The [published assignments](GROUPS.tsv)
still cover 22 distinct paths under twelve groups. Names, tracks, place,
sizing and support have reached native rung 3. Geometry remains with the
lead. The other six groups are open for the coordinator.

| Highest rung | Source files | Test files |
|---|---|---|
| 3 | 7 complete, 4,028 lines | 3 replayed, 314 lines |
| 2 | 1 partial, 992 lines | 0 |
| 1 | 0 | 0 |
| 0 | 8 untouched, 7,651 lines | 3 untouched, 2,719 lines |

[Coverage](coverage.csv) counts newlines at the Rust pin. The 22 files
have 15,704 newlines. Each file's count in the assignment was one higher.
The [study](research.md) records measurements and unresolved comparisons.

## Checks

The [combined check](evidence.json) passed from a clean archive of
793aebcc1 on compiler 2f0700f0, rustc 1.100.1 and Exact3 fa6a2bcc.
The six replays passed 961 tests on each of three builds and rejected
270 fixed mutations. The source and coverage audit passed. The earlier
run at 0e1102dd5 spanned two compiler pins and was discarded.

The [joined adapter](oracle/handoffs.json) installs named lines, style,
repeat, placement, tracks, sizing and simple inline support together.
All 65 unmodified grid tests passed including the normally ignored case
and all three empty-baseline cases. Block passed 192 and ignored 21.
Of two ignored cases rerun separately, cancellation passed. Incremental
reuse failed on uncached seed 1 on both implementations. The
[tree dumps](tracks/oracle/uncached-seed-1.txt) were identical.

* All 30 shared records passed across calls in both directions. All
  198 fields matched on optimized native, sanitized native, Pilot and
  Wasm. The joined archive had 1,964 sites approved by Lean and 805 residual. The release
  libraries and support owner also built with no Rust source checkout.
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
* Support passed 111 tests over 2,487 rows on all three builds. Wasm ran
  2,452 rows. All 48 fixed faults were refused. The live adapter matched
  2,396 placement and sizing rows, 56 pool cases and 35 release traces.
* Extended checks passed 233 tracks and 96 sizing tests, 124 spread
  transactions and 96 sizing owner sequences. [Lead samples](oracle/mutation-sample.tsv)
  and [provider samples](oracle/provider-mutation-sample.tsv) rejected
  169 of 172 changes across 43 files. Three were [equivalent](mutation-survivors.tsv).

Repository checks passed 22 cap tests, issue formatting and 1,637
references across 271 LLP documents.

## Remaining work and blockers

* Geometry constructors and the natural-height walk still need the
  frame's live constraint, style, tree and row loans. The fixture copy
  visits the entire subtree and could exceed one step's work limit.
  The support overlay adds a read-only accessor for the two private
  ratio words. Rust still runs the geometry constructors and walk.
* Position, lanes, lane_updates, patch, simple and frame remain open.
  These eight source files await their own ports. The three broader
  test files still use Rust for uncovered behavior. The whole crate
  has not reached rung 3.
* The merged tracks adapter includes all 7,543 vectors. The sizing
  script now includes core_power before percentage. Newer API
  lengths use five base snapshot 005 modules instead. A scratch build
  verified that order. The standalone manifests must change together
  before another dependency update. See [lead notes](LEAD-NOTES.md).
* The Wasm runtime lacks LaserArena. Names storage, placement and
  support holds remain native. Tracks and sizing use bounded storage
  in their Wasm harnesses. Plain records now cross files
  by value on all four targets. Edited and nested records and owner
  libraries still require joining sources.
* Owner handles lack the Rust cross-thread traits. The adapter has
  bounded slice lengths, copies results into Rust frame slots and
  cannot propagate every private allocation failure. It checks five
  live vector capacities. The K session releases its own hold storage.
* In 15 pairs, simple column placement took 186.41% longer and the
  [joined solve](oracle/joined-solve.csv) took 37.51% longer at the
  median. Joined ranks 4 and 12 were +36.23% and +52.17%.
  Median peak RSS was 3,817,472 bytes for Rust and 3,964,928 bytes for
  K. These measurements rule out adoption.

The lane brief excludes reviewers and remote commands. No panel ran.
