# Spatial physics exports

The update 6 module interface lives in `shared/body.lsrk`. Import the
record and each function you call directly from that file. The public
layout is fixed. A different layout will have a new name.

| Name | Contract |
|---|---|
| `P3BodyRow` | One spatial body. The low 32 bits of `id` are the entity index and the high 32 bits are its generation. Pose, target, mass, forces, saved velocities and working motion use named scalar fields. The optional angular momentum has three f64 components. Other physical values use f32. |
| `p3_body_create(loan, columns, gravity)` | Return an independent row with absent inputs replaced. Bits 0 through 4 select rigid, saved velocity, force, mass and target. The mask must be at most 31. Gravity is the default scale supplied by physics-core. This step precedes pose, parent and inertia validation. |
| `p3_body_store(edit rows, row)` | Replace the same id in place or append once. False reports refused growth. Store validated bodies only. |
| `p3_body_find(rows, id, mode)` | Return the slot or `rows.len` on a miss. Mode 0 accepts any motion, 1 kinematic, 2 dynamic. Higher values violate the precondition. |
| `p3_body_edit(edit rows, slot, row)` | Requires a live slot. Refuse a different id without writing. Otherwise replace the row. |

The caller creates and owns `Arena[P3BodyRow]` within a K invocation.
On Wasm only an enclosing operation taking host values may be exported.
The public record stores the axis classification as 0 free, 1 steady or
2 singular. The validated target, held momentum, endpoint motion and wake
indicators use 0 or 1. An input target's active code is checked during read.

Run `./shared/check.sh` from the 3D directory for the direct module graph.

## Geometry and part selection

Import the following from `shared/geometry.lsrk`. Use separate arenas for
local and placed frames. Keep the sealed shape table live while the rows
refer to it. Each row carries a collider key including its generation.

| Name | Contract |
|---|---|
| `P3GeometryRow` | The centre, three basis vectors, radius, half extents, shape ordinal and part count travel with the tag. Kinds 0 through 4 denote empty, rounded, box, hull and mesh. |
| `p3_geometry_create(frame, clusters)` | Set the count from the kind and the sealed cluster count. Requires kind at most 4. |
| `p3_geometry_find(rows, key)` | Locate the collider or return the length. |
| `p3_geometry_store(edit rows, frame, clusters)` | Append a new frame or replace an existing collider. Return false if growth fails. |
| `p3_geometry_move(edit rows, slot, frame)` | Require a live slot, refuse any identity change and preserve dimensions and count while changing the placement. |

Import `P3WalkCursor`, `P3WalkItem`, `P3WalkPlan` and the following functions
from `shared/part_walk.lsrk`. Import `P3GeometryRow` directly from its
defining file too. `p3_walk_plan` decides grid loading, recording and full
enumeration for ordinary and indexed walks. `p3_walk_begin` creates a
cursor from two frames. `p3_walk_next` edits that cursor and returns a
possibly absent pair. The ordinal and end are u64. `p3_walk_cold` passes
through an ordinary cold cursor. `p3_walk_rediscovered` returns the
absent override code for ordinary walks.

## Contact workspace

Import the row and operations from `shared/scratch.lsrk`. The enclosing
K caller owns three separate arenas of u32. Each lease holds two sets of
xyz points and one set of eight-word witnesses. The immutable table
borrow stays separate. The public row contains no pointers.

| Name | Contract |
|---|---|
| `P3ContactScratch` | The u64 owner key, per-arena record capacity, capacity limit, and accumulated u64 node, triangle and region counts. |
| `p3_scratch_create(key, limit)` | Make an empty lease. A limit of zero forbids growth. At most 536,870,911 records fit the u32 witness word count. |
| `p3_scratch_find(rows, key)` | Return the matching slot or the length. |
| `p3_scratch_store(edit rows, row)` | Replace the same owner or append. The capacity must fit the limit. A failed append returns false. |
| `p3_scratch_grow(edit row, edit poly, edit buffer, edit hits)` | Grow to eight, then double up to the limit. At the limit return false without editing. On allocation failure discard the temporary buffers. Only success changes capacity. |
| `p3_scratch_charge(edit row, nodes, triangles, regions)` | Add three u32 charges to the counters together. Return false and preserve all three on overflow. |

Geometry and terrain contacts start with an empty lease and retry a
capacity refusal before publishing. Status 8 means the caller can retry
with a higher limit or more memory. Status 9 means a diagnostic counter
would overflow. Ignore the patch on either status. Capacity describes
the last operation. Only an enclosing K caller can retain the buffers.

## Broad-phase proxies

Import these items from `shared/proxy.lsrk`. Resolve `key` against the
local and placed geometry tables and the input snapshot. Resolve
`root` against the body table. Keep each table in the same snapshot.

