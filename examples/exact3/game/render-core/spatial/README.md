# Spatial culling

The six fields of RcBox3 carry binary32 values by their bits. The grid
borrows ten words per pose in the storage endpoint order. rc_grid_key
returns the Morton code and the number of radius evaluations. rc_place_cell
writes 21 words in this order.

| Words | Value |
|---|---|
| 0–3 | Code, cell presence, settle flag, radius calls |
| 4–14 | Cell limits, scale, optional axis and fixed flag |
| 15–20 | Fitted world box. rc_box_valid distinguishes absence |

rc_planes prepares six clip planes and rc_outside tests a box. A plane
uses nine u64 words for the flush flag, inward coefficients and pre-sum
magnitudes. rc_rebind reports unchanged, replacement, unsubscribe or
subscribe. The queued bit and two settle bits change via rc_pending.
rc_span_step coalesces consecutive visible bands. The host still owns
the order observer, seek, backing lists, renderer and record handles.

Run ./check.sh here for the combined suite. RC_JOIN_CHECK=1 ./check.sh
runs only this differential. ./check.sh bench measures placement.
The shared driver copies the original Rust cell and geometry modules
into a temporary harness and adds read-only field access for comparison.
The sort expression comes directly from spatial/store.rs. The Rust
oracle and field readers use 340 lines. The K replay uses 86 lines.
The Rust adapter uses 158 lines plus 48 Python setup lines. The Rust
benchmark uses 136 lines. These are all excluded from port counts.

## Interface and owners

The inventory and interface below follow PLAN.md. The two observer files
are partial at handoff. Their new operations are targets until exercised
in the adapter. All rows are lent for one synchronous call.

| Rust surface | K operation | State and publication |
|---|---|---|
| BoundId, index, Registrar::bound, Records::bound | RcBoundId, rc_spatial_bound | Producer owns the append-only RcBox3 directory. Publish an id after reserving its row. |
| Registrar::spatial_cull | rc_width, rc_spatial_install | Validate width and duplicate installation before publishing the observer. Renderer holds the hooks. |
| Records::bound_part, set_bound | rc_spatial_named, rc_rebind, rc_spatial_matches | Check the registration before changing a binding. Store owns the live part lookup and pose subscriptions. |
| Records::spatial_key | rc_pose_admit, rc_grid_key, rc_spatial_sort | Read a bound and pose. Preserve the upper sort word. |
| Renderer::keep_all, set_bounds | rc_spatial_keep, rc_spatial_named, rc_arrived, rc_spatial_sync | Validate the entire batch before changing the table. Store revision and renderer epoch advance on publication. |
| Boxes::touch, clean, drain, reuse, refit | rc_spatial_touch, rc_spatial_refit, rc_band_key, rc_box_union | Observer owns dirty ids, latest representatives and ordered bands. A missing fit keeps the whole band. |
| Boxes::filter, Store::filter_spans, Renderer filter and report hooks | rc_spatial_plan, rc_span_step, rc_outside | Plan each borrowed span by band end. Caller supplies planes and receives forward runs. |
| Spatial::changed, moved, queue, dequeue, settled, evaluate | rc_pending, rc_spatial_queue, rc_spatial_settle, rc_cell_contains, rc_place_cell, rc_kept | One changed queue and two generation queues per producer. An index may be pending in all three. |
| Store::spatial, spatial_mut, invalidate_bound, subscribe_bound, replace_bound, arriving_bounds, sync_spatial, semantic, Row::entry | rc_spatial_matches, rc_spatial_sync, rc_spatial_sort, RcOrderEntry | Store lends live rows, canonical owners and order buckets. Reacquire the bucket after rekey. Never retain an entry loan across edits. |
| Grid::new, key, place, Cell::contains, Placement::kept | rc_width, rc_grid_key, rc_place_cell, rc_cell_contains, rc_kept | Observer retains width, cell, optional fit and settle request. |
| Box3, union, valid, map, largest, finite, OVERFLOW, morton, world | RcBox3, rc_box_union, rc_box_valid, rc_grid, rc_peak, gm_finite3, RC_SPILL, rc_morton, rc_world_box | Pure values. An invalid fitted box denotes absence. |
| Planes::new, outside | rc_planes, rc_outside | Pass owns the coefficients for its own camera. |
