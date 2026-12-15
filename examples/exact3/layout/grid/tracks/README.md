# Grid track sizing

This group owns `layout/grid/src/tracks.rs`. Join the layout API and unit
snapshot, grid shared records and the files listed in SOURCES in that
order. Use `./check.sh build` for K alone, `./check.sh` to regenerate the
evidence and `./check.sh bench` for raw optimized sample pairs. See
[the grid plan](../PLAN.md) and [the port contract](../../../PORTING.md)
for environment and integration.

## Interface and ownership

| Rust item | K counterpart | State and publication |
|---|---|---|
| ONE_FR | GD_ONE_FR | 2^43 raw units per fraction |
| add_fr_weight, share, unit | gd_add_fr_weight, gd_share, gd_unit | Pure values. GdWide carries both limbs of i128. |
| FrRemainder, Default, expand | GdFrRemainder, gd_fr_remainder_default, gd_fr_remainder_expand | One binary32 carry per axis expansion, spent only at or above the base |
| Breadth with Fixed, Auto, MinContent, MaxContent, Fit, Flex | GdBreadth, tags 0 through 5 | Value with raw size or two weight limbs |
| counting_breadth | gd_counting_breadth | Borrows LaGridTrackSize and calculation data. Returns raw size or first diagnostic. |
| Track, new, collapsed, weight, limit | GdTrack, gd_track_new, gd_track_collapsed, gd_track_weight, gd_track_limit | Sizing owns the track arena. Publish min, max, base, optional limit, start, collapsed, fr_frozen and growing_limit_group together with cyclic flag on success. |
| Contribution, Default | GdContribution, gd_contribution_default | Caller owns optional baseline edge and distances, specified_size, cap_automatic_minimum, minimum, authored_minimum, explicit_minimum, min_content, max_content and optional fixed_max. |
| IntrinsicStage with Minimum, MinContent, MaxAuto, MaxContent, MinLimit, MaxLimit | u32 tags 0 through 5 | Sizing owns current stage. Tag 6 ends the sequence. |
| IntrinsicStage::next, grows_base, value | gd_intrinsic_stage_next, gd_intrinsic_stage_grows_base, gd_intrinsic_stage_value | Pure selection |
| IntrinsicStage::single_track_limit, apply_single_track_base, apply | gd_intrinsic_stage_single_track_limit, gd_intrinsic_stage_apply_single_track_base, gd_intrinsic_stage_apply | Return an optional proposal or edit one track. First limit records the span group. |
| PlannedTracks, Default, ensure_len, is_empty | GdPlannedTracks, gd_planned_tracks_default, gd_planned_tracks_ensure_len, gd_planned_tracks_is_empty | Axis lends one arena. K owns values, generation stamps and dirty stack. |
| PlannedTracks::or_insert, max_insert, pop | gd_planned_tracks_or_insert, gd_planned_tracks_max_insert, gd_planned_tracks_pop | First or maximum proposal per track. Reverse insertion order. Drain advances generation. |
| Spread, new, step | GdSpread, gd_spread_new, gd_spread_step | One draft per span. K owns entries, phase, cursor, weights, residual space and proposals. Sizing supplies step credit and commits after the group. |

Dropping the axis retires the arenas. No loan survives a call. A trap
discards unpublished state and its charge is unknown. Rust retains the
surrounding solver, test driver and ABI transport in the overlay.

## Build and evidence

Use the pins in [evidence.json](evidence.json). Set LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE as in PORTING.md. The lane
environment supplies the defaults. The driver uses Python 3, Node, Clang,
LLVM ar, wasm-ld and the Rust tree's offline Cargo cache. The build mode
requires only K, the compiler tools and the K dependencies. [NOTES.md](NOTES.md)
gives the exact join and the edited arena arguments.

* `./check.sh build` builds the ordinary ABI and the independent native
  session ABI under the target directory. The latter adds owner.lsrk.
* `./check.sh` harvests the grid tests, replays the vectors, checks the
  mutants, runs the scratch integration and records the results. It
  checks the reported Wasm arena failure and executes all replay tests
  with fixed K storage. It separately compares two normally ignored block
  tests on both implementations. One fails identically on both. See
  [research.md](research.md) before interpreting the counts.
* `./check.sh bench` rebuilds and prints raw paired samples for fractional
  expansion. It rewrites [benchmark.json](oracle/benchmark.json).

The adapter replaces the entire tracks module in a scratch copy. It
preserves the Rust enum and field surface used by other modules. The
private `Track::new` entry forwards selection to gd_track_select and
resolution to gd_track_resolve. The grid-facing K table API calls those
same helpers on arena slots. The two layout API accessors installed in
scratch expose percentage words and the calculation table for transfer.
Only the caller and the binding layer own transport buffers. On a
successful K step the adapter forwards one action to the plan owner and
adds its visit count to the debug budget.

The 680-line assignment has 752 lines of K in SOURCES including the
local length resolver. The native session adds 62 K lines. The adapter
is 419 Rust lines plus 57 lines of field encoding shared with the
harness. Other oracle and benchmark scaffolding totals 1,431 lines,
plus the 11-line shell launcher. These counts exclude vendored code,
test data, generated bindings and build products.