| Name | Contract |
|---|---|
| `P3ProxyRow` | Child and root keys with generations, collider presence and both masks, friction, restitution, rolling arm, core reach and the working axis-aligned bounds. |
| `p3_proxy_create(loan)` | Normalize missing collider masks to zero. The presence code must be 0 or 1. |
| `p3_proxy_find(rows, key)` | Find a child or return the length. |
| `p3_proxy_store(edit rows, loan)` | Normalize and publish a replacement or append. Allocation refusal returns false. |
| `p3_proxy_bound(edit rows, slot, prediction)` | Update six endpoints only. Requires a live slot. A different child or root returns false with no edit. |
| `p3_proxy_material(friction, restitution)` | Check friction before restitution. Return 0 on success, 1 on nonfinite friction, 2 on a material range error including NaN restitution. |
| `p3_proxy_rolling(present, arm)` | Return 3 for nonzero resistance without a collider, 1 for nonfinite resistance, 4 for a negative arm, otherwise 0. |

Check material before borrowing rolling resistance. With the optional
column disabled the arm is zero. The proxy table accepts validated rows.
The masks are filter inputs borrowed from game/collide's collider.

## Part handles

Import `P3PartRow` and the following functions from `shared/part.lsrk`.
The key identifies a placed geometry in one snapshot. A part is a
borrow of that frame with an ordinal. Keep the frame and backing table
live while using the handle.

| Name | Contract |
|---|---|
| `p3_part_create(key, kind, ordinal)` | Preserve the u64 ordinal. Kind uses the Geometry codes 0 through 4. |
| `p3_part_index(part, clusters)` | Convert only a valid ordinal to u32. Empty frames have no parts, other non-mesh frames have one. Mesh counts are sealed cluster counts. Return 0xffffffff for a miss. |
| `p3_part_find(rows, key, ordinal)` | Find a frame and ordinal together. A miss returns the length. |
| `p3_part_store(edit rows, part, clusters)` | Reject an absent part, otherwise update or append. |
| `p3_part_select(edit part, ordinal, clusters)` | Change the ordinal only if it selects a live part in this frame. |

## Contact patches

Import `P3PatchPoint` and `P3PatchRow` from `shared/patch.lsrk`.
The row owns the normal, up to four ordered pairs of positions and
feature numbers, a degradation flag and an optional lower bound. Both
flags use 0 or 1. The normal points from collider A to collider B.

| Name | Contract |
|---|---|
| `p3_patch_create(a, b, ai, bi, nx, ny, nz)` | Create a cleared patch with the ordered collider keys, local ordinals and normal. |
| `p3_patch_point(row, slot)` | Read a live witness. The slot must be below the count. |
| `p3_patch_append(edit row, point)` | Append in order or return false at four points. |
| `p3_patch_find(rows, a, b, ai, bi)` | Match all four fields or return the length. |
| `p3_patch_store(edit rows, row)` | Replace the matching snapshot or append. Return false on allocation refusal. |
| `p3_patch_pick(row, keys)` | Choose the first minimum among the live ordered depth keys. Empty input returns the count. |

## Solver bodies

Import `P3BodyRow` from `shared/body.lsrk` and `P3GatherLedger` with
these functions from `shared/solver_bodies.lsrk`. The solver owns its
arena and keeps the ledger across attempts. A scatter uses solver
slots, which can hold repeated body keys.

| Name | Contract |
|---|---|
| `p3_gather_create()` | Start with zero successful gathers. |
| `p3_solver_gather(edit work, edit rows, body)` | Append even a duplicate. Requires motion 0 through 2. On allocation refusal or counter overflow neither length nor work changes. |
| `p3_solver_find(rows, start, id)` | Find the next exact key from the given slot through the end. The start may equal the length. A miss returns the length. |
| `p3_solver_write(edit rows, slot, body)` | Replace a live slot only on full key equality. Requires motion 0 through 2. |
| `p3_solver_dynamic(rows, slot)` | Test motion kind 2 at a live slot. |
| `p3_solver_clear(edit rows)` | Return the previous length and clear the rows. |
| `p3_gather_take(edit work)` | Read and reset the count independently of the arena. |

## Derived slots

Import `P3ProxyRow` from `shared/proxy.lsrk` and `P3DerivedSlot`
and its operations from `shared/slots.lsrk`. The low 32 bits of a key
address the slot. A slot with no collider can still hold a body.
Only occupied slots have readable proxy fields.

| Name | Contract |
|---|---|
| `p3_slot_create(loan)` | Build an occupied slot with normalized masks. Requires presence 0 or 1. |
| `p3_slot_live(slots, index)` | Check occupancy. Missing and out-of-range indices are false. |
| `p3_slot_find(slots, key)` | Check the whole key including generation or return the length. |
| `p3_slot_store(edit slots, loan, limit)` | Enforce the exclusive child and root index limits, grow with holes and replace the addressed slot. Return false and roll back any appended holes on refusal. |
| `p3_slot_remove(edit slots, index)` | Clear one occupied slot by index. A second removal returns false. |
| `p3_slot_next(slots, start)` | Find the first occupied index at or after start, or the length. Start may equal the length. |
| `p3_slot_trim(edit slots, limit)` | Keep the extent if it fits. Otherwise compute the last live index plus one, or zero. Shrink only when this fits. A result above the limit is the required capacity. |

## Drift sweeps

