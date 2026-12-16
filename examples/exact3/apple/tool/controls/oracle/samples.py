"""Time the lead's exact predicate benchmark using its original Rust module."""
import csv
import json
import os
from pathlib import Path
import statistics
import sys

import check
import compiler_guard


def measure():
    identity = compiler_guard.identity()
    path = Path("apple/tool/src/build/gesture_hooks.rs")
    # A full overlay has replaced this module. Prepare a new reference in
    # that case, or on a cold build. Only this source supplies the predicate.
    rust = Path(os.environ["RUST_TREE"])
    if not (check.tree / path).exists() or (check.tree / path).read_bytes() != (rust / path).read_bytes():
        check.run([sys.executable, "-B", "oracle/workspace.py"])
    cmd, binary = check.optimized("bench")
    raw = check.run([binary])
    print(raw, end="")
    rows = list(csv.DictReader(raw.splitlines()))
    if len(rows) != 21:
        raise ValueError("expected 21 pairs")
    report = dict(**identity, exact3_pin=os.environ["EXACT3_PIN"], host=check.platform.platform(),
                  rustc=check.run(["rustc", "--version"]).strip(), command=cmd, pairs=len(rows))
    def values(key):
        return [int(row[key]) for row in rows]
    for key in ("rust_ns", "k_ns", "control_ns"):
        report[key] = statistics.median(values(key))
    for key in ("k_ns", "control_ns"):
        report[key + "_paired_percent"] = statistics.quantiles(
            [100 * (n / r - 1) for n, r in zip(values(key), values("rust_ns"))], n=4)
    for key in ("rust_allocs", "rust_bytes", "k_host_allocs", "k_host_bytes"):
        report[key] = sum(values(key))
    compiler_guard.verify(identity)
    print(report)
    Path("controls/oracle/pairs.csv").write_text(raw)
    Path("controls/benchmark.json").write_text(json.dumps(report, indent=2) + "\n")
