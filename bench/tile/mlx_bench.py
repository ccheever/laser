"""Pinned MLX arms. Run from repo root; JSONL retains all latency samples."""
import ctypes
from pathlib import Path
import datetime
import importlib.metadata
import json
import math
import os
import statistics
import time
import mlx.core as mx

SHAPES = ((2048, 2048), (512, 2048), (8192, 2048), (2048, 8192))


def check(x, w, output, m, n, k):
    # CPU double dot products of the actual fp16 values; no GPU reference matmul.
    coords = [((j * 113 + 7) % m, (j * 197 + 3) % n) for j in range(64)]
    xs = mx.stack([x[r] for r, _ in coords]).tolist()
    ws = mx.stack([w[c] for _, c in coords]).tolist()
    actual = mx.stack([output[r, c] for r, c in coords]).tolist()
    errors = []
    failures = 0
    for a, b, got in zip(xs, ws, actual):
        ref = math.fsum(float(u) * float(v) for u, v in zip(a, b))
        error = abs(got - ref)
        errors.append(error)
        failures += not math.isfinite(got) or error > 0.02 + 0.003 * abs(ref)
    return dict(reference="CPU math.fsum of fp16 operands (64 coordinates, full K)",
                max_abs_error=max(errors), failures=failures,
                envelope="abs(error) <= 0.02 + 0.003*abs(reference)")


def measure(fn, timer, context):
    warm_start = time.perf_counter()
    warm_runs = 0
    while warm_runs < 5 or time.perf_counter() - warm_start < 0.25:
        mx.eval(fn())
        warm_runs += 1
    before = os.getloadavg()
    ts = []
    gpu_ts = []
    gpu_sums = []
    counts = []
    for _ in range(25):
        timer.tc_begin(context)
        start = time.perf_counter_ns()
        y = fn()
        mx.eval(y)
        ts.append((time.perf_counter_ns() - start) / 1000)
        values = (ctypes.c_double * 2)()
        count = timer.tc_end(context, values)
        if count <= 0:
            raise RuntimeError(f"Metal timestamp hook saw {count} valid command buffers")
        gpu_ts.append(values[1]*1e6)
        gpu_sums.append(values[0]*1e6)
        counts.append(count)
    return y, dict(median_us=statistics.median(ts), min_us=min(ts), max_us=max(ts),
                   samples_us=ts, device_median_us=statistics.median(gpu_ts),
                   device_samples_us=gpu_ts, device_sum_samples_us=gpu_sums,
                   device_clock="MTLCommandBuffer GPUStartTime/GPUEndTime span; zero-duration fences excluded",
                   command_buffer_counts=counts, runs=25, warmup=warm_runs, warmup_min_seconds=0.25, load_before=before,
                   load_after=os.getloadavg(), unofficial=True,
                   clock="host perf_counter_ns, fresh graph + mx.eval, synchronized",
                   utc=datetime.datetime.now(datetime.timezone.utc).isoformat())


def main():
    print(json.dumps(dict(kind="mlx_environment", version=importlib.metadata.version("mlx"),
                          metal_version=importlib.metadata.version("mlx-metal"),
                          device=mx.metal.device_info(), load=os.getloadavg())), flush=True)
    timer = ctypes.CDLL(str(Path(__file__).resolve().parent / ".build/metal-timestamps.dylib"))
    timer.tc_install.restype = ctypes.c_void_p
    timer.tc_class.argtypes = [ctypes.c_void_p]
    timer.tc_class.restype = ctypes.c_char_p
    timer.tc_begin.argtypes = [ctypes.c_void_p]
    timer.tc_end.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_double)]
    timer.tc_uninstall.argtypes = [ctypes.c_void_p]
    context = timer.tc_install()
    print(json.dumps(dict(kind="timestamp_hook", metal_class=timer.tc_class(context).decode())), flush=True)
    mx.set_default_device(mx.gpu)
    mx.random.seed(20261028)
    for m in (1, 512):
        for n, k in SHAPES:
            x = mx.random.uniform(-0.5, 0.5, (m, k)).astype(mx.float16)
            w = mx.random.uniform(-0.5, 0.5, (n, k)).astype(mx.float16)
            mx.eval(x, w)
            quant = mx.quantize(w, group_size=32, bits=4)
            mx.eval(*quant)
            for arm in ("matmul", "quantized_matmul"):
                if arm == "matmul":
                    fn = lambda: mx.matmul(x, w.T)
                    weights = w
                    weight_bytes = 2 * n * k
                else:
                    fn = lambda: mx.quantized_matmul(x, *quant, transpose=True, group_size=32, bits=4)
                    weights = mx.dequantize(*quant, group_size=32, bits=4)
                    mx.eval(weights)
                    weight_bytes = sum(a.nbytes for a in quant)
                y, result = measure(fn, timer, context)
                validation = check(x, weights, y, m, n, k)
                result.update(kind="mlx", arm=arm, M=m, N=n, K=k, dtype=str(y.dtype),
                              FLOPs=2*m*n*k, bytes=2*m*k+weight_bytes+2*m*n,
                              weight_bytes=weight_bytes, validation=validation,
                              TFLOP_s=2*m*n*k/result["median_us"]/1e6,
                              GB_s=(2*m*k+weight_bytes+2*m*n)/result["median_us"]/1000)
                print(json.dumps(result), flush=True)
                if validation["failures"]:
                    raise RuntimeError("MLX CPU-reference mismatch")

    timer.tc_uninstall(context)


if __name__ == "__main__":
    main()
