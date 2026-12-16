# 3D group integration

The shared layouts are frozen. No change request had landed at the
initial check. The lead owns mesh as well as rotation. Send shared
layout questions in your group's NOTES.md under `## For the lead`.

## Joining

Put a file named `join` at your group root. Each nonempty line names
a production .lsrk file relative to that directory in build order.
Do not include a second copy of the shared schema or any stubs. Put
your independent check.sh and coverage.csv beside join. Test the
release join with `../check.sh build-joined` from the group root.

Five integer records can cross files. See PLAN.md for generating
fields.lsrk and for the remaining layout restrictions. All other
working types need a single joined source.

## Mesh

The lead is implementing the sealed tables, plane and feature queries
in mesh. The frozen P3Mesh will refer to numeric tables loaned by
the shape owner. No private handles or duplicate shared types are needed.

## Body on compiler update 6

The original layout files stay frozen. For new consumers the numeric
record in `shared/body.lsrk` can be imported and edited across files.
The earlier five-header restriction describes the old compiler and the
original public headers. See EXPORTS.md for the presence mask and lifetime.
The initial 7,374 lines overlap other seams. Publishing this row only
removes the Body dependency in the files listed below.

### bodies

Import `P3BodyRow` and `p3_body_create` from `shared/body.lsrk`.
In `src/body.rs`, `p3_body_load` in `bodies/columns.lsrk` replaces the five
component fallbacks before `p3_body_read`. `p3_component_slot` selects
the supplied or provider-default candidate in `read<C>`. The World
adapter loans columns and parentage, then projects the result. This
covers the 258-line body row. In `src/authored.rs` (273), feed the same
reader the borrowed dt in `read_body` and use the row inertia for
`angular_response`. Shape and resource access still need the provider.

### broad

In `src/broadphase.rs` (1,092), import `P3BodyRow`, `p3_body_store`,
`p3_body_find` and `p3_body_edit` from `shared/body.lsrk`. Keep one
row per accepted root. Use mode 0 for `Derived::body`, and retain
the collider-specific radius and endpoint information in the proxy.
Only install refresh edits after validating the new generation.

### geometry

In `src/geometry/mod.rs` (755) and `src/geometry/query_shapes.rs` (109)
import `P3BodyRow` and `p3_body_find` from `shared/body.lsrk`.
Replace the Body borrow in placement, capsule travel and support with
the accepted row. Use its pose in `query_parts`. Keep the binary64 query
conversion separate from the working rotation used for motion.

### packs

In `src/solver/lanes/check.rs` (328) import `P3BodyRow`, `p3_body_store`
and `p3_body_edit` from `shared/body.lsrk`. Seed Shadow's private row
arena in `begin`. Replace its body copies after acceleration and drift.
Keep it separate from the live pack to preserve the independent comparison.

### search

In `src/ccd/search.rs` (738) and `src/ccd/trajectory.rs` (336) import
`P3BodyRow` and `p3_body_find` from `shared/body.lsrk`. Replace body
lookups for `at_time` and `carry` with the two accepted rows. Work on
copies when sampling a candidate time. A kinematic carrier uses mode 1.
Leave the f64 momentum intact across the sample.

### drift

In `src/ccd.rs` (740) import `P3BodyRow`, `p3_body_find` and
`p3_body_edit` from `shared/body.lsrk`. Use the solver's slots for
displacement and impulse response. Replace the accepted body at the
same slot only after a successful advancement or clamp.

### solver

In `src/solver.rs` (1,198) import `P3BodyRow`, `p3_body_store`,
`p3_body_find` and `p3_body_edit` from `shared/body.lsrk`.
Use a fresh arena for `SolverScratch.bodies` per attempt. Insert in
gather order, and copy velocity and pose changes back after a pass.
Mode 2 locates dynamic bodies only. Preserve gathered order on updates.

### commit

In `src/commit.rs` (353) import `P3BodyRow`, `p3_body_find` and
`p3_body_edit` from `shared/body.lsrk`. Read gathered overrides instead
of draining the host body vector. Publish pose and saved velocity after
capacity checks and keep each child's own radius during proxy update.

### terrain

In `src/source_geometry.rs` (131) import `P3BodyRow` and
`p3_body_find` from `shared/body.lsrk`. Supply the root row to `empty`
and the pose to `embedded`. Source names and proxy geometry still need
their own storage.

### step

In `src/step.rs` (1,063) import `P3BodyRow`, `p3_body_find` and
`p3_body_store` from `shared/body.lsrk`. Gather each required root
once, store the slot found by id in the attempt's slot map and use its
local centre for anchors. On retry discard the attempt's arena.

## Geometry and ordinary part walks on compiler update 6

The initial inventory includes 14 partial rows and 7,072 lines for
Geometry. Import `P3GeometryRow`, `p3_geometry_create`,
`p3_geometry_find`, `p3_geometry_store` and `p3_geometry_move` from
`shared/geometry.lsrk`. The row stores the collider key, sealed shape
ordinal, local or placed basis and centre, dimensions and part count.
A placed view over a single borrowed shape uses ordinal zero. The K
geometry owner retains the sealed store. Keep each table alive for its
consumers. No derived address lives in a walk cursor.

### bodies

In `src/authored.rs` (273) use `p3_geometry_create` on the resolved
BodyShape inputs and store the validated frames for mass assembly
with `p3_geometry_store`. The World resource and authored row provider
still own the input stream.

### broad

