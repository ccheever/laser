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
The native P3ShapeBank session owns the words and the lead's shape
spans and mesh views. Cloning the World shares the session. Typed
clients request a single projected hull or mesh when they need it.
The Rust bridge lends the complete words for equality and encoding. It restores static names on the decoded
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

From this directory run `./check.sh` with the compiler, Rust tree and
build directories from PORTING.md. The default mode is `integrated`.
The following commands let a reviewer repeat a particular stage.

| Command | Work |
|---|---|
| `./check.sh differential` | Rebuild Wasm, all three test arms and the native observer. Reharvest Rust answers, compare every row, check bypasses and run the stream and shared record tests. |
| `./check.sh integrated` | Add the copied Cargo workspace, physics-hulls, full 3D and query bypass controls. Compare actual failures with unmodified Rust. |
| `./check.sh mutate` | Refresh the bounded kmutate sweep for changed inputs. Each worker has a private scratch copy. |
| `./check.sh bench` | Print 11 raw sample pairs and Rust controls for mixed primitive mass. |

The observer uses the original query fixture constructors. It records
bit patterns for active fields, order, error returns and progress.
One million table streams include short reads, extra bytes, invalid
counts, invalid topology and nonzero start offsets. Every success is
encoded again. The grouped check reuses the 215 seeded rejections only
for matching code, compiler, vectors and replay. The separate sweep
has its own input hashes in sweep.json. The two owner sources and
the query delivery source have independent checks in retained-sweep.json
and packet-sweep.json. oracle/isolated.py reconstructs the earlier
four-group manifest in scratch and checks its join digest. This omits
the new mesh access exports and broad-only imports in that replay.
The integrated run, accepted-sweep.json and visits-sweep.json use the live providers.

The native check verifies the test files against the pin. It runs the
assigned cases and the dependent with ignored tests enabled, then runs
the full 3D suite with Cargo's normal selection. A matching stock
failure passes the regression comparison but leaves `rung3_passed`
false. See integration.json for the full assertions and evidence.json
for commands and counts. Counts from overlapping runs are separate.

K selects the necessary columns, validates the reference and chooses
the next convex part or triangle. The extended native build uses the
vendored physics-core query constructor and the broad, terrain and body
providers. The regular four-group build takes typed Rust clients at
those boundaries. Rust still owns the World, authored shape retrieval,
evolving field reader, visitor closures and downstream query work. The shared-record tests borrow the lead's actual
records in a separate join. See NOTES.md for the remaining dependencies.

### Shared placement and region search

seams/accepted.lsrk resolves the child and root by generation. Placement
uses the working rotation and accepted translation. The support plane
uses the accepted pose. K stores the local frame and updates its centre
and axes through p3_geometry_move. An immutable loan keeps the incident
words live. Only public mesh topology and test normals need typed copies.
The shared mesh snapshot records the pair before nearest-point lookup.

### Query delivery

The Cargo projection calls p3_geo_visits with the proxy, root, frame,
store, bounds and an exclusive cursor. K resolves the accepted pose
independently of the working rotation. A p3_geo_leaves call loads the
physical tree once. The broad provider records the ordered ids with
p3_hit_id. Each query batch has its own P3PartVisit arena. A triangle
retains winding and gets three edge pairs from p3_visit_corner. A
core goes through p3_geo_packet, also used for a validated cast. K places vertices in a u64 arena and emits
edge pairs and length-prefixed faces into a u32 arena. The constructor
is the vendored physics-core pc_convex body specialized to those
two arena types. The generated version changes the input types,
uses Arena.at for indexing and drops the no_gc declaration. A capacity reply preserves the cursor. K checks cast
bounds before handing a convex to its caller. Rust owns the final
output loan, projects the private fields and calls the visitor.
The stock physics-core observer has no packed constructor. It retains
the earlier fill interface for the independent differential and
six query bypasses.

The supplemental frame comparison checks every binary64 word against
the original private Rust methods. It counts unequal NaN encodings
separately under WORKAROUNDS R4. A difference is accepted only if
both words are NaNs. K f64_to_bits canonicalizes them. Signed zero,
infinities, subnormals and all other results must match bit for bit.
The integrated extent calculation clears the sign bit even for -0.0.
The legacy four-group helper still uses the mesh provider's comparison
with zero. Its ordinary finite vectors do not exercise that distinction.

### Line counts

