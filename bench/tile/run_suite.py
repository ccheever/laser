"""Run the TC0 benchmark serially; retain command, load, exit status and samples."""
import argparse
import datetime
import json
import os
from pathlib import Path
import resource
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[2]
TILE = ROOT / "bench/tile"
FILTER = r"type_a=q4_0,type_b=f32,m=(2048|512|8192),n=1,k=(2048|8192),bs=\[1,1\],nr=\[1,1\],per=\[0,1,2,3\],k_v=0,o=1"


def run(args, name, expected=0):
    args = [str(a) for a in args]
    before = dict(argv=args, cwd=str(ROOT), utc_start=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                  load_before=os.getloadavg(), stdout="results/"+name, stderr="results/"+name+".stderr")
    start = time.monotonic()
    with (TILE/"results"/name).open("w") as out, (TILE/"results"/(name+".stderr")).open("w") as err:
        result = subprocess.run(args, cwd=ROOT, stdout=out, stderr=err)
    before.update(exit_code=result.returncode, elapsed_s=time.monotonic()-start, load_after=os.getloadavg(),
                  utc_end=datetime.datetime.now(datetime.timezone.utc).isoformat())
    with (TILE/"results/run-commands.jsonl").open("a") as log:
        log.write(json.dumps(before)+"\n")
    print(name, "exit", result.returncode, "elapsed", round(before["elapsed_s"], 2), flush=True)
    if result.returncode != expected:
        raise RuntimeError("Unexpected exit status for "+name)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--build", action="store_true")
    parser.add_argument("--measure", action="store_true")
    args = parser.parse_args()
    os.chdir(ROOT)
    (TILE/"results").mkdir(exist_ok=True)
    (TILE/".build").mkdir(exist_ok=True)
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
    (TILE/"results/run-commands.jsonl").write_text("")
    if args.build:
        run(["xcrun", "clang++", "-std=c++17", "-O2", "-fobjc-arc", "-dynamiclib", "bench/tile/metal_timestamps.mm",
             "-framework", "Foundation", "-framework", "Metal", "-o", "bench/tile/.build/metal-timestamps.dylib"], "build-timestamps.log")
        run(["xcrun", "clang++", "-std=c++17", "-O3", "-ffp-contract=off", "-DACCELERATE_NEW_LAPACK", "-fobjc-arc",
             "bench/tile/metal_bench.mm", "-framework", "Foundation", "-framework", "Metal", "-framework", "MetalPerformanceShaders",
             "-framework", "Accelerate", "-o", "bench/tile/.build/metal-bench"], "build-metal.log")
        run([sys.executable, "bench/tile/build_llama.py"], "build-llama.log")
    if args.measure:
        exe = "bench/tile/.build/metal-bench"
        for mode in ("inventory", "mpp-inventory", "accuracy", "hook-check", "bandwidth-check"):
            run([exe, mode], mode+".jsonl")
        for epoch in range(3):
            # Shared-machine drift is visible in three independent 25-run epochs.
            run([exe, "copy"], f"copy-{epoch}.jsonl")
            run([exe, "calibration"], f"calibration-{epoch}.jsonl")
            run([exe, "gemm"], f"gemm-{epoch}.jsonl")
            run([TILE/".venv/bin/python", "bench/tile/mlx_bench.py"], f"mlx-{epoch}.jsonl")
            for kind in ("f32", "f16-converted"):
                run(["bench/tile/.build/llama/llama-bench", kind], f"llama-{kind}-{epoch}.jsonl")
        backend = "bench/tile/.build/llama/test-backend-ops"
        run([backend, "test", "-o", "MUL_MAT", "-b", "MTL0", "-p", FILTER], "llama-upstream-correctness.log")
        run([backend, "perf", "-o", "MUL_MAT", "-b", "MTL0", "-p", FILTER], "llama-upstream-perf.log")
        native = FILTER.replace("type_b=f32", "type_b=f16")
        run([backend, "perf", "-o", "MUL_MAT", "-b", "MTL0", "-p", native], "llama-native-f16-failure.log", expected=-11)


if __name__ == "__main__":
    main()
