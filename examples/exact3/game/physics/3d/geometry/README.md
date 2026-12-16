# Placed geometry

A frame copies the primitive or sealed kind, the local centre and its
three axes. It borrows one immutable store for a mesh or hull. Primitive
calls need no store. The frame is copied when a body moves. A placed
part identifies a cluster ordinal, so a second body can share the
topology without sharing the placement.

## Storage and publication

The caller concatenates stores sealed by the convex and mesh providers.
The hulls precede the meshes. `p3_shapes_seal` checks the boundaries,
copies into the table loan and publishes the two counts and end offset.
The owner keeps those words for the lifetime of the world and each saved
snapshot. A decode reuses the scratch and packed loans for each item.
It sets the final length only after the last mesh succeeds. Code 8 asks
for a larger loan. Errors use the original game/data byte cursor and
failure location. Only the two lists of durable topologies go to disk.
The Rust bridge also projects the K tables into collections for callers
that still take a Rust slice. It restores static names on the decoded
schema and uses game/data's Cursor for cross-version field navigation.

## Placement, mass and contact

The shape decision takes presence flags, the reference and motion kind.
It returns either a frame and ordinal or the original validation error.
Attachment and body placement have separate entries. Frame arithmetic
uses binary32 for contacts and binary64 for query vertices and authored
planes. The shape's volume, centroid and inertia are computed after
scaling the lengths by the supplied power of two.

`p3_contact` returns a patch directly for primitive and convex pairs.
Codes 1 and 2 select the mesh end. `p3_mesh_contact` walks that cluster
without materializing a list of candidate triangles. Each rounded
candidate competes for the closest feature. Face spans and projected
travel have separate endpoint state. Polyhedral contacts clip the
incident face against each triangle and retain unique witnesses before
reduction. Three independent scratch slices hold two polygons and the
witnesses. Status 8 requests more space and never publishes a partial
patch. A borrowed frame or scratch view never survives its call.

## Checks and boundaries

Run `./geometry/check.sh integrated` from the crate directory. The
pinned observer uses the original query fixture constructors, writes
bit patterns for every active field and checks validation refusals.
The native projection runs these inputs again through generated K
bindings. Bypass runs replace one method at a time and must change the
output. The stream driver compares one million tables, including short
reads, extra bytes, invalid counts, invalid sealed items and nonzero
start offsets. Every success is encoded again. The native Cargo tests
are copied unmodified to a scratch workspace and checked byte for byte.

World resource access, authored query validation, spatial indexing,
terrain source facets and the game/physics/core query consumer still
have Rust clients. These limit the claim for the module and query files.
See coverage.csv and the crate report for the exact scope.

## Swept regions

The caller submits the two frames to `p3_sweep_pair`, then lends the
selected cluster to `p3_sweep_scan`. The scan clips the walk to the
other part's remaining reach. It emits the triangle, epsilon and ordered
normal and share pairs. For each pair the motion consumer returns a gap
and time. `p3_sweep_pick` chooses the later time, breaking ties on gap,
and clips the triangle against the other part's faces. It returns
admitted corners or a region with no witness. A short clip loan repeats
selection with the saved rankings. The observer checks all callback
arguments in order, both orientations, ties and witness sequences.

## Owned contact storage

The ordinary, mesh and source projections now call `p3_owned_contact`,
`p3_owned_mesh_contact` and `p3_owned_source_contact`. K owns the
three temporary arenas, the retry decision and the paid counters.
The original slice entries remain public for callers lending storage.
The replay checks both paths against the Rust patch and uses zero
capacity to force a refusal. Rounded queries complete without growing
either polygon. Overflow leaves the accumulated counts unchanged.

A release join instantiates the same contact kernels for the three
arena parameters. The input tables are still borrowed as immutable
slices. See oracle/contact_arenas.py for the bounded prefix conversion.
The ordinary cluster route, sweep side, core travel and test switches
are passed across the projection boundary. No arena escapes a call.

