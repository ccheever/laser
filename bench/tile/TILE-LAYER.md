# TC6 decode layer: compiler output and checked resident plan

All timings are **unofficial: Studio B, shared**, measured 2026-10-28.
[observed] The compiler emits the complete six-dispatch decode layer and checks
each final kernel with TC3 plus the cross-dispatch host plan. This is the decode
half of LLP 0010 §5.7.6 TC6 items 1–2. Prefill is separate.

## Results

[observed] Sixteen counterbalanced epochs, 25 samples per arm per epoch, pooled
median and sorted-sample p10/p90 (400 samples per arm). Every sample is retained.

| Arm | Device µs/layer, median | p10–p90 µs | Derived 16-layer µs/token | Derived tokens/s |
|---|---:|---:|---:|---:|
| Tile compiler | **137.06** | 136.25–137.75 | 2,215.50 | **451.37** |
| Hand-written fused | 140.08 | 139.33–141.13 | 2,263.83 | 441.73 |
| MLX joined | 161.21 | 159.54–163.21 | 2,601.83 | 384.34 |
| llama.cpp | 198.69 | 137.21–243.08 | 3,201.50 | 312.35 |

[observed] The compiler's pooled per-layer median is 1.022×, 1.176×, and 1.450×
faster than the respective comparison medians. The measured lm-head-free tail
is a **compiler-emitted, separately TC3-checked final RMSNorm**: 22.50 µs median,
16.25–24.88 µs p10/p90. It runs on the layer's output with resident synthetic
per-channel gains. Its device agreement has its own opt-in test.

[inferred] The stack figures are **derived**, using the same tail calibration
for every arm: `stack_us = 16 * median_layer_us + 22.50005491`, then
`tokens/s = 1,000,000 / stack_us`. This is not a measured 16-layer model: each
layer timing repeats one warm resident synthetic layer, with the same weights,
input and cache position. Sixteen distinct weight sets, advancing KV state,
embedding lookup, lm-head, sampling, model loading and prompt-token agreement
are outside this measurement. Multiplying individually submitted layer spans
also retains their individual command-buffer overheads.

[observed] Epoch medians remain variable despite counterbalancing and the lock.
Compiler epochs 0–14 are 136.71–137.63 µs; epoch 15 is 85.87 µs. MLX epoch 13
is 77.87 µs versus approximately 160–164 µs elsewhere. llama.cpp includes
93.87, 136.63 and 238.67 µs epochs. No sample or epoch was removed. The earlier
eight-epoch [preliminary series](results/tc-layer/paired/preliminary-summary.json)
also contained one unusually fast compiler epoch. The final series is not pooled
with it. All compiler post-timing correctness checks pass, including the fast
epochs. [inferred] These shared-machine results support the reported medians;
they do not establish a stable quiet-machine speedup or explain the fast epochs.

## Program and guarantees

[observed] Shape and numerical meaning match [DECODE.md](DECODE.md): batch 1,
hidden 2048, FFN 8192, 32/8 heads, dim 64, context 1024, q4b32 weights, fp32
activation/accumulation, and head-major fp16 cache. Input/gains start as
fp16-representable values. The append is at pre-append `len=1023` and attention
includes the new token. The source graph is
[`layer::reference_ops`](../../crates/laser-tile/src/layer_reference.rs), lowered
with an explicit [`Schedule`](../../crates/laser-tile/src/layer.rs):

| Dispatch | Compiler work | Threads / grid |
|---|---|---|
| 0 | RMSNorm + joined QKV + RoPE + fp16 K/V append | 512 / 96×1 |
| 1 | `attend_decode` split | 256 / 32×8 |
| 2 | attention combine | 64 / 32×1 |
| 3 | O GEMV + residual | 128 / 512×1 |
| 4 | RMSNorm + joined gate/up + SiLU multiply | 512 / 512×1 |
| 5 | down GEMV + residual | 128 / 512×1 |

