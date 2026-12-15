import os
from pathlib import Path
import shutil
import statistics
import subprocess
import sys

sys.dont_write_bytecode = True
from integrate import requests

root = Path.cwd()
work = Path(os.environ["CARGO_TARGET_DIR"]) / "origin_development"
os.environ.update(EOD_ABI=str(work), TMPDIR=str(work))
requests(work, (work / "development.lsrk").read_text())
shutil.copy(root / "oracle/vectors.tsv", work)
subprocess.run(["rustc", "--edition=2021", "-C", "opt-level=3", root / "oracle/bench.rs",
                "-L", ".", "-l", "static=eod", "-o", "compare"], cwd=work, check=True)

def sample(arm):
    cmd = ["time", "-l" if sys.platform == "darwin" else "-v", "./compare", arm]
    p = subprocess.run(cmd, cwd=work, text=True, capture_output=True, check=True)
    ns, count = map(int, p.stdout.split())
    line = next(s for s in p.stderr.splitlines() if "maximum resident" in s.lower())
    rss = int(line.split()[0]) // 1024 if sys.platform == "darwin" else int(line.split()[-1])
    return ns, rss, count


print("Windowed running-plan equality, 100000 passes over all plan pairs, one warmup per arm")
print("round first rust_ns k_ns rust_rss_KiB k_rss_KiB equal")
baseline = sample("rust")[2]
assert sample("k")[2] == baseline
changes = []
for i in range(13):
    first = "rust" if i % 2 == 0 else "k"
    result = {arm: sample(arm) for arm in (first, "rust" if first == "k" else "k")}
    rust, k = result["rust"], result["k"]
    assert rust[2] == k[2] == baseline
    print(i, first, rust[0], k[0], rust[1], k[1], baseline, flush=True)
    changes.append(100 * (k[0] / rust[0] - 1))
print("Paired K change in percent, quartiles", statistics.quantiles(changes, method="inclusive"))
print("Rust/Rust control in ns", [(sample("rust")[0], sample("rust")[0]) for _ in range(3)])
