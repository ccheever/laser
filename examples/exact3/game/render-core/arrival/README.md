# Shelf arrival

Run `./check.sh` with the lane environment or supply RUST_TREE, LASER,
LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and the pins.
`./check.sh bench` rotates optimized Rust KeySet, K and a flat Rust
control over 128 batches of 512 waits. Compare paired median elapsed
times after three warmups and check every emitted owner via the digest.

## Interface and ownership

The table includes the planned queue replacement. See coverage.csv for
the implemented subset. Each Shelves instance holds one K index and one
K free list. Exclusive loans end before running external code.

| Rust in arrival.rs | K counterpart | Owner and publication |
|---|---|---|
| Registrar::payload_record | rc_sized, rc_registration_set, rc_payload_issue | Registration grants a lease in the producer's store after the size check. |
| Registrar::geometry_capacity | rc_asset_capacity, rc_registration_set | Registration reserves zeroed vertex and index mirrors in the geometry store. |
| Registrar::pending_pictures, Pending, sync_pending | rc_hook_install, rc_hook_pending | The registration stores event 1. The host supplies the producer and empty Changes loan. |
| Waiting, Shelves, Waits::scopes, contains, push | RcWaiting, rc_shelf_find, rc_wait_matches, rc_records_wait_for_ready | K indexes packed scopes and links callback slots. Rust holds the Rc and captured closure in each slot. |
| Records::wait_for_ready, cancel_wait, Waits::forget, retire | rc_records_wait_for_ready, rc_cancel_wait | The shelf owner coalesces by producer, scope and Rc equality, then releases each cancelled callback. |
| Waits::ready, sync | rc_shelf_walk, rc_wait_action, rc_wait_drain | K orders requests. Rust invokes readiness and producer callbacks. Callback registrations belong to the next drain. |
| Records::inspect_picture_records | store draw iteration | Host lends each typed Record to the visitor. |
| Renderer::asset_ready | rc_asset_publish | Renderer advances its epoch without a write. |
| Renderer::write_vertices | rc_token_owner, rc_vertices_range, rc_asset_publish | Geometry retains ranges. Renderer publishes mirror charges after success. |
| Renderer::write_indices | rc_token_owner, rc_index_plan, rc_geometry_write, rc_asset_publish | Geometry owns the index mirror and cached bounds. |
| Renderer::write_payload | rc_token_owner, rc_payload_named, rc_asset_publish | Store validates the live lease. Renderer charges the successful payload write. |
| Renderer::pending_scopes | rc_renderer_pending_scopes | Shelf owner reads ordered waits without polling. |
| RetainedDraw, Renderer::pending_buffers | RcRetainedDraw, store and pose loans | Caller owns cloned Owner, Record, pose pair and payload snapshot. |
| Renderer::seed_wait_snapshot | rc_arrival_snapshot | Debug-only ordered lookup requests a pose or draw write through the store. |

The adapter and differential harness under oracle/ are scaffolding.
The shared plan counts the final empty line in inventory.csv, giving
2,509 ledger lines for the brief's 2,502 physical lines.
