# TC0 bar — all timings unofficial

[observed] Correction (2026-10-28): the approximately 2.4× MPP-versus-MPS
ratio below depends on arm order and warmup conditioning. Under matched
conditioning, MPS is faster on gate/up and down. See
[TILE-GEMM.md](TILE-GEMM.md) for the retained comparison epochs and protocol;
the original BAR data below is unchanged.

[observed] Studio B: Apple M5 Ultra, 80 GPU cores reported by system_profiler,
256 GiB unified memory, macOS 27.0.1 (26A434), macOS 27.0 SDK, Metal 4.0
source, metalfe 32023.921.6. This is a shared development machine running Lean jobs.
One-minute load readings across the 75-sample bar cases ranged **9.26–12.40**.
Every invocation's before/after 1/5/15-minute load is retained in
[run-commands.jsonl](results/run-commands.jsonl) and the raw per-epoch JSONL files.
Load average is not a GPU-utilization measurement.

[observed] Each case has three epochs of 25 samples, after at least five runs
and 250 ms of warmup **per epoch and case**. The table pools all 75 samples
with equal weight. P10/P90 use sorted observations 8 and 68 (one-based).
Dense inputs and GGML scales exercise full fp16 significands.
Every shape uses synthetic inputs; weights and buffers remain resident and are
reused without a cache flush. This lane's GPU jobs run serially.

[observed] Except the separately labeled upstream-throughput table, times are
`MTLCommandBuffer.GPUEndTime - GPUStartTime`, or the first-to-last device span
when an arm submits multiple positive-duration buffers. MPS and hand MSL use those properties
directly. MLX and GGML use a process-local commit hook; a five-run copy check
matches the direct timestamps exactly in [hook-check.jsonl](results/hook-check.jsonl).
The hook retains command buffers without changing encoding, waits for completion,
and ignores zero-duration empty GGML queue fences. MLX samples had one positive-duration command buffer;
GGML samples had 1–2. Counts are retained with every sample. This is command-buffer elapsed time, including
backend GPU work, not a shader-instruction-only timestamp.
Host synchronized latency is retained separately for MLX and GGML.
Metal GEMM B is prearranged K×N; MLX/GGML weights are N×K.
Layout preparation and quantization occur before timing.

[inferred] Empirical roof: **B=1074.413 GB/s** from the 1 GiB copy,
**P=118.665 TFLOP/s** from a separate 4096³ fp16→fp32 MPP calibration.
`fraction = max(bytes/(B*1000), FLOPs/(P*1e6)) / median_us`.
Bytes and FLOPs follow [SHAPES.md](SHAPES.md). This model uses compulsory
traffic and an observed compute ceiling; it is not a claim about peak hardware
or actual DRAM transactions. Performance units below are decimal.

