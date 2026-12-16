# Dependencies on owners outside render-core

These are the contracts needed by the partial rows at the Update 6
inventory. Paths below are relative to game/render-core/src. A row
can wait on several owners. The line totals overlap.

## Provider status

All ten contracts below have a published provider at 31a620780c.
[Staging and use](EXPORTS.md#upstream-interfaces-at-31a620780c) lists
the modules. The [snapshot](shared/vendor/sources.json) includes
the upstream checks. Its 35 tests passed on all four arms.
Original consumer requirements and weights follow. The provider
delivers code and types. Integrating the live owner pool, typed
change loans and device stream still belongs to their consumers.
No contract is marked adopted merely for arrival.

## game/core · Owner

A stable value with entity generation or instance identity. Equality, total ordering, clone, release and access to its live scope key must agree across jobs.

6010 lines across 13 paths

- `order.rs`
- `poses.rs`
- `producer/sync.rs`
- `records.rs`
- `records/seams.rs`
- `renderer.rs`
- `renderer/pose_map.rs`
- `renderer/sync.rs`
- `renderer/world.rs`
- `report.rs`
- `rows.rs`
- `spatial.rs`
- `spatial/store.rs`

## gpu/device · Handle

Typed index and generation with validation, release, replacement, and device lifetime for buffers, textures, views, shader modules, pipelines and bind groups. The wire pair alone does not prove liveness.

5299 lines across 11 paths

- `buffers.rs`
- `frame.rs`
- `gpu.rs`
- `gpu/emit.rs`
- `gpu/msaa.rs`
- `gpu/named.rs`
- `gpu/pipelines.rs`
- `layers.rs`
- `phases.rs`
- `pixel.rs`
- `zero_base.rs`

## game/core · Sim

An immutable read transaction with identity, lifetime, revision, serial, tick, changed and marked pages, pose ranges, world and view look cursors and presentation state. Reject stale loans and allow retry after a failed producer.

3967 lines across 7 paths

- `frame.rs`
- `frame/report.rs`
- `producer/sync.rs`
- `renderer.rs`
- `renderer/sync.rs`
- `renderer/world.rs`
- `report.rs`

## game/core · Camera

A loan of camera pose, lens and rig history, with exact f32 bits and the lifetime of the view. Supply constructor and update for this non-exhaustive type.

3966 lines across 7 paths

- `buffers.rs`
- `frame.rs`
- `frame/report.rs`
- `pixel.rs`
- `renderer.rs`
- `renderer/sync.rs`
- `renderer/world.rs`

## gpu/device · Command

A K-owned command stream with typed descriptor and byte-range loans, resource creation, writes, draws, destruction, finish and cancellation. Keep the matching Frame and byte arena alive through submission.

3882 lines across 8 paths

- `frame.rs`
- `gpu.rs`
- `gpu/emit.rs`
- `gpu/named.rs`
- `gpu/pipelines.rs`
- `layers.rs`
- `pixel.rs`
- `zero_base.rs`

## game/core · LookChange

A scoped loan of the owner, look id and typed change. Read changed values directly, pass through restarts and expose the corresponding Looks row for the search control.

3137 lines across 6 paths

- `producer.rs`
- `producer/sync.rs`
- `renderer.rs`
- `renderer/sync.rs`
- `renderer/world.rs`
- `rows.rs`

## game/data · SortScratch

Reusable stable key sort and destination permutation with the same tie order and allocation behavior for a warmed renderer.

2702 lines across 4 paths

- `phases.rs`
- `renderer.rs`
- `renderer/sync.rs`
- `renderer/world.rs`

## gpu/device · ShaderKey

The 32-byte key, construction, equality and validation against device shader modules, with stable selection on rebuild.

1993 lines across 4 paths

- `gpu/pipelines.rs`
- `keyed.rs`
- `pixel.rs`
- `renderer.rs`

## game/data · Data::shape

An ordered descriptor of reflected field names, offsets, widths and scalar types. Lend the declared order to snippet packing and report unknown or swapped fields.

309 lines across 1 paths

- `snippet.rs`

## game/store · Component::LISTED

A registered component type witness for Place and a listed query that carries the same store schema identity as the components macro.

16 lines across 1 paths

- `looks.rs`
