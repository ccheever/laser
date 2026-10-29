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
envelope. Round 1 described local reference replay on checked predecessors as an
a-posteriori composition certificate. Round 2 below corrects that claim: the
local checks were valid, but the final triangle comparison added no rejection
power or independent end-to-end guarantee. The argument and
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
replay-derived budget approximately 0.01154 (not an independent end-to-end
bound; corrected in Round 2 below). Both a +0.125 final-coordinate corruption and a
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
refinement. Round 1 did not provide an independent input-only bound; its final composed
comparison followed from the local check by the triangle inequality. Round 2
below supersedes that numerical-composition limitation. Only the fixed
shape/cache position and explicit schedule family are implemented. A future
source parser, prefill builder, broader shapes or stronger proofs are separate
work; no fixed program decision was changed.

## Round 2: end-to-end bound

### What was built

[observed] Review finding P1 is fixed in `layer_envelope.rs` and four new
`layer_bound*.rs` modules. The original local checks remain. Before reading any
device buffer, `compare_layer` now computes a reference-centred, input-only
coordinate bound and checks `abs(Y[i]-R[i]) <= B_final[i]`. The old triangle
comparison has been removed. The public `final_composed_budget` field now means
`max(B_final)`, not a replay-dependent discrepancy.

[observed] Propagation covers both RMSNorms, all q4 dots, RoPE, fp16 append,
attention's declared envelope and Q/K/V perturbations, both residuals,
SiLU·up and down. It carries coordinate and Euclidean bounds and a signed
FFN affine map with explicit nonlinear remainders. Norm conditioning uses a
lower possible mean square plus epsilon; finite but overflowing paths refuse.
The automatic envelope returns `E_ENVELOPE` if any final coordinate budget
exceeds `max(2^-10, max(abs(reference_output)))`. The complete formulas and
trusted assumptions are in [SEMANTICS.md](SEMANTICS.md#composition-and-its-limit).

[observed] The seed's input-only maximum bound is **1.00312527224**, against
reference peak **1.2056465**. The historical **0.01154** figure was the redundant
replay-derived budget, not an end-to-end guarantee. The larger replacement is
reported without interpreting it as percent-level accuracy. The old test's
`budget < 0.125` assertion has been replaced by the declared usefulness condition;
its `+0.125` corruption rejection assertion remains unchanged.

[observed] Lowering, MSL, host plans, collective rules, generic envelopes and
TC3 are unchanged. The new numerical modules separate matrix norms and affine
propagation from graph orchestration so the prefill lane can adopt the argument;
prefill still needs its own causal-attention graph and schedule predicates.
No external Rust crate, network access, sub-agent, commit, push or stash was used.

### What was verified and how

[observed] `cargo test --workspace` passes **897 tests, 3 ignored, zero failures**.
`LASER_TILE_DEVICE=1 cargo test -p laser-tile -- --test-threads=1` passes
**112 tests**, holding the shared GPU lock throughout. The final device run
compares **1,067,008** values, accepts the seed with final error
**3.21865081787e-6** and input-only maximum bound **1.00312527224**, and rejects
the unchanged final `+0.125` and cache-prefix-bit corruptions. All emitted
programs still pass TC3. `npm run check` passes all caps, issue and LLP checks;
new files were staged before checking. Final evidence:
[`workspace-final.log`](../../bench/tile/results/tc-layerfix/round2/workspace-final.log),
[`device-final.log`](../../bench/tile/results/tc-layerfix/round2/device-final.log),
[`check.log`](../../bench/tile/results/tc-layerfix/round2/check.log).

[observed] Every GPU hold was under ten minutes. The final hold lasted about
82 seconds, with load/process snapshots before and after in
[`device-final-command.json`](../../bench/tile/results/tc-layerfix/round2/device-final-command.json).
**Unofficial, Studio B/shared:** this is a correctness run, not a new benchmark.
The lane completed in approximately 47 minutes, within its two-hour deadline.
All changes remain uncommitted.

[observed] The seven focused regressions pass. Sol's exact construction passes
all local checks with output **202.97284** against reference zero; the new
input-only bound is **2708.50922547**, so `compare_layer` refuses with
`E_ENVELOPE` against its **0.0009765625** limit. It also refuses perfect device
values for the same ill-conditioned input, demonstrating input-only refusal.

[observed] The separate well-conditioned fixture has RMS mean square one.
It corrupts FFN by **0.00025** and replays the downstream stages exactly.
Every local check accepts, but `out_composed` rejects final error
**0.000250101089478** against **0.000017866227984**, with `E_AGREEMENT`.
Additional tests cover input-independent budgets, finite-input norm overflow,
nonfinite/oversized bounds, epsilon conditioning, removal of the cooperative
norm path, and square/rectangular signed matrix-norm bounds. Evidence:
[`regressions.log`](../../bench/tile/results/tc-layerfix/round2/regressions.log).

### What is open

[inferred] This is a coarse a-priori numerical argument and an executable final
comparison, not a formal refinement proof or trained-model/token guarantee.
The threshold permits error up to one reference peak (with a small absolute
floor); local checks continue to reject many much smaller corruptions. Metal
arithmetic, precise exp/rsqrt, and the declared attention assumptions remain
trusted. Host f64 BLAS/elementary arithmetic and transcendental evaluation now
also enter the numerical argument, with explicit roundoff margins. The macOS
matrix calculations use system Accelerate; a Rust fallback exists elsewhere,
but this round verified the macOS path only.

[inferred] Dense host matrix calculations make this checker more expensive than
local replay. They are verification work, not additional GPU dispatches. No new
performance or token-throughput claim is made. Prefill, broader shapes, tighter
usefulness thresholds and formal proofs remain separate work; no fixed program
decision was changed.