In `src/broadphase.rs` (1,092) use `p3_geometry_store` for the parts
and placed frames of a new proxy. In `update_bound` use the keyed slot
and `p3_geometry_move` after the body moves. Use store for a changed
shape, since move refuses a change of key, tag or ordinal.

### geometry

In `src/geometry/mod.rs` (755), use the constructor's parts count for
`Geometry::len`, and `p3_geometry_move` when publishing a new centre and
basis from `p3_geo_place`. In `src/geometry/query_shapes.rs` (109) find
the local row and its sealed ordinal before running the binary64 query.

### mesh

In `src/geometry/mesh.rs` (1,155), find the placed frame before bounds,
contact and triangle queries. Supply the borrowed mesh's sealed cluster
count when creating the row. Never substitute its triangle count.

### terrain

In `src/part_walk.rs` (58), import `P3WalkPlan`, `P3WalkCursor`,
`P3WalkItem`, `p3_walk_plan`, `p3_walk_begin`, `p3_walk_next`,
`p3_walk_cold` and `p3_walk_rediscovered` from `shared/part_walk.lsrk`.
`terrain/ordinary.lsrk` resolves both placed rows. The K cursor replaces
the counters in the adapter and the nested Rust iterators. The two
no-op hooks check the ordinary plan. The selected field walk in
`src/mesh_windows.rs` (229) also uses the plan for digest refresh
and for choosing a full product. `src/geometry/mesh_window.rs` (40)
needs the retained table for `Index::read`. In `src/source_geometry.rs`
(131), install source frames with `p3_geometry_store` before publishing
a proxy.

### search

In `src/ccd/search.rs` (738) and `src/ccd/trajectory.rs` (336), use
`p3_geometry_find` for the two local frames and `p3_geometry_create`
for the two trial placements. Never overwrite an accepted frame while
testing a future plane.

### drift

In `src/ccd.rs` (740), use the local rows for the blocker placements
in the clamp and impact paths. Borrow the same sealed ordinal on both
sides of a retry and install the resulting frame only on acceptance.

### commit

In `src/commit.rs` (353), update the placed frames of moved roots and
children with `p3_geometry_move`. Treat a refusal as a stale key or a
changed shape. A new shape requires a full proxy refresh.

### step

In `src/step.rs` (1,063), use the placed row and cursor for the active
walk and the local row for sweep slop. The indexed path can choose a
selected list instead of the full product. The World and Ground
transaction remains open.

## Contact storage on compiler update 6

Import `P3ContactScratch`, `p3_scratch_create`, `p3_scratch_find`,
`p3_scratch_store`, `p3_scratch_grow` and `p3_scratch_charge` from
`shared/scratch.lsrk`. This replaces the clip, alternate and witness
vectors and their retry loop for a contact. The four Rust vectors used
two sets of witnesses. The contact paths share a single witness arena
because each call selects just one of the two paths. Bind the side,
travel and optional test controls at the call boundary. Never hang
onto an arena pointer in a row.

### geometry

In `src/geometry/mod.rs` (755) call `p3_owned_contact` with the two
borrowed stores. For a mesh route call `p3_owned_mesh_contact`.
A refusal returns to the caller without accumulating visits. This
replaces the Rust resize loops in parts.rs and mesh_contact.rs.

### mesh

In `src/geometry/mesh.rs` (1,155), pass the cluster and side in the
request to `p3_owned_mesh_contact`. Use the accepted row for accumulated
node and triangle counts. Keep the sealed store independent of temporary
growth. Sealing and retained query storage have separate lifetimes.

### terrain

In `src/source_geometry.rs` (131) pass the visible and ghost table,
orientation and request to `p3_owned_source_contact`. Its capacity
refusal does not publish a patch or double-charge a retry. This removes
the source adapter's resize loop. The World still owns source selection.

### search

In `src/ccd/search.rs` (738) and `src/ccd/trajectory.rs` (336) bind
the approach side to the first sweep and use a fresh contact lease for
each future placement. Charge regions through `p3_scratch_charge`.
The search still needs the sweep collection and carried bracket.

### drift

In `src/ccd.rs` (740) use `p3_scratch_find` for the active owner,
call the owned contact entry, then update the paid counters through
`p3_scratch_store`. Keep limits and seeds local to that operation.

### solver

In `src/solver.rs` (1,198) borrow the contact workspace for each
refresh or relaxation query. Use the resulting patch only on status
zero. Solver row and body arrays have their own storage.

### step

In `src/step.rs` (1,063) create the workspace before contact generation
and pass the core travel ends on the unswept path. Reset capacity at
each new lease. The current ABI releases the arenas after a call.
Cross-tick retained storage and the step transaction remain separate.

## Proxy on compiler update 6

Import `P3ProxyRow`, `p3_proxy_create`, `p3_proxy_find`,
`p3_proxy_store` and `p3_proxy_bound` from `shared/proxy.lsrk`. Keys
contain both entity index and generation. Two children can share a root
and still own different surfaces, bounds and collision masks.

### broad

In `src/broadphase.rs` (1,092), also import `p3_proxy_material` and
`p3_proxy_rolling` for the two validation stages in Proxy::read.
`broad/proxy.lsrk` adapts these rows to the existing K filters for
Proxy::allows and Derived::candidate. Use `p3_proxy_store` for a full
refresh. A broad-phase prediction updates only its six bounds through
`p3_proxy_bound`. The retained slot map is a separate seam.

### geometry

