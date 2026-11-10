# Sixteen distinct layers with an advancing cache

[observed] This lane delivers one resident real layer at fixed position 1023,
with a real prompt's MLX-captured input and cache prefix. It does not feed its
output through another layer or generate a token. The current fixed layer
builder/host-plan checker uses `layer::LEN=1023`, capacity 1024, exact append
spans and a fixed graph; the prefill builder fixes M=512. Generic tile text
provides affine loads/stores, arithmetic, reductions, matrix products and
q4b32 dequantization; specialized Rust graph collectives add norm, RoPE,
SiLU and attention. See `model.rs`, `layer.rs`, `layer_plan.rs`, `prefill.rs`.

[inferred] Estimates below are single-lane engineering hours on a warm Studio A,
including focused tests and documentation, excluding unattended download/build
waits. They are planning ranges, not assigned work or verified delivery dates.
Items are distinct; the total is **50–96 lane-hours**. No process gate is proposed.

| Missing work | Lane-hours | What the tile IR can express today / gap |
|---|---:|---|
| Model loader and all 16 distinct weight sets | 3–5 | Q4_0 copies/concatenation work. Host ownership/residency needs a stack driver and shape/type validation; this loader captures only layer 2. |
| Q4_1 and Q6_K formats, semantics, proofs, lowerings | 8–16 | Not expressible as existing `DequantQ4B32`. Required by this GGUF's first two down projections and tied embedding/head. A named trusted binding is an explicit alternative, not a proved path. |
| Embedding lookup and tokenizer/prompt boundary | 3–5 | No device-data-dependent gather in current affine Load origins. CPU lookup/dequant is possible, as capture demonstrates, but needs a defined runtime boundary and corpus tokenizer identity. |
| Real RoPE, arbitrary positions and long contexts | 3–5 | Rotation is already a named collective and accepts an external trig table. Real constants work at position 1023. Current layer construction hardcodes that position; runtime varying positions/scaled-frequency tables and checked spans need work. No sin/cos/pow operation exists in generic tile text. |
| Normalization at every layer and final norm | 1–3 | RMSNorm and a checked final-norm calibration already exist, with epsilon 1e-5. Load the model's final gain and connect the tail to real stack output instead of using layer g1; generic tile text has no rsqrt. |
| KV cache across prefill and advancing decode | 8–14 | Decode/prefill attention primitives exist. The present layer plan accepts one fixed length/capacity/append. Need valid-prefix length per step, causal reads, position binding, sixteen independent caches, capacity policy and producer/lease checks. Device-dependent runtime loop/state is not in the fixed layer API. |
| Stack host plan and submission/residency | 5–9 | HostPlan represents buffers and dispatch DAGs, but canonical checking recognizes one layer. Need checked interlayer bindings, all-layer lifetimes, prompt-to-decode transition and one/few submissions; do not multiply warm one-layer medians into a throughput claim. |
| Output head/logits | 4–8 | Dense matrix ops are expressible at fixed sizes; the tied Q6_K head is unsupported until the format item lands. Add vocab=128256 projection and logits checks. No head is in the current layer/tail timing. |
| Greedy token selection and optional sampling | 2–4 | Max reduction exists; argmax with token index/tie policy, top-k/top-p, RNG and sampling semantics are absent. Start with deterministic host argmax; agree EOS and stopping rules before stochastic sampling. |
| Useful real-model numerical guarantee | 8–18 | Existing primitives execute the layer, but its input-only composed bound refuses real layer 2. Improve sound conditioning/propagation or a documented guarantee; do not raise the threshold. A sixteen-layer composition and logit margin/token reasoning are absent. |
| Prompt corpus, advancing agreement and end-to-end timings | 5–9 | Existing timing lock/hook/warmup can be reused. Need fixed prompt/token corpus and lengths, 16-layer intermediate/output/logit checks, greedy token agreement per step against pinned native arms, first-divergence capture, mixed formats, real prefill, and counterbalanced locked epochs. |

