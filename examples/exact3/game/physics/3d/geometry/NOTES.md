# Geometry handoff

## For the lead

The group join still requires only rotation, convex, mesh and the three
shared modules already supplied to geometry. The extended native test
also links bodies, broad and terrain in plan order. It uses the K tree
adapter with p3_node_query, p3_hit_id, rigid pose validation and
source geometry. The regular provider path remains usable without those
later groups.

Please include shared/shape_spans.lsrk, shared/mesh_view.lsrk and
shared/regions.lsrk in the geometry dependencies of oracle/join.py
along with shared/geometry.lsrk. Deduplicate shared/geometry.lsrk when
including terrain. The existing provider closure omits all four when
building just geometry. For the retained body and child lookup add
shared/body.lsrk and shared/proxy.lsrk there as well, once each.
The extended join resolves the imports against the live modules.
For mod.rs the following data still has to cross the adapter.

* P3ProxyRow needs collider.offset and inputs.relative (translation,
  rotation and scale) keyed by child generation. It supplies root,
  presence, material, masks and bounds today. A child's local shape
  may have a different key from the body used by Geometry::place.
* P3RegionRank and P3RegionBound now perform the ordered reductions.
  Neither computes a grant. The search provider must expose the
  captured trajectory, remaining interval, advance budget, region
  witnesses and grant operation for each normal, gap and share.
* P3MeshView requires nodes == 2 * triangles - clusters. A transient
  terrain patch has ghost triangles in its incident lists. Expose a
  separate visible count or a checked constructor for that layout.
  K currently uses the terrain header for those incident addresses.
* Each resolved store has local ordinal zero. For long-lived placed
  frames provide the table identity, original wide ordinal and a
  borrow into that table. Parts and patch snapshots also need the
  owning collider keys to persist beyond the current pair. The local
  snapshot keys 0 and 1 apply only for the duration of that call.

The root gate writes combined.json, imports.json and shared evidence.
Run it in a scratch copy if the group is restricted to its own directory.

The native bridge uses the unchanged constructor prefix of the parent
vendor/game/physics/core/query/geometry.lsrk through pc_convex. To expose
it in the common dependency selector, add query/geometry to the core
file list in oracle/join.py. No additional copy of the physics-core
sources is needed. A query consumes a rounded core, a closed hull or
an open triangle with both windings. Rust owns the typed caller.

The geometry owner now consumes shape_spans and mesh_view from the
lead's shared directory. Keep the host Session alive across snapshots.
For mod.rs please provide a borrowed World column provider for
ShapeRef and RigidBody3D.motion_kind plus game/data's field cursor
plan with the per-slot defaults, skip operations and reader position.
A plain current-version byte slice cannot represent an evolving read.

For query_shapes.rs include shared/visitors.lsrk after the broad tree
providers. P3PartVisit owns winding and slot identity. The original
query_leaves and query_parts clients accept capturing FnMut closures.
Neither the id sink nor the visit row carries those captures or the
private physics-core Convex destination. For a fully K caller, expose
the consumer's query state and accept packed hulls and leaf ids there.
For cast_shape expose authored::shape_geometry's validated World table
lookup and its failure order. The current query takes a selected store,
so the original table identity and ordinal are lost before that call.

The extended geometry projection consumes the existing query constructor
with Arena arguments. The shared mesh reach helper
uses pc_abs64, which preserves -0.0. The integrated geometry extent
entry clears the sign bit as the Rust array map does. Please provide
that behavior in shared wide geometry for the common join.