Import `P3SweepRow` and these operations from `shared/sweeps.lsrk`.
Each endpoint packs the generation above the 32-bit entity index.
The two part ordinals remain separate from the two solver slots.
The row carries restitution, approach XYZ and the physics/core
support code (0 through 3). The attempt owns this ordered arena.

| Operation | Contract |
|---|---|
| `p3_sweep_create(low, high, low_part, high_part, a, b, restitution, x, y, z, support)` | Take a snapshot. Requires a valid support code. |
| `p3_sweep_append(edit rows, row, bodies)` | Require valid support. Append only for two live slot indices. Return false on refusal. Preserve duplicates. |
| `p3_sweep_find(rows, low, high, low_part, high_part)` | Return the first full match or the length. |
| `p3_sweep_update(edit rows, slot, support)` | Require a live slot and valid support. Update only its code and return whether it changed. |
| `p3_sweep_clear(edit rows)` | Clear all entries and return the previous count. |

## Tree nodes

Import `P3TreeNodeRow` and its operations from
`shared/tree_nodes.lsrk`. Each row contains six bound components,
parent, left, right, height and first leaf. The tree owner retains
the free list and root. A stale row in a free slot is unreachable.

| Operation | Contract |
|---|---|
| `p3_node_create(words, at)` | Decode eleven consecutive words. The whole window must be readable. |
| `p3_node_store(edit nodes, slot, row)` | Replace a row or append exactly at the end. An append can fail. |
| `p3_node_find(nodes, slot, parent)` | Require parent equality to match. Return the length for a miss. |
| `p3_node_parent(edit nodes, slot, old, parent)` | Require a live index. Reparent only when the old parent matches. |
| `p3_node_load(edit nodes, words, count)` | Require an empty arena. Import the packed storage in index order, two nodes per 25 words. Leave the arena empty on refusal. |

## Shape table ranges

Import `P3ShapeSpan` and these operations from
`shared/shape_spans.lsrk`. A span addresses one sealed table in
words. The table must outlive every borrower. Hulls (1) precede
meshes (2). Each list has zero-based ordinals.

| Operation | Contract |
|---|---|
| `p3_shape_span(kind, ordinal, start, length)` | Require a valid kind and positive length. |
| `p3_shape_append(edit rows, row, total)` | Require a valid kind. Check ranges, order and adjacency starting after the three header words. Return false on rejection or allocation failure. |
| `p3_shape_find(rows, hulls, kind, ordinal)` | Require a hull count within the row count. Return the matching index or the row count. Oversized ordinals are misses. |
| `p3_shape_reset(edit rows)` | Clear the directory and return the previous count. The table owner manages the underlying bytes. |

## Tree visitor operations

Import the two named visitors from `shared/tree_hits.lsrk`. Each
selects a private function with an editable slice. The return value
is a count. A full output that needed another write returns
0xffffffff without changing its contents.

| Operation | Contract |
|---|---|
| `p3_hit_id(other, slot, edit ids)` | Require a cursor within or at the end of the id loan. Emit the leaf id in traversal order. |
| `p3_hit_pair(id, other, moved, kept, bound, edit pairs)` | Require room for the existing pairs. Ignore self hits and smaller moved peers. Append pairs in source order up to and including the one that crosses the bound. |

## Incidence lists

Import `P3IncidentRow` from `shared/adjacent.lsrk`. Each arena
holds one index's entries in sorted order. For these comparisons,
use the provider's EntityKey convention with index in the upper
word and generation in the lower. Each entry retains both parts.

| Operation | Contract |
|---|---|
| `p3_incident_row(owner, a, b, low, high)` | The owner index must name one of the two endpoints. |
| `p3_incident_before(left, right)` | The owners must agree. Compare both full keys and then both ordinals. |
| `p3_incident_lower(rows, row)` | Return the lower bound, including the end position. |
| `p3_incident_find(rows, row)` | Return the first matching index or the length. |
| `p3_incident_edit(edit rows, row, live)` | Insert once or remove the whole equal run. Roll back on allocation refusal. |

## Changed motion paths

Import `P3ChangedPath` and these operations from
`shared/changed_paths.lsrk`. Retain every motion until the
receiver has gathered both the old and new paths.

| Operation | Contract |
|---|---|
| `p3_path_create(words, at)` | Read a complete seven-word window. The entity index precedes low and high XYZ bounds. |
| `p3_path_append(edit rows, path)` | Append in discovery order or return false on refusal. |
| `p3_path_find(rows, start, id)` | Search from start through the end. Start can equal the length. Return the length on a miss. |
| `p3_path_write(edit rows, slot, path)` | Require a valid slot and replace only the same entity index. |
| `p3_path_clear(edit rows)` | Clear the paths and return their previous count. |

## Solver row directory

Import `P3SolverEntry` and its functions from
`shared/solver_rows.lsrk`. The row index links the ordering data
to its anchors, point state and impulses. Endpoints are gathered
body slots. The comparison keys use the provider's index-high
convention. Store both subshapes in order in `parts`. Keep the
signed bucket's bits intact.

