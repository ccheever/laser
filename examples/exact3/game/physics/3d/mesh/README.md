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
