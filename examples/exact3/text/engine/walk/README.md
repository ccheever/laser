# Glyphless line walks and tight widths

This group owns text/engine/src/lines/walk.rs and replays
tests/walk_and_tight.rs. Use the pinned tools described in
[PORTING.md](../../../PORTING.md). Set LASER, LASER_LEAN_CHECK, K_PIN,
LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE to the compiler, checker,
compiler commit, scratch cache, scratch output and Exact3 tree.
Use `./check.sh bench` for paired
optimized timings and memory. The lead supplies the shared declarations,
layout units, base math and producer modules.

## Interface and ownership

| Rust surface | K counterpart | Who controls state |
|---|---|---|
| LineCursor, cell, Default | TeLineCursor | Caller supplies the initial cell. K advances only on a completed line. |
| LineRange, cells, bytes, source, used, height, baseline, forced, next | TeLineRange | K publishes one value at a time. The receiver owns any retained copy. |
| TextBlockMetrics, line_count, height, max_line_width, Default | TeTextBlockMetrics | K accumulates count, saturating height and maximum from zero. |
| WalkOutcome::Exact, Estimated, is_exact, into_inner | TeWalkOutcome, te_walk_outcome_is_exact, te_walk_outcome_into_inner | K tags an output row. The Rust generic forwards the tag and returns its typed payload. |
| TightWidthNeedsShaper | TeTightWidthNeedsShaper, te_tight status 2 | The solver refuses any estimated probe. |
| advance_cell (parent module) | te_walk_advance | K requests successive flow offsets and moves the cell cursor. |
| PreparedCore::next_line_exact | te_prepared_core_next_line_exact, te_walk_step | K selects cached paint or a synchronous LineJob and owns retry and publication. |
| PreparedCore::next_line_fast | te_prepared_core_next_line_fast, te_walk_step | K selects cached paint or a labeled estimate. |
| PreparedCore::walk_line_ranges | te_prepared_core_walk_line_ranges, te_walk_step | K owns break and run hints, prefix safety, line order, exactness and metrics. Rust calls the supplied closure. |
| PreparedCore::measure_block | te_prepared_core_measure_block, te_walk_step | Same transitions with range delivery suppressed. |
| PreparedCore::tight_width_exact | te_prepared_core_tight_width_exact, te_tight | K owns bounds, requests, acceptance, error and final width. |

The paragraph belongs to preparation and stays borrowed for each query.
Selection owns the complex Measure and LineJob. Paint owns the cached
line check and shaper interaction. The bridge lends their results to K,
drops temporary jobs on return or unwind and calls the Rust visitor.
The K session holds the projected table lease until close. Walk state is per invocation. No operation mutates the core.

## Measurement rule

Compare the same sequence of measured and tight widths over a prepared
paragraph in release builds. Check output equality before comparing elapsed
nanoseconds and peak live heap growth. Alternate order and include a repeat
Rust sample as a noise control. This is a baseline only.

## Running and interpreting the evidence

The three portable fragments in join.txt run in the lead's ABI build.
The cursor starts at phase 1. Phase 2 hands off a committed range and
phase 0 finishes. A higher phase selects a single operation from the
tables or a producer. A response with a stale serial or phase leaves the
current request intact. Cancellation stops further publication. The
caller must discard a cancelled or failed job. A synchronous Rust unwind
drops its local job and temporary producer objects.

The native binding also builds TeWalkOwner in owner.lsrk. Each nonempty
walk opens a fresh session, loads the immutable projection and closes
after delivery. An unwinding host requests cancellation. The compact
driver and the owner check the same final cursor, tag and metrics.
The adapter returns the owner's result. The following operations use
the lead's declarations directly.

| Shared interface | Walk operation |
|---|---|
| Flow.cells | te_slots_append and te_slots_at store and read packed cells. |
| Flow.sources, cell_styles, indices | te_mapped_column_push preserves independent source endpoints. te_column_find locates boundaries and the preceding style. |
| PreparedCore and PreparedRef | te_core_publish, te_core_acquire and te_core_drop track one owner and one borrower in the session. |
| Shaper and IsolatedShape | te_wait_new, te_wait_reply and te_wait_cancel guard the synchronous refit ticket. LineJob retains the provider payload. |
| BreakPoint and CssBreak | te_break_store and te_break_lower index compact breaks. te_filter_break handles the style flags. |
| CachedRun and SafeBits | te_safety and te_word_append load the producer's packed words. K looks up the cluster and calls te_safety_at. |
| PaintJob and Ends | te_paint_trim, the paint end cursor and te_paint_take publish plain prefix bounds. Complex paint goes to the paint provider. |
| LineCursor and visitor | te_walk_open and te_visit_line commit IDs for ranges and suppress them for metrics. lu_add accumulates height. |

The optional consumer in arena.lsrk retains full lines and visitor IDs
and rolls back an unlinked line on refusal. It has separate native and
Wasm tests. The Rust closure receives each range immediately.

Each mode writes under `$CARGO_TARGET_DIR/exact-text-walk/<mode>/`.
The shared harness operates on a private engine copy. Refresh the
committed evidence and benchmark only after checking their outputs.

- `./check.sh k` unsets RUST_TREE and builds both native64 and Wasm from
  the K fragments alone and builds the native storage owner.
- `./check.sh` runs in full mode. It records Rust answers, checks the
  committed vectors, runs Lean and the seeded controls, compares the
  native suites, audits the arena consumer and verifies the combined
  engine. The result is `full/evidence.json`. Separate captures run
  all five walk cases without changing the original tests.
- `./check.sh test` replays the committed vectors without rebuilding Rust.
- `./check.sh bench` writes paired measurements to `bench/bench.json`.
- From this directory, `bash oracle/sweep.sh walk scan resolve` runs
  kmutate on the named files. Supply only changed files. The fast step
  checks the committed vectors on Wasm, then the three native test arms
  examine survivors. Review them in mutation-survivors.tsv before running
  `PYTHONPATH=../oracle python3 oracle/audit.py --record walk scan resolve`
  with the same names and TMPDIR set to scratch. The ordinary check
  verifies receipts. For owner.lsrk use the single name owner in both
  commands. Its native driver checks the committed advance vectors and
  exercises storage boundaries in the generated session. The four
  unchanged implementations retain their earlier sweeps.

## Limits and failures

K reads prepared lengths and provider replies. It never decodes the
text. The prepared tables have u32 indices. Lengths cross the adapter by
checked conversion. Native advance hints and targets travel as u64.
For the two public single-line methods the shared cursor has a u32 cell.
A wider input is terminal for every representable table. It selects the
terminal K state and the caller's original cursor stays intact.

Status 3 with detail 32 through 37 identifies an exhausted break list,
budget failure, absent choice, filtered winner, missing refit or undefined
layout length. The binding restores the Rust panic. An estimate during
a width probe returns TightWidthNeedsShaper. The tests check errors and
callback counts, including NaN before missing breaks. No public walk
result carries a floating NaN. Finite inputs and zero signs in the
recorded exchange are compared by bits.

The adapter has 469 Rust lines. The remaining local oracle and benchmark
have 584 Rust lines, 753 Python lines, 545 K test lines and 22 shell
lines under oracle/. The check entry point has 56 shell lines. These
counts exclude shared tools and generated bindings. None count as
ported Rust.
