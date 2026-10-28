# Decode references and the fusion ceiling

All timings here are **unofficial: Studio B, shared**, on 2026-10-28.
This is hand-written benchmark evidence for
[LLP 0010 §5.7](../../llp/0010-faster-than-rust-cpu-and-gpu.rfc.md#57-matrix-work-and-the-tile-compiler).
The kernels have CPU differential checks; they have **not** passed the tile
compiler's pattern checker, and their fusion plans are not proved.

## Experiment and numerical meaning

[observed] The fixture is one batch-1 layer: hidden 2048, FFN 8192,
32 query heads, 8 KV heads, head dimension 64, and context length 1024.
There are seven projections with four distinct matrix shapes. The first
1023 cache positions are resident; this invocation computes position 1023
and attends to all 1024 positions. RoPE uses the split-half/NeoX pairing,
base 10000, with a precomputed fp32 sine/cosine table. RMSNorm includes
synthetic per-channel gains and epsilon `1e-5`. The FFN is `SiLU(gate) * up`.
Weights and the initial input/cache are deterministic synthetic data, seed
`0xcafef00d`, not a trained model.

[observed] Native MSL and GGML use fp32 activations/accumulators and fp16 KV
storage. Initial activations/gains are fp16-representable values, promoted to
fp32. Standalone GEMV additionally tests full fp32, alternating-sign, and zero
activations. q4b32 has an fp16 scale followed by 16 bytes for 32 weights;
low nibbles describe columns 0–15 and high nibbles columns 16–31.
Dequantization is `float(d) * float(q - 8)`. All model dimensions are fixed;
these layer kernels are not general shapes or ragged-context implementations.

[observed] The CPU reference uses ascending-column fp32 `std::fma` for every
matrix output, ascending fp32 sum-of-squares for RMSNorm, full-context stable
softmax, and ascending-token fp32 weighted sums. It rounds newly appended KV
values to fp16 before attention. Host compilation disables implicit contraction;
explicit `std::fma` remains fused. Runtime MSL compilation requests Metal 4.0
safe math. The GPU's SIMD tree, vector accumulators, and online softmax have
different addition orders, checked under these predeclared envelopes:

| Check | Accepted absolute error |
|---|---|
| Native standalone GEMV | `0.002 + 0.0002 * abs(reference)` |
| Native/GGML layer and attention | `0.002 + 0.0005 * abs(reference)` |
| MLX fp16 layer/intermediates | `0.02 + 0.01 * abs(reference)` |
| Exhaustive q4 unpacking | Bit equality, including zero signs |
| Untouched KV prefix | Exact equality |

[observed] Every native and layer output is checked, not a coordinate sample.
The reused TC0 standalone MLX baseline retains its original 64-coordinate
check. Native checks
include Q after RoPE, attention, the first residual, activated FFN, final
output, and both entire KV caches. Available standalone norm results are also
checked. Outputs are poisoned before correctness launches, and native final
outputs are checked again after timing. The separate attention corpus exercises
uniform logits, a single sharply peaked token, and signed large logits, across
4/8/16/32/64 splits and 32/64/128/256 threads. Nonfinite results fail validation.

## Timing method and reproducibility

[observed] The final dataset is under [results/decode/confirmed](results/decode/confirmed/).
Each case has at least 250 ms and five warmups, then 25 samples; three serial
epochs supply 75 samples for the overhead/GEMV/ablation tables. The headline
layer comparison adds five counterbalanced epochs (125 samples per arm), with
one native form per process to control the observed within-process drift.
Tables pool those samples,
using the median and sorted-sample p10/p90. The process/load/argv/exit/source-hash
journal is [commands.jsonl](results/decode/confirmed/commands.jsonl), and the
machine/toolchain/package pins are [environment.json](results/decode/confirmed/environment.json).
Our GPU processes run serially. Other lanes can run short jobs between process
snapshots, so load averages and these snapshots do not certify an idle GPU.

[observed] Native timings are command-buffer `GPUStartTime` to `GPUEndTime`.
The existing [timestamp hook](metal_timestamps.mm) captures the same timestamps
for MLX/GGML, reporting first-to-last positive-duration buffer span, including
gaps between buffers. Sum-of-buffer durations and buffer counts are retained
separately. Host timings include encoding/evaluation, commit, and wait. Shader
compilation, graph compilation, allocation, fixture generation, and CPU checking
are outside timing. The TC0 hook-versus-direct-clock check is retained in
[BAR.md](BAR.md).

[observed] Each repeated layer reads the same weights, input, and KV prefix and
overwrites the same last cache position. This measures a warm resident layer.
It does not measure sixteen distinct layers, advancing autoregressive state,
model loading, prefill, token selection, or prompt-token agreement. Do not
convert these results to full-model tokens/second or divide TC0's batched
throughput measurements by these single-graph latencies.

Run from the repository root, with the already installed dependencies in
`bench/tile/.venv` and `bench/tile/third_party`:

```sh
python3 bench/tile/decode_run.py --output-dir bench/tile/results/decode/reproduction --build --build-llama --validate --sweep --tune --profile --epochs 3
python3 bench/tile/decode_run.py --output-dir bench/tile/results/decode/reproduction-paired --paired-layers --epochs 5
python3 bench/tile/decode_summarize.py --results bench/tile/results/decode/reproduction --paired-dir bench/tile/results/decode/reproduction-paired
```

[observed] There are no network operations in these commands. A missing local
GGML object build invokes TC0's offline system-toolchain builder. `--mode`
selects one timing family; `--start-epoch` resumes at a named epoch.
`--layer-schedule QKV_THREADS GATE_THREADS SPLITS ATTENTION_THREADS` selects
the final layer schedule, default `512 512 8 256`. Use a fresh output directory
to retain previous evidence. Earlier exploratory files directly under
`results/decode/` and the transition run under `results/decode/final/` remain
exploratory evidence. The confirmed and counterbalanced datasets are pooled
separately; they are not merged across timing regimes.

## Overhead floor

[observed] Device µs, pooled median (75 samples); the last two columns show N=256 spread and host latency.

| Form | N=1 | N=16 | N=64 | N=256 | N=256 p10–p90 | N=256 host median |
|---|---:|---:|---:|---:|---:|---:|
| One serial encoder | 6.000 | 29.958 | 143.750 | 424.125 | 331.375–585.500 | 609.833 |
| N serial encoders | 6.917 | 34.125 | 108.583 | 425.417 | 401.208–586.250 | 659.834 |
| N commit/wait buffers | 6.958 | 102.083 | 409.166 | 1597.833 | 1556.916–1654.917 | 46748.208 |
| Concurrent ICB | 38.833 | 43.375 | 51.625 | 105.000 | 104.125–126.500 | 258.500 |
| One-dispatch recurrence | 7.125 | 6.667 | 10.250 | 15.000 | 14.500–17.583 | 183.417 |

[observed] Fits over N≥16 give **1.577 µs/dispatch** in one encoder, **1.641 µs/dispatch** with N encoders, and **6.234 µs/dispatch** with a commit/wait per dispatch. These are descriptive fits through noisy samples, not hardware constants. The one-empty-dispatch device median is 6.000 µs; its host median is 171.209 µs.

[observed] One-minute loads for these rows range from 5.761 to 7.320. Full N=1/2/4/8/16/32/64/128/256 data and epoch medians are in [summary.json](results/decode/confirmed/summary.json).

[observed] `one_encoder` issues N empty 32-thread dispatches in one serial
encoder. `many_encoders` creates N serial encoders in one command buffer.
`many_command_buffers` commits and waits for each of N one-dispatch buffers;
its device figure is the **sum** of N device durations, while its host figure
includes every round trip. The affine fits use N = 16, 32, 64, 128, 256.
These empty-kernel measurements omit dependency traffic and arithmetic.

[observed] The indirect alternative prebuilds N concurrent dispatch commands
and executes the ICB once. It amortizes at larger N but has a large initial
cost. The persistent toy runs N dependent integer recurrence steps in one
thread of one dispatch, and checks its result. Neither alternative is used
for the layer: the ICB trial has independent work, and the toy has no global
cross-threadgroup dependency or model data.

[inferred] Command-buffer batching removes much of the host round-trip cost;
it does not eliminate GPU dispatch overhead. Encoder count alone is not the
decode bottleneck. The persistent toy demonstrates amortization, not a legal
persistent implementation of a transformer layer. Cross-grid synchronization
and output ownership would need their own primitive and checker contract.

## q4b32 matrix-vector kernels

[observed] Device µs. Contemporaneous vendor columns rerun the unchanged TC0 harnesses in each epoch; historical values come from [BAR.md](BAR.md).

| Projection K→N | Native median (p10–p90) | Native GB/s | MLX Q4 now / BAR | GGML Q4_0×f32 now / BAR |
|---|---:|---:|---:|---:|
| q/o, 2048→2048 | 13.750 (13.625–14.042) | 172.8 | 14.583 / 14.792 | 19.000 / 19.167 |
| k/v, 2048→512 | 12.875 (12.750–13.125) | 46.6 | 13.833 / 13.875 | 17.792 / 17.917 |
| gate/up, 2048→8192 | 25.750 (25.583–26.000) | 368.1 | 20.417 / 20.542 | 24.625 / 24.792 |
| down, 8192→2048 | 32.542 (32.125–32.917) | 291.3 | 29.083 / 29.250 | 33.708 / 33.833 |

[observed] Native GEMV epoch medians, in shape order: 13.667/13.875/13.750; 12.875/12.875/12.958; 25.708/25.792/25.750; 32.625/32.500/32.417 µs. One-minute load ranges are native 5.761–7.132, MLX 5.700–7.132, GGML 5.563–6.862.

[observed] Native beats both contemporaneous vendor medians for q/o and k/v; MLX wins both larger shapes, and GGML narrowly wins gate/up. Thus this lane does not establish a universal standalone GEMV replacement. The native byte-derived rates are about 4–34% of TC0's 1074.413 GB/s streaming roof, which is an older calibration rather than a new hardware-counter measurement.

[observed] The 216-candidate sweep covers 1/2/4 rows per SIMD group,
64/128/256 threads per threadgroup, unroll factors 1/2/4, and either one or two
vector accumulators per row. All candidates check every output against the
serial reference. The full sweep was repeated after a machine timing-regime
change; it is retained separately from the initial sweep. The selected schedule uses one row per SIMD group and a
single `float4` accumulator. The four shape schedules `(threads, unroll)` are
`(128,1)`, `(128,1)`, `(256,2)`, and `(64,1)` in table order. Nearby winners
for the small shapes differ within the observed run variation.

[observed] Lane `l` handles block indices `l/4 + 8*i` and nibble offsets
`4*(l%4)`. Four neighboring lanes cover a block's 32 weights, loading four
packed bytes plus low/high `float4` activations. A `packed_uchar4` load keeps
byte alignment legal for 18-byte blocks; the scale load needs only two-byte
alignment. Dequantized low and high halves feed explicit fp32 FMA; a final
vector sum and `simd_sum` reduce the row. There is no dequantized weight buffer
or standalone unpack dispatch. Effective bandwidth counts packed weights plus
one input/output vector, not measured memory-controller traffic.

[observed] Initial sweep best median per row count (µs), minimized over thread count and unroll with the single accumulator:

| Shape | 1 row/SIMD | 2 rows/SIMD | 4 rows/SIMD |
|---|---:|---:|---:|
| q/o | 13.917 | 18.875 | 30.417 |
| k/v | 13.000 | 18.167 | 30.042 |
| gate/up | 25.750 | 28.417 | 31.833 |
| down | 32.667 | 50.958 | 93.542 |

[observed] Source: [initial sweep](results/decode/sweep-gemv.jsonl). The later [repeated sweep](results/decode/confirmed/sweep-gemv.jsonl) crossed timing regimes partway through the down case; its cross-regime ranking is not used to replace this schedule. All its correctness checks still passed.

[inferred] Multiple rows per SIMD group reduce the number of independent
groups and increase each lane's accumulator/work burden; activation reuse did
not compensate on these shapes. Separate low/high accumulators did not improve
the initial sweep; their small later differences are retained in the raw
results and should not be treated as a stable general winner. This is a bounded sweep, not a claim that no
better hand-written or vendor kernel exists. Use the contemporaneous vendor rows for a speed comparison; the older
BAR.md rows were measured in a different timing regime.

## The layer and what fusion buys

[observed] The unfused arm issues 16 dispatches in one encoder and one command
buffer: RMSNorm; Q; K; V; RoPE; append; attention split; combine; O; residual;
RMSNorm; gate; up; SiLU/multiply; down; residual. Dependencies use explicit
buffer memory barriers. The six-dispatch arm executes:

1. RMSNorm + joined Q/K/V + RoPE + append.
2. Split-KV online attention.
3. Attention combine.
4. O projection + residual.
5. RMSNorm + gate/up + SiLU/multiply.
6. Down projection + residual.

[observed] Each norm folded into a product is recomputed per output
threadgroup, with SIMD sums, a small cross-SIMD partial array, uniform barriers,
and 2048 normalized fp32 values staged in threadgroup memory. The backing allocation is a `float4` array, making
vector-load alignment explicit. QKV assigns the
two RoPE partner rows to one SIMD group, so it can rotate and write Q or append
K/V without a later dispatch. Gate and up similarly assign both products for
one FFN coordinate to one SIMD group. Residual epilogues have unique writers.
The layer's projection groups use 256 threads; folded QKV/gate groups use 512.

[observed] Attention assigns one threadgroup to `(query_head, KV_split)`.
Eight SIMD groups in a 256-thread group consume strided tokens of a 128-token
split, keeping `(maximum, exponential_sum, weighted_value)` online state in
registers. Each lane owns dimensions `lane` and `lane+32`; `simd_sum` computes
the QK dot. A uniform barrier permits a threadgroup reduction of the eight
states. Each split writes its own 66-float record (64 values, max, denominator).
A separate combine rescales the eight records and writes unique output
coordinates. Query heads share KV head `query_head/4`.

[observed] **Headline comparison: five counterbalanced epochs, 125 samples per arm**, one native form per process. Forward order is unfused/native fused/MLX/GGML; alternate epochs reverse that order. One-minute load range is 10.823–11.154.

| Arm | Native dispatches | Device median µs | p10–p90 µs | Host median µs | Five epoch medians µs |
|---|---:|---:|---:|---:|---|
| Native unfused | 16 | 195.625 | 194.375–196.875 | 372.791 | 194.792, 196.250, 195.875, 195.833, 195.000 |
| Native fused | 6 | 139.833 | 139.208–140.500 | 303.167 | 140.125, 139.333, 139.708, 139.917, 139.917 |
| MLX compiled, joined | — | 161.500 | 160.500–162.667 | 379.500 | 161.750, 161.250, 160.792, 161.250, 162.500 |
| GGML Metal graph | — | 199.250 | 197.750–239.792 | 389.583 | 199.125, 199.417, 199.375, 199.292, 198.875 |

[observed] Fusion saves **55.792 µs/layer (28.5% lower device time, 1.399×)**. The fused arm is **1.155× MLX** and **1.425× GGML** by device median; its host median is also shown rather than conflated with device latency. [Counterbalanced raw data and summary](results/decode/paired/summary.json).

[observed] Fusion ablations at the same schedule show the regime changes directly (each cell is one 25-sample epoch median, µs):

| Form | Dispatches | Epoch 0 | Epoch 1 | Epoch 2 |
|---|---:|---:|---:|---:|
| unfused | 16 | 107.958 | 195.500 | 108.250 |
| hoisted | 9 | 68.625 | 154.667 | 85.083 |
| qkv_fold | 7 | 63.875 | 145.792 | 79.083 |
| gate_fold | 8 | 65.708 | 148.875 | 81.458 |
| fused | 6 | 60.833 | 140.333 | 75.625 |

[observed] The complete three-epoch table, including separate low/high accumulators and both MLX graph forms, remains in [confirmed summary](results/decode/confirmed/summary.json). We do **not** use its mixed-regime pooled native median (75.625 µs fused) to claim a 2× MLX win.

[observed] `hoisted` joins QKV, fuses RoPE/append, gate/up/activation, and both
residuals but leaves both norms as standalone dispatches (9 total).
`qkv_fold` additionally folds the first norm and QKV/RoPE/append (7).
`gate_fold` instead folds only the FFN norm (8). `fused` does both (6).
The five forms use the same attention schedule and arithmetic kernels wherever
possible, providing fusion ablations independent of the MLX comparison.

[observed] In ablation epoch 1, where every arm was in the slower regime,
joining/epilogue fusion with standalone norms saves 40.833 µs (195.500→154.667).
Folding the QKV side saves another 8.875 µs, folding the FFN norm alone saves
5.792 µs, and folding both saves 14.333 µs (154.667→140.333).
In the earlier sweep, 512-thread folded groups reduced the six-dispatch layer
from roughly 155 to 148 µs at 16 splits/128 attention threads. Moving attention
to 8 splits/256 threads brought the stable slower-regime result to roughly
140 µs. The initial 1024-thread QKV candidate alternated between roughly 138
and 148 µs; 512 threads were steadier. See the retained
[wide-group sweep](results/decode/layer-wide-sweep.jsonl),
[attention/group sweep](results/decode/layer-tune.jsonl), and
[1024-thread confirmation](results/decode/candidate-layer-0.jsonl).

[inferred] The 512-thread QKV mapping launches 96 threadgroups for 1536 RoPE
pairs; 1024 threads launch only 48 groups on an 80-core GPU. Reduced parallel
coverage is one plausible reason the larger group was less reliable; this is
not established by hardware counters. Norm recomputation is worthwhile here
because it removes launches/materialized intermediates while sharing the
normalized vector within a group. The measured whole-layer gain is not just
`10 * empty-dispatch cost`; live kernels have dependency, staging, and traffic
costs absent from the empty probe.

[observed] Timing instability is material. During the preceding
[transition run](results/decode/final/summary.json), the same schedule measured
62.583 µs fused versus 89.625 µs unfused, MLX 78.375 µs joined, and GGML
94.958 µs. Later native-only cases switched regimes within a process while
vendor cases stayed slower. The cause is unknown; no float envelope failed.
The counterbalanced run above is a reproducible local comparison with stable
epochs, not grounds to discard those faster observations or call the machine
quiet. Isolated [stage profiles](results/decode/confirmed/layer-profile.jsonl)
include their own command-buffer floors and regime changes and cannot be
summed to predict a layer.

[observed] MLX 0.29.3 uses `mx.compile`, fp16 activations, `mx.fast.rms_norm`,
`mx.fast.scaled_dot_product_attention`, and affine Q4 with group size 32.
The two forms use separate or joined QKV and gate/up products. Their integer
nibbles are repacked from exactly the same q4b32 fixture; scale is `d` and
affine bias `-8*d`. The mathematical real weights are the same, while MLX's
fp16 representation/arithmetic has a different rounding contract and 20-byte
blocks instead of 18. Cache updates are inside the timed compiled graph.
An untimed diagnostic graph observes intermediates, because observing them
could inhibit fusion in the timed graph; the timed graph's final output and
both returned caches are checked directly.

[observed] llama.cpp b7999 is driven cheaply through a direct single-layer
GGML Metal graph, using its native Q4_0×fp32 products and flash-attention
operation. The graph includes both ordered in-place KV append roots and both
residuals. This avoids a model loader but is a backend graph benchmark, not a
`llama_decode` application measurement. Every operation is checked for backend
support, and all output/intermediate/cache checks pass. The source pin is
`0c1f39a9ae68d502bc73b2901e6985ae9f4557a1`.

## Lowering features needed by the tile emitter

[inferred] To generate this tested six-dispatch schedule, TC4/TC6 need:

1. **Packed layouts and exact unpacking:** 18-byte blocks, fp16 scale loads,
   byte-aligned vector nibble loads, signed nibble conversion, exact fp32
   dequantization, and verified aligned activation loads. Preserve the
   distinction between packed byte layout and natural vector alignment.
2. **SIMD mapping and reductions:** concrete 32-lane maps, vector accumulators,
   strided K loops, explicit FMA, `simd_sum`, lane-zero stores, and specialization
   of rows/group, thread count, and unroll. The reference reduction order and
   the device envelope must remain recorded across schedule changes.
3. **Cooperative staging:** cross-SIMD reductions, 8 KiB normalized activation
   storage plus 128 bytes for partials, uniform barriers, and distinct barrier
   intervals for producers and consumers. The checker must see the final
   mapping, not only the source norm operation.
4. **Multiple outputs and epilogues:** joined matrices, paired rows separated
   by 32 for RoPE, separate Q/K/V destinations, strided fp16 cache writes,
   two-input gate/up products, SiLU/multiply, and residual addition. Prove
   destination ownership, input lifetime, and absence of invalid aliases.
5. **A named attention primitive:** ordered online-softmax carries, declared
   participants, scratch footprints for split records, one writer per record,
   and a checked combine stage. It is not an ordinary output-stationary matmul;
   no unsupported cross-threadgroup barrier is assumed.
6. **A graph-level host plan:** resident buffers, exact byte/stride bindings,
   one command buffer, dependency barriers, and explicit cache mutation.
   Check fusion legality after choosing where to materialize, recompute, or
   retain a value. Keep standalone norm and bound vendor kernels available
   when a tested shape favors them.
7. **On-device schedule selection:** compare the whole layer, retain rejected
   schedules and distribution/epoch evidence, and score at the actual context
   length and dtype. Selecting the minimum sweep sample could have chosen an
   unstable 1024-thread QKV candidate in the initial search.

[inferred] Six dispatches are the best fusion boundary implemented in this
experiment, not a lower bound. Folding attention combine into O, other SIMD
maps, a better standalone GEMV, or a separately justified persistent primitive
could move it. The observed gain is a useful target for code generation; only
checker integration and full-model/token-agreement measurements can establish
the guarantees and end-to-end bar in LLP 0010 §5.7.5.
