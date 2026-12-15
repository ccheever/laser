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

## Second audit A1 and A2 · Discarded results and producer callbacks

The old check accepted a Rust implementation of center_x that called
tr_center and discarded its answer. The observer now requires the output
to change when tr_center returns a default. In a separate run it corrupts
the return value after K completes. The reviewer's exact substitution
in a scratch copy failed with `adapter result unused: tr_center in ./through`.

The frame observer forwards the actual producer callbacks in both builds.
It observes no deadline before sync and a deadline of u64::MAX after
sync with moving clouds. It schedules post.depth, post.other and a linear
color pass individually. Rust and K report one, zero and one draws.
Defaulting either tr_draw or tr_until now changes the transcript.
The only unchanged default is tr_report. Rust has an empty report
method. Its call marker establishes execution only.

See evidence.json for the producer report and observer results. The
generated scan is in oracle/km.tsv. The reviewer confirmed the prior
lighting fix and the two implementation files.
