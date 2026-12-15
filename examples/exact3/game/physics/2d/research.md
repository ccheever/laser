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

## Body and solver

The body oracle uses the six spin rates from tumble.rs and four extra
values. The row probes import the block diagonal from tests/unit/relax.rs,
probe the four active sets and the singular fallback, and vary restitution,
softness, joint mode and closing gaps. Private probes are appended in
scratch to the stock declarations, with no replacements in those builds.
The adapter replaces method bodies in a separate copy. Inputs cross the
ABI as records. Mutation checks compile independent renamed clones and
require an observable disagreement with at least one selected Rust answer.
An isolated debug probe initially failed with missing QueryWork and
unknown field counts, because the dependencies were release-mode.
Disabling debug assertions for the private probe matches those libraries.

The first 19-seed run left the sign of the two-point bias undetected.
A soft face still unloaded its first point, so the changed impulse was
clamped to the same zero. The second run left this and the closing-gap
assignment undetected (28/30). Reversing spin with a deeper first point,
and adding a positive gap inside the swept slop, produced different
answers. The next run rejected 30/30 with 437 vectors on three arms and
Wasm. The ABI checks compiled with 325 approved sites and 64 residual.
The private-method comparison is weaker than complete world replay.
The stock earlier_rows assertion fails at line 48 on reserved flags,
which Body::read explicitly rejects.

## Contact generation

The first stock adapter run exercises the methods in the initial 61-call
library. The later contact build additionally moves support selection,
box and general separating-plane scans for ordinary patches, capsule
clipping, segment sweeps and obstacle corner naming into K. Both builds
draw their definitions from the same K files. The latter ABI exposes
point, reach, feature and core separately, including the default second
point. Its support projection compares ordered float bits after zero
normalization. The public shape constructor still owns table allocation
in Rust. Geometry in the test bridge is flattened into temporary words,
so a successful comparison would not establish equal allocation counts.

The first four-fault samples detected missing boundary probes for
subnormal area, zero-angle nonunit input, overflow during prediction and
impulse reuse, pack padding, the second contact gap and the seed of a
single active point. The first expanded hand-seed set missed a clamp and
a motion bit (72/74). The clamp did not saturate on an invalid impulse
and the first two motion cases did not distinguish the boolean operators.
Keep those failures in the history when assessing the vector set.

The local coordinator merge at 9a723f226 added the sources window port
and new core groups. The sources snapshot still delegates registration,
contact-world hooks, receipts and candidates to Rust. The core World
specialization handles Transform and selected resources. Arbitrary
registered saved columns and hierarchy dispatch still require Rust.
The snapshot is vendored unchanged. This crate uses no local substitute
for a missing producer implementation. The two ordinals for a segment
come directly from its receipt. RG_FACE comes from the collide port.
