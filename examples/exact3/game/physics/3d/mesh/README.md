# Triangle mesh ownership

The shape owner publishes a P3Mesh after all tables seal successfully.
A loan of its numeric store lasts one query. Offsets are zero-based.
The builder retains temporary storage only for the duration of seal.
On refusal the caller discards the unpublished store and scratch.

| Rust surface | K entry or type | Owner |
|---|---|---|
| TriMesh3D, Node | P3Mesh and eight-word bounds nodes | Sealed data in the shapes table |
| TriMesh3D::seal | p3_mesh_seal | K validates each input and builds normals, incidence, adjacency, planar clusters, feature masks, projection limits and bounds tree |
| TriMesh3D::topology | p3_mesh_topology | The Rust lifetime borrows the vertex and triangle spans K publishes in saved order |
| TriMesh3D::triangle_clusters | p3_mesh_clusters | K writes cluster numbers into a caller loan in triangle order |
| Data::{shape,encode,decode} | p3_mesh_shape, p3_mesh_encode, p3_mesh_decode | Schema and codec belong to the geometry layer. Decode must seal before publishing |
| canonical, plane, support_plane | p3_mesh_canonical, p3_mesh_origin, p3_mesh_axis, p3_mesh_support_plane | Read the sealed cluster and representative |
| intersects, covers | p3_geo_intersects, p3_geo_covers | Geometry borrows the placed frame and mesh store |
| regions | p3_sweep_scan, p3_sweep_pick | K enumerates and selects axes and witnesses. The caller owns the rank and visit callbacks |
| query_triangles | p3_mesh_query_triangles, p3_mesh_query_corner | K walks the tree in order. The caller consumes a triangle before resuming |
| unit_normal, admits, contact | p3_mesh_normal, p3_mesh_admits, p3_owned_mesh_contact, p3_owned_source_contact | K owns per-query contact arenas and charges visits on success |

The table is the contract. See coverage.csv for the current boundary.
No private redefinition of P3Mesh. The join needs GMV3 and the wide
point operations from physics-core. Run ./check.sh in this directory.

## Current slice

The K entry receives a count pair and two packed triple arrays, XYZ
binary32 words and vertex indices. K computes the store and work sizes.
For n vertices and t triangles they are 12 + 4n + 33t and 6t u32 words.
Counts, plane epsilon and bounds precede the vertex and triangle spans.
The incident table holds n+1 offsets followed by 3t triangle indices.
Root, representative and span arrays have capacity t. Only the reported
cluster prefix is valid. A node holds its two corners, the index after
its subtree and the triangle index or 0xffffffff. Span starts count words.
Consumers must acquire a view only on seal success.

| Status | Meaning |
|---|---|
| 0 | All tables sealed |
| 1 | empty triangle mesh |
| 2 | nonfinite scalar |
| 3 | triangle index |
| 4 | triangle area |
| 5 | nonmanifold mesh edge |
| 6 | mesh winding |
| 7 | malformed input loan |
| 8 | insufficient caller storage |

Run `./check.sh` for the matching Rust harvest, native, Wasm, three-arm
and mutation checks. `./check.sh integrated` also uses the adapter for
the original seam, mesh corpus, saved mesh and interior-edge tests.
The Rust harness contains 559 lines and the projection adds 148 lines.
The adapter lends storage to K and projects published results into
collections for remaining callers. K orders the topology and handles
the Data schema, encoding and decoding. The Rust reader loans its
remaining input. K returns both its consumed cursor and error offset.
The test driver reuses the stock codec cases and requires a different
result when each of the three trait methods is skipped. A separate
check refuses a seal bypass.

## Query walk

Pass the four placed binary64 vectors of the geometry frame to the
mesh query. Start the walk at node zero. Each call to
`p3_mesh_query_triangles` returns the next accepted leaf or the node
count. Read its three corners with `p3_mesh_query_corner`, then resume
at the next node. The tree skips disjoint subtrees and allocates no
candidate list. P3MeshCrossing holds one projected endpoint through a
sweep. Its local records and the query frame stay inside this module.


## Saved topology

The game-data provider supplies the scalar readers, count checks, FNV
identities and shape-node encoding. The spatial provider supplies box
intersection. Mesh owns schema construction, the two growing lists,
validation and sealing. The caller loans a packed table and a store and
work range as for seal. Only status zero publishes data. Code 1 marks
an incomplete primitive. Code 2 with reason 3 rejects a bad count and
reason 0x5033 means "invalid sealed topology". Code 8 requests a larger
unpublished loan. Encoding returns the cursor after the two lists or
GD_NONE on insufficient space. The generated decoder check includes
nonzero starting cursors, trailing bytes and malformed inputs.

## Integrated boundary

The mesh check will join rotation, convex, mesh, geometry and terrain
in PLAN order using the lead's shared declarations. The Rust adapter
retains the immutable store and projects the typed slices required by
the public API and private compatibility tests. It must remove every
Rust calculation from mesh.rs. The geometry and terrain providers
supply the contact and sweep consumers. All test files stay unchanged.
The fixture writer runs only in an isolated copy after the read tests.

The baseline workload is sealing and enumerating the triangle clusters
of the committed tables. Compare optimized wall time in alternating
pairs and record peak allocation for each implementation, including
input ownership and transient storage. No performance gate applies.
