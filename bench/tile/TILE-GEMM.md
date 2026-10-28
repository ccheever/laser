# TC4 GEMM — unofficial, Studio B shared

[observed] The historical search below is superseded by the checked shared
`tune` tool. [TILE-TUNE.md](TILE-TUNE.md) records its fresh locked searches,
instability exclusions and exact replay; the historical measurements remain
unchanged here. TC3 now runs on emission (see the tc-mpp integration report).

[observed] MPP lowering, fp16/bf16 device differential, and an explicit device
schedule search are implemented. The generated 64×64 kernel reaches **95.8
TFLOP/s on gate/up and 101.8 TFLOP/s on down after staged-SIMD conditioning**,
close to the hand MPP kernel under the same protocol. Isolated runs are about
40 TFLOP/s. The warmup protocol materially changes this comparison; the faster
numbers are not unconditional kernel-throughput or end-to-end inference claims.

[observed] Timing session: 2026-10-28 07:52–08:02 UTC. Apple M5 Ultra,
macOS 27.0.1 / 26A434, macOS 27 SDK, Metal 4.0, metalfe 32023.921.6,
Rust 1.99.1. One-minute load across retained timing observations ranged
**2.44–18.67**. These are shared-machine results, not official timings.
The [epoch monitor](results/tc-mpp/epoch-monitor.py) waited for known competing
GPU benchmark processes before each invocation and sampled their presence
throughout it. No such overlap was observed in the retained invocations.
This is process observation, not a global GPU lock or utilization measurement.
Every command has a neighboring `.command.json` recording argv, UTC, load,
PID, exit status and observed competitors.

## Search and isolated comparison

[observed] The search enumerated `BM,BN ∈ {16,32,64}` and
`MATMUL ∈ {mpp,simdgroup,scalar}`, with `BK=32` and 128 threads. For each of
the four [prefill shapes](SHAPES.md), 21 schedules ran and six exceeded the
32 KiB staging limit (`E_RESOURCE`). Every accepted schedule checked every
output against ascending-K fp32 CPU products under
`abs(error) <= 0.002 + 0.0002*abs(reference)`.

[observed] The example defaults to three independent epochs, each with at
least five dispatches and 250 ms warmup, followed by 25 single-dispatch
samples. It ranks the pooled median of 75 device timestamp intervals. All
6,300 retained search samples and per-epoch loads are in
[search-q-o](results/tc-mpp/search-q-o.jsonl),
[search-k-v](results/tc-mpp/search-k-v.jsonl),
[search-gate-up](results/tc-mpp/search-gate-up.jsonl), and
[search-down](results/tc-mpp/search-down.jsonl).
BK does not change the recognized full-K MPP contraction; this search varies
output tile size and lowering, without pretending BK produces distinct MPP
pipelines. The 8×8 SIMD and ordered scalar alternatives remain available.

[observed] An initial single-epoch search selected gate/up 16×16 at 389.5 µs;
its independent isolated repeats were 942.4 µs. Those observations remain in
`search-initial-*.jsonl` and the gate/up `generated` comparison files. The
three-epoch search selects 64×64 instead. [inferred] One warmed observation
is insufficient for schedule selection on this machine. Repetition mitigates
this failure but does not make the shared device state stable.

[observed] Independent comparison below uses the same resident buffers,
inputs, timestamp clock and validation for each arm, each in its own process
without an SG conditioning pass. Values pool three epochs of 25 samples;
P10/P90 are sorted observations 8 and 68. Hand MPP uses 64×64/four groups.
The selected gate/up measurements are the `control64` files, since the
single-epoch 16×16 candidate was rejected on repetition.

| Projection, M×N×K | Selected tile | Search median µs | Repeat median µs (P10–P90) | TFLOP/s | Hand MPP µs | MPS µs |
|---|---|---:|---:|---:|---:|---:|
| q/o, 512×2048×2048 | 64×32 | 108.833 | 108.917 (108.375–109.500) | 39.43 | 116.042 | 104.875 |
| k/v, 512×512×2048 | 16×64 | 58.042 | 58.125 (57.875–58.375) | 18.47 | 83.667 | 62.375 |
| gate/up, 512×8192×2048 | 64×64 | 430.125 | 433.083 (416.208–452.583) | 39.67 | 411.625 | 418.250 |
| down, 512×2048×8192 | 64×64 | 425.625 | 425.375 (425.125–425.625) | 40.39 | 430.125 | 379.875 |

## BAR and matched conditioning

[observed] Rebuilding and rerunning the unchanged BAR harness in this session
produced these pooled medians (75 samples each). Its arm order is MPS,
SIMD direct, SIMD staged, MPP, with validation between arms. The two preceding
SIMD arms change the state seen by MPP. Raw runs:
[epoch 0](results/tc-mpp/bar-0.jsonl), [epoch 1](results/tc-mpp/bar-1.jsonl),
[epoch 2](results/tc-mpp/bar-2.jsonl).

| Projection | BAR.md MPS / MPP µs | Same-session BAR MPS / MPP µs |
|---|---:|---:|
| q/o | 105.083 / 116.125 | 104.875 / 116.083 |
| k/v | 62.458 / 83.750 | 62.375 / 83.583 |
| gate/up | 418.750 / 173.292 | 418.708 / 178.083 |
| down | 380.542 / 170.750 | 379.542 / 174.750 |