| Kernel | M×N×K / copy size | Arm | Median µs | P10–P90 µs | GB/s or TFLOP/s | Fraction of empirical roof | Load1 range |
|---|---|---|---:|---:|---:|---:|---:|
| stream_copy | 64 MiB/buffer | MSL uint4 | 125.750 | 125.208–131.750 | 1067.3 GB/s | 0.993 | 10.40–12.40 |
| stream_copy | 256 MiB/buffer | MSL uint4 | 508.333 | 505.417–520.125 | 1056.1 GB/s | 0.983 | 10.40–12.40 |
| stream_copy | 1024 MiB/buffer | MSL uint4 | 1998.750 | 1969.583–2078.250 | 1074.4 GB/s | 1.000 | 10.40–12.40 |
| prefill q/o | 512×2048×2048 | MPS fp16→fp32 | 105.083 | 104.542–108.625 | 40.872 TFLOP/s | 0.344 | 9.96–12.40 |
| prefill q/o | 512×2048×2048 | MSL SG direct 32×32 | 470.542 | 468.333–486.750 | 9.128 TFLOP/s | 0.077 | 9.96–12.40 |
| prefill q/o | 512×2048×2048 | MSL SG staged 64×64 | 756.375 | 753.500–782.250 | 5.678 TFLOP/s | 0.048 | 9.96–12.40 |
| prefill q/o | 512×2048×2048 | MSL MPP cooperative 64×64 | 116.125 | 115.958–116.500 | 36.986 TFLOP/s | 0.312 | 9.96–12.40 |
| prefill k/v | 512×512×2048 | MPS fp16→fp32 | 62.458 | 62.125–62.875 | 17.191 TFLOP/s | 0.145 | 9.96–12.05 |
| prefill k/v | 512×512×2048 | MSL SG direct 32×32 | 219.125 | 218.750–222.958 | 4.900 TFLOP/s | 0.041 | 9.96–12.05 |
| prefill k/v | 512×512×2048 | MSL SG staged 64×64 | 780.875 | 748.917–793.625 | 1.375 TFLOP/s | 0.012 | 9.96–12.05 |
| prefill k/v | 512×512×2048 | MSL MPP cooperative 64×64 | 83.750 | 83.542–84.250 | 12.821 TFLOP/s | 0.108 | 9.96–12.05 |
| prefill gate/up | 512×8192×2048 | MPS fp16→fp32 | 418.750 | 404.500–429.750 | 41.027 TFLOP/s | 0.346 | 9.96–12.05 |
| prefill gate/up | 512×8192×2048 | MSL SG direct 32×32 | 767.625 | 717.542–883.500 | 22.381 TFLOP/s | 0.189 | 9.96–12.05 |
| prefill gate/up | 512×8192×2048 | MSL SG staged 64×64 | 780.000 | 763.875–828.000 | 22.025 TFLOP/s | 0.186 | 9.96–12.05 |
| prefill gate/up | 512×8192×2048 | MSL MPP cooperative 64×64 | 173.292 | 168.625–187.125 | 99.138 TFLOP/s | 0.835 | 9.81–12.05 |
| prefill down | 512×2048×8192 | MPS fp16→fp32 | 380.542 | 379.792–387.625 | 45.146 TFLOP/s | 0.380 | 9.81–12.05 |
| prefill down | 512×2048×8192 | MSL SG direct 32×32 | 879.375 | 835.792–916.042 | 19.536 TFLOP/s | 0.165 | 9.81–12.05 |
| prefill down | 512×2048×8192 | MSL SG staged 64×64 | 1305.917 | 1277.667–1398.000 | 13.155 TFLOP/s | 0.111 | 9.81–12.05 |
| prefill down | 512×2048×8192 | MSL MPP cooperative 64×64 | 170.750 | 170.500–171.583 | 100.614 TFLOP/s | 0.848 | 9.81–12.05 |
| decode q/o | 1×2048×2048 | MLX fp16 | 18.542 | 18.375–20.500 | 452.9 GB/s | 0.421 | 9.81–12.05 |
| decode q/o | 1×2048×2048 | MLX affine Q4 g32 | 14.792 | 14.583–15.750 | 177.8 GB/s | 0.165 | 9.81–12.05 |
| decode k/v | 1×512×2048 | MLX fp16 | 17.333 | 17.125–17.500 | 121.3 GB/s | 0.113 | 9.81–12.05 |
| decode k/v | 1×512×2048 | MLX affine Q4 g32 | 13.875 | 13.708–14.125 | 47.6 GB/s | 0.044 | 9.81–11.41 |
| decode gate/up | 1×8192×2048 | MLX fp16 | 43.375 | 42.542–44.458 | 774.1 GB/s | 0.720 | 9.81–11.41 |
| decode gate/up | 1×8192×2048 | MLX affine Q4 g32 | 20.542 | 20.250–23.833 | 511.5 GB/s | 0.476 | 9.81–11.41 |
| decode down | 1×2048×8192 | MLX fp16 | 51.000 | 31.750–53.792 | 658.3 GB/s | 0.613 | 9.81–11.41 |
| decode down | 1×2048×8192 | MLX affine Q4 g32 | 29.250 | 28.875–29.500 | 359.2 GB/s | 0.334 | 9.81–11.41 |
| prefill q/o | 512×2048×2048 | MLX fp16 | 564.708 | 559.250–576.500 | 7.606 TFLOP/s | 0.064 | 9.81–11.41 |
| prefill q/o | 512×2048×2048 | MLX affine Q4 g32 | 418.875 | 393.750–423.750 | 10.254 TFLOP/s | 0.086 | 9.81–11.41 |
| prefill k/v | 512×512×2048 | MLX fp16 | 165.708 | 163.875–167.750 | 6.480 TFLOP/s | 0.055 | 9.81–11.41 |
| prefill k/v | 512×512×2048 | MLX affine Q4 g32 | 151.875 | 151.000–153.000 | 7.070 TFLOP/s | 0.060 | 9.26–11.41 |
| prefill gate/up | 512×8192×2048 | MLX fp16 | 835.500 | 720.000–996.708 | 20.562 TFLOP/s | 0.173 | 9.26–11.41 |
| prefill gate/up | 512×8192×2048 | MLX affine Q4 g32 | 594.583 | 588.208–693.375 | 28.894 TFLOP/s | 0.243 | 9.26–11.41 |
| prefill down | 512×2048×8192 | MLX fp16 | 655.500 | 652.000–674.417 | 26.209 TFLOP/s | 0.221 | 9.26–11.41 |
| prefill down | 512×2048×8192 | MLX affine Q4 g32 | 627.542 | 607.375–661.708 | 27.376 TFLOP/s | 0.231 | 9.26–11.41 |
| decode q/o | 1×2048×2048 | GGML Q4_0 x f32 | 19.167 | 18.917–42.875 | 123.9 GB/s | 0.115 | 9.26–11.41 |
| decode k/v | 1×512×2048 | GGML Q4_0 x f32 | 17.917 | 17.542–59.667 | 33.5 GB/s | 0.031 | 9.26–11.41 |
| decode gate/up | 1×8192×2048 | GGML Q4_0 x f32 | 24.792 | 24.458–59.958 | 382.3 GB/s | 0.356 | 9.26–11.41 |
| decode down | 1×2048×8192 | GGML Q4_0 x f32 | 33.833 | 33.250–71.625 | 280.1 GB/s | 0.261 | 9.26–11.41 |
| decode q/o | 1×2048×2048 | GGML Q4_0 x f16 via GPU cast to f32 | 31.250 | 30.375–67.500 | 76.4 GB/s | 0.071 | 9.26–10.81 |
| decode k/v | 1×512×2048 | GGML Q4_0 x f16 via GPU cast to f32 | 30.125 | 29.083–65.625 | 20.3 GB/s | 0.019 | 9.26–10.81 |
| decode gate/up | 1×8192×2048 | GGML Q4_0 x f16 via GPU cast to f32 | 36.917 | 36.125–70.000 | 257.1 GB/s | 0.239 | 9.26–10.81 |
| decode down | 1×2048×8192 | GGML Q4_0 x f16 via GPU cast to f32 | 46.125 | 45.125–81.458 | 206.6 GB/s | 0.192 | 9.26–10.81 |

