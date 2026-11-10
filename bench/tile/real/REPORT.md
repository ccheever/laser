# b0-tile-real — unofficial Studio A, 2026-11-09 Pacific

[observed] Setup completed locally: pinned MLX/metal 0.29.3 wheels; clean
llama.cpp b7999 `0c1f39a9ae68d502bc73b2901e6985ae9f4557a1`; rebuilt GGML,
tile exporters, host driver and comparison harnesses. No crate source changed.
SDK is 27.2 versus 27.0; Rust is 1.97.0 versus prior decode report's 1.99.1.
Standalone Metal Toolchain is absent; runtime safe/precise MSL 4.0 works.
[SETUP](SETUP.md) and `results/environment-local.json` retain versions/hashes.

[observed] All measurements below are **unofficial, shared machine**. Each
series uses eight reordered epochs × 25 device samples/arm; existing GPU
mkdir lock, five-run/250-ms warmup and command-buffer GPU clocks are retained.
Every run has before/after `uptime`, load, status and process snapshots in
`results/<series>/*.command.json`; epoch JSON records lock ownership/duration.
`results/timing-summary.json` pools all samples and excludes only separately
identified prefill conditioner/tail measurements, not any layer epochs.

[observed] Synthetic sanity passes all baseline and post-epoch tile checks:

| Layer/arm | Studio A median µs | Studio B median µs |
|---|---:|---:|
| Decode tile / MLX / llama.cpp | 60.54 / 77.75 / 93.33 | 137.06 / 161.21 / 198.69 |
| Prefill tile / MLX / llama.cpp | 1297.92 / 2305.87 / 2703.29 | 1314.46 / 2308.19 / 2692.46 |

[observed] Both public model downloads succeeded, with immutable revisions and
LFS-verified SHA-256 in `results/weights.json`; files stay in `_src/b0/models/`.
Both declare the Llama 3.2 Community License. The named GGUF Q4_0 is mixed:
Q4_1 down in layers 0/1, Q6_K tied embedding/head; other projections Q4_0.
Q4_0 is q4b32 byte/value compatible. Published MLX g64 affine is different.
[FORMAT](FORMAT.md): the timed MLX arm uses lossless g32 repacking of the
GGUF layer, not published g64 weights. Every 60,817,408 layer-2 weight matches
the upstream and MLX fp32 dequantizers exactly (`results/format-check.json`).

[observed] `load_layer.py` selects zero-based layer 2, first entirely-Q4_0
layer. MLX runs real layers 0/1, then captures layer-2 input and KV prefix
for BOS + repeated fixed raw text truncated at 1024 tokens. Exact prompt,
token IDs, buffer hashes and real RoPE constants are in `results/real-inputs.json`.
Tile uses real gains, base-500000 RoPE/frequency factors, and position 1023.
The ordered Rust/C++ references match exactly on all seven exported stages
(`results/real-decode/export.log.stderr`). This is one fixed decode step.

[observed] Final-output errors over all 2048 coordinates (`agreement.py`):

| Pair | Maximum absolute error | Mean absolute error |
|---|---:|---:|
| Tile vs ordered reference | 2.50340e-6 | 9.44598e-8 |
| Tile vs MLX | 7.95513e-4 | 6.53977e-5 |
| Tile vs llama.cpp | 4.75422e-5 | 1.08778e-5 |
| MLX vs ordered reference | 7.93010e-4 | 6.53934e-5 |
| llama.cpp vs ordered reference | 4.73931e-5 | 1.08755e-5 |

[observed] MLX and llama.cpp pass unchanged baseline envelopes at every
reported stage/cache. **Tile refuses on every epoch with E_ENVELOPE**:
input-only max B_final=37.42558 exceeds unchanged usefulness limit 0.6667743.
This refusal occurs before local checks; no local-pass or envelope-pass claim
is made. No check/tolerance was weakened. See `results/real-decode/agreement-*`.

[observed] Real layer diagnostic timings, including refused tile outputs:

| Arm | Median µs | p10–p90 µs | Epoch median range µs |
|---|---:|---:|---:|
| Tile, envelope refused | 61.00 | 59.92–65.25 | 60.00–65.42 |
| MLX, GGUF-equivalent g32 | 76.88 | 76.29–77.87 | 76.50–77.87 |
| llama.cpp/GGML Q4_0 | 93.50 | 92.67–133.12 | 93.13–93.83 |

[inferred] Raw timing lead survives: 1.26× MLX, 1.53× llama.cpp. A verified
real-weight lead is **not established**, because the declared bound refuses.
[observed] Studio A decode is faster than Studio B's published medians;
synthetic tile epochs range 59.96–74.54 µs and MLX 75.63–112.00 µs. No isolated
roughly-2× epoch transition appears here; all epochs remain in evidence.
[inferred] The faster overall regime's cause is unexplained; this is not
an official cross-machine speedup or full-model throughput measurement.

[inferred] Three biggest risks: (1) useful sound numeric composition already
fails one real layer; (2) mixed quantization plus advancing positions/cache
and the missing head can change both accuracy and costs; (3) unexplained
GPU timing regimes and warm resident one-layer reuse may not predict 16 layers.
[PLAN-16](PLAN-16.md) sizes remaining work at **50–96 lane-hours**, including
embedding, formats/proofs, RoPE, norms, cache/stack, head, greedy sampling,
corpus agreement and end-to-end timing. Generic IR/runtime gaps are explicit.
[observed] Required verification: `cargo test -p laser-tile` passes 134 tests;
`npm run check` passes after staging (logs under `results/`).

## Correction — 2026-11-09 Pacific, b1-tile-fix

[observed] The b0 results above computed the wrong RoPE function: GGUF Q/K
rows were in adjacent-pair order, but the captures, all arms and both references
used split-half rotation. In particular the claims of real layer-2 activations
and real Llama layer agreement are withdrawn. Format value identity and the
recorded measurements remain evidence for that incorrect function only.
`ROPE.md` documents the lossless row correction and external model-path check;
`REPORT-2.md` supersedes the real-function, agreement, envelope and timing claims.

[observed] The original eight epochs were not exactly balanced; MLX ran fp16
activations while tile and GGML ran fp32 (all use fp16 KV). The faster Studio A
decode regime, despite matched prefill, is consistent with a cache-resident
single-layer working set, but that cause was not measured by b0. The corrected
run adds sixteen balanced epochs and distinct-layer rotation. No official timing
or full-model throughput follows from either one-layer series.
