# Lane tc-pins report — TC0, unofficial Studio B measurements

## What was built

[observed] All changes are inside `bench/tile/`; no Rust, compiler design,
workspace dependency, or repository process was changed. No commit or push was made.
The work started at 2026-10-28 05:45:41 UTC. The report was completed at
06:24:40 UTC, before the 08:45:41 UTC deadline.

- [INVENTORY.md](INVENTORY.md): SDK header citations paired with executed
  SIMD-group, bf16, MPP/cooperative-tensor, memory-capacity and SIMD-width probes.
- [SHAPES.md](SHAPES.md): all four unique decode and prefill projections,
  invocation multiplicities, FLOPs, compulsory bytes, format differences,
  shader-request traffic, and an empirical roofline.
- [BAR.md](BAR.md): MPS, two hand-written SIMD-group schedules, MPP,
  MLX dense/quantized, and GGML decode bars with samples, spread and load.
- [COMMANDS.md](COMMANDS.md): pinned setup and build commands, reproducible
  harnesses, and links to per-invocation command/load/exit journals.

[observed] Pins are MLX/MLX-Metal 0.29.3 and llama.cpp b7999,
`0c1f39a9ae68d502bc73b2901e6985ae9f4557a1` (unmodified checkout).
The build uses system clang and runtime Metal compilation; CMake is absent.
The actual upstream `test-backend-ops` is built, with only its case list adapted
in a generated copy. A second harness adds CPU references and device timestamps.
The final dense inputs and Q4 scales use full fp16 significands.
Network access was limited to installing MLX and selecting/fetching the llama.cpp tag.

[inferred] The governing context is [LLP 0010 §5.7.6](../../llp/0010-faster-than-rust-cpu-and-gpu.rfc.md#576-build-plan),
with float-envelope limits from §5.3 and the source/schedule distinction from
§5.7.4. Foundation is empty; these are in-flight Draft documents. This lane
produces measurement evidence and does not ratify a design change. Hand-off: none.

## What was verified and how

[observed] The machine reports M5 Ultra, 80 GPU cores, 256 GB, macOS 27.0.1,
SDK 27.0, Metal 4.0 source, metalfe 32023.921.6. Kernels ran on the GPU:
all nine half/float/bfloat operand pairings passed for both 8×8 SIMD-group
fp32-accumulator products and 32×32×32 MPP cooperative products. The limits
probe used 32,768 threadgroup bytes with 1,024 threads; shader and pipeline both
reported SIMD width 32. MPP's 64×64 output tile with dynamic K ran at all
prefill shapes. Header hashes and the complete environment are retained.

[observed] Each bar case has three epochs of 25 device-timed runs, after at
least 250 ms and five warmup runs per case and epoch. The pooled median uses
all 75 samples. MPS/MSL timestamps come directly from command buffers; a
process-local hook gives MLX/GGML device spans and retains host latency separately.
Five copy launches matched direct and hook timestamps exactly. This lane's GPU
runs were serial. The main bar's one-minute load range was 9.26–12.40;
the starting load was 18.79/10.41/8.86. All timings are unofficial.

[observed] The streaming-copy roof is **1074.413 GB/s**, counting reads and
writes over two distinct 1 GiB buffers. A separate 4 GiB-per-buffer run measured
**1077.941 GB/s**, within 0.33%, at load 12.44/13.48/11.77. Complete copies were
byte-equal. Independent 4096³ MPP GEMM calibration measured **118.665 TFLOP/s**.
[inferred] The roof model uses the greater of compulsory-byte time and empirical
compute time; it is a diagnostic estimate, not a physical peak claim.

[observed] Selected pooled prefill medians (µs), with fp16 inputs/fp32 result:

| M×N×K | MPS | SG direct | SG staged | MPP |
|---|---:|---:|---:|---:|
| 512×2048×2048 | 105.083 | 470.542 | 756.375 | 116.125 |
| 512×512×2048 | 62.458 | 219.125 | 780.875 | 83.750 |
| 512×8192×2048 | 418.750 | 767.625 | 780.000 | 173.292 |
| 512×2048×8192 | 380.542 | 879.375 | 1305.917 | 170.750 |

[observed] All 48 dense prefill arm/shape/epoch cases passed full-output CPU
SGEMM comparisons and 1,024 ascending-K fp32-FMA samples per case, under the
predeclared envelope `0.002 + 0.0002*abs(reference)`. Maximum full-reference
error was 0.00017166. All four arms also returned 255.75 on a cancellation
corpus that distinguishes the tested result from sequential fp16 accumulation.
All 48 MLX arm/shape/epoch cases passed 64 full-K CPU-dot samples under their
fp16-output envelope. All 24 GGML decode cases passed every output against
ascending-K CPU fp32 FMA with exact q4b32 dequantization. The upstream f32
correctness run passed **4/4** shapes. See raw validation objects for exact errors.

[observed] MLX's requested bits=4/group_size=32 arm uses affine 20-byte blocks,
including scale and bias, rather than Q4_0's 18-byte blocks; BAR accounts for
that difference. Upstream GGML `perf` was also run 25 times: median batched
averages are 5.58, 5.12, 8.02 and 11.51 µs for q/o, k/v, gate/up and down.
They are reported separately from single-graph device latency.

[observed] `npm run check` passed after the vendored checkout was moved under
its existing raw-data exclusion; no root checker was changed. The first run
failed with 230 third-party Doxygen references, retained in
[npm-check-initial.log](results/npm-check-initial.log). The passing output is in
[npm-check.log](results/npm-check.log). Rust was untouched,
so `cargo test --workspace` was not required or run.

## What is open

[observed] Native Q4_0×f16 is unavailable at the pin: the backend advertises
support but fails to find `kernel_mul_mv_q4_0_f16` and exits with SIGSEGV.
The failure is retained with exit -11. The table's f16-input GGML arm includes
an explicit GPU cast to f32 and temporary traffic; it is not a native-f16 result.
This is the one native-arm capability gap in the delivered TC0 evidence.
The pin's own tensor-feature probe also fails, although our independent MPP
kernels compile and run here.

[inferred] The tested SG schedules being slower than MPS does not establish
§5.7.4's broad claim that no MSL route can reach MPS. MPP already beats the
pooled MPS median at the two larger shapes. Smaller shapes favor MPS, and some
cases show substantial epoch drift; quiet-machine reruns are needed for official
comparisons. No compiler decision was changed on these unofficial results.

[observed] Byte counts are layout-derived lower bounds or explicit shader
request counts, not hardware-counter traffic. MLX's affine check uses
MLX-dequantized fp16 weights and does not independently verify its unpacker.
MPP sizes/scopes outside the exercised cases and bf16 extreme-value behavior
remain untested. No end-to-end tokens/s or prompt-token agreement is claimed;
those belong to TC6.