| Operation | Contract |
|---|---|
| `p3_entry_create(a, b, is_joint, bucket_bits, low, high, parts, joint)` | Require a 0 or 1 joint tag. |
| `p3_entry_append(edit rows, row, bodies)` | Require a valid tag. Check both slots before appending. A refusal leaves the length unchanged. |
| `p3_entry_find(rows, start, key)` | Start at or before the end with a valid tag. Find a joint by its entity key or a contact by both endpoints and both subshapes. A miss returns the length. |
| `p3_entry_bucket(edit rows, slot, bits)` | Update a valid slot and return whether the bucket changed. |
| `p3_entry_clear(edit rows)` | Clear the directory and return its previous count. |

## Narrow dispatch

Import `P3Narrow`, `p3_narrow_create(terrain)` and
`p3_narrow_route(config, end, a, b)` from `shared/narrow.lsrk`.
Retain the configuration for the attempt. The terrain owner supplies
the surface end for each key. Pass a value above one for no surface.
The two geometry tags must be in 0 through 4.

| Result | Operation |
|---|---|
| 0 | Ordinary contact, including the unit implementation |
| 1 | Source contact on the first mesh |
| 2 | Source contact on the second mesh with the returned patch flipped |
| 3 | Empty patch for two terrain meshes |

## Region visitors

Use `shared/regions.lsrk` to keep the per-triangle rank separate
from the bound across triangles. Supply the gap after the physics
core's downward rounding and pass the grant's presence and time.

| Operation | Contract |
|---|---|
| `p3_region_begin()` | Start a `P3RegionRank` with no winning axis and both values at negative infinity. |
| `p3_region_offer(edit best, index, gap, present, time)` | Require an index below 0xffffffff. Prefer more time, then more gap. A missing grant ranks at negative infinity. Keep the earlier winner on a full tie. Return whether the winner changed. |
| `p3_region_clear()` | Start a `P3RegionBound` with no constraint (state 0). |
| `p3_region_visit(edit bound, present, time, x, y, z)` | Require state 0 through 2. Ignore positive infinity. Block for missing or nonpositive time (state 1), otherwise keep the minimum positive grant (state 2). Return whether the normal was assigned. A zero axis can be replaced even on a blocked bound. |

## Solver contact maps, pending removals and observations

Import these three records and their operations from
`shared/ledger.lsrk`. The solver owns the three arenas for the
attempt. The physics/core provider retains the values. Borrow slot
indices only for the lifetime of the corresponding column. A missing
optional value or hint uses 0xffffffff. Compare packed entity keys
with the index above the generation. Store the first subshape
above the second one.

| Operation | Contract |
|---|---|
| `p3_prior(low, high, parts)` | Form a `P3PriorContact` in provider sort order. |
| `p3_prior_insert(edit prior, key)` | Insert in order, coalescing equal keys. Return false on allocation refusal. |
| `p3_prior_removed(edit prior, rows)` | Keep only keys absent from the sorted live map. Return the new length. |
| `p3_map_row(key, meta, impulse, old_impulse, meta_hint, impulse_hint)` | Construct a `P3MapSlot`. The new impulse slot is mandatory. |
| `p3_map_insert(edit rows, row)` | Require a new impulse slot. Return the existing or inserted position. A retained face leaves a solved entry unchanged. Failure returns the length. |
| `p3_map_find(rows, key)` | Find the full key or return the length. |
| `p3_map_impulse(edit rows, slot, impulse)` | Update a live locator to a valid impulse slot and report a change. |
| `p3_map_dirty(before, after)` | Compare two loans of twelve impulse words, including the signs of zeros. |
| `p3_observation(low, high, present)` | Form a `P3ObservedPair`. |
| `p3_observe(edit rows, pair)` | Append in encounter order or return false. |
| `p3_observed_find(rows, start, low, high)` | Start at or before the end. Return the next full match or the length. |
| `p3_observation_action(pair, was, discontinuous)` | Return 0 unchanged, 1 began, 2 ended or 3 ended then began. Renewal preserves the membership count. |

## Sealed triangle meshes

Import `P3MeshView` and its operations from `shared/mesh_view.lsrk`.
The data owner holds the immutable word store. A view describes
the layout of an already sealed mesh and its extent. Mesh sealing
is still responsible for topology and finite vertex checks.

| Operation | Contract |
|---|---|
| `p3_mesh_open(words, ordinal, start, length)` | Check the range, counts, footprint and node count. A zero returned length means an invalid layout. Offsets include start. |
| `p3_mesh_lookup(meshes, ordinal)` | Find the requested ordinal or return the length. |
| `p3_mesh_bind(edit meshes, view)` | Require a successful open. Replace the ordinal or append. Return false on refusal. |
| `p3_mesh_cluster_root(view, words, cluster)` | Borrow the same store with a valid view. Return the root word offset or the store length. |
| `p3_mesh_incident_at(view, words, vertex, position)` | Borrow a valid view. Return the triangle ordinal or 0xffffffff outside the incident list. |

### Source patches, batch views and wide offsets

Import the following operations from `shared/source_views.lsrk`.
The existing `P3MeshView` and `P3ShapeSpan` records keep their
original definitions. The shape owner retains the directory and
the sealed words during every read.