[observed] To compare under matched conditions,
[`tile_gemm_compare.mm`](tile_gemm_compare.mm) runs BAR's 64×64 staged-SIMD
kernel for its normal warmup and 25 samples, then the chosen arm's own
five/250 ms warmup and 25 timed samples. Conditioning is outside the measured
interval and is retained in the raw row. This is done for **each arm**,
including MPS, rather than granting a preceding workload only to MPP.
All results below pool three independently conditioned epochs.

| Projection | Selected tile µs (P10–P90) | TFLOP/s | Hand MPP µs | MPS µs | Selected / empirical roof |
|---|---:|---:|---:|---:|---:|
| q/o | 109.125 (108.375–109.750) | 39.36 | 116.000 | 104.500 | 0.332 |
| k/v | 58.125 (57.917–58.500) | 18.47 | 83.667 | 62.500 | 0.156 |
| gate/up | 179.250 (173.250–188.250) | 95.84 | 191.375 | 169.708 | 0.808 |
| down | 168.708 (168.500–169.000) | 101.83 | 170.792 | 151.000 | 0.858 |

[inferred] The roof column uses BAR's historical 118.665 TFLOP/s calibration
and compulsory-byte model; it is not a fresh hardware peak measurement.
Generated MPP reaches the hand-written primitive's throughput here. A claim
of an unconditional 2.4× win over MPS would be misleading: MPS also speeds up
under the same conditioning and is faster on three shapes; the selected k/v
tile is about 1.075× faster than MPS. The exact driver/hardware cause of the
state dependence remains open. Two seconds of MPP-only warmup did not remove
it in an exploratory probe. Some epochs switch modes even without explicit
conditioning; pooled medians must be read with their retained samples.

## Correctness and reproduction

[observed] `LASER_TILE_DEVICE=1 cargo test -p laser-tile device_ -- --nocapture
--test-threads=1` passed all 11 device test functions. The MPP tests compare
13,635,590 prefill/large-ragged output elements against full ascending-K fp32
products: all four prefill shapes plus 513×515×2053, for both fp16 and bf16.
Maximum absolute errors were 0.000663758 and 0.000442505 respectively, within
the fixed 0.002 + 0.0002·|reference| envelope. Small ragged and 1×1×1 cases,
nonzero initial accumulators, and mixed fp16/bf16 pairings match the tile
interpreter's envelope. A cancellation fixture returns exactly 255.75 for
both types, distinguishing fp32 accumulation from sequential fp16.
[Device output](results/tc-mpp/device-tests.log) and
[numerical details](results/tc-mpp/device-tests.log.stderr) retain the results.
The CPU oracle separately matches the interpreter bitwise, including
summation-order and separate-multiply/add counterexamples.

[observed] The comparison harness reuses BAR's full Accelerate SGEMM oracle
and 1,024 ascending-K fp32 samples; search and device tests use the full
ordered Rust oracle. Inputs are synthetic and resident. Search/test inputs
span [-1,1]; BAR/comparison inputs use BAR's [-0.5,0.5] generator. Compilation,
allocation, input generation, reference computation, file I/O and validation
are outside `GPUStartTime`/`GPUEndTime`. Nothing measures a whole model or
establishes token agreement. Structural TC3 integration is pending; vendor
matrix numerics and functional lowering remain trusted.

[observed] From the repository root, without network:

```sh
cargo build --workspace --offline
cargo build -p laser-cli --release --offline
target/release/laser tile tune \
  crates/laser-tile/examples/gemm.tile \
  --param M=512 --param N=2048 --param K=2048 --param BK=32 \
  --param THREADS=128 --search MATMUL=mpp,simdgroup,scalar \
  --search BM=16,32,64 --search BN=16,32,64 --runs 25 --epochs 3 \
  --out target/tuned-gemm.json
# Use examples/gemm_bf16.tile for the bf16 variant.
xcrun clang++ -std=c++17 -O3 -ffp-contract=off \
  -DACCELERATE_NEW_LAPACK -fobjc-arc bench/tile/tile_gemm_compare.mm \
  -framework Foundation -framework Metal -framework MetalPerformanceShaders \
  -framework Accelerate -o target/laser-tile/tile-gemm-compare
python3 bench/tile/results/tc-mpp/epoch-monitor.py target/comparison.jsonl \
  target/laser-tile/tile-gemm-compare 512 2048 8192 64 64 \
  bench/tile/results/tc-mpp/down-64.metal generated after-SG
```

[observed] Change `after-SG` to `isolated`, and `generated` to `MPP` or `MPS`
for the corresponding controls. Repeat three times; exact executed commands
for every case are beside their results. Emit a new schedule with `laser tile
emit ... --threads 128 --matmul mpp`. The machine-readable
[summary](results/tc-mpp/summary.json),
[source hashes](results/tc-mpp/source-sha256.json), emitted MSL, complete
samples, load records and validation records are retained under
[`results/tc-mpp/`](results/tc-mpp/). These measurements authorize no new
blocking check and do not change the end-to-end bar in LLP 0010 §5.7.5.