The 18 production sources in join have 1,501 lines. The retained
owner, directory and query delivery add 207 K lines. Shared placement adds 117 and the query implementation adds 139. The local oracle
has 569 lines of Rust adapters, 959 lines of other Rust including
the benchmark, 1,033 lines of K probes and 1,378 lines of Python. These counts exclude generated bindings, lead scripts and
other groups' providers. No scaffolding contributes to coverage.

## Swept regions

The caller submits the two frames to `p3_sweep_pair`, then lends the
selected cluster to `p3_sweep_scan`. The scan clips the walk to the
other part's remaining reach. It emits the triangle, epsilon and ordered
normal and share pairs. For each pair the motion consumer returns a gap
and time. `p3_sweep_pick` chooses the later time, breaking ties on gap,
and clips the triangle against the other part's faces. It returns
admitted corners or a region with no witness. A short clip loan repeats
selection with the saved rankings in the narrow replay. In Cargo,
p3_region_offer keeps the first winner on a tie. p3_geo_ranked grows
three K arenas for clipping and copies only the finished witnesses.
p3_region_visit reduces grants at the search consumer. The observer checks all callback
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
| Shapes3D, seal, Data | P3ShapeBank, P3Shapes, p3_shapes_seal, p3_shapes_schema, p3_shapes_encode, p3_shapes_decode | Shape table owns the words, World retains each snapshot. Reader lends the evolving field plan |
| Geometry, Kind, read, from_shape, profile_shape | P3ConvexFrame, P3GeoInput, p3_geo_read, p3_from_shape, p3_geo_profile | Caller lends collider, optional reference, table and motion rows. K validates before returning a frame |
| attach, place, placed | p3_geo_attach, p3_geo_accepted_place | Caller retains local frame and replaces placed copy |
| child_reach, reach, turn | p3_geo_child, p3_geo_size | Core and rounded distances by value |
| solid_radius, sweep_slop, bounds, lowest, interior | p3_geo_limit, p3_geo_bounds, p3_geo_lowest, p3_geo_inside | Sealed store loan and frame value |
| len, part, cluster_intersects | p3_geo_accepted_len, P3PartRow, p3_geo_intersects | Ordinal borrows placement and cluster range |
| Part capsule_travel, is_mesh, arm, clamp_normal, interior | p3_geo_accepted_travel, frame tag, p3_part_arm, p3_clamp_normal, p3_geo_inside | Values valid for current placement |
| canonical, separating_axis, face_height, covers, front | p3_geo_canonical, p3_separating_axis, p3_geo_height, p3_geo_covers, p3_geo_front | Read-only part loans |
| Proxy local_plane, support_plane, authored_support | p3_geo_accepted_plane, p3_geo_accepted_support | Child offset, relative input and root pose loaned for one axis |
| Witness, Patch, nearest | P3Witness, P3PatchRow, p3_mesh_snapshot, p3_patch_nearest | Patch owns up to four ordered witnesses |
| GeoScratch, held_bytes | P3ContactScratch, p3_scratch_charge | Temporary arenas released by K, Rust reports retained adapter buffers |
| contact, sweep_patch, source_contact | p3_part_contact, p3_owned_contact, p3_owned_mesh_contact, terrain p3_owned_source_contact | Per-call scratch, counters only published on success |
| sweep_regions | p3_sweep_pair, p3_sweep_scan, p3_region_offer, p3_geo_ranked, p3_region_visit | Caller lends ranking and output buffers, consumer provides rank callbacks |
| source_offset, source_patch, mesh_window | frame centre, terrain source and window providers | Source owns visible and ghost facets |
| VolumeMoment, volume_moment | p3_volume_moment, p3_geo_mass | Optional result owns volume, centre and six inertia components |
| PLANAR_QUERY, cast_shape | p3_query_planar, p3_cast_shape, p3_query_finite | Query caller retains validated pose and owns output loans |
| Frame new, place, reach, Geometry query_core | P3MeshFrame, p3_query_frame, p3_query_place, p3_geo_query_extent, p3_query_core, p3_query_fill, p3_geo_packet, physics-core pc_convex | Binary64 values, topology and coordinates loaned for conversion to Convex |
| query_parts | p3_geo_visits, p3_query_parts, p3_query_node, p3_query_corner | K orders the visit arena and returns the next cursor. Rust invokes the closure |
| query_leaves, query_node_visits | p3_geo_leaves, broad p3_node_query, p3_hit_id, P3TreeWalk.visits | Derived owns tree, visitor consumes ordered ids |