In `src/geometry/mod.rs` (755), look up the child for its collider
offset and relative input, then resolve the root pose for authored
support. In `src/geometry/query_shapes.rs` (109) the same keys select
the local geometry and accepted body for binary64 queries.

### terrain

In `src/part_walk.rs` (58), callers supply placed frames for the two
child keys. In `src/mesh_windows.rs` (229) use the child key in window
selection and the root for recorded motion. In `src/source_geometry.rs`
(131) validate the surface before storing a proxy for a source frame.

### search

In `src/ccd/search.rs` (738) and `src/ccd/trajectory.rs` (336), fetch
core reach and child shape by key and velocity by root. Predicted
placements stay local to the candidate being evaluated.

### drift

In `src/ccd.rs` (740) use the child key for pair identity and the
root for clamps and body edits. Skip a missing child before dereference.

### commit

In `src/commit.rs` (353) publish bounds using `p3_proxy_bound`. A
failed identity check indicates that the whole child row needs refresh.

### step

In `src/step.rs` (1,063) retain the proxy table with its input snapshot.
Read surface properties from the child and solve using the root body.
Discard the staged table if a provider refuses publication.

## Part on compiler update 6

Import `P3PartRow`, `p3_part_create`, `p3_part_index`, `p3_part_find`,
`p3_part_store` and `p3_part_select` from `shared/part.lsrk`. Resolve the
key in the placed table for the current snapshot. Validate ordinals
before converting them to table indices.

### geometry

In `src/geometry/mod.rs` (755), `p3_part_contact` from
`geometry/part_contact.lsrk` replaces the native cluster dispatch.
Pass the two frames with their u64 ordinals, request and scratch.
K selects the cluster, reverses the normal when required and restores
witness orientation. Empty and mesh/mesh pairs need no cluster loan.

### mesh

In `src/geometry/mesh.rs` (1,155) use `p3_part_index` before reading
the root of the selected cluster. Reject a missing ordinal before
allocating contact buffers.

### terrain

In `src/source_geometry.rs` (131), create a handle for each source
frame and use the sole visible cluster. Keep ghost support points
private to the loan.

### search

In `src/ccd/search.rs` (738) and `src/ccd/trajectory.rs` (336), carry
the two part ordinals with the query. A trial frame must still contain
the selected part before any support-plane read.

### drift

In `src/ccd.rs` (740), find the matching collider and ordinal together
during rediscovery. Preserve the previous handle if selection fails.

### step

In `src/step.rs` (1,063), take both ordinals from the K walk cursor.
The caller can reuse an existing handle with `p3_part_select` within
the same frame. A frame replacement requires a new lookup.

## Patch on the shared record compiler

Import `P3PatchPoint`, `P3PatchRow`, `p3_patch_create`, `p3_patch_point`,
`p3_patch_append`, `p3_patch_find`, `p3_patch_store` and `p3_patch_pick`
from `shared/patch.lsrk`. A patch owns up to four live witness pairs.
Use both collider generations and both ordinals in the original order.

### geometry

In `src/geometry/mod.rs` (755), `geometry/patch.lsrk` replaces the
`Patch::nearest` scan. Use `p3_patch_capture` on a checked contact and
`p3_patch_nearest` on its snapshot. The native bridge uses local keys for
this single lookup. Supply actual collider keys for retained snapshots.

### mesh

In `src/geometry/mesh.rs` (1,155), append emitted witnesses in reduction
order. Store the result only after the cluster visit succeeds. Preserve
the degraded flag and optional lower bound even for an empty result.

### terrain

In `src/source_geometry.rs` (131), capture the completed facet contact
with its source ordinal. Auxiliary support points remain on the input
side of the query.

### search

In `src/ccd/search.rs` (738) and `src/ccd/trajectory.rs` (336), replace
the borrowed nearest point with the witness from `p3_patch_nearest`.
When using `p3_patch_pick` directly, supply one ordered depth key per
live witness. A tie keeps the earliest slot.

### drift

In `src/ccd.rs` (740), find a saved patch by its ordered pair and part
ordinals. Reversing the pair requires reorienting the contact and both
features before capture.

### step

In `src/step.rs` (1,063), consume witnesses with `p3_patch_point` up to
the live count. A missing nearest point can still carry a lower bound.
Keep that bound for the next trial.

## SolverScratch.bodies on compiler update 7

Import `P3BodyRow` from `shared/body.lsrk` and `P3GatherLedger` plus
the solver operations below from `shared/solver_bodies.lsrk`. The
ledger records all successful appends, including duplicate keys and
rows dropped during a retry.

### solver

In `src/solver.rs` (1,198), create work with `p3_gather_create`.
Use `p3_solver_gather` for each append, `p3_solver_dynamic` for
island membership and `p3_solver_clear` when clearing the attempt.
Retain the ledger until the step takes the work.

### packs

For `src/solver/lanes/check.rs` (328), use the solver row indices
when reading velocity and pose. Update that specific slot with
`p3_solver_write` to preserve duplicate identity.

### search

In `src/ccd/search.rs` (738) and `src/ccd/trajectory.rs` (336), use
the two solver indices from the sweep and borrow both rows during
evaluation. Locate a fresh key with `p3_solver_find` only when an
index is unavailable.

### drift

In `src/ccd.rs` (740), read and replace both sweep endpoints by
solver index. Keep the old slot if the replacement key differs.

### commit

In `src/commit.rs` (353), traverse in gather order and use a second
lookup starting one past the previous match if an entity repeats.

