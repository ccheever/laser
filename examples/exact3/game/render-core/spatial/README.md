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
rc_span_step coalesces consecutive visible bands. K decides which row
to inspect, when to rekey, which bucket to reacquire, which chunks to
refit and how to advance the counters. For both single and batch replacements K selects
the live matching rows. The store adapter executes each request
against those rows. K owns the typed mesh and band edits.
Rust owns vector allocation, subscriptions, hooks, producer handles
and destruction. The two source files
that share this storage remain partial.

## Reproduction

Run `./check.sh` from this directory in the lane environment.
It verifies both targets, regenerates the Rust answers, runs the
three-arm and Wasm replays, tries directed faults, checks the
content-addressed mutation sample and retests the survivors. It
then uses the lead's full production join and overlay to run the
unmodified render-core and 2d suites. Each native entry has
skip and result replacement controls. The public producer in oracle/adapter/retirement.rs
compares both builds on removal, bound replacement and rejected
batches followed by a retry. The generated comparison extracts the
original methods from the pin. It checks one million inputs per path
under each of two independent overflow and assertion configurations.
Following R4, the checks compare arithmetic NaNs by class. All other
results, including signed zero, compare bit for bit. Incoming mesh
rows retain the original bits even for NaNs. See research.md for the
private plane coefficient payload diagnostic.
The lead join supplies the registration module. The standalone check
adds the same module through oracle/linked.py. See [evidence.json](evidence.json).
Pending group ledger differences are listed in [NOTES.md](NOTES.md).

* `RC_JOIN_CHECK=1 ./check.sh` delegates the integration step to the
  lead. It regenerates group evidence through rung 2 only.
* `./check.sh smoke` replays the vectors without mutations or integration.
* `./check.sh bench` prints paired placement, seek, refit and store
  timings. The separate end-column trial applies to the old layout at
  544993f72b. Its two oracle/trial files remain historical material.

Port counts exclude the local scaffolding. The Rust differential and
field readers use 883 lines, the Rust adapters 417, the integration
probes 153 and the benchmarks 331. The K replay and edge cases use
565 lines. The local Python drivers use 1,150 lines including 20 in
the archived trial. check.sh uses 31 lines. The shared driver supplies
the pose math, endpoints, bindings, reporting and production join.

## Interface and owners

The table follows PLAN.md. All borrowed rows expire on return.
The Rust harness exposes private operations from the pinned source.
The native wrapper passes only explicitly encoded values to K.

| Rust surface | K operation | State and publication |
|---|---|---|
| BoundId, index, Registrar::bound, Records::bound | RcRegistrationState, RcBoundId, rc_spatial_registered, rc_spatial_bound | The registration header grants identity. The producer retains the RcSpatialMesh directory. Publish an id after reserving its row. |
| Registrar::spatial_cull | rc_width, rc_spatial_install | Validate width and duplicate installation before publishing the observer. Renderer holds the hooks. |
| Records::bound_part, set_bound | rc_spatial_named, rc_spatial_reassign, rc_spatial_publish, rc_spatial_observe | Check the registration before changing a binding. Store owns the live part lookup and pose subscriptions. |
| Records::spatial_key | rc_pose_admit, rc_grid_key, rc_spatial_sort | Read a bound and pose. Preserve the upper sort word. |
| Renderer::keep_all, set_bounds | rc_spatial_keep, rc_spatial_named, rc_spatial_publish, rc_spatial_match_page, rc_spatial_sync | Validate the entire batch before changing the table. Store revision and renderer epoch advance on publication. |
| Boxes::touch, clean, drain, reuse, refit | RcSpatialHead, RcSpatialBand, rc_spatial_mark, rc_spatial_compact | Observer owns dirty ids, latest representatives and ordered bands. A missing fit keeps the whole band. |
| Boxes::filter, Store::filter_spans, Renderer filter and report hooks | RcPlan, rc_spatial_batches, rc_spatial_view, rc_spatial_filter, rc_outside | Plan each borrowed span by band end. Caller supplies planes and receives forward runs. |
| Spatial::changed, moved, queue, dequeue, settled, evaluate | rc_spatial_observe, rc_pending, rc_spatial_queue, rc_spatial_settle, rc_spatial_place, rc_cell_contains, rc_place_cell, rc_kept | One changed queue and two generation queues per producer. An index may be pending in all three. |
| Store::spatial, spatial_mut, invalidate_bound, subscribe_bound, replace_bound, arriving_bounds, sync_spatial, semantic, Row::entry | rc_spatial_subscribers, rc_spatial_observe, rc_spatial_sync, rc_spatial_sort, rc_spatial_entry, RcOrderEntry | Store lends live rows, canonical owners and order buckets. Reacquire the bucket after rekey. Never retain an entry loan across edits. |
| Grid::new, key, place, Cell::contains, Placement::kept | rc_width, rc_grid_key, rc_place_cell, rc_cell_contains, rc_kept | Observer retains width, cell, optional fit and settle request. |
| Box3, union, valid, map, largest, finite, OVERFLOW, morton, world | RcBox3, rc_box_union, rc_box_valid, rc_grid, rc_peak, gm_finite3, RC_SPILL, rc_morton, rc_world_box | Pure values. An invalid fitted box denotes absence. |
| Planes::new, outside | rc_planes, rc_outside | Pass owns the coefficients for its own camera. |
