# TC6 decode lane

## What was built

[observed] The batch-one 2048/8192, 32/8-head, dim-64, context-1024 decode layer
is compiler output through `layer::reference_ops`, `layer::lower` and the
`layer_export` example. Its explicit schedule has six dispatches: norm/QKV/RoPE/
KV append; attention split; attention combine; O/residual; norm/gate/up/SiLU;
down/residual. There is no heuristic optimizer or hand-written layer source
included by the emitter.

[observed] New `layer_*.rs` modules own the lowering, complete collective rules,
reference, numerical budgets, plan checks, driver, and tests. Existing shared
checker/emitter files receive only enum/mod/dispatch hooks. The fixed q4 row
collective uses the existing GEMV's SIMD/vector/FMA mapping with complete byte
and input footprints; this keeps joined QKV inside TC3's unchanged work cap.
Norm-square publication and normalization have separate collective contracts
and explicit checked staging barriers. RoPE, fp16 stores, residuals and SiLU
have exposed operands and checked writers. QKV has three device outputs.

[observed] The host plan records one command buffer, exact byte/stride bindings,
16 resident buffers (36,464,896 bytes), an explicit dependency DAG, and eight
128-byte append spans per cache at `len=1023`. It rejects uncovered reads,
conflicting accesses without dependency paths, aliasing, changed stage coverage,
and wrong cache positions. A generic host manifest/driver executes the plan;
its representation can carry a later prefill variant without replacing the host
structure. The current graph recognizer deliberately accepts only this decode
composition. Its source interface is Rust IR data, not new text or Laser syntax.

[observed] The named graph reference ops preserve C++ ascending fp32 FMA order,
including norms, and use the existing attention interpreter. Automatic norm/dot
bounds apply only to their actual reassociated paths. Attention keeps its declared
envelope. Local reference replay on checked predecessors supplies an a-posteriori
composition certificate against the complete layer reference. The argument and
trusted numeric assumptions are documented, marked [inferred], in
[SEMANTICS.md](SEMANTICS.md#tc6-decode-graph-and-reference-composition).

## What was verified and how

[observed] `cargo build --workspace` passes. `cargo test -p laser-tile` passes
82 tests. `cargo test --workspace` passes **866 tests, 3 ignored, zero failures**.
`npm run check` passes (all caps, issue, and LLP checks; final run 5.48 seconds).
The opt-in layer device suite and independent final-norm device test pass under
`LASER_TILE_DEVICE=1`; no default test requires Metal. Build/test logs are under
[`bench/tile/results/tc-layer/build`](../../bench/tile/results/tc-layer/build/).

[observed] Every six-dispatch program passes TC3. Default work counts are
12,353,640 (QKV), 255,163 (attention split), 985 (combine), 14,393 (O),
123,089 (gate/up), and 52,793 (down), all below 20 million. Negative tests cover
reordered and aliasing plans, missing edges/producers, wrong stride/append
position, missing norm barriers, incomplete participants, wrong storage/address
space, out-of-bounds dot footprints, and multiple epilogue writers. A regression
confirms that removing the cooperative norm path removes its automatic budget.

[observed] The Rust reference matches every exported C++ coordinate exactly for
norm1, Q, attention, first residual, norm2, FFN and final output on the shared
seed fixture. Device agreement checks 1,067,008 values per invocation, including
both entire KV caches. Final error is approximately 3e-6 with maximum composed
budget approximately 0.01154. Both a +0.125 final-coordinate corruption and a
one-bit untouched-prefix corruption are rejected. The first device attempt
exposed printer-local name shadowing; reserved `tile_` temporaries fixed it before
any reported timing. All final device and reference checks pass.

[observed] [TILE-LAYER.md](../../bench/tile/TILE-LAYER.md) records sixteen final
counterbalanced epochs, 400 samples per arm, all under the GPU timing lock with
load/process snapshots. Every post-timing compiler agreement check passes.
**Unofficial, Studio B/shared** pooled device medians are **137.06 µs compiler**,
140.08 µs hand-written fused, 161.21 µs MLX and 198.69 µs llama.cpp. The separately
measured compiler final RMSNorm tail is 22.50 µs. Derived sixteen-layer rates,
using `16*layer_us+tail_us`, are respectively **451.37**, 441.73, 384.34 and
312.35 tokens/s. These are derived synthetic-stack figures, not measured model
throughput. All timing samples, including anomalous epochs, remain in the evidence.

[observed] Lane work took approximately 42 minutes (0.70 single-agent hours),
within the four-hour budget. No network, sub-agents, commits, pushes, or stashes were used. Only
this worktree was written; installed baseline dependencies were reused read-only.

## What is open

[inferred] The assigned decode implementation and measurement are complete;
TC6's prefill half remains a separate lane. This does not claim a trained-model
prompt/token agreement result, sixteen distinct resident layers, advancing
cache state, lm-head/sampling throughput, or a quiet-machine performance result.
Some epochs in all major arms are unusually fast or slow; the cause is unresolved.
The reported pooled medians retain those epochs and cannot establish stable
performance beyond this shared-machine run.

[inferred] Collective internals, lowering value preservation, the MSL printer,
Metal compilation/runtime/hardware, and the exp/rsqrt error assumptions remain
trusted. TC3 proves the implemented pattern's structural checks, not numerical
refinement. The composed envelope is a run-specific certificate built from local
checks, not one input-only bound for every possible execution. Only the fixed
shape/cache position and explicit schedule family are implemented. A future
source parser, prefill builder, broader shapes or stronger proofs are separate
work; no fixed program decision was changed.