* `p3_source_open(words, ordinal, start, length, visible)` checks
  the full source footprint including every ghost. The one visible
  cluster has `2 * visible - 1` nodes. Incident triangles still
  index the full table. A zero length signals refusal.
* `p3_mesh_batch(words, spans, hulls, edit dst)` takes a validated
  contiguous Shapes3D directory. It reads the mesh suffix in ordinal
  order once and checks each cluster's root and end. On success it
  writes all views and returns the mesh count. On refusal it returns
  u32::MAX and leaves the destination unchanged. Use the source
  constructor separately for temporary patches.
* `p3_seal_offsets(vertices, faces)` returns `P3SealOffsets`. The
  five u64 positions are relative word offsets of triangle indices,
  incidence, clusters, nodes and the exclusive end. Vertices start
  at word 11. The normal and neighbor triples follow the triangle
  triples in two more arrays. Each occupies three words per face.
* `p3_seal_window(extent, index, need)` checks the entire request
  before returning its first contiguous span. `P3SealWindow` has
  a u64 segment number and a u32 offset and count. Directory entries
  use an absolute u64 start and length. Check the start against
  the store extent and the length against the remaining extent
  before adding a relative position. Use 1,048,576 elements per
  segment except the final segment. Use words for seals and bytes
  for serialized input. Advance by the returned count and request
  the remainder on the next segment. A nonempty request returning
  zero is invalid. This API specifies addressing. The full segmented
  seal writer and byte decoder still need implementation.

## Overlap delivery and caching

Import `P3Overlap` and the operations from `shared/overlaps.lsrk`.
Keep the incoming orientation for both visitors. The destination is
a flat loan of alternating first and second ids. The count is in pairs.

| Operation | Contract |
|---|---|
| `p3_overlap(first, second)` | Preserve traversal order. |
| `p3_overlap_find(rows, start, first, second)` | Start at or before the end. Return the first exact ordered match from there or the length. |
| `p3_overlap_cache(edit rows, row, bound)` | Retain at most one pair past the bound. Refuse on allocation failure. Continue visiting after overflow. |
| `p3_overlap_finish(edit rows, bound)` | Retain a fitting list and return true. Otherwise clear the list and return false. |
| `p3_overlap_emit(row, kept, edit dst)` | Require an existing count that fits the loan. Return the new count or 0xffffffff if the next pair cannot fit. |
| `p3_overlap_marked(row, left, right, kept, edit dst)` | Same count contract. Emit once if either endpoint is marked. |

## Derived links

Import `P3ChildLink` and `P3JointLink` from `shared/links.lsrk`.
Child links are physical indices. Joint references are full keys
with index in the high word. The Joint3D provider owns the value.

| Operation | Contract |
|---|---|
| `p3_child(root, child)` | Form one installation record. |
| `p3_child_append(edit links, link, limit)` | Check both indices against the exclusive limit and append in installation order. |
| `p3_child_next(links, start, root)` | Search from start through the end. A miss returns the length. |
| `p3_child_remove(edit links, root, child)` | Remove all exact matches, preserve order and return the removed count. |
| `p3_joint(entity, first, second, slot)` | Require a value slot below 0xffffffff. |
| `p3_joint_store(edit joints, link, limit)` | Check for a live slot, distinct endpoint keys and indices within the limit. Replace by full joint identity or append. Refusal preserves existing entries. |
| `p3_joint_find(joints, entity)` | Match the whole generation and index or return the length. |
| `p3_joint_remove(edit joints, entity)` | Remove the exact joint if present and keep its peers in order. |

## Solver feedback

Import `P3RollEntry` and these operations from `shared/feedback.lsrk`.
The dense roll array uses the solver row order. Each path is a
seven-word loan in the format of `shared/changed_paths.lsrk`.

| Operation | Contract |
|---|---|
| `p3_roll_entry(arm)` | Start with the supplied arm and zero spent impulse. |
| `p3_roll_append(edit rows, row)` | Append or return false on refusal. Preserve zero-arm rows. |
| `p3_roll_active(rows, slot, joint)` | Require an existing contact row with positive arm to return true. |
| `p3_roll_spent(edit rows, slot, x, y, z)` | Write the new spent vector to an existing slot. Return whether its numeric value changed. |
| `p3_roll_clear(edit rows)` | Clear the entries and return the old count. |
| `p3_paths_send(paths, indexed, keep, edit dst)` | Require whole paths and an existing prefix that fits. Skip inactive receivers. Otherwise append in order or return 0xffffffff before writing. Return the total path count on success. |

The `Shapes3D.hulls` directory uses `P3ShapeSpan` kind 1. The
`TriMesh3D.nodes` range in `P3MeshView` starts at `node_at` and
contains `nodes` live preorder entries of eight words each.
The first six words are the bounds, followed by exclusive subtree
end and triangle id. A missing triangle uses 0xffffffff.

## Refresh, retry and neighbor selection

Import `P3WorkId` from `shared/worklists.lsrk`. Keep a separate
arena per list, sorted by physical index then generation.

