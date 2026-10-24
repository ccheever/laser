#!/usr/bin/env python3
"""Five interleaved runs of preserved pre-Build-7 and post-Build-7 binaries."""
import hashlib
import json
import os
from pathlib import Path
import statistics
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[4]
WORK = ROOT / "target/build7"
REPORT = Path(__file__).resolve().parent


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def sample(binary, label, input_path=None):
    out = WORK / f"{label}.stdout"
    err = WORK / f"{label}.stderr"
    env = dict(os.environ, PWD=str(ROOT))
    if input_path:
        env["KV_INPUT"] = str(input_path.relative_to(ROOT))
    started = time.perf_counter_ns()
    with out.open("wb") as stdout, err.open("wb") as stderr:
        process = subprocess.Popen([str(binary)], cwd=ROOT, env=env, stdout=stdout, stderr=stderr)
        _, status, usage = os.wait4(process.pid, 0)
        process.returncode = os.waitstatus_to_exitcode(status)
    wall_ms = (time.perf_counter_ns() - started) / 1_000_000
    if process.returncode:
        raise RuntimeError(f"{label}: {process.returncode}: {err.read_text()}")
    rss_bytes = usage.ru_maxrss if sys.platform == "darwin" else usage.ru_maxrss * 1024
    return dict(cpu_ms=(usage.ru_utime + usage.ru_stime) * 1000, wall_ms=wall_ms,
                rss_bytes=rss_bytes, stdout_sha256=digest(out), stdout_bytes=out.stat().st_size)


def pair(name, before, after, input_path=None):
    samples = []
    expected = sample(before, name + "-warm-before", input_path)["stdout_sha256"]
    assert sample(after, name + "-warm-after", input_path)["stdout_sha256"] == expected
    for round_number in range(5):
        order = [("before", before), ("after", after)]
        if round_number % 2:
            order.reverse()
        for side, binary in order:
            row = dict(round=round_number + 1, side=side, **sample(binary, f"{name}-{side}", input_path))
            assert row["stdout_sha256"] == expected, row
            samples.append(row)
    medians = {side: {key: statistics.median(row[key] for row in samples if row["side"] == side)
                      for key in ["cpu_ms", "wall_ms", "rss_bytes"]}
               for side in ["before", "after"]}
    return dict(name=name, input=str(input_path.relative_to(ROOT)) if input_path else None,
                binaries={side: dict(path=str(path.relative_to(ROOT)), sha256=digest(path),
                                    source_sha256=digest(path.parent / "main.c"))
                          for side, path in [("before", before), ("after", after)]},
                samples=samples, medians=medians, stdout_sha256=expected)


def main():
    generated = ROOT / "ladder/05-btree/bench/input.ops"
    if generated.exists():
        input_path, repeats = generated, 1
    else:
        input_path, repeats = WORK / "mixed-large-200.ops", 200
        input_path.write_bytes((ROOT / "ladder/05-btree/fixtures/public/09-mixed-large.ops").read_bytes() * repeats)
    results = dict(platform=sys.platform, input_sha256=digest(input_path), repeats=repeats,
                   input_bytes=input_path.stat().st_size, pairs=[])
    for name in ["kvstore", "field"]:
        results["pairs"].append(pair(name, WORK / f"before/{name}/main-c",
                                    WORK / f"after/{name}/main-c", input_path if name == "kvstore" else None))
    # This is an explicit historical copying control, never labelled as the
    # entering branch: P50 had already removed the quadratic copy there.
    control_dir = WORK / "field-copy-control"
    control_dir.mkdir(exist_ok=True)
    source = (WORK / "before/field/main.c").read_text()
    old = "uint64_t x10 = f_code_at(p8, x9);"
    assert source.count(old) == 1
    source = source.replace(old, "lsr_buf copied = clone_buf(p8); uint64_t x10 = f_code_at(&copied, x9); drop_buf(&copied);")
    (control_dir / "main.c").write_text(source)
    subprocess.run(["cc", "-std=c11", "-O2", "-ffp-contract=off", "-g", "-w", str(control_dir / "main.c"),
                    "-lm", "-o", str(control_dir / "main-c")], check=True)
    results["pairs"].append(pair("field-copy-control", control_dir / "main-c", WORK / "after/field/main-c"))
    (REPORT / "timings.json").write_text(json.dumps(results, indent=2) + "\n")
    for result in results["pairs"]:
        print(result["name"], json.dumps(result["medians"]))


if __name__ == "__main__":
    main()
