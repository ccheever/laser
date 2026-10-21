#!/usr/bin/env python3
"""Run the three contract probes and retain their exact source/environment evidence."""

import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import platform
import subprocess
import sys
import time


def command(argv, cwd):
    try:
        result = subprocess.run(argv, cwd=cwd, capture_output=True, text=True, timeout=15)
        return {"argv": argv, "exit": result.returncode,
                "stdout": result.stdout, "stderr": result.stderr}
    except (OSError, subprocess.TimeoutExpired) as error:
        return {"argv": argv, "error": str(error)}


def source_hashes(base):
    hashes = {}
    for path in sorted(base.rglob("*")):
        rel = path.relative_to(base)
        if not path.is_file() or any(part in {"raw", "build", "__pycache__"} for part in rel.parts):
            continue
        if path.suffix in {".py", ".cpp", ".c", ".h", ".hpp", ".rs", ".toml", ".lock", ".md"}:
            hashes[str(rel)] = hashlib.sha256(path.read_bytes()).hexdigest()
    return hashes


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", required=True, type=Path,
                        help="New evidence directory; existing paths are refused")
    parser.add_argument("--lanes", nargs="+", choices=["lifecycle", "revisions", "durability"],
                        default=["lifecycle", "revisions", "durability"],
                        help="Rerun only changed lanes while preserving previous evidence")
    args = parser.parse_args()
    base = Path(__file__).resolve().parent
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    metadata = {
        "utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
        "supervisor_pid": os.getpid(), "host": platform.node(),
        "platform": platform.platform(), "python": sys.version,
        "source_sha256": source_hashes(base), "runs": [], "requested_lanes": args.lanes,
        "environment": [command(argv, base) for argv in [
            ["uname", "-a"], ["uptime"], ["lscpu"], ["free", "-b"],
            ["df", "-B1", str(base)],
            ["findmnt", "-T", str(base), "-o", "SOURCE,FSTYPE,OPTIONS", "-n"],
            ["clang++", "--version"], ["curl-config", "--version"],
        ]],
    }
    metadata_path = output / "metadata.json"
    metadata_path.write_text(json.dumps(metadata, indent=2) + "\n")
    failures = []
    for lane in args.lanes:
        argv = [sys.executable, str(base / lane / "run.py"),
                "--output", str(output / (lane + ".json"))]
        started = time.perf_counter()
        with (output / (lane + ".log")).open("w") as log:
            child = subprocess.Popen(argv, cwd=base / lane, stdout=log, stderr=subprocess.STDOUT)
            record = {"lane": lane, "argv": argv, "pid": child.pid}
            metadata["runs"].append(record)
            metadata_path.write_text(json.dumps(metadata, indent=2) + "\n")
            print(json.dumps({"started": lane, "pid": child.pid}), flush=True)
            try:
                record["exit"] = child.wait(timeout=300)
            except subprocess.TimeoutExpired:
                # Only the child this supervisor created is signalled.
                child.terminate()
                try:
                    child.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    child.kill()
                    child.wait()
                record["exit"] = child.returncode
                record["timeout"] = True
            record["elapsed_seconds"] = time.perf_counter() - started
        if record["exit"] != 0 or not (output / (lane + ".json")).is_file():
            failures.append(lane)
        metadata_path.write_text(json.dumps(metadata, indent=2) + "\n")
        print(json.dumps({"finished": record}), flush=True)
    metadata["source_sha256_after"] = source_hashes(base)
    metadata["sources_unchanged"] = metadata["source_sha256"] == metadata["source_sha256_after"]
    metadata["load_after"] = command(["uptime"], base)
    if not metadata["sources_unchanged"]:
        failures.append("sources changed during execution")
    metadata["failures"] = failures
    metadata_path.write_text(json.dumps(metadata, indent=2) + "\n")
    return 1 if failures else 0


if __name__ == "__main__":
    raise SystemExit(main())