| Operation | Contract |
|---|---|
| `p3_work_id(index, generation)` | Retain both u32 words. Supply zero generation for a physical index. |
| `p3_work_add(edit rows, id)` | Insert in order. Duplicates succeed without allocating. False leaves the list unchanged. |
| `p3_work_find(rows, id)` | Return the exact slot or the length. |
| `p3_work_drop(edit rows, index)` | Remove every generation at the index and return the count. |
| `p3_work_snapshot(src, edit dst)` | Require an empty distinct destination. On refusal it remains empty and the source stays live. |
| `p3_work_clear(edit rows)` | Release all entries and return the previous length. |
| `p3_neighbor(mode, id, other, marked)` | Mode 0 accepts all, 1 accepts larger indices, 2 also accepts unmarked indices. Other modes fail the precondition. |

## TriMesh3D incident triangles

`p3_mesh_incident_at(view, words, vertex, position)` in
`shared/mesh_view.lsrk` reads a vertex's sealed incidence row
in stored order. Positions start at zero. A missing or malformed
entry returns 0xffffffff. The view must have a nonzero length.

## Drift flights

Import `P3FlightRow` from `shared/flights.lsrk`. The three plane
columns hold normals paired with body slots. The turn keeps the
rate, momentum presence and all three f64 momentum components.
Missing fixed, anchor and carrier indices are 0xffffffff.

| Operation | Contract |
|---|---|
| `p3_flight_begin(rx, ry, rz, held, mx, my, mz)` | Initialize all fields with the supplied torque-free turn and no constraints. |
| `p3_flight_plane(edit row, x, y, z, other)` | Append one plane, preserving the row on overflow at three. |
| `p3_flight_store(edit rows, slot, bodies, row)` | Replace or append at the end. Validate active body slots before writing. Skipping a slot or passing a count over three violates the precondition. |
| `p3_flight_capacity(rows, i, j, limit)` | Return remaining advances after charging the larger count, floored at zero. Both slots must exist. |
| `p3_flight_clear(edit rows)` | Return the old count and empty the table. |

## Rediscovery after a changed path

Import `P3Candidate` from `shared/discovery.lsrk`. The candidate
and extra lists are independent arenas with full entity keys.

| Operation | Contract |
|---|---|
| `p3_discover(edit rows, low, high)` | Append an ordered pair from core. Preserve duplicates and delivery order. Refuse reversed and equal keys. |
| `p3_candidate_find(rows, start, pair)` | Return the first match from start, or length if missing. Start can equal length. |
| `p3_rediscover(edit extra, pair, local, tested, culled)` | Local 0 falls back to tested and culled membership. Local 1 means unchanged, 2 means expanded. Return bit 0 on insertion and bit 1 on expansion even for a duplicate. A refusal yields 4 alone. |
| `p3_discovery_clear(edit rows)` | Return the previous count and clear the list. |

## Physics3D kernel selection

Import `P3KernelCall` from `shared/kernel.lsrk` and keep one
per active workspace. Registration selects 0 ordinary or 1 mesh
windows. Use 2 only at explicit source entry.

| Operation | Contract |
|---|---|
| `p3_kernel_create(kind, rolling)` | Require kind 0 through 2. Store the rolling choice independently. |
| `p3_kernel_enter(edit call, subnormals, cached, current)` | Pass the result of the numerical check and the cached and current resource checks. Ordinary and windows accept either resource check. Sources require current resources. Return 0 on acquisition, 1 for numerical failure, 2 for missing resources, 3 for reentry. |
| `p3_kernel_leave(edit call, status)` | Require a live invocation, clear the walk and ground loans and return the supplied status unchanged. |

## Groups and solver operations

Import `P3BatchGroup` and `P3Pass` from `shared/batch_groups.lsrk`.
The group representation matches the six words emitted by
`p3_solver_groups`. Rows stay in lane order.

| Operation | Contract |
|---|---|
| `p3_batch_read(src, index)` | Read one group or return zero count for a missing or truncated group. |
| `p3_batch_append(edit groups, group, rows, packs, scalars)` | Accept one to four distinct in-range rows. Check a singleton against scalar capacity, others against pack capacity. Refusal preserves the arena. |
| `p3_batch_row(group, lane)` | Require a live lane and count at most four. Return its gathered row index. |
| `p3_batch_clear(edit groups)` | Empty the schedule and return the prior length. |
| `p3_pass(op)` | Map Prepare, Capture, Warm, Velocity, RelaxFirst, Relax, Refresh, Bounce in order from 0 through 7 to apply codes 0, 3, 4, 5, 6, 6, 2, 7. Prepare also needs code 1 after 0. Retain the original op for checking. |

## Joined pack, scalar point and shadow storage

Use `shared/batch_groups.lsrk` and `shared/pack_store.lsrk` after
the Rows and Packs production sources. These operations use their
existing nested work records in the joined K call. No arena loan
crosses the host boundary. The replay constructs the same join in
`oracle/shared.py`.