### step

In `src/step.rs` (1,063), keep the arena through solve and publication.
Use `p3_gather_take` once when charging active gathers. Clearing the
attempt alone preserves that work.

### solver snapshot adoption

In `src/solver.rs`, `solver/gather.lsrk` now supplies the motion
column for both island construction and row ordering. Use
`p3_solver_population` with the live count and a destination of at
least that size. A u64 maximum means refusal with no published words.
The returned count measures this snapshot. The step still owns the
work charged across attempts.

## Derived.slots on compiler update 7

Import `P3DerivedSlot` and the slot operations from `shared/slots.lsrk`,
and `P3ProxyRow` from `shared/proxy.lsrk`. An occupied slot and a
collider have separate presence indicators. The derived cache owns the
slot arena until the next successful publication.

### broad

In `src/broadphase.rs` (1,092), use `p3_slot_live` for index-only reads,
`p3_slot_find` for body lookups and `p3_slot_next` to iterate live ids.
Remove by index during refresh before storing the new generation with
`p3_slot_store`. After a limit reduction call `p3_slot_trim`. Report
the returned required capacity if it exceeds the limit.

### search

For `src/ccd/search.rs` (738) and `src/ccd/trajectory.rs` (336),
validate the full pair keys before borrowing the frames for a trial.

### drift

In `src/ccd.rs` (740), resolve a candidate from the tree by index.
Read its current generation before forming the key for rediscovery.

### terrain

In `src/mesh_windows.rs` (229), use `p3_slot_find` for both endpoints
before selecting the field side. A stale generation cannot stand in
for the newly installed geometry.

### commit

In `src/commit.rs` (353), walk occupied slots in ascending index order.
Keep the previous publication when staged growth or a limit check fails.

### step

In `src/step.rs` (1,063), retain the arena for the attempt. Enumerate
root bodies even when they have no collider. A successful refresh
can reuse a removed index with a different generation.

### broad snapshot adoption

The `Derived::ids` enumeration and the required extent after a limit
change in `src/broadphase.rs` now call `p3_slot_scan` in
`broad/slots.lsrk`. Pass the input slots, live prefix length and
new exclusive limit. Borrow a destination at least as long as that
prefix. K rejects malformed slot identities before writing ids.

## Drift.sweeps

Import the row and functions in `shared/sweeps.lsrk`. Keep the
support codes from `vendor/game/physics/core/tier_sweep_paths.lsrk`.

### drift

For `src/ccd.rs` (740), use `p3_sweep_create` and `p3_sweep_append`
for each discovery. Keep both generations and part ordinals. Change
an existing response by slot with `p3_sweep_update`. Repeated keys
can have different gathered indices.

### search

In `src/ccd/search.rs` (738) and `src/ccd/trajectory.rs` (336),
carry the selected approach and restitution into the same row as
the hit. Use `p3_sweep_find` only when the first hit is wanted.

### terrain

In `src/mesh_windows.rs` (229) and the caller of `src/part_walk.rs`
(58), preserve the subshape ordinals in the order of the low and
high keys when resolving a represented triangle. The walk itself
already uses K.

### solver

In `src/solver.rs` (1,198), gather the body slots first, append
rows in discovery order and copy their endpoints after contacts
for the island pass. Reject the batch before publishing a pair
when a slot is outside the body arena.

### step

For `src/step.rs` (1,063), retain these rows until the response is
settled. Use `p3_sweep_clear` when starting a fresh attempt.

### solver island input adoption

`src/solver.rs` now uses `p3_solver_sweep_pairs` from
`solver/sweeps.lsrk`. Pass the gathered body count and the number
of words already written for contacts. K validates every sweep
before it writes the first new endpoint.

## Tree.nodes

Import `P3TreeNodeRow` and its operations from
`shared/tree_nodes.lsrk`. A copied snapshot is valid for one tree
revision. Resolve children from the root. Free slots may contain
old bounds.

### broad

In `src/tree.rs` (359), replace word reads with `p3_node_load`
and indexed loans. Use `p3_node_find` to check the expected parent
and `p3_node_parent` on rotation. Use `p3_node_store` to install a
leaf. In `src/broadphase.rs` (1,092), retain the root and cursor
between hit batches.

### drift

In `src/ccd.rs` (740), use the path bound for descent. A returned
first leaf identifies an index in the same proxy revision.

### geometry

For `src/geometry/query_shapes.rs` (109), enumerate overlapping
leaves in left-first order before lending the corresponding shapes.

### terrain

For `src/source_geometry.rs` (131), apply the same query to the
source bound and retain the caller's ordering of the hits.

### commit

For `src/commit.rs` (353), keep the prior tree root until all node
updates succeed. Rebuild the snapshot on rollback.

### step

For `src/step.rs` (1,063), keep the snapshot live until the final
visitor batch and its visit charge have been consumed.

## Shapes3D.meshes

Import `P3ShapeSpan` and its functions from
`shared/shape_spans.lsrk`. These ranges are relative to one
immutable Shapes3D store. The external `game/data` owner still
retains and releases shared handles.

### bodies

In `src/authored.rs` (273), resolve a shape with `p3_shape_find`
before taking the requested subrange. Keep the full ordinal until
after the range check.

### broad

For `src/broadphase.rs` (1,092), keep the table revision alongside
the proxy. Re-resolve spans on replacement.

### geometry

