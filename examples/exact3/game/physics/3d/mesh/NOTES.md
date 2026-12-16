# Mesh exchange

## For the lead

The mesh-only join still builds without geometry. For the integrated
join, append the three files in exchange/ after geometry and terrain.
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
exceed the maximum loan. The reader also needs a segmented byte loan
and wide positions. No local Rust algorithm substitutes for either.

The Rust query callback receives each triangle in order. The K node
and corner entries supply the continuation and values. If the caller
moves to K, expose its visitor with three PcPoint arguments in the
joined module and a mutable caller state argument. The internal
shadow-axis loop already writes directions in K. Incident offsets and
lists reside in the sealed store.

The current ABI projects one view at a time. For many shapes, a batch
entry that writes an edit Slice[P3MeshView] for all the ordinals in a
single pass would avoid rescanning the shape directory on every bind.
