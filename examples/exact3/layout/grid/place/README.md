# Grid placement and repeat

This directory implements the place group of [the grid plan](../PLAN.md).
The two public exports are MAX_GRID_TRACKS and auto_repeat_count. The
remaining interfaces are crate-private, including the public members of
crate-private types. The table defines the port boundary.

| Rust | K | State owner and contract |
|---|---|---|
| MAX_GRID_TRACKS | GD_MAX_GRID_TRACKS | Constant 4096, independent of placement overrides |
| track_limit_for, track_limit | gd_place_valid, gd_extent_after | Return status 2 or a tagged refusal carrying the active maximum. The adapter projects LayoutRefusal |
| auto_repeat_count | gd_auto_repeat_count | Local plan counts whole copies before fit collapse |
| RepeatPlan, Default | GdRepeatPlan, gd_repeat_plan_default | Frame resets one accumulator per axis |
| RepeatPlan::step | gd_repeat_plan_step | One fixed or repeated breadth per step, then one finish step |
| RepeatPlan::count, fit_range, track | gd_repeat_plan_count, gd_repeat_plan_fit_range, gd_repeat_plan_track | Read the expanded count, optional fit interval and GdTrackIndex without owning style storage |
| placement, line_index, extent_after | gd_in_flow_pair, gd_line_index, gd_extent_after | K computes signed starts, spans and checked end coordinates before changing bounds |
| Item, node, Clone, Copy, range | GdItem, gd_item_range | Value copies retain node index and generation. Range is relative to the first line |
| Placement::new | gd_place_new | Frame lends fresh storage. Check explicit tracks before collecting any children |
| Placement::step | gd_place_step | One charged transition. Placement owns stable ordering, queues, candidate, bitsets and cursors |
| Placement.items, out_of_flow, first, end | GdPlaceState and frame-local arenas | K publishes ordered items and out-of-flow keys separately. Bounds are half-open |
| Placement.coverage | GdPlacementCells.coverage and GdCoverageLine | K stores both axes and lends one signed delta per sizing request. A stored zero differs from an absent line |
| Placement::positioned_lines | gd_absolute_edges | Absolute edges borrow explicit and final bounds. Each absent edge uses padding |
| Placement::retire | GdPlacementCells.retire, release | Transfer the pending batches once. The host arena schedules each K release, including published keys |

The native GdPlacementCells session owns the state and all working
storage. A min-heap orders nonzero priorities by order and source
position. An all-zero walk uses the original item sequence. The session
links three queues and maintains sparse row locks, dense resume cursors,
coverage deltas and 64-bit occupancy words. Probe and mark each visit up
to 64 cells per call. Clear counts distinct overflow words and cursor
keys in batches of 64.

The frame supplies repeat flags. K selects the enabled axes with
gd_coverage_mask and records endpoints with gd_place_cover. Sizing
borrows the completed session for one line at a time through the
[shared coverage interface](../EXPORTS.md#placement-coverage).
Retirement closes all loans and reports the heap, wide-word, cursor,
inline-key and block-key counts even after publication. The Rust
carrier transfers five iterators to the fragment arena. Each scheduled
release pops one K entry. The last iterator drop releases the session.
See the [queue checks](oracle/stock/README.md).

The standalone adapter answers child-walk requests using BoxChildren
and styles. At completion it projects ordered items and positioned
keys into the collections required by the Rust frame. The combined
frame supplies the shared walk. The stock private probe test calls the K scan.

The enclosing frame spends the budget before a call. The API supplies
BoxChildren events, styles, length resolution and fragment retirement.
Geometry and tracks supply box limits and counting breadths. Normal refusal
retains attempted progress, including axis one when axis two fails. Discard
an unpublished owner after a trap. The charge on a trap is unknown.

## Reproduction

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, K_PIN, EXACT3_PIN and RUST_TREE set. The lane environment
supplies the pins and tool paths. The default run writes fresh evidence
under the printed Cargo scratch directory.
Use `./check.sh owner` to replay all recorded owner transactions.
Use `./check.sh bench` for the private line operation and the 48-child
placement workload, including publication and retirement.
See [coverage](coverage.csv) for the current implementation stage.
