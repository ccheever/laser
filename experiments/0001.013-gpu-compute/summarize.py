#!/usr/bin/env python3
"""Summarize complete matched runs without dropping unfavorable samples."""
import argparse
import csv
import hashlib
import json
import math
from pathlib import Path
import statistics


def summarize(root, runs):
    output = []
    evidence = []
    expected_hashes = None
    for run in runs:
        directory = root/"raw"/run
        metadata = json.loads((directory/"metadata.json").read_text())
        raw = (directory/"observations.jsonl").read_bytes()
        assert metadata.get("passed") and metadata["rounds"] == 30, run
        assert hashlib.sha256(raw).hexdigest() == metadata["observations_sha256"], run
        code_names = ["cpu.cpp", "cpu.hpp", "main.mm", "kernels.metal", "run.py", "fixtures.json", "PLAN.md"]
        hashes = {name: metadata["source_sha256"][name] for name in code_names}
        if expected_hashes is None:
            expected_hashes = hashes
        assert hashes == expected_hashes, "Cross-machine source/fixture mismatch"
        records = [json.loads(line) for line in raw.decode().splitlines() if line.startswith("{")]
        assert records[-1] == {"type": "complete", "passed": True, "rounds": 30}, run
        device = next(r for r in records if r["type"] == "device")
        samples = [r for r in records if r["type"] == "sample"]
        expected_arms = {"cpu_auto_1", "cpu_auto_4", "cpu_auto_all", "gpu_shared_fused",
                         "gpu_private_fused", "gpu_private_stages", "gpu_roundtrip_stages",
                         "gpu_resident_fused", "gpu_resident_stages"}
        expected_sizes = {(16,16), (64,64), (320,180), (640,360), (960,540), (1920,1080)}
        assert len(samples) == len(expected_arms)*len(expected_sizes)*30, run
        assert all(r["validated"] and r["wall_ns"] >= 0 for r in samples), run
        for size in sorted(expected_sizes):
            for arm in sorted(expected_arms):
                group = [r for r in samples if (r["width"], r["height"]) == size and r["arm"] == arm]
                assert sorted(r["round"] for r in group) == list(range(30)), (run, size, arm)
                times = sorted(r["wall_ns"]/1000 for r in group)
                row = {"run": run, "device": device["name"], "width": size[0], "height": size[1],
                       "arm": arm, "samples": len(times), "median_us": statistics.median(times),
                       "p95_us": times[math.ceil(len(times)*.95)-1],
                       "gpu_median_us": statistics.median(r["gpu_ns"]/1000 for r in group)}
                for key in ("blit_bytes", "launches", "submissions"):
                    values = {r[key] for r in group}
                    assert len(values) == 1, (run, size, arm, key)
                    row[key] = values.pop()
                output.append(row)
        evidence.append({"run": run, "device": device,
                         "gpu_inventory": metadata.get("gpu_inventory"),
                         "thermal_states": sorted({r["thermal_state"] for r in samples}),
                         "fixture_summary": next(r for r in records if r["type"] == "fixtures"),
                         "numerical_summary": next(r for r in records if r["type"] == "numerical_summary"),
                         "exceptional_probes": [r for r in records if r["type"] == "exceptional_probe"],
                         "failure_summary": next(r for r in records if r["type"] == "failure_summary"),
                         "lifetime": next(r for r in records if r["type"] == "lifetime")})
    result = {"schema": 1, "source_sha256": expected_hashes, "runs": evidence, "measurements": output}
    (root/"summary.json").write_text(json.dumps(result, indent=2, sort_keys=True)+"\n")
    with (root/"summary.csv").open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(output[0]), lineterminator="\n")
        writer.writeheader()
        writer.writerows(output)
    for run in runs:
        print(run)
        for size in sorted({(r["width"], r["height"]) for r in output}):
            group = {r["arm"]: r for r in output if r["run"] == run and (r["width"], r["height"]) == size}
            cpu = min((r for name, r in group.items() if name.startswith("cpu_")), key=lambda r: r["median_us"])
            shared = group["gpu_shared_fused"]["median_us"]
            print(f"  {size[0]}x{size[1]} CPU {cpu['arm']} {cpu['median_us']:.2f} us; GPU shared {shared:.2f} us; CPU/GPU {cpu['median_us']/shared:.2f}x")
    print(f"Validated and summarized {len(output)} groups / {len(output)*30} samples.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("runs", nargs="+")
    args = parser.parse_args()
    summarize(Path(__file__).resolve().parent, args.runs)
