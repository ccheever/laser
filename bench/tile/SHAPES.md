# TC0 shapes — unofficial Studio B estimates

[observed] Problem dimensions come from the lane brief and [LLP 0010 §5.7](../../llp/0010-faster-than-rust-cpu-and-gpu.rfc.md#57-matrix-work-and-the-tile-compiler).
The fixed model has hidden 2048, FFN 8192, 32 query heads, 8 KV heads,
head dimension 64, and 16 layers. Decode M=1; prefill M=512.
The multiplication is `C[M,N] = A[M,K] × W[N,K]^T`.
The Metal harness stores B as contiguous K×N; MLX and GGML store W as N×K.

[inferred] FLOPs below count one multiply and one add per MAC: `2*M*N*K`.
These mathematical GEMM counts exclude dequantization, unpacking and epilogue work.
Bytes are **compulsory traffic lower bounds**, with each input read once, beta=0,
and each output written once. They are calculated from the layouts, not DRAM counters.
For fp16/bf16 inputs and fp32 output, `D16 = 2*M*K + 2*N*K + 4*M*N`.
For q4b32 weights, `D4 = 2*M*K + 18*N*K/32 + 4*M*N`.
K is divisible by 32 at every shape; scale and packed nibbles are included.

[observed] The 1 GiB-per-buffer copy's pooled median gives **1074.413 GB/s**
(read plus write, decimal GB). A separate 4096³ fp16→fp32 MPP GEMM gives
**118.665 TFLOP/s** as an empirical compute ceiling. [inferred] The estimate is
`t_roof = max(D/B, FLOPs/P)`. It is a diagnostic model for these hot, resident
benchmarks; cache reuse and a stronger kernel can exceed it. It is not a hardware specification.

| Kernel(s) | M | N | K | FLOPs | D16 bytes | D4 bytes | D16 roof µs | D4 roof µs |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| q/o | 1 | 2048 | 2048 | 8,388,608 | 8,400,896 | 2,371,584 | 7.819 | 2.207 |
| k/v | 1 | 512 | 2048 | 2,097,152 | 2,103,296 | 595,968 | 1.958 | 0.555 |
| gate/up | 1 | 8192 | 2048 | 33,554,432 | 33,591,296 | 9,474,048 | 31.265 | 8.818 |
| down | 1 | 2048 | 8192 | 33,554,432 | 33,579,008 | 9,461,760 | 31.253 | 8.806 |
| q/o | 512 | 2048 | 2048 | 4,294,967,296 | 14,680,064 | 8,650,752 | 36.194 | 36.194 |
| k/v | 512 | 512 | 2048 | 1,073,741,824 | 5,242,880 | 3,735,552 | 9.049 | 9.049 |
| gate/up | 512 | 8192 | 2048 | 17,179,869,184 | 52,428,800 | 28,311,552 | 144.776 | 144.776 |
| down | 512 | 2048 | 8192 | 17,179,869,184 | 46,137,344 | 22,020,096 | 144.776 | 144.776 |

[inferred] q and o are two separate invocations of the first shape; k and v
are two of the second; gate and up are two of the third; down is one of the fourth.
The seven projection matrices contain 60,817,408 weights per layer,
973,078,528 over 16 layers. Their weight payload is 121,634,816 fp16 bytes or
34,209,792 q4b32 bytes per layer. These totals exclude embeddings, norms,
activations, attention and the KV cache. Context/cache length was not pinned,
so this lane does not invent attention or KV traffic numbers.

[observed] q4b32/Q4_0 is 18 bytes per 32 K-contiguous weights: little-endian
fp16 d, then 16 qs bytes. The low nibble of qs[j] is weight j; its high nibble
is weight j+16. The reference computes `float(d) * (q-8)` before fp32 FMA.
The executable GGML harness populates this exact layout and checks all outputs.

[observed] Arm-specific byte accounting used in BAR:

- MPS and both hand-written GEMMs and MPP: D16, fp32 output.
- MLX dense: `2*M*K + 2*N*K + 2*M*N`, fp16 output.
- MLX affine bits=4/group=32: `2*M*K + 20*N*K/32 + 2*M*N`.
  MLX stores packed uint32 nibbles plus one fp16 scale and one fp16 bias per
  block. It is **20 bytes/block**, and is not the q4b32/Q4_0 layout.
  `weight_bytes` in the raw results is the sum of actual MLX array `nbytes`.
- GGML native Q4_0×f32: `18*N*K/32 + 4*K + 4*N`, fp32 output.
- GGML Q4_0×f16 through an explicit GPU cast: `18*N*K/32 + 10*K + 4*N`.
  That includes reading fp16 input, writing fp32 temporary, and reading that
  temporary. The native quantized/f16 kernel is unavailable at the pin.

[inferred] The dense compulsory count assumes perfect reuse. From the actual
MSL indices, the 32×32 direct-load SIMD-group kernel requests `M*N*K/4` input
bytes plus `4*M*N` output bytes before caching. The 64×64 staged kernel
requests `M*N*K/16 + 4*M*N` device bytes before caching, plus `M*N*K/8`
bytes of SIMD-matrix reads from threadgroup memory, plus `M*N*K/16` bytes
of threadgroup staging writes.
These are shader-request counts, not measured memory-controller traffic.
MPP, MPS, MLX and GGML's internal traffic is not inferred from their API shapes.

[observed] The streaming kernel copies uint4 elements. Buffers are 64, 256,
and 1024 MiB each, with an independent 4 GiB-per-buffer cross-check; source and destination are distinct, shared, fully initialized,
and compared byte-for-byte after timing. No host allocation, initialization,
reference calculation, library compilation, or data upload is timed.
All source dimensions divide the tile sizes; edge tiles are outside this lane's bar.
