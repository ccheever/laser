# Terrain audit response

The independent review refuted the payload comparison. I withdrew both
implementation rows while correcting it.

## F1 and F2 · Signed zero and the false equivalence claim

The old explanation overlooked the zero right operand at the lighting
call. I removed that entry from mutation-survivors.tsv. Before changing
the implementation, I ran the new negative-zero case against it.
`laser_test_zero_lighting` failed. The stock and native adapter outputs
disagreed at byte offsets 12, 44 and 76. The sun, fill and ambient words
were all 0 in Rust and 2147483648 in K.

`tr_max` now takes the second argument on equality. This selects the
positive-zero floor even when the first argument is negative zero.
`edge_payloads` in oracle/private.rs checks each word after
`TerrainPatch::from_lighting` and encode. The inputs include both signed
zeros, -1, a NaN, the smallest positive subnormal and 1. The
`signed-zero` edit in oracle/mutations.tsv restores the old comparison.

## F3 · Normal steps

`edge_normals` records every vertex word of a one-cell grid with a steep
profile at 5e-5, the two binary32 neighbors of 1e-5 and 1e-5 itself.
The `normal-floor-x` and `normal-floor-z` edits raise each floor to
1e-4 independently.

## F4 · Cloud axis

The cloud example now also uses storm axis [0, 1]. The payload cases check
all twelve packed cloud words, including word 31 at byte 124. The
`cloud-axis` edit excludes the first row's last component.

## Remaining reviewer mutations

* T2 removes the positive-depth comparison. Earlier checks require finite,
  strictly ordered back and front coordinates. Their exact difference
  is at least one binary32 subnormal quantum. With gradual underflow it
  stays positive, and the separate finite check rejects overflow.
* T5 changes wrapping multiplication to checked multiplication. Each
  incremented dimension is at most 2^32. The preceding test rejects
  both dimensions being maximal, so the product is at most 2^64 − 2^32.

## Reproduction

Run `./check.sh` for the two native observers, device-free producer
report, three-arm and Wasm replay, targeted edits and Cargo tests.
The device-free scene drives the producer callbacks with a camera.
Skipping any of the 15 K operations fails the call check. Skipping
`tr_elevation` must also change the result or terminate the observer.
`./check.sh k-only` uses the committed shader and vector data without
a Rust checkout.

The archive run passed 83 groups, all 29 targeted edits, four Terrain
tests and four Foliage tests. I restored the three rung 3 rows after
both Cargo suites passed. Three of the 15 bypasses (draw, report and
until) are detected by the missing call in this input. The device-free
frame reports one record and zero draws. The Cargo pixel tests exercise
the GPU path using SwiftShader. See evidence.json for the complete run.
The generated scan rejected 105 of 108 edits. The other three preserve
the result on equality as shown in mutation-survivors.tsv. See
oracle/km.tsv for every outcome. The coordinator decides the outcome
of the new independent review.