| Operation | Contract |
|---|---|
| `p3_pack_store(edit packs, slot, value)` | Borrow an arena of P3Packed. Require width at most four. Append at length or overwrite a slot, refusing widths below two, gaps and failed growth. |
| `p3_points_store(edit points, slot, value)` | Store P3RowWork by scalar slot, disallow gaps. |
| `p3_shadow_copy(edit rows, row, work, bodies)` | Retain the gathered row and initial work in P3ScalarCopy. Require at most four points. Check distinct live endpoints before allocation. |
| `p3_shadow_group(edit rows, edit bodies, group, op, limits)` | Preflight all gathered indices and endpoints. Apply the scalar pass to independent P3RowEnd values in lane order. Return scalar visits, or u64 max on invalid group. |

## Search event transfer

Import `P3SweepEvent` from `shared/events.lsrk`. Tags follow the
frozen declaration. The sweep slot is local to one search iteration.

| Operation | Contract |
|---|---|
| `p3_event_miss()` | Tag 0 with infinite time and no sweep slot. |
| `p3_event_impact(sweep, advances, at, nx, ny, nz, ax, ay, az, bx, by, bz, vn, k)` | Tag 1 retains both arms and all impact terms. |
| `p3_event_clamp(sweep, advances, at, nx, ny, nz)` | Tag 2 retains the clamp axis. Like an impact, require a slot below 0xffffffff. |
| `p3_event_offer(edit first, event, writable, remaining)` | Require both tags in range. Ignore misses, nonwritable endpoints at or past remaining time and ties. Return true on replacement. |

## Workspace, buffers and frontier

Use `P3Workspace`, `P3Buffers` and `P3StepSlot` from
`shared/workspace.lsrk`. A revision slot of 0xffffffff is absent.

| Operation | Contract |
|---|---|
| `p3_workspace(derived, buffers, solver)`, `p3_buffers()` | Construct the capability's three owner references and an invalidated buffer header. |
| `p3_workspace_take(edit state, edit buffers, since, rolling)` | Refuse reentry. Preserve the prior revision, preferring since to retry. Consume reopened after its caller reads it. |
| `p3_workspace_return(edit state, edit buffers, edit slots, accepted)` | Require an active loan. On error invalidate and restore the prior retry revision. Return accepted and release either way. |
| `p3_step_reserve(edit slots, count)` | Resize awake, visiting and body indices together. Return initialized words or u64 max on rollback. |
| `p3_step_set(edit slots, index, row)` | Replace an in-range row. |
| `p3_step_invalidate(edit buffers, edit slots)` | Clear the header and every stamp, retaining storage. |
| `p3_step_epoch(edit buffers, edit slots)` | Increment, invalidating on wrap and restarting at one. |
| `p3_frontier_mark(edit slots, ids, epoch)` | Validate the frontier then mark its members visiting. Epoch must be nonzero. |
| `p3_frontier_drain(edit slots, edit ids)` | Validate before removing visiting marks and clearing the frontier. Awake and gathered body slots survive. |

## Mesh, cold and uncertified keys

Import `P3FeatureKey` from `shared/feature_keys.lsrk`. Use separate
arenas for ordered sets and delivery logs.

| Operation | Contract |
|---|---|
| `p3_feature_key(low, high, i, j)` | Retain both entity comparison words and pack the two subshape ordinals with i first. |
| `p3_key_lower(rows, key)` | On a sorted arena return the first position greater than or equal to the full key. |
| `p3_key_insert(edit rows, key, scheduled)` | Insert into a sorted arena, returning 0 if scheduled or present, 1 on growth, 2 on refusal. |
| `p3_key_record(edit rows, key)` | Append to an unsorted log, returning 1 on first occurrence, 0 for a repeat and 2 on refusal. |
| `p3_key_find(rows, start, key)` | Search from start through the end, returning length on a miss. |
| `p3_key_clear(edit rows)` | Empty the arena and return its former length. |

## Triangle, convex and axis visits

Import `P3PartVisit` and `P3ShadowAxis` from `shared/visitors.lsrk`.
Slots below 0xffffffff identify the source part.

| Operation | Contract |
|---|---|
| `p3_visit_triangle(slot, ax, ay, az, bx, by, bz, cx, cy, cz)` | Retain all three placed f64 points in order. |
| `p3_visit_core(slot)` | Refer to the placed convex at slot. |
| `p3_visit_part(edit rows, part)` | Append one hit in visit order. Repeats are significant. |
| `p3_visit_corner(edge, end)` | Return the start or end of triangle edge 0 through 2 with wraparound. |
| `p3_visit_axis(axis, convex_edge, edit dst)` | Deliver a single axis or a convex side followed by its negative. Return vector count or zero on short output, without a partial write. |

## Solver order, batch ranges, velocities and poses

Import `P3RowOrder`, `P3BatchSpan`, `P3VelocitySlot` and
`P3PoseSlot` from `shared/solver_tables.lsrk`.

| Operation | Contract |
|---|---|
| `p3_motion_append(edit velocities, edit poses, velocity, pose)` | Require aligned lengths. Append both gathered entries or roll back on failure. |
| `p3_motion_velocity(edit velocities, index, velocity)`, `p3_motion_pose(edit poses, index, pose)` | Update a live slot in one column independently of the other. |
| `p3_order_append(edit order, words, index)` | Read a comparison row from the twelve-word comparison buffer, undo the sign-bit flip and retain the source row. Check extent, joint presence and source index before appending. |
| `p3_batch_range_append(edit ranges, span, rows)` | Append a contiguous nonempty range returned by core's pc_batch_range. Reject gaps, overlaps and ends beyond rows. |
| `p3_batch_complete(ranges, rows)` | Check that the last range ends at rows or both lengths are zero. |

