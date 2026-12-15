# Spatial queries in K

K accepts a typed projection of the world and owns the spatial index for
one batch. The table gives the correspondence, including interfaces still
waiting for the engine. Function names use the prefix `game_space_`.
See coverage.csv for the evidence and remaining work per file.

| Rust public API | K counterpart | Owner |
|---|---|---|
| Extent.half, Layers.0, Layers::ALL, Offset.0, list | SpaceComponents and project, default mask 0xffffffff | world, optional offset |
| Grid::{CELL,COARSE,OFFSETS}, register, offsets | SpaceIndex size, coarse, offsets and register | checked world configuration |
| Spatial, of, Spatial::rebuilt_equals | SpaceIndex and set. Full rebuild comparison remains Rust | world publishes derived view after marked rows |
| Capability name, checkpoint, restore, save, load, checkpoint_cost, as_any, as_any_mut | No engine binding. Derived arenas end at batch exit | world, no dynamic downcast |
| Work, work, reset_work, View::work | SpaceIndex counters for this batch. Engine meter remains Rust | K reports rows, moved, edits, cells, probes, laid, fallback, entries, selected, pruned, exact, crowded and crowded_cell. Remaining figures need the engine or allocator |
| Seed, inject | Rust debug hooks and independent K source mutations | tests alone alter behavior |
| Filter::ALL, layers, except | SpaceRequest every, mask and excluded handle | request value |
| View::reader, Reader::get, admit_world_pose, resource, query | Projected rows only. Heterogeneous reader still in Rust | world lends component values |
| Aabb min/max, Round::{Outward,Nearest,Padded}, Aabb::of, of_offset, placed | SpaceBox3 lo/hi, modes 0/1/2, pose and matrix with zero or explicit offset | value |
| Aabb::intersects, contains, View::bounds | meet, contains, bounds | derived entry by generation |
| Within(center,radius,filter), InBox(min,max,filter), Nearest(point,max,k,filter), RayRequest(origin,direction,max,filter), Ask::filter, touched | SpaceRequest kind, vectors, limit, k, filter, query | caller supplies immutable batch |
| View::candidates, candidates_into, candidates_each | query in candidate mode | K orders unique handles by row |
| within, within_into, within_each, in_box, in_box_into, in_box_each | query in sphere and box modes | K owns scratch and result spans |
| nearest, nearest_into, nearest_each, Near(entity,distance) | query in nearest mode, SpaceAnswer | K keeps k ordered by distance then index |
| ray, ray_into, ray_each, ray_first, ray_first_each, Hit(entity,distance,point,normal) | query in ray and first modes, SpaceAnswer | K clips, orders and checks narrowing |
| OverlapGrid::default, clone, neighbors, query, remove, update | SpaceEdge, neighbors, query, disconnect, retained, envelope and connect. graph_copy clones both offset stores | grid owns envelopes and both directions of edges |

## Native interface

`project` checks extents, transforms local offsets and half extents and
applies the all-layers default. The caller supplies the current pose or
world matrix. `batch` reads two little-endian byte slices. A 36-byte
initial row holds index, generation, mask and six f32 corner coordinates.
One 52-byte request holds a kind, two xyz vectors, optional maximum
(0xffffffff means absent), k, every, mask and an excluded index and
generation. A sphere always supplies its radius.

| Kind | Meaning | Published u32 words after the count |
|---|---|---|
| 0, 1 | Within, InBox | index and generation |
| 2 | Nearest | handle and distance |
| 3, 4 | Ray, first hit | handle, distance, point and normal |
| 5, 6 | Nearest and ray candidates | handle |
| 7, 8 | Remove or upsert the row at byte 4 | no output |
| 9 | Refit a graph envelope, row at byte 4 and margin at byte 40 | no output |
| 10 | Neighbors of the index at byte 4 | neighbor indices |

A graph starts empty and uses 9 to insert, 7 to remove, 1 to query and
10 to read edges. One edge represents both directions. The state owner
allocates rows, handle directory, cell buckets, dense slots, memberships,
free list, edges, visit stamps and selection scratch in K. Arenas drop
on exit. The output slice belongs to the caller. Only the written prefix
is committed. The progress record reports completed requests, words
written and words left. Code 1 means grid error, 2 framing or kind,
3 to 7 invalid query, 8 narrowing overflow, 9 storage refusal, 10 short
output and 11 invalid row or margin. Projection uses 12 for extent and
13 for nonfinite corners. Retry by replaying with adequate output.

The current compatibility patch replaces geometry, grid arithmetic and OverlapGrid.
Rust still owns the live ECS and the integrated traversal. The K query
engine runs separately against Rust vectors. The work counts of its
chained grid, bounded selection and fallback differ from the Rust search.
No full-crate integration or performance equivalence is claimed.

## Membership and replay boundaries

`runs.lsrk` owns packed segments by layer mask. It orders the directory,
grows a segment, reshapes a box, fills a gap from the tail and saves
empty buffers for the next mask. These arenas live for a single trace.
The native comparison applies one edit at a time. The three-arm replay
coalesces contiguous operations only when the oracle reports the same
costs and no allocation or mask transition. Each insert still writes an
item. Each removal checks the identity moved into the gap. Allocation
counts describe the logical growth policy of the reference vectors.
They do not measure the allocator used by K. The main batch still
stores linked memberships and reports its own counters.

The Rust harness captures outputs before testing K. It keeps private
member operations in the original module and inserts observers into
copies of the callers under scratch. Large worlds run through the native
ABI only. No allocation, engine checkpoint or traversal cost guarantee
is inferred from equality of the answers.

## Reproduction

Source the lane environment and run `bash check.sh` here. The script
builds the reference offline, instruments test callers in scratch,
replays disjoint worlds and script ticks with up to four workers and
writes evidence.json after successful checks. The graph adapter adds 65 lines. The geometry adapter is
a 729-line patch with 203 added lines. The separate harness totals
1530 lines excluding generated files and bindings. The launchers use
llvm-ar, Apple clang, disabled contraction and an 8 MiB Wasm stack.
`bash check.sh bench` is a single smoke workload for offset boxes.
Raw observations and limitations are in research.md.


Run with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR
and RUST_TREE set. Set LASER_COMPILER_PIN for a separate toolchain.
`bash check.sh k-only` needs no Rust tree. The integrated graph stores
eleven words per entity index and a reusable slice of neighbor indices.
A short loan returns the required size before changing either buffer.
The caller lends storage and visits one entity at a time. K controls
the order, envelope retention, edge edits, clone and progress.

The 97-line membership adapter keeps the exact private Rust declarations
required by the unit tests. K returns search positions, reserve requests,
movement spans and a sorted permutation. Rust provides storage for the
live borrowed slices and calls each requested visitor. The three original
private tests run unmodified in the integration build.

The 121-line cell adapter maps K slots back to borrowed Members.
`table.lsrk` owns the open-addressed and dense lookups, growth, removal,
relaying, order and comparison logic used by the live interface.
The batch API keeps its independent chained representation.
