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
| WalkOutcome::Exact, Estimated, is_exact, into_inner | TeWalkOutcome, te_walk_is_exact, te_walk_inner | K tags an output row. The Rust generic forwards the tag and returns its typed payload. |
| TightWidthNeedsShaper | TeTightWidthNeedsShaper, te_tight status 2 | The solver refuses any estimated probe. |
| advance_cell (parent module) | te_walk_advance | K requests successive flow offsets and moves the cell cursor. |
| PreparedCore::next_line_exact | te_prepared_core_next_line_exact, te_walk_step | K selects cached paint or a synchronous LineJob and owns retry and publication. |
| PreparedCore::next_line_fast | te_prepared_core_next_line_fast, te_walk_step | K selects cached paint or a labeled estimate. |
| PreparedCore::walk_line_ranges | te_walk_line_ranges, te_walk_step | K owns break and run hints, prefix safety, line order, exactness and metrics. Rust calls the supplied closure. |
| PreparedCore::measure_block | te_measure_block, te_walk_step | Same transitions with range delivery suppressed. |
| PreparedCore::tight_width_exact | te_tight | K owns bounds, requests, acceptance, error and final width. |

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