## Impact and retained-face delivery

Import `P3ImpactEntry` and `P3FaceKeep` from `shared/publication.lsrk`.
Pass comparison keys with index in the high word.

| Operation | Contract |
|---|---|
| `p3_impact_append(edit rows, row)` | Retain impact input in submission order. |
| `p3_impact_words(rows, start, edit dst)` | Export all remaining entries in the twelve-word input layout of pc_impacts. Start can equal length. Return count or 0xffffffff if the output would be short. |
| `p3_face_test(persistent, front, prior_dot, initial_height)` | Test persistence, starting face and initial placement against the signed prior dot. |
| `p3_face_keep(edit rows, row, high_face, height, covers)` | For a covered final face with negative height, append the logical key and orient the normal. Return 0 skipped, 1 appended or 2 refused. |

## Known joint rows

Use a second arena of `P3JointLink` from `shared/links.lsrk` with
the operations in `shared/known.lsrk`. The provider retains the
matching Joint3D value column.

| Operation | Contract |
|---|---|
| `p3_known_find(rows, index)` | Search by physical index, returning length on a miss. |
| `p3_known_store(edit rows, link)` | Require a valid value slot. Replace any previous generation at that index or insert in order. Refusal preserves the table. |
| `p3_known_drop(edit rows, index)` | Remove the row at that physical index if present. |
| `p3_known_same(rows, index, current, present, entity, equal_value)` | Require current rows, matching live identity and provider value equality for a true result. |

## Sweep cache and search samples

Join `shared/search_calls.lsrk` with `search/cache.lsrk`. The
substep owns a 192-word table. The first 64 words are flight
versions and the rest are clear tags.

| Operation | Contract |
|---|---|
| `p3_cache_begin(edit words)` | Initialize a complete table, refusing a short slice. |
| `p3_cache_probe(words, sweep, a, b, carried_a, carried_b)` | Return 1 to search or 0 for an unchanged certified pair. |
| `p3_cache_certify(edit words, sweep, a, b, carried_a, carried_b, limit)` | Mark an unbounded miss only on a cacheable pair. An independent full-interval certificate can use the underlying mark operation. |
| `p3_cache_changed(edit words, body)` | Increment a cacheable body's version, skipping zero. |
| `p3_cache_reset(edit words)` | Invalidate the tags, leaving versions unchanged. |
| `p3_end_at(last, clock, time, dt)` | Return P3EndAt. Reuse the supplied final pair for next-plane trials. Otherwise ask pair_at for clock + (time + dt). |
| `p3_plane_sample(snap, first, second)` | Combine snap with both drift errors in source order at the requested sample time. |

## Index, fields and source names

Import `P3GridSlot`, `P3Fields` and `P3FeatureName` from
`shared/fields.lsrk`. The concrete index provider supplies its
own read result per mesh and cluster ordinals for an XZ window.

| Operation | Contract |
|---|---|
| `p3_fields()`, `p3_fields_begin(edit state, digest)` | Construct an empty header. At each attempt discard the cold pair and indicate whether the digest needs a rebuild. |
| `p3_grid_read(edit grids, slot, clusters)` | Append one provider index reference or 0xffffffff for an unindexed mesh. Retain shape order. |
| `p3_fields_publish(edit state, digest, grids, meshes)` | Require a complete staging table to change the digest and indexed flag. |
| `p3_grid_slot(grids, kind, ordinal)` | Return the provider slot only for a live mesh entry of kind 2, else 0xffffffff. |
| `p3_fields_pair(edit state, low, high)` | Require a published directory. Return true on the first or a changed cold pair. |
| `p3_cluster_visit(edit ids, grid, id, intersects)` | Preserve repeated in-range intersections. Return 0 skipped, 1 appended, 2 refused. |
| `p3_names_append(edit names, ordinals, exposed)` | Append seven rigid feature ordinals and a seven-bit exposure mask together. Restore the old length on refusal. |
| `p3_feature_name(names, raw)` | Return the ordinal at the live raw feature index across triangle rows. |

## Retained children in the Broad projection

P3ResidentFamilies in broad/families.lsrk uses the shared
P3ChildLink. The portable implementations in broad/children.lsrk
use a caller-owned arena of P3ChildPage. A consumer can also borrow
a result from a single host call without keeping the session open
across an edit. The destination belongs to the caller.

| Session method | Result and caller obligation |
|---|---|
| `change(root, child, add)` | Use distinct admitted indices. Zero means success, including removal of an absent link. One means the child already has a parent. Two means invalid indices or failed growth. A refusal leaves the family unchanged. |
| `count(root)` | Number of direct children, excluding the root. An absent list returns zero. |
| `collect(root, dst)` | Copy the children in installation order. A short destination returns u32::MAX before writing. |
| `find(start)` | Inclusive search for the next nonempty root. At exhaustion the result is u32::MAX. |
