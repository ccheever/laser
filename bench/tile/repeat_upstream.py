"""Median of 25 upstream perf invocations, each averaging >=1 s per shape.

This measures batched throughput, separately from single-graph device latency.
"""
import datetime
import json
import os
from pathlib import Path
import re
import resource
import statistics
import subprocess
import time

ROOT = Path(__file__).resolve().parents[2]
PATTERN = r"type_a=q4_0,type_b=f32,m=(2048|512|8192),n=1,k=(2048|8192),bs=\[1,1\],nr=\[1,1\],per=\[0,1,2,3\],k_v=0,o=1"


def main():
    os.chdir(ROOT)
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
    samples = {}
    for index in range(25):
        argv = ["bench/tile/.build/llama/test-backend-ops", "perf", "-o", "MUL_MAT", "-b", "MTL0", "-p", PATTERN]
        before = os.getloadavg()
        utc = datetime.datetime.now(datetime.timezone.utc).isoformat()
        start = time.monotonic()
        result = subprocess.run(argv, capture_output=True, text=True)
        name = f"llama-throughput-{index:02d}"
        (ROOT/f"bench/tile/results/{name}.log").write_text(result.stdout)
        (ROOT/f"bench/tile/results/{name}.stderr").write_text(result.stderr)
        row = dict(argv=argv, cwd=str(ROOT), utc_start=utc, load_before=before,
                   load_after=os.getloadavg(), elapsed_s=time.monotonic()-start, exit_code=result.returncode,
                   stdout=f"results/{name}.log", stderr=f"results/{name}.stderr")
        with (ROOT/"bench/tile/results/upstream-commands.jsonl").open("a") as f:
            f.write(json.dumps(row)+"\n")
        if result.returncode:
            raise RuntimeError("upstream perf failed")
        found = re.findall(r"MUL_MAT\(type_a=q4_0,type_b=f32,m=(\d+),n=1,k=(\d+),[^\n]+?([\d.]+) us/run", result.stdout)
        assert len(found) == 4, found
        for n, k, us in found:
            samples.setdefault((int(n), int(k)), []).append(float(us))
        print("upstream throughput repetition", index+1, "/ 25", flush=True)
    with (ROOT/"bench/tile/results/llama-throughput.jsonl").open("w") as f:
        for (n, k), ts in samples.items():
            f.write(json.dumps(dict(kind="llama_throughput", arm="Q4_0 x f32 upstream perf", M=1, N=n, K=k,
                                    median_us=statistics.median(ts), samples_us=ts, runs=25,
                                    bytes=n*k*18//32+4*k+4*n, FLOPs=2*n*k, unofficial=True,
                                    clock="host ggml_time_us; median of 25 >=1 s batched averages"))+"\n")


if __name__ == "__main__":
    main()
