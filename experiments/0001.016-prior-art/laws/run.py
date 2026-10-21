#!/usr/bin/env python3
"""Run RFC 0001.016 D's finite models; never replace existing evidence."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import sys
import time

import reaction
import replicated


def all_controls(reactions, replication):
    controls = {"reaction." + key: row["detected"]
                for key, row in reactions["controls"].items()}
    for family in ("threshold", "completeness", "administration"):
        for key, row in replication[family]["controls"].items():
            controls[family + "." + key] = row["detected"]
    return controls


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    if not args.output.is_absolute():
        parser.error("--output must be an absolute new result path")
    if args.output.exists():
        parser.error("refusing to overwrite existing output: " + str(args.output))
    if not args.output.parent.is_dir():
        parser.error("output parent directory must already exist")
    started = time.perf_counter()
    reactions = reaction.run()
    reaction_seconds = time.perf_counter() - started
    replication = replicated.run()
    controls = all_controls(reactions, replication)
    failures = []
    if not reactions["passed"]:
        failures.append("reaction candidate, progress fixture, or expected broken-control detection failed")
    for family in ("threshold", "completeness", "administration"):
        if not replication[family]["passed"]:
            failures.append(family + " candidate, progress fixture, or expected broken-control detection failed")
    failures.extend("undetected control: " + key for key, detected in controls.items() if not detected)
    root = Path(__file__).resolve().parent
    source_hashes = {path.name: hashlib.sha256(path.read_bytes()).hexdigest()
                     for path in sorted(root.iterdir()) if path.suffix == ".py" or path.name == "README.md"}
    counts = {
        "reaction_states": reactions["normal_callbacks"]["counts"]["states"] + reactions["a_closes_b"]["counts"]["states"],
        "reaction_transitions": reactions["normal_callbacks"]["counts"]["transitions"] + reactions["a_closes_b"]["counts"]["transitions"],
        "threshold_states": replication["threshold"]["counts"]["states"],
        "threshold_transitions": replication["threshold"]["counts"]["transitions"],
        "completeness_local_states": replication["completeness"]["local_graph"]["counts"]["states"],
        "completeness_local_transitions": replication["completeness"]["local_graph"]["counts"]["transitions"],
        "unsafe_admin_states": replication["administration"]["unsafe_control"]["counts"]["states"],
        "coordinated_admin_states": replication["administration"]["coordinated_candidate"]["counts"]["states"],
    }
    result = {
        "schema": "fire-prior-art-laws-v1", "experiment": "LLP 0001.016 probe D",
        "passed": not failures, "failures": failures,
        "evidence": "Fully explored stated finite graphs, exact independent-recipient product factorization, and named progress/control fixtures; no unbounded protocol or Fire implementation proof.",
        "metadata": {"pid": os.getpid(), "launched_child_pids": [], "python": sys.version,
                     "platform": platform.platform(), "hostname": platform.node(),
                     "command": [sys.executable, *sys.argv], "source_sha256": source_hashes,
                     "wall_seconds": time.perf_counter() - started,
                     "reaction_wall_seconds": reaction_seconds,
                     "timing_scope": "Descriptive host Python harness runtime including all finite checks and controls; not Fire latency or physical deadlines."},
        "counts": counts, "controls_detected": controls,
        "reaction": reactions, "replicated": replication,
    }
    # Exclusive creation also refuses an output created by another process mid-run.
    with args.output.open("x", encoding="utf-8") as handle:
        json.dump(result, handle, indent=2, sort_keys=True)
        handle.write("\n")
    print(json.dumps({"passed": result["passed"], "output": str(args.output), "pid": os.getpid(),
                      "counts": counts, "detected_controls": sum(controls.values()),
                      "total_controls": len(controls), "failures": failures,
                      "wall_seconds": result["metadata"]["wall_seconds"]}, sort_keys=True))
    return 0 if result["passed"] else 1


if __name__ == "__main__":
    sys.exit(main())
