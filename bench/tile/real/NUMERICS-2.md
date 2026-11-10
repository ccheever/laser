# Numerical evidence on the corrected layer — 2026-11-09 Pacific

[observed] `check2.py` compares all 2048 final coordinates. Its command and
uptime records are in `results/b1/*check.jsonl.command.json`; results are in
`external-agreement.json`. The external graph is llama.cpp's actual loader,
model architecture and decode path, not the GGML graph built by our harness.
All arms use the same real-model input and prefix, the same Q4_0 mathematical
weights, fp16 K/V, and the same epsilon/scaled frequencies/position.

[observed] Input vs model: max=0, mean=0 (the fp32 input is exported from the
evaluation callback). Separately executing the corrected first two layers
through MLX fp16 gives final input max=0.0003353953, mean=0.00005440069
(`inputs.json`). This difference is not fed into the timed layers.

| Every output coordinate vs actual model | Maximum absolute difference | Mean absolute difference |
|---|---:|---:|
| Ordered C++ / Rust reference | 0.0001657456 | 0.00001819488 |
| Tile | 0.0001655966 | 0.00001818631 |
| MLX, fp16 activations | 0.0003364086 | 0.00006125084 |
| Bench GGML, fp32 activations | 0.0000001043081 | 0.00000002175534 |

[observed] The table is from `results/b1/external-agreement.json`.
The GGML arm's near equality independently connects the corrected split-half
bench graph to the real adjacent-pair model graph. MLX passes its original
0.02+0.01*abs(reference) comparison; GGML passes its original
0.002+0.0005*abs(reference) comparison. The external comparison applies those
same bounds and records zero failures. This empirical check adds no tile
guarantee and does not replace the compiler envelope.

[observed] Tile vs ordered reference: maximum=8.9406967e-7,
mean=8.1992312e-8. Ordered Rust and C++ agree exactly on all seven exported
stages (`export-2.log.stderr`), despite the larger difference from the model.
The independent references use ordered fp32 reductions; the model's vendor
kernels use different reductions. The observed stage/output errors, including
fp16 cache rounding, are retained rather than declaring bit equality.

[inferred] Agreement with actual Llama is supported within the existing
precision budgets. The different reduction paths and cache rounding are
consistent with the remaining differences; these measurements are not a proof
of a per-coordinate error decomposition or token agreement.

[observed] The unchanged tile checker refuses before local stage/cache checks:
`E_ENVELOPE`, maximum bound **28.80157950301011**, usefulness limit
`max(2^-10, ||R||_inf)` = **0.5659606456756592** (`envelope.log.stderr`).
The bound is about 50.89 times the limit. Small measured error cannot change
that input-only verdict. All post-epoch layer-2 envelope invocations retain the
same refusal. There is no checked real-weight lead.
