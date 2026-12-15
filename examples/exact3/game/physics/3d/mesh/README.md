# Triangle mesh ownership

The shape owner publishes a P3Mesh after all tables seal successfully.
A loan of its numeric store lasts one query. Offsets are zero-based.
The builder retains temporary storage only for the duration of seal.
On refusal the caller discards the unpublished store and scratch.

| Rust surface | K entry or type | Owner |
|---|---|---|
| TriMesh3D, Node | P3Mesh and eight-word bounds nodes | Sealed data in the shapes table |
| TriMesh3D::seal | p3_mesh_seal | K validates each input and builds normals, incidence, adjacency, planar clusters, feature masks, projection limits and bounds tree |
| topology | p3_mesh_view | Borrowed vertex and triangle spans in input order |
| triangle_clusters | p3_mesh_clusters | K writes cluster numbers into a caller loan in triangle order |
| Data::{shape,encode,decode} | p3_mesh_shape, p3_mesh_encode, p3_mesh_decode | Schema and codec belong to the geometry layer. Decode must seal before publishing |
| canonical, plane, support_plane, intersects, covers, regions, query_triangles | p3_mesh_ functions with the same suffix | Read sealed rows, write through checked caller loans |
| unit_normal, admits, contact | p3_mesh_normal, p3_mesh_admits, p3_mesh_contact | Local arithmetic and per-query scratch |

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
The Rust harness contains 129 lines in tables.rs, 143 in dump.rs, 24
in forward.rs and 29 in project.rs. The adapter contains 87 more. It lends the store
and projects published rows into Rust collections for unported callers.
No Rust sorting or topology repair supplies the K result.

## Query walk

Pass the four placed binary64 vectors of the geometry frame to the
mesh query. Start the walk at node zero. Each call to
`p3_mesh_query_triangles` returns the next accepted leaf or the node
count. Read its three corners with `p3_mesh_query_corner`, then resume
at the next node. The tree skips disjoint subtrees and allocates no
candidate list. P3MeshCrossing holds one projected endpoint through a
sweep. Its local records and the query frame stay inside this module.
