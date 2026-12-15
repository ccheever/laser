# Spatial queries in K

Planned interface. See coverage.csv for implementation status. Functions in
the table use the prefix `game_space_`. Rust is the reference and test driver.
Each world owns its live rows, index, scratch, counters and generations.
Results copy entity handles and values. A read never grants mutation rights.
Only component data belongs in a save. A load invalidates derived membership.

| Rust public API | K counterpart | Owner |
|---|---|---|
| Extent.half, Layers.0, Layers::ALL, Offset.0, list | SpaceRow half, layers, 0xffffffff, offset and component layout | world, optional offset |
| Grid::{CELL,COARSE,OFFSETS}, register, offsets | SpaceGrid size, coarse, offsets and register | checked world configuration |
| Spatial, of, Spatial::rebuilt_equals | SpaceIndex, refresh, rebuilt_equals | world publishes derived view after marked rows |
| Capability name, checkpoint, restore, save, load, checkpoint_cost, as_any, as_any_mut | typed world, checkpoint, restore, save, load, zero derived cost | world, no dynamic downcast |
| Work, work, reset_work, View::work | SpaceWork, work, reset_work | index owns rows, moved, cell_edits, rebuilds, compared, shifted, growth_bytes, capacity_growths, keys, queued_keys, cells, probes, laid, fallback_cells, entries, runs, selected, pruned, exact, crowded, crowded_cell |
| Seed, inject | test mutations in Rust discriminant order | tests alone alter behavior |
| Filter::ALL, layers, except | SpaceFilter every, mask and excluded handle | request value |
| View::reader, Reader::get, admit_world_pose, resource, query | immutable world, row, pose, resource, query reads | world lends component values |
| Aabb min/max, Round::{Outward,Nearest,Padded}, Aabb::of, of_offset, placed | SpaceBox3 lo/hi, modes 0/1/2, pose and matrix with zero or explicit offset | value |
| Aabb::intersects, contains, View::bounds | meet, contains, bounds | derived entry by generation |
| Within(center,radius,filter), InBox(min,max,filter), Nearest(point,max,k,filter), RayRequest(origin,direction,max,filter), Ask::filter, touched | SpaceRequest kind, vectors, limit, k, filter, query | caller supplies immutable batch |
| View::candidates, candidates_into, candidates_each | query in candidate mode | K orders unique handles by row |
| within, within_into, within_each, in_box, in_box_into, in_box_each | query in sphere and box modes | K owns scratch and result spans |
| nearest, nearest_into, nearest_each, Near(entity,distance) | query in nearest mode, SpaceAnswer | K keeps k ordered by distance then index |
| ray, ray_into, ray_each, ray_first, ray_first_each, Hit(entity,distance,point,normal) | query in ray and first modes, SpaceAnswer | K clips, orders and checks narrowing |
| OverlapGrid::default, clone, neighbors, query, remove, update | SpaceOverlap, neighbors, query, remove, update | grid owns envelopes and both directions of edges |

Primary baseline planned before measurement. Alternate optimized K and Rust
on matched box placements, checking results, elapsed time and process peak RSS.

From the lane root in Bash run `source "$PWD/lane-env.sh"`, then
`bash laser/examples/exact3/game/spatial/check.sh`. The script joins the
sources in order and builds the test-only oracle/main.rs against generated
bindings. The oracle/clang launcher drops the requested lld linker because
it cannot read this SDK's arm64e.x1 TAPI files. Apple clang retains sanitizer
and optimization flags. The script uses llvm-ar for deterministic archives.
