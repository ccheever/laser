# TC4 MPP lane report

## What you built

[observed] Implemented the MPP matmul lowering, device differential and schedule
search requested by lane tc-mpp. The recovered work resumed at 2026-10-28
07:14 UTC with a 10:14 UTC deadline. Work is uncommitted for the orchestrator;
no network, sub-agents, stashes, clones, pushes or process killing were used.

[observed] Governing context: LLP 0010 [§5.3](../../llp/0010-faster-than-rust-cpu-and-gpu.rfc.md#53-what-the-meaning-covers-and-floats),
[§5.7.4](../../llp/0010-faster-than-rust-cpu-and-gpu.rfc.md#574-if-the-tile-compiler-is-built)
and [§5.7.6](../../llp/0010-faster-than-rust-cpu-and-gpu.rfc.md#576-build-plan)
are in current and Draft; foundation is empty. This work uses the allowed
Metal/vendor-primitive path, explicit schedule search and device envelopes.
It introduces no heuristic optimizer, Rust dependency, new gate or proof
claim. The covering documentation updated is [SEMANTICS.md](SEMANTICS.md);
there is no LLP-corpus maintenance hand-off.

[observed] Added one last-stage instruction, `Instruction::CooperativeMatmul`,
with declared SIMD-group participation and boxed `TensorRegion` operands in
[`src/lowered.rs`](src/lowered.rs). The printer emits its tensor wrappers,
MPP descriptor, cooperative fp32 destination, matmul and store directly.
There is no arbitrary source-text escape. Four complete SIMD groups enter
uniformly. The operation reads lhs[M,K], rhs[K,N], optional initial[M,N], and
writes result[M,N], with widths/types and allocation bounds explicit.
Footprints count elements, not bytes; outside the M/N far edges, reads are
zero and writes are suppressed. One collective owns those accesses, not 128
independent writers. It implies no surrounding threadgroup-memory fence;
staged producers and consumers use explicit `Barrier` nodes.

[observed] The supported contract requires **full K**: lhs.origin[1] and
rhs.origin[0] are literal zero, and both K shapes equal their backing
allocation's K bounds. M/N origins start inside the allocation; shapes agree
on M/N/K and coordinates fit signed i32. Dynamic descriptor K then reads
exactly the declared contraction. The printer asserts the full-K invariant.
A typed negative K sub-slice probe exposed accesses beyond its advertised
clipped rectangle, so arbitrary K sub-slices are outside this instruction's
contract. Fixed descriptor K also rejects nonmultiples of 16; dynamic K
handles ragged contractions. These restrictions are documented, rather than
claiming a broader memory abstraction than the exercised SDK provides.

[observed] `LoweringOptions` replaces `simdgroup_matrices` with
`matmul: MatmulLowering::{Scalar, Simdgroup, Mpp}`. MPP requires 128 threads,
fp16/bf16 inputs, fp32 accumulation, M/N/K tile extents divisible by eight,
and at least one of M/N divisible by 16. Other MPP schedules use the ordered
scalar alternative. The existing 8×8 SIMD lowering remains separately
selectable. A fixed pattern recognizes a zero-initialized, canonical
load/load/matmul K carry followed by a store; for M/N tiles at most 64 it
contracts the complete K loop into one device-buffer MPP operation with zero
threadgroup staging. Generic eligible products retain their explicit K loop,
threadgroup tiles, initial accumulator and barriers. Source grid orientation
is preserved to match TC3's existing output-ownership convention.

[observed] `laser tile emit|run --matmul mpp|simdgroup|scalar` selects the
lowering; `--scalar` remains an alias and existing defaults remain SIMD/32
threads. MPP needs `--threads 128`. Added a tangible
[`gemm_bf16.tile`](examples/gemm_bf16.tile) example.
[`tune_gemm`](examples/tune_gemm.rs) searches IR parameters, `MATMUL` and
`THREADS`; it defaults to three independent epochs of 25 device samples per
candidate, each after at least five dispatches and 250 ms warmup. It retains
all samples and loads, ranks the pooled median, and checks every output in
every epoch against full ascending-K fp32 CPU products. Device tests and the
example require `LASER_TILE_DEVICE=1`. The library's explicit device calls
remain available without an environment gate.

## What was verified and how

[observed] `cargo build --workspace --offline` and the release example build
passed. `cargo test --workspace --offline --no-fail-fast` passed with **829
reported passes, zero failures and three existing ignored tests**. This
ordinary run skips the gated device bodies. Strict
`cargo clippy -p laser-tile --all-targets --offline -- -D warnings` passed.
Logs are in [`bench/tile/results/tc-mpp/`](../../bench/tile/results/tc-mpp/).
Every maintained source file is below 1,500 lines. `git diff --check` passed.

[observed] `LASER_TILE_DEVICE=1 cargo test -p laser-tile --offline device_ --
--nocapture --test-threads=1` passed **all 11 device test functions**, including
the existing emitter/numeric regressions under MSL 4.0. New MPP tests cover
fp16, bf16 and both mixed pairings; direct and staged products; nonzero initial
accumulators; 1×1×1, 67×71×73 and 17×19×23; all four prefill shapes; and
513×515×2053. The prefill/large-ragged tests compare **13,635,590 elements**
against full ascending-K fp32 reference products. Maximum absolute errors
were **0.000663758 for fp16** and **0.000442505 for bf16**, within
`0.002 + 0.0002*abs(reference)`. The cancellation fixture returns exactly
255.75 for both types. The fast CPU oracle separately agrees bitwise with
the tile interpreter and passes order and separate-multiply/add fixtures.

[observed] The bf16 CLI example ran on device and reported agreement. Both
fp16 and bf16 emitted shaders compiled offline with `xcrun metal
-std=metal4.0 -fno-fast-math`. Ordinary tests check direct footprints, scalar
fallbacks, retained nonzero initialization, and rejection of malformed public
IR that contradicts the full-K contract. No structural proof is implied by
these functional tests.

[observed] The final search ran **84 accepted schedules** (21 per shape),
checked every output and retained **6,300 timestamp samples**. Another 24
candidates were rejected at the 32 KiB staging limit. Independent comparison
epochs and fresh BAR epochs retain complete samples, validation, source hashes,
command arguments and system load in the results directory. The selected
schedules are 64×32 for q/o, 16×64 for k/v, and 64×64 for gate/up and down.
Details and reproduction are in
[`bench/tile/TILE-GEMM.md`](../../bench/tile/TILE-GEMM.md).

[observed] Timings are **unofficial, Studio B shared**. The known-benchmark
process monitor observed no overlap during retained timing commands. It is
not a global GPU lock or a GPU-utilization measurement. One-minute loads
ranged 2.44–18.67. Generated 64×64 MPP reaches **95.84 / 101.83 TFLOP/s** on
gate/up / down after the same staged-SIMD conditioning used for the hand arm;
isolated results are about 40 TFLOP/s. The unchanged BAR ordering reproduces
its fast MPP rows, but MPS also speeds up when given equivalent conditioning.
Under that matched protocol MPS is faster on three shapes; selected k/v is
about 1.075× faster than MPS. A single warmed epoch misranked an initial
16×16 candidate; repeated search corrected it. The report retains that
counterexample and does not claim an unconditional 2.4× gain or end-to-end
inference throughput.

[observed] With the new files staged for the tracked-file scanners,
`npm run check` passed in 6.58 seconds: caps, all 22 caps regression tests,
issue formatting, and LLP metadata/reference checks (zero errors or unchecked
references). Archived log/MSL trailing empty lines were normalized, with
original and archived shader hashes retained. No commit has been made.

## What is open

[observed] TC3 is a concurrent lane and is not merged into this worktree.
Integration must adapt the new instruction to `collective::operation` with
`Participants::SimdGroupSet { first: 0, count: 4 }`, validate actual buffer
space/type/allocation against each region, enforce full K, matching M/N/K,
signed-i32 coordinates and uniform complete participation, and account for
clipped two-dimensional edge footprints. The adapter must include the
optional accumulator read and model the operation as one collective writer.
Explicit barriers order surrounding staged memory. Existing TC3 flat
rectangles need clipping support for the direct ragged case; this lane does
not claim that checker integration has already happened.

[observed] Arbitrary K sub-slices, non-four-group MPP execution and a general
fused cooperative accumulator are not implemented. Generic staging retains
the existing 32 KiB limit; the direct fast path recognizes a deliberately
small canonical pattern. Unsupported MPP choices retain the scalar path.

[inferred] The warmup-order effect warrants isolated device work before any
official performance claim; its hardware/driver cause is unresolved. Vendor
matrix arithmetic, the numerical envelope, and functional preservation remain
trusted. Whole-model token agreement and TC6 end-to-end comparisons are
outside this lane. The fixed program decisions need no change.
