#!/usr/bin/env python3
"""Record one follow-up lane on its assigned host, keeping earlier runs intact."""

import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import time


def inspect_command(argv):
    try:
        result = subprocess.run(argv, capture_output=True, text=True, timeout=15)
        return {"argv": argv, "exit": result.returncode,
                "stdout": result.stdout, "stderr": result.stderr}
    except (OSError, subprocess.TimeoutExpired) as error:
        return {"argv": argv, "error": str(error)}


def source_hashes(base, lane):
    paths = [base / "run_followups.py", base / "FOLLOWUP-PLAN.md"]
    paths.extend((base / lane).rglob("*"))
    result = {}
    for path in sorted(paths):
        relative = path.relative_to(base)
        if not path.is_file() or any(p in {"build", "__pycache__"} for p in relative.parts):
            continue
        result[str(relative)] = hashlib.sha256(path.read_bytes()).hexdigest()
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--lane", required=True,
                        choices=["capture_release", "reentrant_publication"])
    parser.add_argument("--output", type=Path, required=True,
                        help="New directory for this run; existing evidence is refused")
    args = parser.parse_args()
    base = Path(__file__).resolve().parent
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    before = source_hashes(base, args.lane)
    metadata = {
        "schema": "fire-workload-followup-run-v1", "lane": args.lane,
        "started_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
        "supervisor_pid": os.getpid(), "host": platform.node(),
        "platform": platform.platform(), "python": sys.version,
        "cores": os.cpu_count(), "load_before": list(os.getloadavg()),
        "disk_before": shutil.disk_usage(base)._asdict(),
        "source_sha256": before,
        "environment": [inspect_command(argv) for argv in [
            ["uname", "-a"], ["free", "-b"], ["clang++", "--version"],
            ["findmnt", "-T", str(base), "-o", "SOURCE,FSTYPE,OPTIONS", "-n"],
        ]],
    }
    metadata_path = output / "metadata.json"
    argv = [sys.executable, str(base / args.lane / "run.py"),
            "--output", str(output / "observations.json")]
    started = time.perf_counter()
    with (output / "runner.log").open("w") as log:
        child = subprocess.Popen(argv, cwd=base, stdout=log, stderr=subprocess.STDOUT)
        metadata["child"] = {"argv": argv, "pid": child.pid}
        metadata_path.write_text(json.dumps(metadata, indent=2) + "\n")
        print(json.dumps({"started": args.lane, "pid": child.pid}), flush=True)
        # Each lane bounds, kills, and reaps its own native children. An outer
        # timeout must not kill that owner while its compiler/probe is running.
        # Keep this harness-tracked parent attached until lane cleanup finishes.
        child.wait()
        metadata["child"]["exit"] = child.returncode
    metadata["elapsed_seconds"] = time.perf_counter() - started
    metadata["source_sha256_after"] = source_hashes(base, args.lane)
    metadata["sources_unchanged"] = before == metadata["source_sha256_after"]
    metadata["load_after"] = list(os.getloadavg())
    metadata["finished_utc"] = datetime.datetime.now(datetime.timezone.utc).isoformat()
    try:
        observations = json.loads((output / "observations.json").read_text())
        metadata["candidate_pass"] = observations.get("candidate_pass") is True
        metadata["all_controls_detected"] = observations.get("all_controls_detected") is True
    except (OSError, ValueError) as error:
        metadata["observation_error"] = str(error)
    passed = (child.returncode == 0 and metadata["sources_unchanged"]
              and metadata.get("candidate_pass") and metadata.get("all_controls_detected"))
    metadata["pass"] = bool(passed)
    metadata_path.write_text(json.dumps(metadata, indent=2) + "\n")
    print(json.dumps({"finished": args.lane, "exit": child.returncode,
                      "pass": bool(passed), "elapsed_seconds": metadata["elapsed_seconds"]}), flush=True)
    return 0 if passed else 1


if __name__ == "__main__":
    raise SystemExit(main())
