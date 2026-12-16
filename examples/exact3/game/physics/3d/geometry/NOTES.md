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