[observed] One command buffer, one encoder, explicit buffer dependency barriers,
16 resident allocations totaling 36,464,896 bytes, exact zero-offset byte/stride
bindings, and explicit per-cache append spans. The host plan checks producer
coverage, dependency edges and aliasing. Every emitted kernel passes the existing
TC3 checker without raising its limits or using a debug bypass. The three new
collectives expose their complete participant and memory contracts; norm staging
barriers and scalar epilogue writes remain checked. See
[CHECKER.md](../../crates/laser-tile/CHECKER.md#tc6-decode-collectives-epilogues-and-graph-plan).

[observed] The reference is the composition of the tile interpreter's named graph
ops and existing attention op. All seven exported C++ reference arrays match
exactly. Each device comparison checks 1,067,008 values, including both complete
caches; untouched cache bits are exact. The shared fixture's maximum final error
is about 3e-6 against a composed budget about 0.01154. A 0.125 corruption and an
untouched-cache bit change are rejected. GEMV/norm budgets are automatic for their
actual reduction paths; attention uses its declared envelope. The run-specific
composition argument, transcendental assumptions and limitations are in
[SEMANTICS.md](../../crates/laser-tile/SEMANTICS.md#tc6-decode-graph-and-reference-composition).

## Method and evidence

[observed] [Final raw data](results/tc-layer/final/),
[summary](results/tc-layer/final/summary.json),
[epoch lock/load journal](results/tc-layer/final/epochs.jsonl), and
[command journal](results/tc-layer/final/commands.jsonl) preserve the evidence.
The order is a balanced Latin square and its reverse, repeated twice. Every
arm warms for at least 250 ms and five runs before its 25 samples. Compilation,
fixture creation, allocation, reference evaluation and agreement checks are
outside timed spans. Compiler/hand-written clocks are command-buffer GPU start
and end. MLX/GGML reuse the existing timestamp hook's first-to-last positive
command-buffer span, including inter-buffer gaps. Host times remain in the raw
records and are not reported as device latency.

[observed] Each four-arm epoch holds
`~/projects/laser-lanes/.gpu-timing.lock` via atomic `mkdir`, then releases with
`rmdir`. Busy acquisition retries after 15 seconds. Final holds are 2.47–2.71
seconds, all below ten minutes. One-minute loads range 5.08–7.81. Before/after
snapshots record executable names of possible GPU runners/Python processes;
short jobs between snapshots cannot be excluded. Initial preliminary snapshots
included command arguments; those arguments were elided after capture while
preserving pid/ppid/executable, timings, orders, loads and statuses. Final
snapshots capture executable names directly.

[observed] [Environment pins](results/tc-layer/final/environment.json): Apple
M5 Ultra, macOS 27.0.1 (26A434), SDK 27.0, Metal 4 safe/precise math, Apple clang
21.0.0, Rust 1.99.1, MLX 0.29.3, llama.cpp b7999 at
`0c1f39a9ae68d502bc73b2901e6985ae9f4557a1`. MLX uses its existing fp16 activation
path and envelope; native/GGML use fp32 activations and fp16 KV. Compiler sources
and emitted MSL hashes are recorded separately. Existing local MLX/llama sources
were reused read-only from the `tc-pins` worktree; all generated builds and data
are in this lane. No network was used.

Reproduce offline from the repository root with the installed dependencies:

```sh
python3 bench/tile/decode_run.py --output-dir bench/tile/results/tc-layer-repro/build --build --build-llama
cargo build --release -p laser-tile --example layer_export
cargo run --release -p laser-tile --example layer_export -- bench/tile/.build/decode-fixture bench/tile/.build/tc-layer --device
python3 bench/tile/tile_layer_run.py --epochs 16 --output-dir bench/tile/results/tc-layer-repro/final
LASER_TILE_DEVICE=1 cargo test -p laser-tile layer_tests
```

[observed] `tile_layer_run.py` reuses `decode_run.run`, the native fused form,
`decode_mlx.py --form joined`, and the locally built `decode_llama.mm` harness.
It rechecks compiler output/caches after every epoch. The checked manifest and
all six MSL programs can be inspected in `bench/tile/.build/tc-layer/`; changing
the Rust plan requires a fresh check/export. The host driver trusts that exported
manifest and is not a validator for arbitrary external JSON edits.