[inferred] Critical sequence: freeze common numeric model/format → preserve
Q4_1/Q6_K semantics → varying-position cache/host stack → head/greedy output →
corpus agreement → timing. Embeddings/tokenization and real constants can be
built beside the cache work; numerical-envelope work should start immediately
because it already blocks a verified one-layer result.

[observed] `E_ENVELOPE` is an input-only refusal, even for exact reference
output. This lane's small observed error does not remove it. Baseline tolerance
success does not substitute for the tile guarantee. The current synthetic
issue already records the weak composed bound; this lane leaves the issue and
compiler unchanged and supplies the real counterexample in `results/real-decode/`.

[inferred] Acceptance for the next run: sixteen distinct resident layers,
correct real RoPE at every advancing token, prefix-preserving per-layer caches,
embedding/final norm/head included, prompt corpus with declared greedy/EOS
semantics and token agreement, plus decode and prefill tokens/s against native
MLX and llama.cpp. Report full-model native-g64 versus GGUF quantization
separately unless a common exact model conversion is established. Quiet-machine
official timings remain separate from this shared-machine experiment.

## Correction and revised scope — 2026-11-09 Pacific, b1-tile-fix

[observed] The delivered b0 prefix and layer used the wrong Q/K coordinate
pairing. Its assertion that real RoPE worked is withdrawn. `ROPE.md` corrects
that function and checks it against llama.cpp's actual model graph. Agreement
between our own bench graphs cannot serve as the external model-level check.
The original 50–96 hours does not buy the checked sixteen-layer bar.

[inferred] **First: a 2–4 lane-hour numerics research spike**, before resident
stack engineering. Reproduce the unchanged envelope on the corrected real
activation, identify its dominant terms, and test whether a sound, useful
one-layer bound is attainable. Sketch propagation through sixteen distinct
layers and the head; stop at the time limit and report evidence. Success is
not promised. Failure leaves the checked bar unsized; it cannot be addressed
by raising its limit or replacing it with empirical agreement.

[inferred] A provisional **unchecked resident-stack budget is 55–104 lane-hours**:
the original engineering rows, except replace the 8–16h formats/proofs row
with 3–6h for explicitly trusted Q4_1/Q6_K bindings and remove the 8–18h
numerical-guarantee row; then add these distinct items. These are planning
ranges without measured implementation calibration, not delivery commitments.

| Additional work | Lane-hours | Acceptance |
|---|---:|---|
| External model-level oracle | 4–8 | Actual pinned llama.cpp or mlx-lm/HF loader and model graph; same IDs, positions, intermediate states, caches and logits. First-divergence capture; never substitute our bench graphs. The b1 one-layer check is a starting point. |
| Sixteen-layer incumbent arms | 12–24 | Build resident 16-layer, mixed-format, advancing-cache, embedding/head and greedy-output MLX and llama.cpp comparison paths; match synchronization/timing boundaries and document each activation precision. Existing single-layer graphs are insufficient. |
| Token agreement rule and quantizer split | 2–4 | For a common GGUF numerical model require exact greedy token IDs against the external oracle; capture first divergence and logit margins. Declare differing-precision ties/divergences as failures to establish token agreement, not a new tolerance. Native MLX g64 remains a separate quantized-model comparison. |

[inferred] The **checked bar is separately unsized research plus engineering**:
useful sound bounds for every primitive and all sixteen layers/head; Q4_1/Q6_K
semantics, proofs and checked lowering (or an explicitly limited trusted boundary);
checked interlayer/cache plans; and external corpus token agreement. The old
8–18h guarantee estimate and 8–16h formats-with-proofs estimate are withdrawn.
The 2–4h spike buys a decision and evidence, not a checked implementation.

[inferred] Revised sequence: numerics spike → external oracle and token rule →
common formats and incumbent stack arms → unchecked resident stack with advancing
cache/head → external intermediate/logit/token checks → matched timing. Progress
on the unchecked stack must remain labeled unchecked until the separate bar is
met. Warm repeated-layer timing must not be extrapolated into 16-layer throughput;
include distinct-layer memory-regime evidence before making that estimate.
