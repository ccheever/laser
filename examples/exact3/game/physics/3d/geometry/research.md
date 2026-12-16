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

## Native projection

The separate integration build reaches bodies for rigid pose validation,
broad for p3_tree_node_batch, and terrain for source sealing and contact.
The Rust visitor consumes the cursor one part at a time. Triangle corners
come from the same K node as the next cursor. The two-sided triangle
connectivity is constant. The physics-core Convex constructor remains a
Rust client. The typed World, reference-counted shape mirrors and
cross-version Reader are also Rust. No external crate or copied base
snapshot was added. The existing parent vendor tree supplies game/math,
game/physics/core, game/data and game/spatial.

The unmodified native tests passed the 15 selected library cases,
including all matrix and rest cases, and all four cases in the queries
target. Physics-hulls passed five with ignored cases enabled. The
independent free-flight and contact witnesses stay in the Rust test
oracle. The test rows only claim rung 1 because the full scenes run
through native K, while the three-arm differential exercises smaller
geometry operations.
