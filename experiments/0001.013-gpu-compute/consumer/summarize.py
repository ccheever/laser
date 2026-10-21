#!/usr/bin/env python3
"""Validate complete trials and derive metrics from all retained frame timings."""
import csv
import gzip
import hashlib
import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parent
RUNS = ["local-final-1", "local-final-2", "studio-final-1", "studio-final-2"]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def quantile(values, q):
    values = sorted(values)
    return values[max(0, math.ceil(len(values) * q) - 1)]


def summarize():
    result, sources, consumer = [], None, None
    for run in RUNS:
        folder = ROOT / "raw" / run
        metadata = json.loads((folder / "metadata.json").read_text())
        assert metadata.get("passed"), f"Incomplete run: {run}"
        assert len(metadata["commands"]) == len(metadata["schedule"])
        if sources is None:
            sources, consumer = metadata["source_sha256"], metadata["consumer"]["source_sha256"]
        assert metadata["source_sha256"] == sources, f"Different experiment source: {run}"
        assert metadata["consumer"]["source_sha256"] == consumer, f"Different incumbent source: {run}"
        assert metadata["consumer"]["revision"] == "814f12e7250af76f86d828c44b5c208cdd4ba292"
        for index, command in enumerate(metadata["commands"]):
            assert command["complete"] and command["returncode"] == 0
            assert command["argv"][1:] == metadata["schedule"][index]
            raw = folder / command["raw"]
            assert digest(raw) == command["sha256"], str(raw)
            records = [json.loads(line) for line in gzip.open(raw, "rt")]
            assert records[-1] == {"type": "complete", "passed": True}
            row = next(r for r in records if r["type"] == "benchmark")
            samples = row.pop("samples")
            n = len(samples)
            assert n == row["completed"] and 0 < n <= 100_000
            assert row["offered"] == n + row["superseded"]
            assert row["published"] + row["out_of_order_suppressed"] == n
            assert row["maximum_in_flight"] <= row["depth"] <= 8
            assert row["last_output_exact"]
            assert len(set(s[0] for s in samples)) == n
            assert max(s[0] for s in samples) == row["offered"] - 1
            for s in samples:
                assert s[1] == s[0] % 4
                assert s[2] <= s[3] <= s[4] <= s[5], f"Timestamp order: {run}, {index}, {s}"
            if row["contention"]:
                assert row["render_load_completed"] > 0 and row["render_load_gpu_s"] > 0
            admission = [s[5] - s[3] for s in samples]
            arrival = [s[5] - s[2] for s in samples]
            encode = [s[4] - s[3] for s in samples]
            device = [s[6] for s in samples if s[6] >= 0]
            item = {"run": run, "machine": "M5" if run.startswith("local") else "M5 Ultra",
                    "case": index, "arm": row["arm"], "width": row["width"], "height": row["height"],
                    "depth": row["depth"], "hz": row["hz"], "contention": row["contention"],
                    "requested_s": row["duration_requested_s"], "wall_s": row["wall_s_including_drain"],
                    "boundary": row["boundary"], "completed": n, "offered": row["offered"],
                    "superseded": row["superseded"], "published": row["published"],
                    "fps": n / row["wall_s_including_drain"],
                    "cpu_equivalent_cores": row["process_cpu_s"] / row["wall_s_including_drain"],
                    "pool_payload_bytes": row["pool_payload_bytes"], "process_peak_rss_bytes": row["process_peak_rss_bytes"],
                    "metal_allocated_bytes_after": row["metal_allocated_bytes_after"],
                    "eligible_frame0": row["eligible_frame0"], "quality_mean": row["quality_frame0"]["mean"],
                    "quality_max": row["quality_frame0"]["max"], "producer_wait_s": row["producer_wait_s"],
                    "render_load_completed": row["render_load_completed"], "render_load_gpu_s": row["render_load_gpu_s"],
                    "thermal_before": row["thermal_state_before"], "thermal_after": row["thermal_state_after"],
                    "raw": str(raw.relative_to(ROOT))}
            for name, values in [("admission", admission), ("arrival", arrival), ("encode", encode)]:
                for suffix, q in [("p50", .5), ("p95", .95), ("p99", .99)]:
                    item[f"{name}_{suffix}_ms"] = quantile(values, q)
            item["gpu_p50_ms"] = quantile(device, .5) if device else None
            item["arrival_over_8_33ms"] = sum(v > 1000 / 120 for v in arrival)
            item["arrival_over_16_67ms"] = sum(v > 1000 / 60 for v in arrival)
            result.append(item)
    assert sources == {n: digest(ROOT / n) for n in sources}, "Current measured inputs changed"
    result.sort(key=lambda r: (r["machine"], r["run"], r["width"], r["arm"], r["depth"], r["hz"], r["contention"], r["requested_s"]))
    (ROOT / "summary.json").write_text(json.dumps(result, indent=2) + "\n")
    with (ROOT / "summary.csv").open("w") as f:
        writer = csv.DictWriter(f, fieldnames=list(result[0]), lineterminator="\n")
        writer.writeheader(); writer.writerows(result)
    print(json.dumps({"complete_runs": len(RUNS), "conditions": len(result),
                      "frames": sum(r["completed"] for r in result),
                      "superseded": sum(r["superseded"] for r in result), "validated": True}))


if __name__ == "__main__":
    summarize()
