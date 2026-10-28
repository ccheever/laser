# TC6 prefill lane

## What was built

[observed] The M=512 prefill half of TC6 items 1–2 is implemented as compiler
output. `prefill::lower` builds the complete 2048/8192, 32/8-head, dim-64 layer
with the decode fixture's exact q4b32 weights and gains. It covers RMSNorm,
joined QKV, RoPE, all-position KV writes, causal attention, O/residual,
RMSNorm, joined gate/up, SiLU×up, and down/residual. The selected plan has
16 dispatches in one command buffer, 29 resident buffers and 266,092,544 bytes.
The fused q4 control has 12 dispatches, 25 buffers and 144,457,728 bytes.
The existing host-plan structs gain an optional prefill schedule and stage
variant; their allocation/dependency checker remains shared.

[observed] Both requested projection strategies exist: fused bit-exact fp32
q4 unpacking followed by fp16 conversion during MPP operand staging, and
separate dequantization/conversion followed by full-K MPP. The selected
**unfused** strategy includes dequantization inside every timed layer invocation.
Its 64×32/BK64 schedule beat the best fused 32×32/BK64 control in the explicit
search and independent final epochs. The generic MPP path uses the landed
`tune::lower_schedule`; the lane also exercised `tune::load_checked` on TC4's
q/o artifact. `tune::SearchSpace` enumerates the layer candidate space. Main's
tc-tune changes were integrated locally from `82767817`, without a commit.

[observed] `attend_prefill` is a named primitive with a full stable-softmax
reference over each causal prefix. Its selected 8-query × 32-key tiled online
schedule uses SIMD-group matrices for QK and PV, fp32 state/accumulation,
fp16 query/probability operands, and 8,800 bytes of declared scratch. The
correct simple SIMD-dot online schedule remains available. The new collective
model checks complete footprints, exact scratch allocations, participation,
output ownership and uniformity. Fixed collective internals and their internal
barriers remain trusted, as documented; they are not a general source escape.
Shared lowerer/checker/emitter files received only enum, module and dispatch hooks.

[observed] Rust and C++ references, input-derived local envelopes, opt-in device
regressions, baseline extensions, an offline build script, lock-owning benchmark
runner, matched staged-SIMD conditioner, and result summarizer are included.
The full contracts and derivations are in
[SEMANTICS.md](SEMANTICS.md#tc6-prefill-reference-and-local-envelopes) and
[CHECKER.md](CHECKER.md#prefill-collectives-and-the-shared-host-plan).

## What was verified and how

[observed] `cargo build --workspace`, `cargo test --workspace`, and
`npm run check` passed. The workspace test run has **898 passed, zero failed,
three existing ignored**; the tile crate has **113 passing default tests**,
with device bodies gated by `LASER_TILE_DEVICE=1`. The repository gate includes
all 22 caps regressions, issue formatting, and LLP metadata/reference checks.
Logs are under [results/tc-prefill](../../bench/tile/results/tc-prefill/).

[observed] `LASER_TILE_DEVICE=1 cargo test -p laser-tile device_prefill --
--nocapture --test-threads=1` passed both device test functions in 30.32 seconds.
They execute fused/simple and unfused/matrix layers, compare every local stage,
and reject a +0.125 corruption of the real final device output. Both attention
schedules also pass causal-prefix and fp16-subnormal probability fixtures and
reject corrupted attention output. Default negative tests reject changed cache
positions/spans, missing dependency edges, aliasing, invalid schedules,
incomplete/divergent participants (including unreachable internal barriers),
wrong scratch types/lengths, out-of-bounds rectangles, and scratch reuse without
a barrier. Removing reassociating instructions removes their automatic budgets.

[observed] Rust and C++ full reference meanings agree bit for bit on
**22,544,384 coordinates**. A selected layer replay checks **91,226,112 values**,
including every unfused weight conversion, complete caches, all intermediates
and the final output; a fused replay checks 30,408,704. The original decode
weights and gains match byte for byte. Every final timing epoch has a successful
native local replay afterward, and full Rust replay also passes. Exact casts,
cache writes, RoPE and residuals are checked on their checked predecessors.
**These per-stage local checks carry the guarantee. No composed end-to-end
budget is presented as an independent bound.**

[observed] Every emitted program passes TC3. The largest selected check is
RoPE/cache: 4,162,576 work units, with 512 exactly enumerated threadgroups;
TC3's 20-million-work cap was not changed. An initially expanded staged-MPP
schedule exceeded it and was replaced by a bounded collective contract.
No unchecked emitter or driver path is used. Final source regeneration
reproduces every timed Metal source byte for byte; generated MSL, manifests,
source hashes, fixture hashes and raw observations are retained.

[observed] [TILE-PREFILL.md](../../bench/tile/TILE-PREFILL.md) contains the full
results and reproduction commands. Eight final counterbalanced epochs retain
200 samples per arm, with the shared GPU timing lock, identical staged-SIMD
conditioning, matched five/250 ms arm warmups, and load/process snapshots.
All timings are **unofficial (Studio B, shared)**. Pooled device medians are
**1,314.46 µs selected compiler**, 4,217.81 µs fused control,
2,308.19 µs MLX, and 2,692.46 µs llama.cpp. Derived 16-layer prompt rates are
**24,344.63**, 7,586.87, 13,863.69, and 11,885.05 tokens/s respectively, using
`512e6/(16*layer_us)`. They are derived layer-stack estimates, not measured
model throughput. Final lock holds were 6.22–6.43 seconds; one-minute load
ranged 3.88–7.39. All 1,200 search samples and all final samples are retained.

[observed] The lane used no network, sub-agents, clones, commits, pushes, or
stashes. Installed MLX and GGML packages were reused. Work finished within the
four-hour deadline (approximately 1.1 single-agent hours, starting 09:29 UTC);
all edits and generated benchmark artifacts belong to this
worktree. New source files are below the 1,500-line cap.

## What is open

[observed] Optional `cargo clippy -p laser-tile --all-targets` exits successfully
with five inherited warnings in `attention_host.rs`, `lower.rs`, and
`gemv_tests.rs`; no prefill warning remains. Those unrelated shared-file style
changes were left outside this lane.

[inferred] The assigned prefill implementation and measurement are complete.
The selected unfused path is about 3.21× faster than the best fused control;
faster q4 operand transforms or persistent MPP staging could change this choice.
Further attention tiling, epilogue fusion and resident-buffer lifetime reuse
may improve the current implementation. The diagnostic attention dispatch is
247.00 µs, but isolated dispatch spans include their own command-buffer overhead
and are not additive layer measurements.

[inferred] This does not establish trained-model prompt/token agreement,
quiet-machine performance, sixteen distinct resident layers, advancing a
nonempty cache, or lm-head/sampling throughput. Only the fixed M=512 shape and
explicit schedule family are implemented. The float envelopes are conditional
on the documented matrix, fp16-subnormal, exp and rsqrt arithmetic assumptions.
Vendor compilation/runtime/hardware, fixed collective internals, the MSL printer
and functional lowering preservation remain trusted. TC3 establishes its
structural properties, not numerical refinement. No fixed program decision was
changed.
