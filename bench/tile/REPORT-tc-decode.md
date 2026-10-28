# Lane tc-decode report — unofficial Studio B, shared

## What was built

[observed] The resumed lane rebuilt and extended the preserved work in this
worktree. All changes are under `bench/tile/`; no Rust or compiler source was
changed, and no commit, push, stash, repository clone, sub-agent, or network
request was made in this resumed session. Existing MLX and llama.cpp installs
were reused. The session's first recorded UTC is 2026-10-28 07:10:16, with a
restarted three-hour deadline.

[observed] Delivered artifacts:

- [DECODE.md](DECODE.md): numerical contract, overhead measurements, kernel
  schedule comparisons, fusion ablations, vendor comparisons, reproduction
  commands, and the lowering features needed by TC4/TC6.
- [decode_kernels.metal](decode_kernels.metal): empty/indirect/persistent-toy
  experiments, vectorized q4b32 GEMV, RMSNorm, RoPE/KV append, split-KV attention
  and combine, gate/up/SiLU, and residual epilogues.
- [decode_bench.mm](decode_bench.mm), [decode_common.h](decode_common.h), and
  [decode_reference.h](decode_reference.h): native device/host timing, complete
  serial CPU references, five layer fusion forms, schedule sweeps, and
  differential corpora.
- [decode_mlx.py](decode_mlx.py) and [decode_llama.mm](decode_llama.mm): compiled
  fp16 MLX affine-Q4 layers and a direct GGML Metal single-layer graph using the
  same synthetic mathematical weights and KV state.
- [decode_run.py](decode_run.py), [decode_summarize.py](decode_summarize.py), and
  [retained results](results/decode/): serial command/load/source journals,
  full samples, validation details, exploratory evidence, and pooled summaries.
  The `.gitignore` adjustment also ignores the existing dependency symlinks.