In `src/geometry/mod.rs` (755), use `p3_shape_span` and
`p3_shape_append` to validate every range before publishing the
directory. In `src/geometry/query_shapes.rs` (109), use the kind
and ordinal to find the sealed range for the query.

### mesh

For `src/geometry/mesh.rs` (1,155), borrow the selected range
during traversal. Keep its owner alive across callbacks.

### terrain

For `src/geometry/mesh_window.rs` (40) and `src/mesh_windows.rs`
(229), select the represented mesh by the table ordinal before
applying the window to its local triangles.

## Tree.query.hit

Import `p3_hit_id` and `p3_hit_pair` from `shared/tree_hits.lsrk`.
A private operation takes the incoming leaf, a cursor and a writable
slice. Its caller selects the operation by name.

### broad

For `src/tree.rs` (359), pass the current batch to `p3_hit_id`
during ordinary descent. Use `p3_hit_pair` during incremental
repair, checking the sorted move set only for a smaller peer. In
`src/broadphase.rs` (1,092) use the id visitor for cold discovery.

### geometry

Use `p3_hit_id` in `src/geometry/query_shapes.rs` (109) before
resolving the list of convex parts. Drain hits before resuming
the traversal cursor.

### terrain

In `src/source_geometry.rs` (131), use `p3_hit_id` to preserve
source enumeration across a full batch.

### drift

For `src/ccd.rs` (740), use `p3_hit_id` with the current path
bound before rediscovery. A stopped batch must keep its parent
cursor.

### step

In `src/step.rs` (1,063), feed returned ids to the frontier
predicate and apply its mark check at that revision. Captured
World state must still come from the caller.

## Derived.adjacent

Import `P3IncidentRow` and its operations from
`shared/adjacent.lsrk`. The outer directory is indexed by physical
slot, while the inner sorted row retains full endpoint identities.

### broad

In `src/broadphase.rs` (1,092), use `p3_incident_row` and
`p3_incident_edit` for both endpoint lists. Skip allocation for a
missing delete. Use `p3_incident_find` to compare the saved pair
with the expected liveness.

### drift

In `src/ccd.rs` (740), enumerate the ordered list for each
incident body before expanding the new path.

### commit

In `src/commit.rs` (353), apply both endpoint edits to the staged
snapshot. The previous publication must survive a refusal on
either end.

### step

In `src/step.rs` (1,063), enumerate retained rows in order and
check both generations before using the subshape ordinals.

## Drift.changed_paths

Import the row and operations from `shared/changed_paths.lsrk`.

### drift

For `src/ccd.rs` (740), use `p3_path_append` when staging the
initial motion or a redirected motion. Equal indices can carry
different bounds, so retain each occurrence.

### solver

In `src/solver.rs` (1,198), loan the same ordered batch to the
ground and mesh receivers. Call `p3_path_clear` after both return.

### terrain

For `src/mesh_windows.rs` (229), use `p3_path_create` to ingest
each packed range. Sort and union equal indices before discovery.

### step

In `src/step.rs` (1,063), discard private paths on refusal and
start the next attempt with an empty path batch.

## SolverScratch.rows

Import the ordering directory from `shared/solver_rows.lsrk`.
Retain point and impulse columns by directory slot. A permutation
of row indices keeps those payloads in place.

### solver

In `src/solver.rs` (1,198), call `p3_entry_create` and
`p3_entry_append` during gather. Read the slots for island input,
use `p3_entry_bucket` when a row changes tier and keep duplicate
contacts in insertion order.

### packs

For `src/solver/lanes/check.rs` (328), resolve both body slots from
the same entry as the joint tag before comparing a shadow result.

### commit

For `src/commit.rs` (353), use `p3_entry_find` to match a contact
or a joint. Pass the position after the last match for duplicates.

### step

In `src/step.rs` (1,063), clear the directory together with the
point columns only when the attempt has finished.

## Narrow.narrow

Import `P3Narrow` and the two operations from `shared/narrow.lsrk`.

### terrain

In `src/source_geometry.rs` (131), replace the route decision in
`p3_source_route` with `p3_narrow_route`. Lend the surface end from
Ground for terrain. Mode 2 must reverse the input normal and flip
the result exactly once. Mode 3 skips both kernels.

### step

In `src/step.rs` (1,063), retain `p3_narrow_create` for the chosen
implementation across the attempt.

### drift

For `src/ccd.rs` (740), carry that configuration to each discovery.
Resolve the current surface end for each pair.

### search

In `src/ccd/search.rs` (738), call the route with the two selected
part tags. Pass the same scratch to the selected contact operation.

## sweep_regions.f and sweep_regions.rank

Import the two accumulators and their operations from
`shared/regions.lsrk`. Both use named K operations for the
selection rules.

### geometry

In `src/geometry/mod.rs` (755), keep the original orientation
when preparing each grant and flip the selected normal once
when appropriate. Use `p3_region_begin` at each new triangle.
Call `p3_region_offer` on each candidate in the order supplied,
including repeated axes. The chosen index selects the direction
and share for the witness search.

### mesh

For `src/geometry/mesh.rs` (1,155), retain the local triangle
until the rank visitor finishes. A winning axis is local to that
triangle. The contact bound persists across triangles.

### search

In `src/ccd/search.rs` (738), preserve the downward-rounded gap
and the grant's presence. Use `p3_region_clear` once per search
pass, then `p3_region_visit` after processing each witness. If the
impact makes the pass blocked, set state 1 before the visit.
Closing-face and velocity accounting remain in the caller.

## SolverScratch.maps, SolverScratch.observations and SolverScratch.previous

