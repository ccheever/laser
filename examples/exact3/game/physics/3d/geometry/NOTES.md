# Geometry handoff

## For the lead

The group join still requires only rotation, convex, mesh and the three
shared modules already supplied to geometry. The extended native test
also links bodies, broad and terrain in plan order. It uses the K tree
adapter with p3_tree_node_batch, p3_hit_id, rigid pose validation and
source geometry. The regular provider path remains usable without those
later groups.

Please include shared/shape_spans.lsrk, shared/mesh_view.lsrk and
shared/regions.lsrk in the geometry dependencies of oracle/join.py
along with shared/geometry.lsrk. Deduplicate shared/geometry.lsrk when
including terrain. The existing provider closure omits all four when
building just geometry. For the retained body and child lookup add
shared/body.lsrk and shared/proxy.lsrk there as well, once each.
The tests currently use a borrowed placed frame, store and accepted
pose for one query at a time. The shared records need no field edits.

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

The extended geometry projection consumes the existing query constructor
with Arena arguments. The common query caller needs a borrowed visitor
context for leaves and parts, or K operations for all of the caller's
captured search state. Please expose that state and the authored
ShapeSource lookup from the World owner. The shared mesh reach helper
uses pc_abs64, which preserves -0.0. The integrated geometry extent
entry clears the sign bit as the Rust array map does. Please provide
that behavior in shared wide geometry for the common join.
