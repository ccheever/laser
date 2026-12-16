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

The generator used seed 0x39d157a1 and matched 332,900 successful
decodes, 162,289 truncated inputs, 145,266 invalid counts and 359,608
invalid meshes. It compares the byte cursor, failure position, reason,
encoded topology and cluster ordinals. The generator exercises nonzero
starting positions, trailing bytes, malformed coordinates and counts.
One earlier Wasm test reported `AssertionError: codec comparison 1, 1 !== 0`.
The harness had passed the address of the header flag to a scalar argument.
Passing its value fixed it. The revised test agrees with the original
shape encoding, 212 decoding fixtures and 1,000,063 generated streams.
The original million retain their order and seed. Each component of
each corner in the first face also takes seven fixed bit patterns,
including both zeros, infinities, a NaN and signed subnormals.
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
A sealed mesh retains a K view into a shared allocation. K scans
the shape sizes once, then fills a borrowed array of shared P3MeshView
records using constant-time span lookup. Each register checks all
cluster roots against the sealed range. Previously the Rust adapter
called K once per ordinal and each call rescanned the table. K writes
vertex rows and returns one visited leaf together with three corners.
Production triangle slices borrow the store through as_chunks. The
Rust compatibility tests access private fields directly, so cfg(test)
also copies index triplets and converts the K normal rows to Vec3.
The source plane's ghost faces are excluded from its visible tree.
That transient store continues to use the terrain provider directly.

Search retains its user-supplied rank and witness callbacks. K selects
the winning axis for each local triangle, retries clipping without
calling rank again and updates one bound across the search pass.
The source plane, shape and contact providers are the existing K groups.
World publication, integration, the rest of CCD and solver behavior
remain outside this row. No local implementation of another crate
was added.

## Shared incident and visitor records

The integrated join imports P3MeshView from shared/mesh_view.lsrk
and P3PartVisit and P3ShadowAxis from shared/visitors.lsrk.
The query adapter converts a single triangle event to the three
external Point values. The world query branch takes the same K event.
The previous private row held three points beside the continuation.
The continuation now accompanies the shared part record.

The incident comparison checks the Rust order at every vertex of
each accepted table and a missing position after every run. A second
mesh in a directory is corrupted independently to check displacement.
Malformed offsets and out-of-range face ids must fail before a support
test. The public shape owner retains one validated view per mesh.
The full store and a transient terrain patch have different layouts.
The latter still uses its original K spans.

The same shadow visitor feeds triangle coverage and sweep ranking.
A box aligned to a horizontal triangle emits three triangle sides
and sixteen nonzero convex directions. A sphere above the interior
emits three sides and three projected segment differences. The checks
include sign bits on the paired directions, clipping, callback order
and the transition from overlapping to separated shapes.

## Integration and limits

The stock and adapted release suites each passed 454 tests, failed two
and ignored 155. The failure text matches after removing thread IDs.
The old hull bytes assertion in durable_save and the generated-4 loaded
boundary assertion in observe remain failures. Under the stock control
rule, the check requires identical failures, output, test digests and
counts. The unchanged run before these edits exited 1 on the same two
failures. This report reserves rung 3 for a passing crate suite. See [the full output](integration.json).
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

## Reader, writer and native limits

The integrated adapter lends at most 4 KiB of the Reader at a time.
K returns the number of consumed bytes, a separate error offset and
the number of words written. Count checks use the full u64 remaining
length. The same packed input enters the public seal and the decoder.
An early streaming comparison failed at case 64. The Rust cursor
stayed at 50 and End.at was 52. The K error used the cursor. It now
reports the available length on a partial word.

A second comparison sends the same generated streams through the
installed codec and checks both borrowed topology slices by bits.
Another 275 checks cover real split counts, payloads, suffixes and
incomplete words near 4 KiB and 8 KiB. The three-arm transfer replay
uses the 87 sealed Rust tables, two queries per table, five-word
fragments, typed projections and five private tests. The Wasm arm
also calls the empty-directory ABI. Wasm borrows the table directly
to avoid placing an 18,064-word array on its stack.

The optimized native min/max probe compares 98 answers by bits.
On this x86 host a tie selected the second operand. Using the first
one failed for +0 and -0. The probe supplies the target flag to K
and the private tests cover both rules. Mesh bounds use physics-core
deterministic extrema. Dot products for projection intervals begin
at positive zero. The probe checks the standalone tie rule and does
not replace those operations. The observer also varies admission
points and normals, query bounds, travel, slop and last direction.

The remaining R12 gap is a retained table above u32::MAX words.
[The reproducer](repro/mesh.lsrk) shows a native size calculation
that succeeds where the binding cannot accept the result as one loan.
The shared geometry Shapes3D codec is a separate provider and still
uses whole byte loans. The streamed codec here is for TriMesh3D.

## Timing and allocation

[Raw samples](bench.json) alternate the engine run first. Each timed
sample contains 32 passes over all 103 tables. Median elapsed time was
25.63 ms for K and 62.39 ms for Rust on the shared host. A separate
counting allocator observed peaks of 94,164 and 154,612 live bytes
above the resident input corpus. Both paths create owned input, seal
and return cluster ordinals. K uses packed words, Rust uses typed
vectors. The comparison includes temporary buffers, excludes table
parsing and does not include the additional typed projection required
by the integrated Rust API. It measures this workload only.

## Mutation sweep

[The changed-file audit](sweep.json) tried 129 mutations across access,
directory, placed and regions. The previous check refused 121 with no timeouts. The current check
retains those results as history. The provider join has changed.
Eight changes preserve the observable answer. Each has a reason in
[mutation-survivors.tsv](mutation-survivors.tsv). A refusal includes a
compiler rejection or a failed replay. These counts are separate from
the 91 selected K mutations and 84 runtime controls. Those controls
cover 28 calls in the integrated adapter. For each one a skip and a
corruption after the K call must change an assertion or observed bits.
The corresponding stock binary supplies the Rust answer for the same
test and must fail that sensitivity check. This last comparison is at
the observer boundary. Internal K helpers have no matching Rust ABI.

The initial directory sweep let a second cluster use the wrong root.
The check now compares the headers for all accepted Rust tables and
rejects a disconnected second leaf whose end equals its own index.
The size guard is also exercised near u32::MAX without allocating a
multi-gigabyte array. The first sweep of region selection let two
changes read an axis before receiving a grant. The added unranked
case supplies no axes. Both changes now fail.

The shared visitor update changes one production file, transfer.lsrk.
Its sweep uses the Rust table and feature vectors, the shared calls
and the additional private transfer tests. The four unchanged files
retain their earlier input hashes under historical in sweep.json.
The audit verifies the archived receipts and checks the merged inputs
separately. It excludes these older counts from the current sweep.

The initial Wasm stage refused 37 of 40 edits and the three remaining
ones passed the original private tests. A zero-length view obtained
from p3_mesh_open also has zero triangles. The triangle guard alone
therefore masked a weakened length guard. The added ABI check sets
the length to zero on a view that still claims one triangle. The
unchanged entry refuses it with contract status 4. I replayed this
one edit with the public entry exposed and the new check refused it.
The receipt records both outcomes. The two remaining edits preserve
behavior for feature 3 and at the split between serialized lists.
The exact arguments are in mutation-survivors.tsv.
