# Grid placement and repeat

This directory implements the place group of [the grid plan](../PLAN.md).
The two public exports are MAX_GRID_TRACKS and auto_repeat_count. The
remaining interfaces are crate-private, including the public members of
crate-private types. The table defines the port boundary.

| Rust | K | State owner and contract |
|---|---|---|
| MAX_GRID_TRACKS | GD_MAX_GRID_TRACKS | Constant 4096, independent of placement overrides |
| track_limit_for, track_limit | gd_track_limit_for, gd_track_limit | Return LaRefusal with the active maximum |
| auto_repeat_count | gd_auto_repeat_count | Local plan counts whole copies before fit collapse |
| RepeatPlan, Default | GdRepeatPlan, gd_repeat_plan_default | Frame resets one accumulator per axis |
| RepeatPlan::step | gd_repeat_plan_step | One fixed or repeated breadth per step, then one finish step |
| RepeatPlan::count, fit_range, track | gd_repeat_plan_count, gd_repeat_plan_fit_range, gd_repeat_plan_track | Read the expanded count, optional fit interval and GdTrackIndex without owning style storage |
| placement, line_index, extent_after | gd_in_flow_pair, gd_line_index, gd_extent_after | K computes signed starts, spans and checked end coordinates before changing bounds |
| Item, node, Clone, Copy, range | GdItem, gd_item_range | Value copies retain node index and generation. Range is relative to the first line |
| Placement::new | gd_placement_new | Frame lends fresh storage. Check explicit tracks before collecting any children |
| Placement::step | gd_placement_step | One charged transition. Placement owns stable ordering, queues, candidate, bitsets and cursors |
| Placement.items, out_of_flow, first, end, coverage | GdPlacement and frame-local arenas | K publishes ordered items and out-of-flow keys separately. Half-open bounds and coverage deltas advance inline first |
| Placement::positioned_lines | gd_placement_positioned_lines | Absolute edges borrow explicit and final bounds. Each absent edge uses padding |
| Placement::retire | gd_placement_retire | Revoke access and transfer remaining maps to the release queue for bounded reclamation |

The native GdPlacementCells session owns a sparse hash table and all
64-bit occupancy words until retirement. Each scan takes a candidate
and axis bounds, consumes up to 64 cells, and returns the next phase and
coordinates. A track refusal leaves the caller's candidate unchanged.
The first clear operation revokes all further access. Count one step per
distinct overflow word and release storage as a unit when the owner
drops. Rust still manages the order and cursor maps and the coverage
deltas. The table above includes their intended K interfaces.

The enclosing frame spends the budget before a call. The API supplies
BoxChildren events, styles, length resolution and fragment retirement.
Geometry and tracks supply box limits and counting breadths. Normal refusal
retains attempted progress, including axis one when axis two fails. Discard
an unpublished owner after a trap. The charge on a trap is unknown.

## Reproduction

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE set. The lane environment supplies defaults.
See [coverage](coverage.csv) for the current implementation stage.
