#!/usr/bin/env python3
"""Run recorded, bounded consumer trials; stream raw evidence into gzip files."""
import argparse
import datetime
import gzip
import hashlib
import json
import os
from pathlib import Path
import random
import subprocess
import time

ROOT = Path(__file__).resolve().parent


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def cases(mode, duration):
    if mode == "preflight":
        return [["preflight"]]
    if mode == "pilot":
        return [["bench", arm, "240", "180", "2", "0.3", "0", "0"]
                for arm in ["cpu", "software_ci", "ci", "metal", "resident"]]
    result = []
    for w, h in [(240, 180), (800, 600), (1600, 1200)]:
        for arm, depths in [("cpu", [1, 4, 8]), ("software_ci", [1]), ("ci", [1, 2]),
                            ("metal", [1, 2, 4, 8]), ("resident", [1, 2, 4, 8])]:
            for depth in depths:
                result.append(["bench", arm, str(w), str(h), str(depth), str(duration), "0", "0"])
    for arm, depths in [("resident", [1, 2, 4]), ("metal", [2])]:
        for depth in depths:
            for hz in [120, 2000]:
                for contention in [0, 1]:
                    result.append(["bench", arm, "1600", "1200", str(depth), str(duration), str(hz), str(contention)])
    for depth in [1, 4]:
        result.append(["bench", "cpu", "1600", "1200", str(depth), str(duration), "120", "0"])
    for depth in [2, 4]:
        result.append(["bench", "resident", "1600", "1200", str(depth), "20", "0", "0"])
    return result


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--run-id", required=True)
    p.add_argument("--mode", choices=["preflight", "pilot", "full"], default="full")
    p.add_argument("--seed", type=int, default=13021)
    p.add_argument("--seconds", type=float, default=3)
    args = p.parse_args()
    if not args.run_id.replace("-", "").isalnum() or not 0 < args.seconds <= 30:
        p.error("bounded duration and alphanumeric/dash run id required")
    build = ROOT / "build"
    compiled = json.loads((build / "consumer.json").read_text())
    for name, expected in compiled["harness_sha256"].items():
        if digest(ROOT / name) != expected:
            raise RuntimeError(f"Rebuild changed input: {name}")
    for key, name in [("executable_sha256", "consumer-bench"), ("metallib_sha256", "ExactSvgFilter.metallib")]:
        if digest(build / name) != compiled[key]:
            raise RuntimeError(f"Changed build artifact: {name}")
    out = ROOT / "raw" / args.run_id
    out.mkdir(parents=True, exist_ok=False)
    source_names = ["harness.swift", "bridge.h", "prepare.py", "run.py", "PLAN.md"]
    metadata = {"started_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(), "supervisor_pid": os.getpid(),
                "consumer": compiled, "mode": args.mode, "seed": args.seed, "commands": [],
                "source_sha256": {n: digest(ROOT / n) for n in source_names}, "environment": []}
    for argv in [["uname", "-smr"], ["sysctl", "hw.model", "hw.memsize", "hw.ncpu", "vm.loadavg"],
                 ["xcrun", "swiftc", "--version"], ["xcrun", "--show-sdk-version"]]:
        value = subprocess.run(argv, capture_output=True, text=True)
        metadata["environment"].append({"argv": argv, "returncode": value.returncode, "stdout": value.stdout, "stderr": value.stderr})
    schedule = cases(args.mode, args.seconds)
    random.Random(args.seed).shuffle(schedule)
    metadata["schedule"] = schedule
    def save():
        (out / "metadata.json").write_text(json.dumps(metadata, indent=2) + "\n")
    save()
    env = dict(os.environ, EXACT_SVG_METALLIB=str(build / "ExactSvgFilter.metallib"))
    for i, case in enumerate(schedule):
        argv = [str(build / "consumer-bench"), *case]
        entry = {"argv": argv, "index": i, "raw": f"case-{i:03}.jsonl.gz", "stderr": f"case-{i:03}.stderr.log"}
        start = time.monotonic()
        with (out / entry["stderr"]).open("w") as err, gzip.open(out / entry["raw"], "wb") as raw:
            child = subprocess.Popen(argv, cwd=ROOT, env=env, stdout=subprocess.PIPE, stderr=err)
            entry["pid"] = child.pid
            metadata["commands"].append(entry); save()
            try:
                stdout, _ = child.communicate(timeout=120)
            except subprocess.TimeoutExpired:
                child.kill()
                stdout, _ = child.communicate()
                entry["timed_out"] = True
            raw.write(stdout)
            code = child.returncode
        entry.update(returncode=code, wall_seconds=time.monotonic() - start)
        entry["sha256"] = digest(out / entry["raw"])
        with gzip.open(out / entry["raw"], "rt") as f:
            records = [json.loads(line) for line in f]
        complete = bool(records and records[-1] == {"type": "complete", "passed": True})
        entry["complete"] = complete
        save()
        print(json.dumps({"case": i + 1, "of": len(schedule), "run": args.run_id, "condition": case,
                          "returncode": code, "complete": complete}), flush=True)
        if code != 0 or not complete:
            raise RuntimeError(f"Failed recorded trial: {entry['raw']}")
    if metadata["source_sha256"] != {n: digest(ROOT / n) for n in source_names}:
        raise RuntimeError("Inputs changed during run")
    metadata.update(passed=True, finished_utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                    load_after=subprocess.check_output(["sysctl", "vm.loadavg"], text=True).strip())
    save()


if __name__ == "__main__":
    main()
