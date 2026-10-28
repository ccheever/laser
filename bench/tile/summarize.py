"""Generate SHAPES.md and BAR.md from retained samples; no benchmark runs here."""
import json
import math
from pathlib import Path
import statistics

TILE = Path(__file__).resolve().parent
ROLES = {(2048,2048): "q/o", (512,2048): "k/v", (8192,2048): "gate/up", (2048,8192): "down"}


def read(name):
    return [json.loads(s) for s in (TILE/"results"/name).read_text().splitlines() if s]


def pool(prefix, kind):
    groups = {}
    for epoch in range(3):
        for row in read(f"{prefix}-{epoch}.jsonl"):
            if row["kind"] != kind:
                continue
            key = (row.get("M"), row.get("N"), row.get("K"), row.get("arm", row.get("buffer_bytes")))
            groups.setdefault(key, []).append(row)
    result = []
    for key, rows in groups.items():
        assert len(rows) == 3
        device = kind == "mlx"
        samples = [t for row in rows for t in row["device_samples_us" if device else "samples_us"]]
        assert len(samples) == 75
        if kind != "copy":
            assert all(r["validation"]["failures"] == 0 for r in rows)
        else:
            assert all(r["correct"] for r in rows)
        ordered = sorted(samples)
        keep = ("kind", "arm", "M", "N", "K", "buffer_bytes", "bytes", "FLOPs", "dtype", "weight_bytes", "clock")
        row = {key: value for key, value in rows[0].items() if key in keep}
        row["raw_files"] = [f"{prefix}-{epoch}.jsonl" for epoch in range(3)]
        row["warmup_runs_by_epoch"] = [r["warmup"] for r in rows]
        row["warmup_min_seconds"] = 0.25
        if kind != "copy":
            row["validation_by_epoch"] = [r["validation"] for r in rows]
        row.update(median_us=statistics.median(samples), p10_us=ordered[7], p90_us=ordered[67],
                   samples_us=samples, epochs=3, samples=75,
                   epoch_medians_us=[r["device_median_us" if device else "median_us"] for r in rows],
                   load1_range=[min(r["load_before"][0] for r in rows), max(r["load_after"][0] for r in rows)])
        if device:
            row["host_median_us"] = statistics.median(t for r in rows for t in r["samples_us"])
            row["clock"] = rows[0]["device_clock"]
        if kind == "llama":
            row["host_median_us"] = statistics.median(t for r in rows for t in r["host_samples_us"])
        row.pop("TFLOP_s", None)
        row.pop("GB_s", None)
        result.append(row)
    return result


def shape_doc(bw, compute):
    text = f'''# TC0 shapes — unofficial Studio B estimates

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

[observed] The 1 GiB-per-buffer copy's pooled median gives **{bw:.3f} GB/s**
(read plus write, decimal GB). A separate 4096³ fp16→fp32 MPP GEMM gives
**{compute:.3f} TFLOP/s** as an empirical compute ceiling. [inferred] The estimate is
`t_roof = max(D/B, FLOPs/P)`. It is a diagnostic model for these hot, resident
benchmarks; cache reuse and a stronger kernel can exceed it. It is not a hardware specification.

| Kernel(s) | M | N | K | FLOPs | D16 bytes | D4 bytes | D16 roof µs | D4 roof µs |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
'''
    for m in (1,512):
        for (n,k), role in ROLES.items():
            flops=2*m*n*k
            dense=2*m*k+2*n*k+4*m*n
            quant=2*m*k+18*n*k//32+4*m*n
            roof=lambda d:max(d/(bw*1000),flops/(compute*1e6))
            text+=f"| {role} | {m} | {n} | {k} | {flops:,} | {dense:,} | {quant:,} | {roof(dense):.3f} | {roof(quant):.3f} |\n"
    text+='''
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
'''
    (TILE/"SHAPES.md").write_text(text)


