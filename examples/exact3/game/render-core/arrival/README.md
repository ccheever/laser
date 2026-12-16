# Shelf arrival

Run `./check.sh` with the lane environment or supply RUST_TREE, LASER,
LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and the pins.
`./check.sh bench` rotates optimized Rust KeySet, K and a flat Rust
control over 128 batches of 512 waits. Compare paired median elapsed
times after three warmups and check every emitted owner via the digest.

## Interface and ownership

Each Shelves instance holds one K scope index and one K free list.
The adapter supplies backing and invokes each foreign capture requested
by the K cursor. It drops each cancelled reference before polling another wait.
The K loan ends before every callback. A separate waiting list receives
registrations made by the callback. Retained waits merge into that
list in scope and insertion order, preserving the new callback on ties.

| Rust in arrival.rs | K counterpart | Owner and publication |
|---|---|---|
| Registrar::payload_record | rc_arrival_payload, rc_registration_set, rc_payload_issue | Registration grants a lease in the producer's store after the size check. |
| Registrar::geometry_capacity | rc_asset_stride, rc_asset_capacity, rc_registration_set | Registration reserves zeroed vertex and index mirrors in the geometry store. |
| Registrar::pending_pictures, Pending, sync_pending | rc_hook_install, rc_hook_pending, rc_arrival_changes | The registration stores event 1. The host supplies the producer and empty Changes loan. |
| Waiting, Shelves, Waits::scopes, contains, push | RcWaiting, rc_shelf_slots, rc_shelf_find, rc_wait_matches, rc_records_wait_for_ready | K indexes packed scopes and links callback slots. Rust holds the Rc and captured closure in each slot. |
| Records::wait_for_ready, cancel_wait, Waits::forget, retire | rc_records_wait_for_ready, rc_shelf_resume, rc_cancel_wait | The shelf owner coalesces by producer, scope and Rc equality, then releases each cancelled callback. |
| Waits::ready, sync | rc_shelf_walk, rc_shelf_request, rc_wait_action, rc_shelf_resume, rc_wait_drain | K orders requests. Rust invokes readiness and producer callbacks. Callback registrations belong to the next drain. |
| Records::inspect_picture_records | store draw iteration | Host lends each typed Record to the visitor. |
| Renderer::asset_ready | rc_asset_publish | Renderer advances its epoch without a write. |
| Renderer::write_vertices | rc_token_owner, rc_vertices_range, rc_asset_publish | Geometry retains ranges. Renderer publishes mirror charges after success. |
| Renderer::write_indices | rc_token_owner, rc_index_plan, rc_geometry_write, rc_asset_publish | Geometry owns the index mirror and cached bounds. |
| Renderer::write_payload | rc_token_owner, rc_payload_named, rc_asset_publish | Store validates the live lease. Renderer charges the successful payload write. |
| Renderer::pending_scopes | rc_renderer_pending_scopes | Shelf owner reads ordered waits without polling. |
| RetainedDraw, Renderer::pending_buffers | RcRetainedDraw, store and pose loans | Caller owns cloned Owner, Record, pose pair and payload snapshot. |
| Renderer::seed_wait_snapshot | rc_arrival_snapshot | Debug-only ordered lookup requests a pose or draw write through the store. |

## Evidence and boundaries

The standalone script uses the lead's production join in GROUPS.tsv
order and a disposable overlay. It compares both default suites with
stock and runs the two ignored arrival laws separately. The check
records the missing-Bun registration failure only if both runs fail
with that exact diagnostic and Bun is absent. See NOTES.md about
the inventory mismatch. The ledger uses the brief's physical counts.

Use `./check.sh smoke` for the pinned differential, `./check.sh focused`
for the arrival Rust tests and reduced arithmetic comparison, and
`./check.sh sweep` to refresh changed mutation receipts. The full
`./check.sh` also tests real sibling imports, the two default suites
and the exhaustive shelf laws. The lead invokes the group with RC_JOIN_CHECK=1 and
supplies its own combined integration. The shelf index is private to
its owner. Its exported operations expect the matching header, pool
and complete backing from that session. Nodes cost six u64 words per
scope. There is no raw pointer or type ID in the K data.

The row remains partial. Rust owns arbitrary captured closures,
Rc identity and drop, typed Record and Owner loans, dispatch across
producer calls, snapshot cloning, mirror backing and the panic
boundary. The registration and lease operations use the shared
provider adapters. The snapshot selector is used in debug builds.

Scaffolding counts exclude generated bindings and vectors. The
adapter has 341 Rust lines in oracle/adapter and 70 Python lines
in prepare.py. The Rust probes, references and benchmark have 519
lines. K tests have 347 lines. The remaining local Python drivers
have 589 lines and check.sh has 29. These counts are excluded from
the ported source totals.
