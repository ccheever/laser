# Planar physics study

## Scope and method

The first workload measures 200,000 validations of the convex square in
tests/topology.rs, with vertex storage allocated outside each loop.
Compare Rust and K durations in nanoseconds within alternating pairs after
one warmup. A repeated Rust run is the noise control. Both check every
result. Neither timed loop allocates. Record the combined high water mark
of the executable. This does not isolate per-arm stack cost. A standalone
comparison cannot qualify the engine for replacement.

The snapshot in vendor/game contains unmodified implementation K sources
of core, math, data, collide, spatial and physics/core. oracle/join.py
selects transitive declarations because the vector and quaternion types
have floating fields and cannot use the integer-only import protocol.
No physics/sources tree was available. No local replacement yet.
LLP 0041.004 motivates fixed-width indices and charges. The binary32
operations follow examples/game via the published game/math port.
Do not infer the correctness of ABI conversion or behavior from Lean
site counts.

## Sealing

The public Rust harness links the stock release library. The shape
vectors compare the first refusal and signed binary32 input words.
The polygon cross product can overflow even with finite components.
A degenerate edge does not override an earlier nonfinite coordinate.
K validates one record at a time. Rust owns allocator, table order,
sharing and persistence. The adapters are experimental.

All 75 cases passed native optimized, sanitizer, Pilot and Wasm. The
three seeded faults changed 3, 6 and 3 answers. Lean approved 15 sites
and left 16 checked on each target. [Samples](oracle/bench.txt) show
large noise and no basis for a speed claim. The initial linker invocation
failed with "posix_spawn failed: No such file or directory" until clang
could locate the versioned wasm-ld. The benchmark needed CARGO_PKG_NAME
for the components macro.
