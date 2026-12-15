"""Time the unmodified 577-line example end to end, with a duplicate control."""
import csv
import json
import os
from pathlib import Path
import statistics
import sys
import time
from adapter.integrate import prepare
from workspace import OUT, RUST, run


def build(work, env):
    data = run("cargo", "build", "--release", "--offline", "--locked", "-p",
               "exact-layout-flex", "--example", "share_edges", "--message-format=json",
               cwd=work, env=env)
    results = [json.loads(x) for x in data.stdout.splitlines() if x.startswith("{")]
    [exe] = [r["executable"] for r in results if r.get("executable") and
             r["target"]["name"] == "share_edges"]
    return exe


def sample(path):
    start = time.monotonic_ns()
    pid = os.posix_spawn(path, [path], os.environ)
    got, status, usage = os.wait4(pid, 0)
    elapsed = time.monotonic_ns() - start
    assert got == pid and status == 0
    return elapsed, usage.ru_maxrss * (1 if sys.platform == "darwin" else 1024)


def compare():
    stock = build(RUST, {})
    work, env = prepare("edge")
    env["CARGO_TARGET_DIR"] = str(OUT / "target-edge")
    k = build(work, env)
    assert stock != k
    print("example image bytes", Path(stock).stat().st_size, Path(k).stat().st_size)
    samples = []
    columns = ["pair", "rust_ns", "control_ns", "k_ns", "rust_peak", "control_peak", "k_peak"]
    for i in range(-4, 20):
        values = [None]*3
        for j in range(3):
            arm = (j+i) % 3
            values[arm] = sample(k if arm == 2 else stock)
        if i >= 0:
            samples.append([i, *[x[0] for x in values], *[x[1] for x in values]])
    with (OUT / "edges.csv").open("w") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(columns)
        writer.writerows(samples)
    print((OUT / "edges.csv").read_text())
    print("median", {col: statistics.median(row[j] for row in samples)
                     for j, col in enumerate(columns) if j})
    for index in [2, 3]:
        delta = sorted(100*(row[index]/row[1]-1) for row in samples)
        print(columns[index], "paired changes", delta[5], statistics.median(delta), delta[14])
