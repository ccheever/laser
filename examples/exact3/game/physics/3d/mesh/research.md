# Sealed triangle meshes

The Rust recorder calls the original crate for public topology, cluster
membership and errors. A second build appends a read-only observer to
the original module to read normals, incidence, adjacency, feature masks,
representatives, spans and nodes. Every public answer has to agree first.
The vectors include all 36 stored tables and 67 boundary or seeded cases.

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

## Differential results

The current [verification](verification.json) includes 103 tables, of
which 87 seal with 1,527 faces and 16 return the recorded error. All
three arms compare every word, including the largest trees. The harness
instantiates one replay with small arrays and another with room for the
largest input. This keeps the small cases inexpensive and avoids a
separate native-only claim. There are 317 tests including the private
publication case and 213 codec cases. Lean approved 455 sites and left
428 dynamic checks per target on the mesh-only join.

The generator used seed 0x39d157a1 and matched 332,864 successful
decodes, 162,289 truncated inputs, 145,266 invalid counts and 359,581
invalid meshes. It compares the byte cursor, failure position, reason,
encoded topology and cluster ordinals. The generator exercises nonzero
starting positions, trailing bytes, malformed coordinates and counts.
One earlier Wasm test reported `AssertionError: codec comparison 1, 1 !== 0`.
The harness had passed the address of the header flag to a scalar argument.
Passing its value fixed it. The revised test agrees with the original
shape encoding, 212 decoding fixtures and the million generated streams.
The direct native comparison checks all successful payloads by reencoding
and comparing the cluster indices.


An early mutation dropped an exact expansion residual but still passed
85 tables. A triangle at (2^80,0), (1,1), (0,1) leaves a unit residual
between opposite large terms. Dropping that term changes acceptance.
The corpus now refuses this change. The targeted replay rejects 91 K
edits, including incorrect topology selection and admission.

## Consumer checks

The contact suite uses the geometry and terrain groups' committed Rust
recordings. It substitutes the new publication, placed-frame, patch
and rank paths in the joined replay. Wasm checked 303 mesh contacts,
312 source contacts, 104 sweeps and 103 shadow cases. Three private
tests cover the directory, malformed loans and visitor state. All 825
passed on the three arms. Inlining the directory assertions in the
existing shadow loop prevented Lean from checking its cutpoints.
Factoring out p3_mt_loan resolved the failure without dropping a check.

The integrated projection discards the original mesh implementation.
A sealed mesh retains a K view into a shared allocation. The shape
owner creates a fresh directory on publication. Looking up one ordinal
scans the sizes of the sealed items, so binding an entire table one
ordinal at a time can take quadratic work in the number of shapes.
The source plane's ghost faces are excluded from its visible tree.
That transient store continues to use the terrain provider directly.

Search retains its user-supplied rank and witness callbacks. K selects
the winning axis for each local triangle, retries clipping without
calling rank again and updates one bound across the search pass.
The source plane, shape and contact providers are the existing K groups.
World publication, integration, the rest of CCD and solver behavior
remain outside this row. No local implementation of another crate
was added.

## Integration and limits

The stock and adapted release suites each passed 454 tests, failed two
and ignored 155. The failure text matches after removing thread IDs.
The old hull bytes assertion in durable_save and the generated-4 loaded
boundary assertion in observe preclude rung 3. See [the full output](integration.json).
Heightfields passed two tests. Hulls passed four with one ignored. All
29 selected unit tests, eight interior-edge tests and six mesh-save
target tests passed with ignored cases enabled. The save recorder wrote
the same two files in both disposable trees. These focused runs overlap
the default suite. Rust world tests give replay credit, with no claim
of three-arm replay of an entire simulated world.

The first negative run selected an ignored ricochet test without
enabling it. Four controls survived. The runner now includes ignored
tests and requires exactly one executed case. The zero-capacity scratch
fault also survived a round-only contact. The observer now requests
box clipping. A stock observer provides the answer before any fault
is injected.

A native sealed store still cannot exceed u32 word positions. A Reader
with more than u32::MAX bytes remaining exceeds the binding, even for
a small first mesh. The growing decode buffers saturate at u32::MAX,
so doubling no longer skips the last usable size. The wide native case
needs segmented loans and offsets. This is an R12 gap.

## Timing and allocation

[Raw samples](bench.json) alternate the engine run first. Each timed
sample contains 32 passes over all 103 tables. Median elapsed time was
39.58 ms for K and 71.72 ms for Rust on the shared host. A separate
counting allocator observed peaks of 94,164 and 154,612 live bytes
above the resident input corpus. Both paths create owned input, seal
and return cluster ordinals. K uses packed words, Rust uses typed
vectors. The comparison includes temporary buffers, excludes table
parsing and does not include the additional typed projection required
by the integrated Rust API. It measures this workload only.

## Mutation sweep

[The changed-file audit](sweep.json) tried 129 mutations across access,
directory, placed and regions. The check refused 121 with no timeouts.
Eight changes preserve the observable answer. Each has a reason in
[mutation-survivors.tsv](mutation-survivors.tsv). A refusal includes a
compiler rejection or a failed replay. These counts are separate from
the 91 selected K mutations and 52 runtime binding controls.

The initial directory sweep let a second cluster use the wrong root.
The check now compares the headers for all accepted Rust tables and
rejects a disconnected second leaf whose end equals its own index.
The size guard is also exercised near u32::MAX without allocating a
multi-gigabyte array. The first sweep of region selection let two
changes read an axis before receiving a grant. The added unranked
case supplies no axes. Both changes now fail.