Import `P3MapSlot`, `P3ObservedPair`, `P3PriorContact` and their
functions from `shared/ledger.lsrk`.

### solver

For `src/solver.rs` (1,198), keep separate arenas for the map,
observations and previous keys. Insert via `p3_map_insert` before
saving locators. Use `p3_observe` for pair-level observations and
`p3_prior_insert` for the subshape keys, retaining their full
generations. Map indices into the value columns must stay live
through validation.

### commit

For `src/commit.rs` (353), write solved impulse locators before
inserting retained faces. Then call `p3_prior_removed` and apply
the limits to the resulting count. Use `p3_map_dirty` for old and
new impulses and preserve the original hints on publication.
`p3_observation_action` separates renewals from membership changes.

### step

For `src/step.rs` (1,063), keep the live map sorted, gather old
keys before edits and check each insertion for refusal. Do not
retain a row index across an insertion at a smaller position.

## TriMesh3D

Import `P3MeshView` and its operations from
`shared/mesh_view.lsrk`. Use a single owner for the view arena
and keep the referenced sealed words alive for every reader.

### mesh

For `src/geometry/mesh.rs` (1,155), call `p3_mesh_open` after
sealing and `p3_mesh_bind` after checking the length. Rebind
the same ordinal on table replacement.

### geometry

In `src/geometry/mod.rs` (755), pass the range returned by the
shape directory to `p3_mesh_open`. In `src/geometry/query_shapes.rs`
(109), use `p3_mesh_lookup` to borrow that range for the callback.

### terrain

For `src/geometry/mesh_window.rs` (40) and `src/mesh_windows.rs`
(229), resolve the selected cluster with `p3_mesh_cluster_root`.
In `src/geometry/source_mesh.rs` (157) and
`src/source_geometry.rs` (131), use `p3_mesh_incident_at` with
the stored local vertex id and the current incident position.

## Tree.overlapping.hit and Tree.overlaps

Broad now uses both operations in `broad/list.lsrk`. The persistent loan
is passed between calls. The batch arena belongs to the current K call.

Import the ordered pair record and operations in `shared/overlaps.lsrk`.

### broad

For `src/tree.rs` (359), form a `p3_overlap` for every hit, then
call `p3_overlap_emit` and `p3_overlap_cache` independently. A cache
overflow must still deliver the current hit and every later hit.
At exhaustion use `p3_overlap_finish` to determine whether the
next query can replay the cache. In `src/broadphase.rs` (1,092),
preserve the ordering of this list before the candidate test.

### step

For `src/step.rs` (1,063), pass the two current visiting bits to
`p3_overlap_marked` before invoking candidate collection. A pair
with two marked endpoints contributes once.

## Derived.children and Derived.joints

Import `P3ChildLink` and `P3JointLink` from `shared/links.lsrk`.
The provider supplies the Joint3D column and its revision.

### broad

In `src/broadphase.rs` (1,092), call `p3_child_remove` when
uninstalling a proxy and `p3_child_append` when installing a
non-root proxy. Read the root before enumerating its children
with `p3_child_next`. Validate both joint endpoints before
`p3_joint_store` and use the full joint key on removal.

### commit

For `src/commit.rs` (353), resolve a live joint by `p3_joint_find`
and keep the old value column until the replacement is accepted.

### step

In `src/step.rs` (1,063), retain both link arenas alongside their
matching proxy and joint revisions. Preserve child order on a retry.

### broad implementation

For `src/tree.rs`, call `p3_tree_node_batch` with the current
physical node count and a resumable parent cursor. The two named
hit operations cover id output and incremental repair. For
`src/broadphase.rs`, `p3_adjacent_extent` computes the table size
and `p3_adjacent_update` edits one endpoint. Lend six words per
key, with the requested key before the existing sorted entries.
Output is published only when the entire edited list fits.

## SolverScratch.rolls and SolverScratch.solve.paths

Import `P3RollEntry` and its functions and `p3_paths_send` from
`shared/feedback.lsrk`.

### step

In `src/step.rs` (1,063), use `p3_roll_entry` and `p3_roll_append`
for each slot including joint placeholders. Pass the walk's
`record_paths` decision to the solver. The field receiver sorts
and combines the prefix and additions after successful delivery.

### solver

For `src/solver.rs` (1,198), call `p3_roll_active` before resistance
and write the spent impulse with `p3_roll_spent`. Send the same
path loan to ground and the selected walk before clearing it.
`p3_paths_send` specializes the callback for ordinary and indexed
walks. A full loan leaves the old prefix untouched.

## Shapes3D.hulls and TriMesh3D.nodes

### bodies

In `src/authored.rs` (273), import `shared/shape_spans.lsrk` and
use `p3_shape_find` with kind 1 for authored hull references.

### broad

In `src/broadphase.rs` (1,092), check the same hull lookup against
the table revision before replacing a cached proxy.

### geometry

In `src/geometry/mod.rs` (755) and `src/geometry/query_shapes.rs`
(109), read the sealed hull from its kind 1 span. For a mesh,
use `shared/mesh_view.lsrk` to locate the cluster root. Step by
eight words per node and skip to the exclusive end on rejection.

### mesh

In `src/geometry/mesh.rs` (1,155), keep the immutable node range
of `P3MeshView` beside the sealed bytes. Use `p3_mesh_cluster_root`
only on successful views. Compare the returned position to the
backing store length before reading.

### terrain

