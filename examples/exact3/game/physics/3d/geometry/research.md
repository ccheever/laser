# Placed geometry experiment

## Differential

The inherited observer covers table sealing and decoding, placed frames,
mass, support, convex and mesh contacts, and ordered sweep callbacks.
The new negative-zero input uses the same Rust constructor. In the pin,
game/physics/core/src/math.rs check_vec3 calls check_finite and norm_zero
on each offset component. Copying the original offset preserved the sign
bit. shape.lsrk now calls pc_norm_zero before publishing the frame.
The measure rows include an empty part whose placement is arbitrary.
An absent collider instead produces zero and identity axes.

## Timing rule

Measure the mixed primitive mass workload in oracle/bench.rs. Use a
single optimized driver, alternate execution order and retain raw wall
nanoseconds and a repeated Rust control. Compare all ten output words
before timing, then compare the accumulated digest for every sample.
Each measurement uses a preconstructed box and capsule and cycles
power-of-two scales. Report the sizes of both input frames, live return
values and whole-process peak RSS. The loop has no scratch or heap
allocation. It includes generated native ABI cost on the K side.
A busy shared host and one process cannot establish performance parity.

The first 11 pairs of 200,000 calls had median Rust 6,730,822 ns,
K 8,540,436 ns and Rust control 6,102,008 ns. Digest
4507890536971976335 agreed in every run. The Rust input was 64 bytes
and the ABI frame 68 bytes. Optional results occupied 44 bytes each.
The process peak was 12,521,472 bytes including startup. These are
observations of this host and build only.
