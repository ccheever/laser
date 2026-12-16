# Geometry and texture transfers

rc_index_plan puts a refusal or the index stride below the maximum
index. The stride cannot narrow on a rewrite. rc_geometry_write takes
an empty old slice for in-place writes and live short indices to widen
on promotion. rc_geometry_reach consumes little-endian words. The
returned high half is the minimum. The low half is the maximum.

rc_layer_accept validates one rectangle before producer access.
rc_layers_write takes separate retained and frame buffers. Its upload
flag selects the copy direction. rc_layer_plan returns row count, pitch,
length, top, height, remaining credit, next row and completion. The
caller publishes progress after copying. rc_sampler returns the binding
and descriptor, or a refusal. The device format and sampler helpers
come unchanged from the pinned gpu/device copy.

## Reproduce

Source the lane environment and run `./check.sh` here. Elsewhere
provide LASER, LASER_PIN, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, EXACT3_PIN and RUST_TREE with the pinned toolchain
and Bun on PATH. The check regenerates evidence.json. It uses the
render-core join and an isolated Rust workspace. No test source changes.
Use `./check.sh build` to verify K alone, `./check.sh generated` for
the million-case corpus and `./check.sh bench` for all timing series.
RC_JOIN_CHECK=1 delegates integration to the lead.

Each production unit has a sweep of up to 40 edits. The check verifies the
compiler, actual test bytes, fixture prefix, runner and per-file hashes.
To sample again use `python3 -B oracle/sweep.py ranges catalog dispatch cache views world geometry sampler layers queue`.
The fast stage uses only the affected Wasm replay. Surviving edits
reach the three native arms. Review survivors and run `python3 -B oracle/receipts.py record` after
accounting for every one. The raw receipts live under oracle/sweeps.

The lead's manifest still lacks the contract modules. The local
integration check stages the published providers and their consumers
in scratch via oracle/adopt.py. It runs the normal production join,
Rust test overlay and result challenges there. The isolated group
continues to test the earlier path for the unextended lead join.
The contract suite checks the extended source separately on all
targets. The isolated ABI probes and integrated suite both use the
published path. See NOTES.md for adoption steps and missing loans.

Scaffolding counts exclude generated bindings, extracted source and
shared tools. The adapter has 420 Rust lines and 181 Python lines.
The oracle has 1019 Rust lines, 757 Python lines and 773 K test lines.
The shell driver has 45 lines. None count as ported Rust.

## Interface and publication

The table includes crate-visible items. coverage.csv names the two
partial sources. The renderer still owns initialized backing, scope objects,
seat enumeration and calls to external producers and the device.
The host keeps the default budget constant and the session constructor.
Only K selects the queue prefix, tracking changes and sampler fields.
See BLOCKERS.md for cross-group requirements.

| Exact3 entry | K boundary | State and publication |
|---|---|---|
| bytes_of, Geometry::new | rc_attribute, rc_vertex_count, rc_index_plan, rc_index_size, rc_geometry_write | Geometry takes the vertices and the packed mirror after validation. The storage group owns Mirror and Dirty. |
| Geometry::reach, Geometry::write_indices | rc_geometry_reach, rc_assets_lookup, rc_assets_fill, gd_op, rc_assets_invalidate, rc_index_plan, rc_index_dirty, rc_geometry_write | Geometry owns four ordered rows and an AVL for later misses. rc_assets_cache supplies the SortedVec development fault. Invalidate on a successful nonempty rewrite. |
| Geometry::remember | rc_assets_arrival, rc_dirty_mark | Geometry selects the arrival run. The storage owner merges it. |
| WorldUsers, GeometryViews::update, forget, drawn | rc_assets_world, rc_assets_user, rc_assets_draw, rc_assets_delta, rc_assets_saved | One recording per ViewKey, one membership per distinct world geometry. Tracking begins from recorded frames. |
| GeometryViews::wake, tracking, wake_world | rc_assets_scope, rc_assets_wake | A session publishes either the world or the last drawing views into its shared scope set. |
| Renderer::single, record_view_geometry, tracks_view_geometry, track_view_geometry | rc_assets_tracking, rc_assets_catalog | Renderer owns the session, seats and optional tracking table. Initial mode is single. |
| LayerWrite, LAYER_BYTES, LayerHooks, LAYERS, MIPS | RcLayerWrite, rc_assets_hooks, rc_layer_install, rc_assets_rebuild | GPU owns queue backing and actual function pointers. K selects the specialization and rebuild order. Default budget is 1 MiB. |
| Renderer::layer_bound, layer_bound_now | rc_layer_bound, rc_assets_minimum | Publish credit only after the pending writes and all formats admit it. |
| Renderer::write_layer, write_layer_mip | rc_assets_name, rc_assets_route, rc_layer_accept, rc_assets_window, rc_layers_write, rc_assets_store | Producer lends current pixels. Queue a region only after a successful copy. |
| Renderer::upload, prepare_upload, writing, layer_queue_capacity | rc_assets_pending, rc_assets_begin, rc_writer_append, rc_assets_window, rc_layers_write, rc_assets_publish, rc_assets_close | GPU supplies handles and callbacks. K advances the pending prefix and epoch after emission. Capacity describes the actual backing. |
| Registrar::sampler, sampler_address, sampler_anisotropic, comparison_sampler | rc_sampler kinds 0, 1, 2, 3 | Registrar appends the K-selected binding and descriptor after validation. |

Use the group ledger's shared inventory counts for the production join.
They include the final empty line. The brief counts newlines, 1,933
across six files versus 1,939 in the shared inventory.
