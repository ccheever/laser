"""Admission timing and process high-water marks, excluding builds."""
import os
import platform
from pathlib import Path
import json
import shutil
import statistics
import csv

import integrate


def peak(executable, arm):
    pid = os.posix_spawn(str(executable), [str(executable), arm], os.environ)
    _, status, usage = os.wait4(pid, 0)
    assert status == 0, (arm, status)
    scale = 1 if platform.system() == "Darwin" else 1024
    return usage.ru_maxrss * scale


def benchmark(work, workspace, run, evidence):
    stage = "bench"
    info = evidence[stage] = dict(workload="native_admission", commands=[])
    root = work/"bench"
    crate = workspace(root)
    examples = crate/"examples"
    shutil.copyfile("oracle/bench.rs", examples/"fh_bench.rs")
    with (crate/"Cargo.toml").open("a") as f:
        f.write('\n[[example]]\nname="fh-bench"\npath="examples/fh_bench.rs"\n')
    fixtures = Path("oracle/vectors.txt").read_text().splitlines()
    cases = [line.split(' ',1)[1] for line in fixtures if line.startswith("admit ")]
    (examples/"admit.txt").write_text("\n".join(cases)+"\n")
    extern = integrate.bindings(work, run, stage)
    run(stage, "cargo", "rustc", "--offline", "--locked", "--release", "-p",
        "exact-store-file-host", "--example", "fh-bench", "--", *extern, cwd=root)
    exe = Path(os.environ["CARGO_TARGET_DIR"])/"release/examples/fh-bench"
    result = run(stage, exe)
    print(result, end="")
    (work/"admission.csv").write_text(result)
    rows = list(csv.DictReader(result.splitlines()))
    assert len(rows) == 11 and all(int(row["calls"]) == len(cases)*1024 for row in rows)
    info.update(samples=rows, input_count=len(cases))
    info["median_ns"] = {key:statistics.median(int(r[key]) for r in rows)
                         for key in ["rust_ns", "k_ns", "rust_repeat_ns"]}
    info["peak_bytes"] = {arm:peak(exe, arm) for arm in ("rust", "k")}
    print("Process peak bytes", info["peak_bytes"], "Median ns", info["median_ns"])
    Path("benchmark.json").write_text(json.dumps(evidence, indent=2)+"\n")