[observed] Independent large-stream check: 4 GiB per buffer, 25 samples, median 7968.833 µs, **1077.941 GB/s**, load [12.4404296875, 13.47509765625, 11.7666015625], byte-for-byte equality passed. This is 0.33% from the 1 GiB roof calibration. [Raw check](results/bandwidth-check.jsonl).

[observed] GEMM requests fp16 inputs and fp32 accumulation/output for MSL SG
and MPP (`relaxed_precision=false`). MPS uses fp16 matrices and fp32 result.
MLX returns fp16. Quantized MLX has a different block layout and numerical
contract from GGML Q4_0. Its byte count includes its scale and bias arrays.
Every timing row passed its retained CPU-reference envelope. Dense MPS/MSL
checks cover every output against CPU Accelerate SGEMM and 1024 full-K,
ascending fp32-FMA coordinates; GGML checks every output against that serial
reference. MLX checks 64 full-K CPU double-dot coordinates per case. The affine
reference uses MLX-dequantized fp16 weights, so it is not an independent check
of MLX's unpacking. See the raw `validation` objects for errors and envelopes.

[observed] The explicit f16→f32 GGML row includes the GPU conversion and temporary
traffic. Native Q4_0×f16 advertises support at b7999 but fails looking up
`kernel_mul_mv_q4_0_f16`; the process exits with SIGSEGV (-11).
[Failure log](results/llama-native-f16-failure.log.stderr). No native-f16 timing is claimed.
The pinned GGML build's own tensor-feature probe also disables its tensor path;
our independent MPP probes do run. These are distinct source/API compatibility observations.