def main():
    copies=pool("copy","copy")
    calibrations=pool("calibration","gemm_calibration")
    metal=pool("gemm","gemm")
    mlx=pool("mlx","mlx")
    llama=pool("llama-f32","llama")+pool("llama-f16-converted","llama")
    bw=next(r["bytes"]/r["median_us"]/1000 for r in copies if r["buffer_bytes"]==1<<30)
    compute=next(r["FLOPs"]/r["median_us"]/1e6 for r in calibrations if r["arm"]=="MPP")
    shape_doc(bw,compute)
    rows=copies+metal+mlx+llama
    all_load=[v for r in rows for v in r["load1_range"]]
    ggml_counts = [n for prefix in ("llama-f32", "llama-f16-converted") for epoch in range(3)
                   for r in read(f"{prefix}-{epoch}.jsonl") for n in r.get("command_buffer_counts", [])]
    text=f'''# TC0 bar — all timings unofficial

[observed] Studio B: Apple M5 Ultra, 80 GPU cores reported by system_profiler,
256 GiB unified memory, macOS 27.0.1 (26A434), macOS 27.0 SDK, Metal 4.0
source, metalfe 32023.921.6. This is a shared development machine running Lean jobs.
One-minute load readings across the 75-sample bar cases ranged **{min(all_load):.2f}–{max(all_load):.2f}**.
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
GGML samples had {min(ggml_counts)}–{max(ggml_counts)}. Counts are retained with every sample. This is command-buffer elapsed time, including
backend GPU work, not a shader-instruction-only timestamp.
Host synchronized latency is retained separately for MLX and GGML.
Metal GEMM B is prearranged K×N; MLX/GGML weights are N×K.
Layout preparation and quantization occur before timing.

[inferred] Empirical roof: **B={bw:.3f} GB/s** from the 1 GiB copy,
**P={compute:.3f} TFLOP/s** from a separate 4096³ fp16→fp32 MPP calibration.
`fraction = max(bytes/(B*1000), FLOPs/(P*1e6)) / median_us`.
Bytes and FLOPs follow [SHAPES.md](SHAPES.md). This model uses compulsory
traffic and an observed compute ceiling; it is not a claim about peak hardware
or actual DRAM transactions. Performance units below are decimal.

| Kernel | M×N×K / copy size | Arm | Median µs | P10–P90 µs | GB/s or TFLOP/s | Fraction of empirical roof | Load1 range |
|---|---|---|---:|---:|---:|---:|---:|
'''
    names={"MPS":"MPS fp16→fp32","simdgroup":"MSL SG direct 32×32","simdgroup-staged":"MSL SG staged 64×64","MPP":"MSL MPP cooperative 64×64","matmul":"MLX fp16","quantized_matmul":"MLX affine Q4 g32"}
    for r in rows:
        m,n,k=r.get("M"),r.get("N"),r.get("K")
        flop=r.get("FLOPs",0)
        if r["kind"]=="copy":
            kernel="stream_copy"
            shape=f"{r['buffer_bytes']//(1<<20)} MiB/buffer"
            arm="MSL uint4"
        else:
            kernel=("decode " if m==1 else "prefill ")+ROLES[n,k]
            shape=f"{m}×{n}×{k}"
            arm=names.get(r["arm"], "GGML "+r["arm"])
        roof=max(r["bytes"]/(bw*1000),flop/(compute*1e6))
        rate=f"{flop/r['median_us']/1e6:.3f} TFLOP/s" if m==512 else f"{r['bytes']/r['median_us']/1000:.1f} GB/s"
        lo,hi=r["load1_range"]
        text+=f"| {kernel} | {shape} | {arm} | {r['median_us']:.3f} | {r['p10_us']:.3f}–{r['p90_us']:.3f} | {rate} | {roof/r['median_us']:.3f} | {lo:.2f}–{hi:.2f} |\n"
        r["roof_us"]=roof
        r["fraction_of_empirical_roof"]=roof/r["median_us"]
    large=read("bandwidth-check.jsonl")[0]
    text+=f"\n[observed] Independent large-stream check: 4 GiB per buffer, 25 samples, " \
          f"median {large['median_us']:.3f} µs, **{large['GB_s']:.3f} GB/s**, " \
          f"load {large['load_before']}, byte-for-byte equality passed. " \
          f"This is {abs(large['GB_s']/bw-1)*100:.2f}% from the 1 GiB roof calibration. " \
          "[Raw check](results/bandwidth-check.jsonl).\n"
    text+='''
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
'''
    for r in calibrations+metal:
        if r["kind"]!="gemm_calibration" and r["arm"] not in ("MPS","MPP"):
            continue
        text+=f"| {r['M']}×{r['N']}×{r['K']} | {names[r['arm']]} | {r['median_us']:.3f} | {r['FLOPs']/r['median_us']/1e6:.3f} | "+", ".join(f"{t:.3f}"for t in r['epoch_medians_us'])+" |\n"
    text+='''
[observed] Upstream `test-backend-ops perf` throughput, kept separate from device latency:
25 independent invocations; each shape's upstream result averages at least one
second over thousands of repeated graph nodes. Median below is the median of
those 25 averages, read at upstream's printed 0.01 µs resolution. The upstream
warmup and perf loop are unchanged; only the requested shapes were added to the
case list. Commands and loads: [upstream-commands.jsonl](results/upstream-commands.jsonl).

| Kernel | M×N×K | Arm | Median of batched averages µs | Effective GB/s | Fraction of empirical roof |
|---|---|---|---:|---:|---:|
'''
    throughput=read("llama-throughput.jsonl")
    for r in throughput:
        n,k=r['N'],r['K']
        roof=max(r["bytes"]/(bw*1000),r['FLOPs']/(compute*1e6))
        text+=f"| decode {ROLES[n,k]} | 1×{n}×{k} | GGML Q4_0×f32 upstream perf | {r['median_us']:.3f} | {r['bytes']/r['median_us']/1000:.1f} | {roof/r['median_us']:.3f} |\n"
    text+='''
[inferred] Fractions above 1 in the hot batched regime show where the streaming
DRAM model ceases to be a ceiling (cache residency and the empirical compute
calibration). They are not evidence of exceeding a hardware bandwidth limit.
Single-graph latency and batched throughput must not be divided into one speedup.
These kernel bars do not establish model tokens/second or an end-to-end win.
'''
    (TILE/"BAR.md").write_text(text)
    (TILE/"results/summary.json").write_text(json.dumps(dict(bandwidth_GB_s=bw, compute_TFLOP_s=compute, rows=rows,
                                                             calibrations=calibrations, throughput=throughput),indent=2)+"\n")
    print(json.dumps(dict(bandwidth_GB_s=bw,compute_TFLOP_s=compute,rows=len(rows))))


if __name__ == "__main__":
    main()
