# Glyphless line walks and tight widths

This group owns text/engine/src/lines/walk.rs and replays
tests/walk_and_tight.rs. Run `./check.sh` with the environment in
[PORTING.md](../../../PORTING.md). Use `./check.sh bench` for paired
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
holds no loans across callbacks and drops temporary jobs on return or
unwind. Walk state is per invocation. No operation mutates the core.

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

The additional in-K consumer in native.txt borrows the lead's core,
breaks, slots and columns. It stores retained lines and visitor IDs in
two arenas and rolls back an unlinked line on refusal. The callback ABI
uses a single borrowed range and never needs to allocate that history.
The lead's portable join lacks the visitor arena, so the consumer has a
separate native and Wasm test. Its storage helpers are outside the Rust
ABI claim.

- `./check.sh` records stock answers, runs replay, proofs and seeded
  controls, compares the stock and integrated test suites, then audits
  the committed data, arena consumer and joint build. The extra capture
  runs all five walk cases in a separate test binary. The original test
  files stay unchanged. Repeated captures must equal the committed data.
- `./check.sh test` runs the focused recordings from the committed
  vectors without rebuilding Rust. The full audit requires the reference.
- `./check.sh bench` writes raw paired measurements to bench.json.
- `bash oracle/sweep.sh walk scan resolve arena` repeats the seeded Wasm
  sweeps. The check validates saved inputs and reruns changed sweeps.

Scaffolding counts exclude production K, the lead's shared harness and
generated bindings. The adapter has 409 Rust lines. The local oracle and
benchmark have 376 Rust lines, 462 Python lines, 412 K test lines and
16 shell lines under oracle/. None count as ported Rust.