[observed] Calibration and epoch drift:

| Case | Arm | Pooled median µs | TFLOP/s | Three epoch medians µs |
|---|---|---:|---:|---|
| 4096×4096×4096 | MPS fp16→fp32 | 1170.125 | 117.457 | 1678.375, 1156.792, 1156.208 |
| 4096×4096×4096 | MSL SG direct 32×32 | 5267.792 | 26.090 | 5243.917, 5311.208, 5302.833 |
| 4096×4096×4096 | MSL SG staged 64×64 | 5681.417 | 24.191 | 5650.750, 5712.917, 5656.500 |
| 4096×4096×4096 | MSL MPP cooperative 64×64 | 1158.208 | 118.665 | 1156.125, 1158.750, 1159.250 |
| 512×2048×2048 | MPS fp16→fp32 | 105.083 | 40.872 | 104.875, 104.917, 105.625 |
| 512×2048×2048 | MSL MPP cooperative 64×64 | 116.125 | 36.986 | 116.083, 116.167, 116.208 |
| 512×512×2048 | MPS fp16→fp32 | 62.458 | 17.191 | 62.417, 62.500, 62.417 |
| 512×512×2048 | MSL MPP cooperative 64×64 | 83.750 | 12.821 | 83.792, 83.667, 83.792 |
| 512×8192×2048 | MPS fp16→fp32 | 418.750 | 41.027 | 419.042, 419.417, 415.292 |
| 512×8192×2048 | MSL MPP cooperative 64×64 | 173.292 | 99.138 | 177.333, 169.625, 175.500 |
| 512×2048×8192 | MPS fp16→fp32 | 380.542 | 45.146 | 380.875, 380.708, 380.167 |
| 512×2048×8192 | MSL MPP cooperative 64×64 | 170.750 | 100.614 | 170.750, 170.750, 170.958 |

[observed] Upstream `test-backend-ops perf` throughput, kept separate from device latency:
25 independent invocations; each shape's upstream result averages at least one
second over thousands of repeated graph nodes. Median below is the median of
those 25 averages, read at upstream's printed 0.01 µs resolution. The upstream
warmup and perf loop are unchanged; only the requested shapes were added to the
case list. Commands and loads: [upstream-commands.jsonl](results/upstream-commands.jsonl).

| Kernel | M×N×K | Arm | Median of batched averages µs | Effective GB/s | Fraction of empirical roof |
|---|---|---|---:|---:|---:|
| decode q/o | 1×2048×2048 | GGML Q4_0×f32 upstream perf | 5.580 | 425.7 | 0.396 |
| decode k/v | 1×512×2048 | GGML Q4_0×f32 upstream perf | 5.120 | 117.2 | 0.109 |
| decode gate/up | 1×8192×2048 | GGML Q4_0×f32 upstream perf | 8.020 | 1181.8 | 1.100 |
| decode down | 1×2048×8192 | GGML Q4_0×f32 upstream perf | 11.510 | 823.5 | 0.766 |

[inferred] Fractions above 1 in the hot batched regime show where the streaming
DRAM model ceases to be a ceiling (cache residency and the empirical compute
calibration). They are not evidence of exceeding a hardware bandwidth limit.
Single-graph latency and batched throughput must not be divided into one speedup.
These kernel bars do not establish model tokens/second or an end-to-end win.
