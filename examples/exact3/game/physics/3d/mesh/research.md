# Sealed triangle meshes

The Rust recorder calls the original crate for public topology, cluster
membership and errors. A second build appends a read-only observer to
the original module to read normals, incidence, adjacency, feature masks,
representatives, spans and nodes. Every public answer has to agree first.
The vectors include all 36 stored tables and 49 boundary or seeded cases.

TwoSum matters for a line through widely separated coordinates whose
rounded cross product looks nonzero. The normalized vector is formed
only after the six exact products have been accumulated. Invalid vertices
are refused even when the triangles do not reference them.

The sorted edge list is an ordinal permutation. Filling incident lists
backwards keeps input order. The same scratch holds cluster membership,
the breadth-first frontier and a spare merge buffer. Subtrees contain
exactly 2n−1 nodes. A pending subtree stores its input range in the slots
that will become its bounds, so building the preorder tree uses no
recursive calls. The sort compares centroid sums with ordinal tie breaks
and selects the last axis on equal extent.

Initial runs agreed on 85 tables and 1,501 sealed faces in native and
Wasm. The three-arm replay uses the 77 smaller tables, plus a separate
capacity and malformed-input test. The eight larger tables remain in
both compiled replays. Storage is sized at run time for production.
The current integration only replaces seal. The Rust implementation of
the source-plane builder can still use its original private tree helper.
