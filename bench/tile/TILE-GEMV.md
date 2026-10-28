# q4b32 GEMV through the tile compiler

[observed] `gemv_sweep` has been replaced by `laser tile tune` and the shared
search API. [TILE-TUNE.md](TILE-TUNE.md) records the new multi-epoch searches
and explains each selection change. The native/MLX comparisons below remain
historical evidence; `gemv_run.py` can still inspect its retained candidate
manifests, but is no longer the compiler schedule selector.

All timings are **unofficial (Studio B, shared)**, measured 2026-10-28.
Scope: [LLP 0010 §5.7.6, TC4 item 1](../../llp/0010-faster-than-rust-cpu-and-gpu.rfc.md#576-build-plan).

## Result

[observed] All four compiler schedules meet the requested native +10% bar.
The compiler is 7.2–16.3% faster than the contemporaneous hand-written native
median. MLX remains faster on gate/up. These are standalone, warm resident
GEMV results, not layer or token-throughput measurements.

[observed] Device µs, median (sorted-sample p10–p90), **unofficial (Studio B,
shared)**. Each cell pools 100 samples from confirmation epochs 5–8; all
three arms were remeasured in those epochs under the shared timing lock.

| Projection K→M | Tile compiler | Native q4b32 | MLX Q4 | Compiler vs native |
|---|---:|---:|---:|---:|
| q/o, 2048→2048 | 12.875 (12.625–17.125) | 13.875 (13.625–14.208) | 14.625 (9.958–14.958) | −7.2% |
| k/v, 2048→512 | 11.458 (11.250–11.750) | 13.042 (12.875–13.250) | 13.833 (13.625–17.125) | −12.1% |
| gate/up, 2048→8192 | 23.417 (23.167–23.750) | 25.958 (25.708–26.208) | 20.479 (20.250–20.792) | −9.8% |
| down, 8192→2048 | 27.229 (26.625–27.750) | 32.542 (32.250–32.875) | 29.125 (28.750–29.375) | −16.3% |

[observed] Selected compiler parameters:

| Shape | Threads/threadgroup | Rows/SIMD group | Unroll | BM | BB |
|---|---:|---:|---:|---:|---:|
| q/o | 128 | 1 | 2 | 4 | 8 |
| k/v | 64 | 1 | 2 | 2 | 8 |
| gate/up | 64 | 2 | 2 | 4 | 8 |
| down | 64 | 1 | 2 | 2 | 8 |

[observed] The final sweep covered 108 candidates: all four shapes ×
threads 64/128/256 × rows 1/2/4 × unroll 1/2/4. Every candidate passed TC3
before printing and checked every output before and after timing. Selection
used the smallest candidate median; confirmation samples are separate from
selection. The API additionally accepts three rows/group and unroll eight.

## What the compiler emits

[observed] [`gemv.rs`](../../crates/laser-tile/src/gemv.rs) recognizes the
load/dequant/matmul carry graph in `q4_matvec.tile`, checking def-use, shapes,
zero padding and affine origins. It keeps the original output grid/ownership.
Lane l processes blocks `l/4 + 8*i`, with four packed bytes at `4*(l%4)`.
An aligned fp16 scale load, byte-aligned `packed_uchar4`, aligned `float4`
activation loads, and two explicit FMAs per block feed each row's vector
accumulator. A horizontal vector sum and `simd_sum` finish the dot product;
lane zero alone stores. Threadgroup scratch usage is zero.

[observed] The only new instruction is `SimdSum`, with explicit complete-SIMD
participants and no memory effects. Fixed numeric expressions expose every
vector/half load to TC3. Alignment and checked 32-bit pointer offsets have
independent checker obligations; the printer receives no source-text escape.
Bounds checks are omitted only where the instantiated extents make them
redundant, and TC3 independently verifies the resulting accesses. The shared
files contain hooks; lowering, numeric operations, new checking rules,
envelope analysis and tests live in new modules.

[observed] The first implementation missed native parity. Aligned loads and
removing redundant masks narrowed the gap. Explicit checked 32-bit offsets
closed it in the subsequent sweep. [inferred] Native-width address arithmetic
was a material missing lowering feature; these runs are not an ISA or
hardware-counter proof of the cost. There is no known missing lowering
feature preventing the requested native bar on these four shapes.

## Numerical checks

[observed] The primary reference remains the tile interpreter's separate
fp32 multiply/add operations in ascending padded K order. A second CPU oracle
models the schedule: per-lane low/high vector FMAs, `(x+y)+(z+w)`, then five
simultaneous XOR butterfly rounds with partners 16, 8, 4, 2, 1. Device
`simd_sum` is not asserted to use that exact tree; small differences from the
schedule oracle were observed and are covered by the declared envelope.

[inferred] The automatic absolute budget is
`(gamma(2*Kp) + gamma(2*ceil(Q/8)+2+31))*S + flush`, with
`gamma(n)=n*2^-24/(1-n*2^-24)`, Kp the source's padded K and S the largest
row's sum of absolute products. The 31 permits any binary SIMD summation
tree. The analysis includes conservative fp32 flushing and fp64 bound-sum
roundoff allowances, and rejects nonfinite inputs or potential fp32 overflow.
The same `gemv::plan` predicate selects the lowering and envelope. Other
ordered paths and integer outputs acquire no new tolerance.

[observed] `LASER_TILE_DEVICE=1 cargo test -p laser-tile` checks all four
selected schedules plus M=19/K=105 and M=7/K=33 against both CPU references.
The largest difference against the ordered reference was `1.3733e-4`.
Every output is checked, with NaN-poisoned device outputs before dispatch.
Each case also corrupts one returned device value and verifies rejection.
An additional device probe checks 2,097,152 dequantized values bit-for-bit:
all 63,488 finite fp16 scale encodings, every nibble, signed zero and
subnormal scales. Nonfinite scale slots in that probe are replaced with zero.
Divergent participation, partial SIMD groups, duplicate writers, misalignment,
and overflowing narrowed offsets are negative checker regressions.

[observed] Timing fixtures reuse `decode_reference.h`: deterministic q4b32
weights and fp16-representable activations stored in fp32. Native and compiler
arms check all outputs against ascending fp32 `std::fma`, with the existing
`0.002 + 0.0002*abs(reference)` benchmark envelope. This is independent of the
automatic tile envelope tested above. MLX uses the unchanged `mlx_bench.py`,
including its affine Q4 representation, fp16 activations/output, and original
64-coordinate CPU check. MLX is a performance baseline with different
quantization/numerical semantics, not a bit-identical q4b32 implementation.

## Timing method and retained evidence

[observed] Each case warms for at least 250 ms and five dispatches, then takes
25 single-dispatch command-buffer samples. Native and compiler use the same
host harness and `GPUStartTime`/`GPUEndTime` clock. MLX uses the existing
Metal timestamp hook, reporting command-buffer span. Compilation, allocations,
fixture generation, and CPU validation are outside timing. Host samples are
retained separately. Epochs alternate native/compiler order and MLX position.
The native shader and its selected schedules are unchanged from `DECODE.md`.

[observed] Every timing epoch acquired
`~/projects/laser-lanes/.gpu-timing.lock` with atomic `mkdir`, retrying every
15 seconds if occupied, then removed it in `finally`. The longest hold was
under 35 seconds, well below ten minutes. The command journal records argv,
exit status, load and possible GPU processes before and after, and source
hashes. Final epochs' one-minute load ranged **6.207–29.030**. Other lanes
may run correctness jobs while the timing lock is held; snapshots cannot
certify an idle GPU. The q/o and MLX distributions retain visible outliers.

[observed] Confirmation epochs 3–4 showed a different down timing regime:
compiler medians 11.708/11.667 µs and native 14.708/32.500 µs, all **unofficial
(Studio B, shared)**. The journal captured a tc-attn correctness-test process
at those boundaries. No causal attribution is established. Those epochs are
retained but excluded from the headline pool. Epochs 5–8 consistently give
down compiler medians 27.083/27.292/27.333/27.250 µs and native
32.500/32.500/32.667/32.583 µs, all **unofficial (Studio B, shared)**. The bar
also holds in each of epochs 3–4. Earlier sweeps and epochs 0–2 describe
superseded lowerings and are exploratory; epoch 0 overlapped this lane's
correctness pass and is not headline evidence.

[observed] Machine: Apple M5 Ultra, macOS 27.0.1 (26A434), Xcode 27.1
(27A9275), Apple Metal compiler 32023.921, Rust 1.99.1, MLX/MLX Metal 0.29.3.
Compiler shaders use the existing runtime driver's MSL 3.1 safe/precise
settings and explicit no-contraction/no-reassociation pragmas; native shaders
use their unchanged MSL 4.0 safe settings on the same Metal 4 machine.

- [Summary and epoch medians](results/tile-gemv/summary.json)
- [Final sweep, all candidates](results/tile-gemv/sweep-final.jsonl)
- [Command/load/process/source-hash journal](results/tile-gemv/commands.jsonl)
- [Environment pins](results/tile-gemv/environment.json)
- [Exact selected emitted shaders and manifest](results/tile-gemv/selected/)
- [Final device suite](results/tile-gemv/device-tests-final.log)

## Reproduce offline

```sh
cargo build -p laser-cli --release --offline
python3 bench/tile/tune_shapes.py --family gemv --output bench/tile/results/tc-tune/reproduction
LASER_TILE_DEVICE=1 cargo test -p laser-tile -- --nocapture --test-threads=1
```

[observed] The historical native/MLX timing scripts use the already-installed
`bench/tile/.venv` MLX arm and timestamp dylib. The shared tuner needs only
the Rust workspace and system Metal toolchain; it performs no downloads. Use fresh labels and
epoch numbers to preserve recorded evidence. This lane adds no blocking gate
and makes no end-to-end inference or token-agreement claim.
