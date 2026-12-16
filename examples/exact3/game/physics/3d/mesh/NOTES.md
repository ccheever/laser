# Mesh exchange

## For the lead

The mesh-only join still builds without geometry. For the integrated
join, append the three files in exchange/ after geometry and terrain,
then transfer.lsrk as in oracle/transport.py.
Resolve their imports once as in oracle/exchange.py. The root builder
already supplies part, scratch, patch and geometry. Add mesh_view,
shape_spans and regions when joining the extensions. No copies of
the shared declarations are needed.

The ordinary view checks nodes == 2 * triangles - clusters. A transient
source patch includes ghost faces for normal support but has a tree
over visible faces only. Please add a source view constructor taking
the visible triangle count separately, checking the full backing length
against all faces and the node range against visible faces. The source
adapter currently keeps that loan separate and uses the terrain path.

Please specify a segmented store for P3Mesh and the directory offsets
for a native seal beyond u32 word positions. A three-word triangle
index can still fit while the 33 words per face in the sealed store
exceed the maximum loan. See repro/mesh.lsrk. The integrated
game/data reader and writer now use 4 KiB fragments with a u64
remaining byte count. They no longer require a single byte loan.

p3_mesh_directory scans the shape sizes once and lends a typed
P3MeshView for every mesh. p3_mesh_register checks the cluster root
before reading its node. p3_mesh_next_leaf returns all three corners
and the continuation together. The geometry callback is an arbitrary
Rust FnMut. A caller moving to K can consume the same P3MeshVisit
record. The search caller still supplies its rank and grant closures.
