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

Run ./check.sh for integration, RC_JOIN_CHECK=1 ./check.sh for the
isolated comparison, ./check.sh generated for the seeded corpus or
./check.sh bench for packing. The harness has 297 Rust vector lines,
61 Rust generator lines, 59 Rust timing lines and 143 K replay lines.
The adapter includes 94 Rust lines and 103 lines of Python setup.
Another 85 lines of Python assemble original Rust modules for the
harness. These counts exclude shared drivers and generated artifacts.

## Interface and publication plan

The table includes crate-visible items. The two partial rows in
coverage.csv distinguish the implemented subset from this target.

| Exact3 entry | K boundary | State and publication |
|---|---|---|
| bytes_of, Geometry::new | rc_attribute, rc_vertex_count, rc_index_plan, rc_index_size, rc_geometry_write | Geometry takes the vertices and the packed mirror after validation. The storage group owns Mirror and Dirty. |
| Geometry::reach, Geometry::write_indices | rc_geometry_reach, rc_assets_cache, rc_index_plan, rc_index_dirty, rc_geometry_write | Geometry owns an ordered range cache. Invalidate on a successful nonempty rewrite. |
| Geometry::remember | rc_assets_arrival, rc_dirty_mark | Geometry selects the arrival run. The storage owner merges it. |
| WorldUsers, GeometryViews::update, forget, drawn | rc_assets_user, rc_assets_draw, rc_assets_delta | One recording per ViewKey, one membership per distinct world geometry. Tracking begins from recorded frames. |
| GeometryViews::wake, tracking, wake_world | rc_assets_wake | A session publishes either the world or the last drawing views into its shared scope set. |
| Renderer::single, record_view_geometry, tracks_view_geometry, track_view_geometry | rc_assets_tracking | Renderer owns the session, seats and optional tracking table. Initial mode is single. |
| LayerWrite, LAYER_BYTES, LayerHooks, LAYERS, MIPS | RcLayerWrite, rc_assets_hooks, rc_assets_rebuild | GPU owns queue backing and actual function pointers. K selects the specialization and rebuild order. Default budget is 1 MiB. |
| Renderer::layer_bound, layer_bound_now | rc_layer_bound, rc_assets_minimum | Publish credit only after the pending writes and all formats admit it. |
| Renderer::write_layer, write_layer_mip | rc_layer_accept, rc_layers_write, rc_assets_enqueue | Producer lends current pixels. Queue a region only after a successful copy. |
| Renderer::upload, prepare_upload, writing, layer_queue_capacity | rc_assets_pending, rc_layer_plan, rc_layers_write, rc_assets_commit | GPU supplies handles and callbacks. K advances the pending prefix and epoch after emission. Capacity describes the actual backing. |
| Registrar::sampler, sampler_address, sampler_anisotropic, comparison_sampler | rc_sampler kinds 0, 1, 2, 3 | Registrar appends the K-selected binding and descriptor after validation. |

Use the group ledger's shared inventory counts for the production join.
They include the final empty line. The brief counts newlines, 1,933
across six files versus 1,939 in the shared inventory.