In `src/geometry/source_mesh.rs` (157), start source enumeration
at the same cluster root and restrict every subtree end to the
validated node count.

## Derived work lists

### broad

In `src/broadphase.rs` (1,092), use `shared/worklists.lsrk` and
one arena of `P3WorkId` per list. Store both entity words in holds.
Movers, reread and retry use generation zero. Pass the frontier
mark for the other body to mode 2 of `p3_neighbor`.

### step

In `src/step.rs` (1,063), keep the retry snapshot alive across
refusal. Reuse its storage only after accepting the revision.
Use `p3_work_find` with the current generation to check holds.

## Mesh incidence and Broad adoption

### mesh

Use `p3_mesh_incident_at` for the incident table in
`src/geometry/mesh.rs` (1,155). Bind the sealed layout once.

### geometry

In `src/geometry/mod.rs` (755), keep the borrowed words alive
while the incident rows of a selected mesh are in use.

### terrain

In `src/geometry/source_mesh.rs` (157), position zero means the
first incident triangle of that vertex in the selected mesh.
Offsets in the view already include the source displacement.

### broad

`src/tree.rs` (359) uses shared tree nodes and query callbacks.
`src/broadphase.rs` (1,092) uses shared incidence. The joined
build is recorded in `shared/broad-joined.json`.

## Drift flight storage

### drift

For `src/ccd.rs` (740), create an arena of `P3FlightRow` from
`shared/flights.lsrk` in gathered body order at each substep.
Compute the turn in rotation. The anchor index addresses immutable
manifold keys. Keep the core wide anchor in a parallel column at
the carried body's own slot. The carrier index names its parent.

### search

For `src/ccd/search.rs` (738) and `src/ccd/trajectory.rs` (336),
borrow this table and the corresponding wide anchors for the
same trajectory revision. Use `p3_flight_capacity` before advancing.

## Drift and Step candidates

### drift

In `src/ccd.rs` (740), use `P3Candidate` from
`shared/discovery.lsrk`. Keep every delivered pair in order.
Use core's Pair constructor before calling `p3_discover`.

### step

In `src/step.rs` (1,063), call the walk once per delivered pair
before `p3_rediscover`. Accumulate both return bits for retries.
A refusal requires rollback. Drain the candidate list at the end.

## Step dispatch

### step

In `src/lib.rs` (288) retain the chosen `P3KernelCall` from
`shared/kernel.lsrk`. For `src/step.rs` (1,063) enter once
before taking the workspace. Preserve the rolling choice across
all retries. Return the capability and call `p3_kernel_leave`
on both success and failure. Step still owns the actual solve.

### terrain

In `src/mesh_windows.rs` (229), choose kind 1 for either registration.
When fields is true take the fields capability and clear extra once
before the first attempt. The separate source path uses kind 2.

## Groups and pass identity

### solver

For `src/solver.rs` (1,198), read the six words per group from
`p3_solver_groups` using `shared/batch_groups.lsrk`. Register each
group with `p3_batch_append`. A singleton slot addresses the scalar
point array. The other slots address packs and their auxiliary data.

### packs

For `src/solver/lanes/check.rs` (328), preserve `P3Pass.op` when
checking the selected seed. The two relax checks have distinct
identities even though their numerical kernel is the same.
Read only lanes below `P3BatchGroup.count`.

## Solver storage and independent scalar passes

### packs

In `src/solver/lanes/check.rs` (328), use the joined
`shared/pack_store.lsrk` after `shared/batch_groups.lsrk`. Seed
the shadow before preparing a pack. Use `p3_shadow_group` for
the scalar callback, pass the original op and compare the visit
count before comparing the existing pack bit views. Apply drift
to the reference endpoints independently between passes.

### solver

In `src/solver.rs` (1,198) keep separate arenas for packed groups
and singleton point work. `p3_pack_store` and `p3_points_store`
use the slot within each class. Establish the gathered rows
and endpoint copies before starting the first pass. Discard the
attempt on a failed allocation.

## Sweep events

### search

For `src/ccd/search.rs` (738) use the constructors from
`shared/events.lsrk`. Keep both arms in endpoint order. Pass
relative time and the exact number of advances used.

### drift

For `src/ccd.rs` (740), initialize the iteration with a miss.
Apply clamp certification before `p3_event_offer`. The stored
time is the next search limit. Equal times keep the first sweep.

## Workspace acquisition

### step

In `src/lib.rs` (288) store the three owner references in
`P3Workspace` from `shared/workspace.lsrk`. In `src/step.rs`
(1,063) read reopened before taking the loan, enter once across
retries and return the workspace on error too. A revision slot
refers to the matching world directory. Do not truncate a revision.
Keep `Arena[P3StepSlot]` aligned with physical slots. Append to
the u32 frontier, sort and deduplicate each batch before marking,
and process all members before draining.

## Mesh extras, cold keys and uncertified sweeps

### terrain

For `src/mesh_windows.rs` (229), use two sorted arenas of
`P3FeatureKey` from `shared/feature_keys.lsrk`. Cold parts for
one pair use a fixed entity prefix and the two ordinals. Seek
the first part at or after the cursor. Extras retain the full
pair across retries. Pass sweep membership to `p3_key_insert`.

### step

For `src/step.rs` (1,063), keep the cold keys in delivery order
and let the field walk retain its separate sorted sets.

### drift

For `src/ccd.rs` (740), record every uncertified key and increment
the distinct counter only on result 1. Search from the length
saved at substep entry to test local membership. Reset at substep zero.

