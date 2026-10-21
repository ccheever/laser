#!/usr/bin/env python3
"""Run candidate and matched broken controls, preserving raw observations."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import py_compile
import subprocess
import sys
import time


def run_child(command, timeout):
    child, failure = None, None
    stdout, stderr = b"", b""
    start = time.perf_counter_ns()
    try:
        child = subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        try:
            stdout, stderr = child.communicate(timeout=timeout)
        except subprocess.TimeoutExpired:
            failure = "child exceeded %.6g-second deadline" % timeout
            child.kill()
            stdout, stderr = child.communicate()
    except Exception as error:
        failure = "%s: %s" % (type(error).__name__, error)
    finally:
        # This also runs on KeyboardInterrupt/SystemExit. Kill only this launched
        # child, and reap it before propagating an interruption or returning.
        if child is not None:
            if child.poll() is None:
                child.kill()
            child.wait()
            child.stdout.close()
            child.stderr.close()
    elapsed = time.perf_counter_ns() - start
    output = stdout.decode("utf-8", errors="replace")
    try:
        observation = json.loads(output)
        if not isinstance(observation, dict):
            raise ValueError("expected JSON object")
    except (json.JSONDecodeError, ValueError) as error:
        observation = {"contract_pass": None, "invalid_output": output[:4000],
                       "output_error": str(error)}
    if failure is not None:
        observation = {"contract_pass": None, "invalid_output": output[:4000]}
    return {"child_pid": child.pid if child else None, "command": command,
            "exit_status": child.returncode if child else None,
            "process_wall_ns": elapsed, "timeout_seconds": timeout,
            "process_failure": failure, "stderr": stderr.decode("utf-8", errors="replace"),
            "observation": observation}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--child-timeout-seconds", type=float, default=30,
                        help="per-child deadline (default: 30); timeout never counts as control detection")
    args = parser.parse_args()
    if not 0 < args.child_timeout_seconds <= 30:
        parser.error("child timeout must be greater than zero and at most 30 seconds")
    root = Path(__file__).resolve().parent
    build = root / "build"
    build.mkdir(exist_ok=True)
    start = time.perf_counter_ns()
    py_compile.compile(str(root / "model.py"), cfile=str(build / "model.pyc"), doraise=True)
    build_ns = time.perf_counter_ns() - start
    variants = ["candidate", "omit-negative-dependencies", "accept-stale-completion",
                "publish-cancelled-prefix", "omit-generator-identity"]
    reports = []
    for variant in variants:
        command = [sys.executable, str(build / "model.pyc"), "--variant", variant]
        reports.append({"variant": variant, **run_child(command, args.child_timeout_seconds)})
    fixtures = {r["observation"].get("fixture_identity_sha256") for r in reports}
    same_fixture = len(fixtures) == 1 and None not in fixtures
    candidate_pass = (reports[0]["process_failure"] is None and reports[0]["exit_status"] == 0
                      and reports[0]["observation"].get("contract_pass") is True)
    # A crash/invariant-only failure is not sufficient detection: require an oracle counterexample.
    controls_detected = all(r["process_failure"] is None and r["exit_status"] == 1
                            and r["observation"].get("contract_pass") is False
                            and r["observation"].get("mismatch_count", 0) > 0 for r in reports[1:])
    result = {"schema": "fire-revisions-surrogate-v1", "runner_pid": os.getpid(),
              "host": {"hostname": platform.node(), "platform": platform.platform(),
                       "python": sys.version, "logical_cpus": os.cpu_count(), "load": os.getloadavg()},
              "source_sha256": {name: hashlib.sha256((root / name).read_bytes()).hexdigest()
                                for name in ["model.py", "run.py", "README.md"]},
              "build": {"operation": "stdlib Python bytecode compilation; no native compiler", "elapsed_ns": build_ns},
              "candidate_pass": candidate_pass, "all_controls_detected": controls_detected,
              "matched_fixture": same_fixture, "runs": reports,
              "interpretation": "Counts measure summary/map/memo items, not allocator bytes. Timings describe this Python toy only."}
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(result, indent=2, sort_keys=True) + "\n")
    print(json.dumps({"output": str(args.output), "candidate_pass": candidate_pass,
                      "all_controls_detected": controls_detected, "matched_fixture": same_fixture,
                      "child_pids": [r["child_pid"] for r in reports]}))
    return 0 if candidate_pass and controls_detected and same_fixture else 1


if __name__ == "__main__":
    raise SystemExit(main())