[inferred] The governing context is LLP 0010
[§5.3](../../llp/0010-faster-than-rust-cpu-and-gpu.rfc.md#53-what-the-meaning-covers-and-floats),
[§5.7.2](../../llp/0010-faster-than-rust-cpu-and-gpu.rfc.md#572-what-laser-offers-on-inference),
and [§5.7.4–6](../../llp/0010-faster-than-rust-cpu-and-gpu.rfc.md#574-if-the-tile-compiler-is-built),
read through `llp-orient` with the local `style` skill. Foundation remains
empty; this lane supplies measurements and does not ratify Draft design,
expand the compiler surface, or add a repository gate. Hand-off: none.

## What was verified and how

[observed] **Five counterbalanced epochs, 125 device samples per arm:**

| Layer arm | Median µs | p10–p90 µs |
|---|---:|---:|
| Native unfused, 16 dispatches | 195.625 | 194.375–196.875 |
| Native fused, 6 dispatches | 139.833 | 139.208–140.500 |
| MLX compiled fp16, joined products | 161.500 | 160.500–162.667 |
| llama.cpp GGML Metal graph | 199.250 | 197.750–239.792 |

[observed] Fusion reduces device time by **28.5%**, a **1.399×**
speedup over the unfused form and **1.155×** over MLX. The five fused epoch
medians are 140.125, 139.333, 139.708, 139.917, 139.917 µs;
one-minute load was 10.82–11.15. [Raw samples/validation](results/decode/paired/summary.json).
An earlier run measured a much faster timing regime for all implementations;
it is retained and excluded from this counterbalanced comparison.

[observed] The final standalone native GEMV medians are **13.750, 12.875,
25.750, 32.542 µs** for q/o, k/v, gate/up, and down. Contemporaneous MLX Q4
medians are 14.583, 13.833, 20.417, 29.083 µs; GGML Q4_0×fp32 medians are
19.000, 17.792, 24.625, 33.708 µs. Native leads both on the smaller shapes;
MLX leads on the larger shapes. The empty-dispatch median is 6.000 µs;
N≥16 fits give 1.577 µs per dispatch in one encoder, 1.641 with N encoders,
and 6.234 with one commit/wait per dispatch. These fits have substantial
spread. [Three-epoch samples, loads, sweeps, and summary](results/decode/confirmed/summary.json).

[observed] System pins remain macOS 27.0.1, SDK 27.0, Metal 4.0 source/safe
math, metalfe 32023.921.6, Apple clang 21.0.0, MLX/MLX-Metal 0.29.3, and
llama.cpp b7999 (`0c1f39a9ae68d502bc73b2901e6985ae9f4557a1`).
[Before/after environment check](results/decode/confirmed/environment.json).
The command journals retain exact argv, loads, exits, process snapshots, and
source hashes. The headline comparison reverses arm order on alternate epochs.

[observed] The layer has batch 1, hidden 2048, FFN 8192, 32 query heads,
8 KV heads, dimension 64, and 1024 cache positions. Native and GGML activations
are fp32 with fp16 KV; MLX uses fp16 activations and affine Q4 group size 32.
Native/GGML q4b32 blocks are 18 bytes versus MLX's 20-byte affine blocks.
Native comparison envelopes are `0.002 + 0.0002*abs(ref)` for GEMV and
`0.002 + 0.0005*abs(ref)` for the layer; MLX uses
`0.02 + 0.01*abs(ref)`. The ascending fp32 CPU meanings and full-cache checks
are described in DECODE.md. Errors did not require widening an envelope.
Across the confirmed cases, maximum absolute errors were `1.1063e-4` for
standalone GEMV, `5.7221e-6` across native layer intermediates, `3.5019e-3`
for MLX, and `9.3461e-5` for GGML. [Recorded audit](results/decode/artifact-audit.json).

[observed] Exhaustive unpacking covers 63,488 finite fp16 scale encodings,
every signed nibble value, and both nibble positions: 2,097,152 outputs,
including substituted +0 scales for the nonfinite encodings. All outputs are
bit-equal, including signed zero. Seventy-two extra GEMV cases cover all four
shapes with full fp32, alternating-sign, and zero inputs; 60 extra attention
cases cover uniform/peaked/signed logits across five split counts and four
threadgroup sizes. The 216 GEMV sweep candidates, 180 initial layer schedule
candidates, 135 wider fused-layer candidates, and 27 isolated stage profiles
all have passing CPU comparisons. Every timed native layer checks its final
output and intermediate arrays, and checks both entire caches for a correct
append and an unchanged prefix. Native results are checked before and after
timing. MLX checks the timed output/caches and an untimed diagnostic graph's
intermediates. GGML checks every exposed intermediate, output, and cache.

[observed] llama.cpp could be driven cheaply: the direct backend graph includes
RMSNorm, Q4_0 products, RoPE, both cache appends, flash attention, activation, and
residuals. No single-layer comparison was omitted. The preserved initial
development log contains Metal compile errors involving a function-constant
array extent and mixed scalar/vector builtins; the current source uses fixed
array extents and matching vector builtin shapes. All final resumed builds
and validation/benchmark commands passed.

[observed] `npm run check` passed after the requested source/docs/results were
added to the index: budgets, 22/22 caps regression tests, issue format, and
LLP references/metadata (zero errors/unchecked references). Output is retained
in [npm-check.log](results/decode/npm-check.log). Rust was untouched, so
`cargo test --workspace` was not required or run. The summary tool also
verified sample counts and rejected failed numerical/cache checks before
producing the tables.

## What is open

[observed] These hand-written kernels and fusion plans are not pattern-checked
or proved. The lane establishes numerical and timing references for the
compiler, not completion of TC4/TC6's compiler-generated/checker-integrated
deliverables. The six-dispatch form is the fewest implemented here; no global
minimum dispatch count was established. The persistent recurrence and
concurrent ICB are overhead probes, not transformer execution alternatives.

[observed] Large timing-regime changes occurred on the shared machine and
affected native, MLX, and GGML code. Their cause is unknown. Both regimes,
sample spreads, epoch medians, and machine loads are retained. The report uses
contemporaneous vendor reruns as well as the historical BAR values; it makes
no official performance claim. No core clock or hardware traffic counter was
captured, and process snapshots cannot exclude short overlapping GPU jobs.

[inferred] The next implementation work is to express the SIMD maps, packed
loads, normalized threadgroup staging, multi-output epilogues, online attention
state/combine, and graph dependency plan in the checked emitter. Preserve
standalone/vendor alternatives and remeasure the whole layer: recomputing a
norm per group trades dispatches and device reads for redundant work.

[observed] This is one repeatedly executed synthetic layer with fixed context
position and resident weights. It does not test sixteen distinct layers, a
trained model, advancing cache positions, prefill, ragged lengths, real prompt
token agreement, or end-to-end model tokens/second. The MLX layer has a
different rounding contract; the contemporaneous TC0 standalone MLX baseline
retains its original 64-coordinate CPU check rather than the full-output
native check. Quiet-machine reruns and the model-level corpus remain open.
