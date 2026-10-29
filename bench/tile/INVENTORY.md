# TC0 Metal inventory — executed on Studio B

[observed] Environment pins and SHA-256 hashes of every cited header are in
[environment.json](results/environment.json). Source is compiled at runtime by
`newLibraryWithSource` with `MTLLanguageVersion4_0` and `MTLMathModeSafe`.
The offline system compiler is metalfe 32023.921.6; the runtime compiler's
reported include path is under GPUCompiler.framework/Versions/32023.
The hardware reports Apple M5 Ultra (80 GPU cores), Metal 4, 256 GB,
macOS 27.0.1 build 26A434. Hardware identity comes from system_profiler;
capability acceptance below comes from kernels that completed and checked results.

[observed] Header path abbreviations in this document:

- `SDK = /Applications/Xcode.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX27.0.sdk`
- `MSL = /private/var/run/com.apple.security.cryptexd/mnt/com.apple.MobileAsset.MetalToolchain-v27.1.266.1.ez3qQp/Metal.xctoolchain/usr/metal/32023/lib/clang/32023/include/metal`
- Runtime diagnostics resolve `metal_simdgroup_matrix` to
  `/System/Library/PrivateFrameworks/GPUCompiler.framework/Versions/32023/Libraries/lib/clang/32023/include/metal/metal_simdgroup_matrix`.

[observed] Runtime results, not just declarations:

| Facility | Header citation | Kernel that ran | Checked result |
|---|---|---|---|
| SIMD-group 8×8×8 multiply-accumulate | `MSL/metal_simdgroup_matrix:50`, aliases at 77–80, multiply-accumulate at 185 | `metal-bench inventory`: all nine A/B pairings of half, float and bfloat, fp32 C | 9/9 compiled and ran; all 64 output elements per case exactly matched the CPU dot products |
| bf16 matrix operands | same aliases and `MSL/metal_tensor:148` | bfloat×bfloat, bfloat×half/float, half/float×bfloat in both SG and MPP probes | All checked outputs exact on the small binary-exact corpus |
| MPP `matmul2d` | `SDK/System/Library/Frameworks/MetalPerformancePrimitives.framework/Headers/MPPTensorOpsMatMul2d.h:371` (descriptor), 413 (op) | `metal-bench mpp-inventory`: nine half/float/bfloat pairings, 32×32×32, four SIMD groups, fp32 result | 9/9 compiled and ran; all 1024 outputs per case exactly matched CPU |
| Cooperative result tensor | same MPP header:549; `MSL/metal_cooperative_tensor` | MPP probe and full GEMM use `get_destination_cooperative_tensor<...,float>()`, `run`, then `store` | Small probes and all prefill shapes pass CPU comparisons |
| Shader-allocated tensor wrappers | `MSL/metal_tensor:5431` (pointer/extents/strides), 5455 (packed layout) | Probe wraps threadgroup arrays; full GEMM wraps device buffers with `tensor_inline` | Both execute; no host MTLTensor descriptor is needed by this tested path |
| MPP larger/dynamic-K tiles | MPP descriptor header above; template defaults dynamic K | 64×64 output tiles, four SIMD groups, dynamic K=2048/4096/8192; full fixed-shape GEMMs plus 4096³ calibration | All output elements pass the declared CPU envelope; fp32-accumulation cancellation case also passes |
| SIMD width | `SDK/System/Library/Frameworks/Metal.framework/Headers/MTLComputePipeline.h:230` | SG probe reads `[[threads_per_simdgroup]]` and compares pipeline `threadExecutionWidth` | Both are 32 in every SG probe |
| Threadgroup memory | `SDK/System/Library/Frameworks/Metal.framework/Headers/MTLDevice.h:939` | One kernel allocates all reported dynamic capacity, writes all words, barriers, reads in reverse, returns to CPU | Reported 32768 bytes; all 8192 uint words checked correctly |
| Thread count | `MTLDevice.h:487`, `MTLComputePipeline.h:224` at the framework path above | Same capacity probe dispatches 1024 threads in one dimension, reports `[[threads_per_threadgroup]]` | 1024 threads and SIMD width 32 returned; correct full-memory result |
| fp16 GEMM to fp32 result via MPS | `SDK/System/Library/Frameworks/MetalPerformanceShaders.framework/Frameworks/MPSMatrix.framework/Headers/MPSMatrixMultiplication.h` | Four prefill shapes plus cancellation and 4096³ cases | Full CPU reference and serial-FMA samples pass |
| Shared memory buffers | device/shared-buffer API, exercised rather than extrapolated | Every harness consumes CPU-written shared buffers and CPU reads results; streaming kernel copies up to 4 GiB per buffer | Complete copy is byte-equal; all GEMMs validate |
| Device timestamps | `SDK/System/Library/Frameworks/Metal.framework/Headers/MTLCommandBuffer.h:289,294` | Direct command-buffer timing and a separately loaded capture hook observe the same five copy launches | The duration and span match exactly in all five cases |

