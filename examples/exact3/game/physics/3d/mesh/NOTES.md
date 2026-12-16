# Mesh exchange

## For the lead

The mesh-only join still builds without geometry. For the integrated
join, append the three files in exchange/ after geometry and terrain,
then transfer.lsrk as in oracle/transport.py.
Resolve their imports once as in oracle/exchange.py. The root builder
already supplies part, scratch, patch and geometry. Add mesh_view,
shape_spans, regions and visitors when joining the extensions. No copies of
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

The three requested interfaces are in transfer.lsrk. For integration
with the lead's join use these substitutions from oracle/transport.py.

* Keep the directory's P3MeshView and full words together for
  p3_mesh_resident. The incident offsets are absolute. The binding
  uses p3_mesh_incident_at and borrows the local slice for support.
  Contact and sweep call p3_mesh_contact_admits on their local loan.
  Unpadded and transient views still use the existing K span path.
  Please expose a view accepting the used node prefix as well as the
  reserved capacity, with an explicit visible count for ghost faces.
* Route the mesh branch of p3_query_parts through p3_mesh_next_leaf
  and p3_mesh_part. p3_visit_triangle receives the three binary64
  corners in winding order. The single placed frame uses slot zero.
  The exclusive next node is independent of that slot.
* Call p3_mesh_shadow_meets from p3_geo_covers and p3_mesh_shadows
  for the lateral part of p3_scan_axes. Both consume p3_visit_axis.
  Only the other convex's edges ask for a pair. Triangle edges and
  projected segment differences each ask for one direction.

The root group join is unchanged. The mesh extension resolves the
shared definitions once after both providers are present. Arbitrary
Rust query visitors still receive one callback per accepted triangle.