The native contact projection calls `p3_part_contact` once with both
frame loans. The request's cluster is untrusted. K derives it from the
corresponding part and the sealed table. Mode 7 rejects a missing
cluster, even when the low 32 bits of the ordinal look valid. Swapping
the inputs reverses the previous normal and the selected witnesses.
The low-level slice and arena contact calls remain in the replay.

The nearest-point projection copies the live prefix with
`p3_patch_capture` and returns `p3_patch_nearest` on that snapshot.
The bridge uses temporary keys for a single call. The replay also
checks distinct generations and ordinals, the optional lower bound,
every live point and the original private nearest-point calculation.
Both calculations use the convex provider's unsigned depth key.

## Rust interface and ownership

The following map covers the three assigned production files, including
crate-visible entries. A provider name identifies the group supplying
that implementation. The coverage table records the tested subset.

| Rust entry | K entry or representation | Owner and lifetime |
|---|---|---|
| ConvexHull3D, TriMesh3D reexports | P3Hull, P3Mesh | Convex and mesh seal immutable words |
| Shapes3D, seal, Data | P3Shapes, p3_shapes_seal, p3_shapes_schema, p3_shapes_encode, p3_shapes_decode | Shape table owns the words, World retains each snapshot. Reader lends the evolving field plan |
| Geometry, Kind, read, from_shape, profile_shape | P3ConvexFrame, P3GeoInput, p3_geo_read, p3_from_shape, p3_geo_profile | Caller lends collider, optional reference, table and motion rows. K validates before returning a frame |
| attach, place, placed | p3_geo_attach, p3_geo_place | Caller retains local frame and replaces placed copy |
| child_reach, reach, turn | p3_geo_child, p3_geo_size | Core and rounded distances by value |
| solid_radius, sweep_slop, bounds, lowest, interior | p3_geo_limit, p3_geo_bounds, p3_geo_lowest, p3_geo_inside | Sealed store loan and frame value |
| len, part, cluster_intersects | p3_geo_len, P3PartRow, p3_geo_intersects | Ordinal borrows placement and cluster range |
| Part capsule_travel, is_mesh, arm, clamp_normal, interior | p3_capsule_travel, frame tag, p3_part_arm, p3_clamp_normal, p3_geo_inside | Values valid for current placement |
| canonical, separating_axis, face_height, covers, front | p3_geo_canonical, p3_separating_axis, p3_geo_height, p3_geo_covers, p3_geo_front | Read-only part loans |
| Proxy local_plane, support_plane, authored_support | p3_local_plane, p3_authored_support | Child offset, relative input and root pose loaned for one axis |
| Witness, Patch, nearest | P3Witness, P3Patch, p3_geo_nearest | Patch owns up to four ordered witnesses |
| GeoScratch, held_bytes | P3ContactScratch, p3_scratch_charge | Temporary arenas released by K, Rust reports retained adapter buffers |
| contact, sweep_patch, source_contact | p3_part_contact, p3_owned_contact, p3_owned_mesh_contact, terrain p3_owned_source_contact | Per-call scratch, counters only published on success |
| sweep_regions | p3_sweep_pair, p3_sweep_scan, p3_sweep_pick | Caller lends ranking and output buffers, consumer provides rank callbacks |
| source_offset, source_patch, mesh_window | frame centre, terrain source and window providers | Source owns visible and ghost facets |
| VolumeMoment, volume_moment | p3_volume_moment, p3_geo_mass | Optional result owns volume, centre and six inertia components |
| PLANAR_QUERY, cast_shape | p3_query_planar, p3_cast_shape, p3_query_finite | Query caller retains validated pose and owns output loans |
| Frame new, place, reach, Geometry query_core | P3MeshFrame, p3_query_frame, p3_query_place, p3_query_reach, p3_query_core, p3_query_fill | Binary64 values, topology and coordinates loaned for conversion to Convex |
| query_parts | p3_query_parts, p3_query_node, p3_query_corner | Caller owns resumable cursor and visit closure |
| query_leaves, query_node_visits | broad p3_tree_begin, p3_tree_query, P3TreeWalk.visits | Derived owns tree, visitor consumes ordered ids |
