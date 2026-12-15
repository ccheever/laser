# Convex recipe findings

K owns the 24-sided prism, point normalization and sorting, exhaustive planes,
face projection, monotone chains, ordering, compaction, refusal tags and work
counts. Game math and physics core supply vendored scalar helpers. No physics
3D port is present. The boundary passes K's recipe to the actual dependency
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
reader. Large 64-point and 65th-face cases run through the native ABI in
addition to the small three-arm vectors. Pilot's single-test fuel limits large
exhaustive searches. The samples do not establish near-coplanar robustness
beyond the Rust comparison or integrated performance parity.

See oracle/bench.csv for alternating optimized cube recipes including sealing
and encoding. Peak RSS includes the process. This experiment retains Rust.

The separate kmutate scan refused 31 of 40 changes. I replayed the six
behavior-changing survivors against the new tests and each was refused.
The remaining three keep the selected value or ordinal and are explained in
mutation-survivors.tsv. The extra private-plane test puts a point exactly
on the tolerance and checks which axis wins a tie. The outline fixture
places two distinct points at the same projection to check stable ordering
and minimum ring size. K requires named constructor fields in declaration
order, even in a test. See oracle/km.tsv for scan results.

## Baseline and evidence

Six alternating optimized pairs had equal checksums. Median Rust time was
40.989 ms and K time was 51.016 ms. Median process peak RSS was
2048 KiB for Rust and 2048 KiB for K. This shared machine
was under variable load. These measurements do not isolate heap allocation.
See oracle/bench.csv for every observation.

Both Lean builds reported 115 approved and 169 residual sites each.
All 20 groups passed the release, forced-check sanitizer and Pilot
comparison and ran again on Wasm. All 12 targeted mutations were
rejected by Wasm replay. The evidence includes the compiler and Rust version
for this run. Record arguments and floating fields still require joining
sources across both targets.