## Geometry callbacks

### mesh

In `src/geometry/mesh.rs` (1,155), pass the three placed corners
from `p3_mesh_query_corner` to `p3_visit_triangle` in
`shared/visitors.lsrk`. Preserve binary64 placement. For shadow
axes request both orientations only for the other convex's edges.

### geometry

In `src/geometry/query_shapes.rs` (109), emit the ordinary convex
once with `p3_visit_core`. For each triangle visit, retain winding
and build edges with `p3_visit_corner`. The visit arena preserves
multiplicity across the whole query.

## Solver table ownership

### solver

In `src/solver.rs` (1,198), use `shared/solver_tables.lsrk` for
aligned motion columns, comparison order and published ranges.
Pass comparison keys from `p3_order_rows` before discarding the
scratch. Retain the sequence for counting sort. Core's PcBatches
owns the colouring and held-byte accounting. Publish the ranges
only when `p3_batch_complete` succeeds.

## Impact staging and retained faces

### drift

In `src/ccd.rs` (740), append each impact before publication
using `shared/publication.lsrk`. Check low then high for retained
faces. Only after the initial predicate passes compute the new
height and footprint. Supply the final front before reversing it.

### commit

In `src/commit.rs` (353), consume retained faces in order and
skip existing map keys. Submit the full impact batch to core's
`pc_impacts` before the publication limit. Keep the scratch
private until that call succeeds.

## Known joint revisions

### broad

For `src/broadphase.rs` (1,092), use `shared/known.lsrk` with a
separate sorted arena of `P3JointLink`. Read old endpoints before
installing a replacement. Keep the known directory and its value
column across failure even when the installed directory resets.

## Search requests

### search

For `src/ccd/search.rs` (738) and `src/ccd/trajectory.rs` (336),
join `shared/search_calls.lsrk` after the existing cache operations.
Use the supplied last pair only when `P3EndAt.reuse` is set.
Propagate an endpoint error before evaluating any frame. For
plane_time, pass both drift errors at the current request's h.

### drift

For `src/ccd.rs` (740) begin the 192-word cache once per substep,
probe before search and invalidate on path changes. A finite-limit
miss does not establish a full-interval certificate.

## Index providers and source names

### terrain

In `src/mesh_windows.rs` (229), stage the concrete index provider's
read results in `shared/fields.lsrk`. Retain the old directory
until publish succeeds. Keep the provider's inclusive XZ query
and test the placed bound before delivering clusters. Clear
paths on every attempt and clear extras only on kernel entry.

In `src/source_geometry.rs` (131), append seven feature names per
triangle using the source provider's ordinals and exposure bits.
The feature lookup reads only the ordinal.

## Broad adoption of children and movers

The native proxy refresh now uses the shared child and work-list
operations through `broad/family.lsrk`. A removal drops every matching
child and preserves the remaining order. Motion filtering compares
physical indices. Held-entity generations must be kept separately.
The owners of the live World and the persistent backing vectors
still supply loans to each call.

## Broad retry, hold and neighbor adoption

Broad uses the work-list module for holds, retry, reread and all
three neighbor modes. The native step projection sends the visiting
bit to K only as input to mode two. Use the full proxy generation
when selecting pairs. The order in the physics-core key puts the
physical index above the generation. The proxy loan puts it below.
The four changes bring SEAMS.tsv to 20 adopted and 52 published.

## Broad joint directories

Broad now uses shared known and links. This brings SEAMS.tsv to
22 adopted and 50 published. A marked read uses the physical
index for replacement and the full entity key for incidence.
Keep the previous and incoming joint values alive until consuming
the action log and slot order. Apply the known read before checking
capacity for the live directory. The next retry needs that observation
even if the live update fails.

## Mesh and Geometry handoff from 9103dc16d5

The full production join now includes mesh/exchange after terrain.
The individual Mesh and Geometry test joins remain independent.
Geometry can use the six shared providers listed in geometry/NOTES.md
and physics-core's query/geometry functions. Use the source reader,
mesh batch and wide offsets in shared/source_views.lsrk as documented
in EXPORTS.md. The source validator reads the vertex and ghost counts
from the layout produced by terrain/source_patch.lsrk. Direct checks
are in shared/check_source_views.lsrk. A borrowed window must end
before the next segment is loaded. The typed triangle callback remains
with the external Rust caller.

## Tree and family owners for Step and Commit

The Broad projection at bc42611851 uses two generated host sessions.
Keep one P3ResidentTree and one P3ResidentFamilies for the lifetime
of each Derived. A clone needs fresh sessions. In particular, a
failed step can retire its own lists without changing the accepted
state. The Rust projection is in broad/oracle/adapter/tree.rs and
broad/oracle/adapter/families.rs. The portable join uses pages.lsrk
and children.lsrk with the shared node and child records.

Step can query the tree in batches. Carry the three cursor words
through every batch and stop at the all-ones node, including when
the last batch was exactly full. Pair listing starts once, then
repeats the batch call until zero pairs remain. Each pair takes
two output words. When a cache overflows, the owner still emits
the rest of the callbacks.

Commit can read a family once per body. Call count and collect
before writing the root, then visit those physical child indices
in the returned order. Release the temporary list after the last
write. Detach a child before attaching its new parent. A child
can itself have a list that must survive changing its own parent.
Membership uses a physical slot and the proxy key supplies the
generation. The shared child helpers remain available for clients
that have a single temporary list.
