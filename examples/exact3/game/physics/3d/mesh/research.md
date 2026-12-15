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

## Projection and feature checks

A broader mutation survey found that changing `residual!=0.0` to
`residual==0.0` still passed 85 tables. The first joined run with
that seed stopped at `RuntimeError: unexpected exit status` because
Node returned 0, reporting 85 tables, 73 sealed, 12 refused and 1501
faces. A triangle at (2^80,0), (1,1), (0,1) leaves a unit residual
between opposite large terms. Dropping it changes acceptance. Four
more tables exercise nonfinite X and Y and exact index bounds.

The [expanded check](evidence.json) compares 90 native and Wasm tables
and samples 74 sealed tables for representative planes, exact support
values, concavity, containment, canonical ordinals and feature admission.
There are 82 table tests on three arms and one transport check. All 22
targeted K edits and an early adapter return failed their replays. A
larger survey still has coplanarity threshold survivors under study.

The [native test run](integration.json) used the original four-file K
seal build at 62ae9260d, before the feature helper addition. Both seal
tests including the hourly table corpus ran. Sixteen seam and eleven
mesh corpus tests passed with Rust contact still active. Integration
passed 10, with both hourly slides, a hull law and the fixture recorder
ignored. No fixture was modified. This test run earns no group-wide
integration claim.

## Traversal

The next seven tables separate planar distance equality, rounded
normal disagreement and crease entry. Of 97 tables, 81 seal and 16
return the original error. Each sealed mesh supplies two box requests.
The reference records every emitted binary64 vertex in visit order.
Three crease meshes supply 48 sweeps. Nine miss the band, 39 reach
it, and 19 produce a point. The replay compares projected paths,
times, visited nodes, coverage and both ways to produce a contact point.
Near cancellation, K splits the products before summing all 60 terms.

The adapter still replaces sealing alone. The expanded oracle checks
the private calculations directly. All 40 targeted edits failed and
89 table cases plus the capacity case passed the three-arm test.

## Region and saved topology

Region projection computes the closest point and the local feature in a
single traversal of the three nonzero sealed edges. Spatial box intersection
uses game_space_meet from the unchanged spatial provider. The cluster bounds
use the same binary32 placement order as the Rust geometry. The convex and
geometry groups still need to supply the general segment and placement
functions. The mesh-local projection and basis calculations can then use
those functions directly.

The codec uses the game-data preorder schema and primitive reader and
writer. It seals before publishing. It maps a failed seal to the start
of the topology and the public error text "invalid sealed topology".
Counts and truncated primitive reads keep their original offsets. The
Rust driver compares the cursor as well as each refusal. Its deterministic
generator uses seed 0x39d157a1 and varies prefixes, counts, coordinate
bits, winding, indices, truncation and trailing bytes.

One early Wasm probe gave `AssertionError: codec comparison 1, 1 !== 0`.
The harness had passed the address of the header flag to a scalar argument.
Passing its value fixed it. The revised test agrees with the original
shape encoding, 209 decoding fixtures and the million generated streams.
The direct native comparison checks all successful payloads by reencoding
and comparing the cluster indices. The original Cargo adapter still
projects only K sealing. No codec integration credit is claimed.

## Whole seal check

The full check on the expanded mesh library verified 449 sites and
retained 431 runtime checks on each target. The 100-table comparison,
303 three-arm tests, 57 targeted faults, native adapter bypass and
one million generated cases are recorded in evidence.json. The latest
integration.json identifies that same K source and the projection.
The original test inputs are unmodified. The two ignored slide families,
the ignored hull law and the fixture writer remain outside this check.

The query mutation campaign took longer than the single-seed tests.
One edit changed the end condition to include the node after the tree.
With a zeroed spare slot, a malformed skip can repeat an earlier node.
Six deliberately altered traversals timed out and are separate from
the 30 prompt refusals. Four others require exact-touch and widened
box cases. The early run was interrupted and the second used a
45-second per-fault deadline.

## Boundary audit follow-up

The first forty faults selected by kmutate per implementation gave the
following counts before adding regressions. Timeouts stay separate.

| File | Refused | Survived | Timed out |
|---|---:|---:|---:|
| normal | 33 | 7 | 0 |
| order | 31 | 9 | 0 |
| tree | 36 | 4 | 0 |
| seal | 35 | 5 | 0 |
| features | 36 | 4 | 0 |
| query | 30 | 4 | 6 |
| crossing | 24 | 16 | 0 |
| region | 36 | 4 | 0 |
| codec | 28 | 12 | 0 |

The replay ran on isolated copies using `./mesh/check.sh audit`.
See mutation-survivors.tsv for equivalent edits. The query now bounds
tree traversal by the available nodes. Its old open loop timed out on
a mutated termination test, two malformed address calculations, two
invalid skip offsets and a zero increment. The first mutation no longer
has a matching expression. The other five have individual seeds.
The crease comparison now includes projected slab boundaries, the
last entry from another visited face, and cancellation below a binary64
ulp. Near-zero projections include an underflow to negative zero in
the segment ratio, and squared costs of f32::MAX and infinity.
The codec checks private shape subtree offsets, capacities at one and
two header words, error progress and an unchanged destination for a
short write. The first combined codec test failed Lean's cutpoint check
with 571/1116 sites. Moving the payload comparison to a separate helper
allowed verification with the same comparisons.

The next projection retains the sealed K store for the lifetime of
the mesh. Seal and successful decode project the same layout for the
remaining Rust clients. Decode retries an unpublished loan on code 8.
The shape descriptor carries wire ids and field tags from K. The
projection restores the build-only static Rust field names. The
projection runner now also compiles the original codec driver against
these three methods, compares all 213 rows and repeats with each
method individually bypassed.
