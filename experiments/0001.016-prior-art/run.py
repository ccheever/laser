#!/usr/bin/env python3
"""Run the four deterministic probes; retain source and execution provenance."""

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


def observe(argv, cwd):
    try:
        result = subprocess.run(argv, cwd=cwd, capture_output=True, text=True,
                                timeout=15)
        return {"argv": argv, "exit": result.returncode,
                "stdout": result.stdout, "stderr": result.stderr}
    except (OSError, subprocess.TimeoutExpired) as error:
        return {"argv": argv, "error": str(error)}


def sources(base):
    result = {}
    for path in sorted(base.rglob("*")):
        relative = path.relative_to(base)
        if not path.is_file() or any(part in {"raw", "build", "__pycache__"}
                                     for part in relative.parts):
            continue
        if path.suffix in {".py", ".mjs", ".js", ".c", ".cpp", ".h", ".json", ".md"}:
            result[str(relative)] = hashlib.sha256(path.read_bytes()).hexdigest()
    return result


def write_json(path, value):
    path.write_text(json.dumps(value, indent=2) + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--lanes", nargs="+",
                        choices=["agent", "service", "replacement", "laws"],
                        default=["agent", "service", "replacement", "laws"])
    args = parser.parse_args()
    base = Path(__file__).resolve().parent
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    metadata = {
        "started_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
        "supervisor_pid": os.getpid(), "host": platform.node(),
        "platform": platform.platform(), "python": sys.version,
        "disk": shutil.disk_usage(base)._asdict(), "cpus": os.cpu_count(),
        "source_sha256": sources(base), "lanes": args.lanes, "runs": [],
        "environment": [observe(argv, base) for argv in [
            ["uname", "-a"], ["uptime"], ["free", "-b"],
            ["ps", "-eo", "pid,pcpu,pmem,comm", "--sort=-pcpu"],
            ["node", "--version"], ["clang++", "--version"],
        ]],
    }
    metadata_path = output / "metadata.json"
    write_json(metadata_path, metadata)
    failures = []
    # @ref LLP 0001.016#7-consolidated-experiments-and-acceptance — each lane keeps an independent oracle and reports its actual evidence scope.
    for lane in args.lanes:
        result_path = output / (lane + ".json")
        argv = [sys.executable, str(base / lane / "run.py"),
                "--output", str(result_path)]
        record = {"lane": lane, "argv": argv}
        metadata["runs"].append(record)
        start = time.perf_counter()
        with (output / (lane + ".log")).open("w") as log:
            child = subprocess.Popen(argv, cwd=base / lane, stdout=log,
                                     stderr=subprocess.STDOUT)
            record["pid"] = child.pid
            write_json(metadata_path, metadata)
            print(json.dumps({"started": lane, "pid": child.pid}), flush=True)
            # Each lane owns and bounds its children. This supervisor remains
            # attached to the tool harness rather than leaving a detached job.
            record["exit"] = child.wait()
        record["elapsed_seconds"] = time.perf_counter() - start
        try:
            payload = json.loads(result_path.read_text())
            record["result_keys"] = sorted(payload) if isinstance(payload, dict) else None
            record["result_sha256"] = hashlib.sha256(result_path.read_bytes()).hexdigest()
        except (OSError, ValueError) as error:
            record["result_error"] = str(error)
        if record["exit"] != 0 or "result_error" in record:
            failures.append(lane)
        write_json(metadata_path, metadata)
        print(json.dumps({"finished": record}), flush=True)
    metadata["source_sha256_after"] = sources(base)
    metadata["sources_unchanged"] = metadata["source_sha256"] == metadata["source_sha256_after"]
    if not metadata["sources_unchanged"]:
        failures.append("source changed during execution")
    metadata["load_after"] = observe(["uptime"], base)
    metadata["finished_utc"] = datetime.datetime.now(datetime.timezone.utc).isoformat()
    metadata["failures"] = failures
    write_json(metadata_path, metadata)
    return 1 if failures else 0


if __name__ == "__main__":
    raise SystemExit(main())
