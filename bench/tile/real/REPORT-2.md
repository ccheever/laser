# b1-tile-fix — unofficial Studio A, 2026-11-09 Pacific

[observed] **Fix:** convert each GGUF Q/K head's whole quantized rows from
adjacent-pair to split-half order, losslessly, so the existing tile RoPE
collective computes Llama's function. V and O stay in their original order.
Both references and all three arms use those corrected coordinates.
`ROPE.md`, `load_layer2.py`; no crate/check/tolerance/envelope changes.
All 851,443,712 rotating-layer weights match upstream and MLX fp32
dequantization exactly (`results/b1/format-check.json`, `format_check2.py`).

[observed] **External check:** `python3 bench/tile/real/capture2.py` builds and
runs pinned llama.cpp b7999's actual model path and evaluation callback:
1023 prefix tokens + one decode token, same GGUF and prompt, fp16 KV.
Its tokenizer IDs match all 1024 harness IDs. Layer-2 input is now the actual
model's exported fp32 state: max/mean difference **0 / 0** by construction.
Separately corrected MLX fp16 prefix vs that final input: max **0.0003353953**,
mean **0.00005440069** (`results/b1/inputs.json`). These are not timed inputs.

[observed] Every layer-2 output coordinate vs actual model (`check2.py`,
`results/b1/external-agreement.json`):

| Output | Max absolute difference | Mean absolute difference |
|---|---:|---:|
| Ordered reference | 0.0001657456 | 0.00001819488 |
| Tile | 0.0001655966 | 0.00001818631 |
| MLX | 0.0003364086 | 0.00006125084 |
| llama.cpp/GGML bench | 0.0000001043081 | 0.00000002175534 |

[observed] External comparisons have zero failures using the existing
incumbent precision tolerances. The GGML bench closely matches the model's
own adjacent-pair graph; references use ordered reductions (`NUMERICS-2.md`).
Tile vs independent reference: max **8.940697e-7**, mean **8.199231e-8**;
Rust/C++ agree exactly on all seven stages (`export-2.log.stderr`).

[observed] **Envelope: refused**, unchanged `E_ENVELOPE`: bound
**28.80157950301011**, limit **0.5659606456756592**, on true activations
(`results/b1/envelope.log.stderr`, all 32 post-epoch envelope logs).
Refusal precedes local stage/cache checks. No checked real-weight lead exists.

[observed] **Device timing, median µs** (`results/b1/timing-summary.json`):
activation/weight precision is stated in each column; all arms have fp16 KV.

| Memory regime | Tile fp32 / Q4_0 | MLX fp16 / affine Q4 g32 | GGML fp32 / Q4_0 | Tile/MLX | Tile/GGML |
|---|---:|---:|---:|---:|---:|
| Layer 2 repeated | 60.46 | 78.50 | 95.75 | 0.7702 | 0.6314 |
| Real layers 2–15 rotating | 73.75 | 96.92 | 109.40 | 0.7610 | 0.6742 |

[observed] P10–p90 µs, tile/MLX/GGML: repeated 59.92–61.62 /
76.37–80.13 / 93.00–135.04; rotating 72.75–78.79 / 94.50–100.50 /
106.75–150.83. All samples retained; see epoch ranges in the summary.

[observed] Sixteen epochs per regime; three balanced cyclic order blocks per
epoch, reversed on alternate epochs. Each arm occupies every position once
per epoch. 28 samples/run give two complete fourteen-layer rotations, rather
than b0's 25: **1344 samples/arm/regime**. Warmup is ≥5 runs and ≥250 ms,
ending at a rotation boundary. Weights remain resident; one layer/sample,
478.94 MB Q4_0 or 532.15 MB MLX projection payload across fourteen banks.
Existing GPU lock and device clocks; uptime/load/process records for every
timed invocation. Load1 2.26–6.43; longest lock 12.43 s (`TIMING-2.md`).

[observed] Incumbent stage/cache checks pass throughout. All fourteen layers'
outputs agree within existing precision budgets with their actual model-path
outputs; tile prefix bits are unchanged (`results/b1/rotation-agreement.json`).
These are empirical diagnostics; tile's envelope still refuses.

[inferred] **Does the raw lead survive? (a) Yes**, after correcting the
function: **1.30× MLX, 1.58× GGML**. **(b) Yes in the requested rotating
weight regime: 1.31× MLX, 1.48× GGML.** Rotation removes immediate one-layer
reuse; cache misses/DRAM traffic were not measured. This is not official
timing, a verified numerical lead, or measured sixteen-layer token throughput.

[observed] Dated corrections are appended to REPORT, FORMAT and PLAN-16.
`cargo test -p laser-tile`: **134 passed**; `npm run check`: **passed**
(`results/b1/cargo-test.log`, `npm-check.log`). Crate diff against origin/main
is empty; no weights/binaries are committed. All new files are under 1500 lines.