[observed] Raw evidence: [SG and limits](results/inventory.jsonl),
[MPP types](results/mpp-inventory.jsonl), [accumulation](results/accuracy.jsonl),
[timer check](results/hook-check.jsonl), [large stream](results/bandwidth-check.jsonl), and the three `gemm-*.jsonl` epochs.
Every successful capability in the table was checked by a kernel that actually ran.

[observed] Negative compile probes: 4×4 and 16×16 SIMD-group matrices are rejected.
The header's static assertion at line 50 restricts rows and columns to 8.
These negative cases did **not** run; their compiler diagnostics are retained in
`inventory.jsonl`. The functioning 8×8 matrix is the composable primitive;
32×32 and 64×64 are output tiles assembled around that primitive, not additional
SG matrix types. No claim is made about other accumulator types or arbitrary MPP
sizes/scopes. The exercised MPP scope is exactly four SIMD groups (128 threads).

[observed] The SG direct kernel uses no explicit threadgroup memory. Its four
SIMD groups each own a 16×16 output tile inside a 32×32 threadgroup tile.
The staged SG variant has a 64×64 output tile, K-stage 32, four 32×32 SIMD-group
output tiles, and 8192 static threadgroup bytes, confirmed by pipeline metadata
and full-kernel execution. All barriers in that kernel are uniform and outside
per-thread conditionals. MPP's 64×64 full GEMM pipeline reports zero static
threadgroup bytes; the 32×32 threadgroup-input probes report 4096–8192 bytes.
This is pipeline metadata and execution evidence, not an inference about hidden
register allocation or the physical neural-accelerator instruction path.

[observed] The numerical cancellation corpus is A=1 and B's ascending-K values
`[2048, 0.125 repeated 2046 times, -2048]`. All four dense arms return 255.75,
matching CPU fp32, for all 64×64 outputs. A sequential fp16 accumulator loses
those small increments. This guards against that specific precision failure;
it does not prove every vendor rounding behavior. The main envelope is
`abs(error) <= 0.002 + 0.0002*abs(reference)`. Neither `mathMode=Safe` nor a
float accumulator is claimed to make arbitrary GPU sums bit-identical to CPU.

[observed] Two pinned-library limitations matter to the other lanes:

- llama.cpp b7999's own tensor feature probe fails and prints `has tensor=false`.
  Our MSL 4 `tensor_inline`/MPP kernels compile and run. Do not treat that
  library's feature probe as this machine's capability inventory.
- The same tag advertises Q4_0×f16 but cannot find `kernel_mul_mv_q4_0_f16`
  when run and exits with SIGSEGV. Q4_0×f32 and an explicit GPU f16→f32
  conversion followed by that native f32 operation both run and validate.

[inferred] For TC2/TC4 the measured mapping is: 32-lane SIMD groups; assemble
8×8 SG operations or use an MPP cooperative operation; budget at most the
reported 32 KiB of threadgroup memory; keep the dispatched group count equal
to the MPP execution scope. Using tensor_inline on ordinary buffers is a proven
host-driver route on this machine. This is a measured candidate path, not a new
compiler design decision or an end-to-end inference result.
