# Convex recipe findings

K owns the 24-sided prism, point normalization and sorting, exhaustive planes,
face projection, monotone chains, ordering, compaction, refusal tags and work
counts. Game math and physics core supply vendored scalar helpers. The current
Physics 3D checkout has no K implementation of the convex seal. The
boundary passes K's recipe to the actual dependency
ConvexHull3D::seal, which owns plane and incidence validation and the private
cached hull. Its result returns to hu_sealed. No local approximation to sealing
is used. The output loan holds 4,354 words. Each row has space for 64 ordinals.
K uses fixed local working arrays. Host allocations include conversions, the
loan's stack space, and the final object's own vectors.

The original nested triple loop failed verification with
`port.function 21 failed Lean cutpoint check`. A lexicographic while loop
retains evaluation order. The original ignored test passes with K counters for
one and two calls at both sizes. All four obstacle tests run in the overlay,
but none import the hull library. Cairn supplies real dependent coverage.
Serialized vertices and face ordinals are compared directly using the Data
reader. The 64-point cloud and 50-point sphere run through the native ABI.
A separate pair of 34- and 35-point sphere prefixes now checks both
sides of the face limit in the three arms and on Wasm. The samples do not establish near-coplanar robustness
beyond the Rust comparison or integrated performance parity.

See oracle/bench.csv for alternating optimized cube recipes including sealing
and encoding. Peak RSS includes the process. This experiment retains Rust.

The current kmutate scan refused 39 of 40 changes. test_extrema places
both Y extrema between the X endpoints and checks normalized coordinates.
It also passes an empty mask to the private outline function. The remaining
edit picks the same minimum ring ordinal. The outline and plane tests check
projection ties, tolerance and winding. The loan tests check that malformed
buffers precede point errors, that 65 points take precedence over a NaN and
that 64 repeated points reach the distinct-count check. The adapter sends
at most 65 points to K and preserves the full required count for the error.
See mutation-survivors.tsv and oracle/km.tsv.

The joined implementation and tests have no name collisions, unresolved
calls, signed i64 slices, arenas or needle comparisons. The maximum sum
of fixed locals in a single function is 2,048 bytes in the implementation
and 18,228 bytes in the tests. The Wasm replay links a two MiB stack.
Angle reductions with decimal literals use binary64. Prism step is a
binary32 local.

## Plane math

The current join takes base_sqrt and base_fabs from unchanged Exact3
base/libm sources. The original Rust crate still produces the stock
transcript. A second scratch build of its module calls the libm 0.2.16
crate for plane lengths and magnitudes. The observer compares every call
to the generated K ABI by bits, records the platform ULP distribution
and checks the complete hull transcript. In this Linux run, all 60,331
square roots and 236,265 absolute values matched K and the platform at
zero ULP. These totals count repeated arguments. The first attempt to
include generated bindings in the observer violated forbid(unsafe_code).
A separate binding crate keeps the Rust restriction in place.

## Baseline and evidence

Six alternating optimized pairs had equal checksums. Median Rust time was
45.143 ms and K time was 39.566 ms. Median process peak RSS was
2048 KiB for Rust and 2112 KiB for K. This shared machine
was under variable load. These measurements do not isolate heap allocation.
See oracle/bench.csv for every observation.

Both Lean builds reported 118 approved and 169 residual sites each.
All 26 groups passed the release, forced-check sanitizer and Pilot
comparison and ran again on Wasm. All 15 targeted mutations were
rejected by Wasm replay. The evidence includes the compiler and Rust version
for this run. Record arguments and floating fields still require joining
sources across both targets.
