#!/usr/bin/env python3
"""Compile and run deterministic native cases, preserving every child observation."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
from datetime import datetime, timezone

from oracle import inspect

ROOT = Path(__file__).resolve().parent
CASES = ("success", "cancel_delayed", "close_before_complete", "stale_reuse",
         "active_close", "refusal", "repeated")
CONTROLS = {
    "gated_retained": ("close_before_complete", "operation_detached"),
    "unbroken_cycle": ("close_before_complete", "application_reclaimed"),
    "premature_backing": ("close_before_complete", "backing_lifetime"),
    "no_generation": ("stale_reuse", "generation_fence"),
}
FLAGS = ["-std=c++17", "-O1", "-g", "-fsanitize=address,undefined",
         "-fno-sanitize-recover=all", "-fno-omit-frame-pointer"]


def launch(command, timeout, children, env):
    record = {"command": command, "timeout_seconds": timeout, "cwd": str(ROOT)}
    children.append(record)
    try:
        child = subprocess.Popen(command, cwd=ROOT, env=env, stdout=subprocess.PIPE,
                                 stderr=subprocess.PIPE, text=True)
    except OSError as error:
        record.update(pid=None, exit=None, timed_out=False, stdout="", stderr=str(error))
        return record
    record["pid"] = child.pid
    try:
        stdout, stderr = child.communicate(timeout=timeout)
        timed_out = False
    except subprocess.TimeoutExpired:
        child.kill()  # Only this recorded child; communicate also reaps it.
        stdout, stderr = child.communicate()
        timed_out = True
    record.update(exit=child.returncode, timed_out=timed_out, stdout=stdout, stderr=stderr)
    return record


def strict_load(line):
    def invalid(value):
        raise ValueError(f"non-JSON number: {value}")
    return json.loads(line, parse_constant=invalid)


def measured(binary, variant, case, children, env):
    child = launch([str(binary), variant, case], 20, children, env)
    index = len(children) - 1
    try:
        events = [strict_load(line) for line in child["stdout"].splitlines()]
        if not all(isinstance(event, dict) and isinstance(event.get("event"), str) for event in events):
            raise ValueError("malformed event")
        # Preserve native stdout once as decoded JSONL, avoiding redundant raw snapshots.
        child.pop("stdout")
        child["stdout_jsonl"] = events
        result = inspect(events, case)
    except (ValueError, KeyError, TypeError) as error:
        result = {"passed": False, "public_pass": False,
                  "failures": [{"invariant": "evidence", "detail": str(error)}]}
    healthy = child["exit"] == 0 and not child["timed_out"] and not child["stderr"]
    if not healthy:
        result["passed"] = False
        result["failures"].append({"invariant": "child_health", "detail": "exit/timeout/stderr"})
    return {"variant": variant, "case": case, "child_index": index, "healthy": healthy, **result}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    if not args.output.is_absolute():
        parser.error("--output must be absolute")
    # Exclusive creation reserves evidence before any child runs and refuses overwrite.
    try:
        output = args.output.open("x", encoding="utf-8")
    except OSError as error:
        parser.error(str(error))
    result = {"schema": "fire.capture-release.v1", "candidate_pass": False,
              "all_controls_detected": False, "children": [], "cases": [],
              "started_utc": datetime.now(timezone.utc).isoformat(),
              "environment": {"platform": platform.platform(), "python": sys.version,
                              "hostname": platform.node(), "cpu_count": os.cpu_count(),
                              "loadavg": list(os.getloadavg()),
                              "free_disk_bytes": shutil.disk_usage(ROOT).free},
              "sources": {name: hashlib.sha256((ROOT / name).read_bytes()).hexdigest()
                          for name in ("probe.cpp", "oracle.py", "run.py", "README.md")},
              "relations": {"public": "capture-release-public-v1",
                            "native": "capture-release-native-lifetime-v1"}}
    env = dict(os.environ)
    env["ASAN_OPTIONS"] = "detect_leaks=1:halt_on_error=1"
    env["UBSAN_OPTIONS"] = "halt_on_error=1:print_stacktrace=1"
    result["sanitizer_environment"] = {key: env[key] for key in ("ASAN_OPTIONS", "UBSAN_OPTIONS")}
    try:
        compiler = shutil.which(os.environ.get("CXX", "clang++"))
        if not compiler:
            raise RuntimeError("clang++ unavailable; set CXX to a compiler executable")
        version = launch([compiler, "--version"], 10, result["children"], env)
        result["compiler_version"] = version["stdout"]
        if version["exit"] != 0 or version["timed_out"]:
            raise RuntimeError("compiler version failed")
        build = ROOT / "build"
        build.mkdir(exist_ok=True)
        binary = build / "capture-release"
        compiled = launch([compiler, *FLAGS, str(ROOT / "probe.cpp"), "-o", str(binary)],
                          90, result["children"], env)
        if compiled["exit"] != 0 or compiled["timed_out"]:
            raise RuntimeError("sanitized build failed")
        for case in CASES:
            result["cases"].append(measured(binary, "candidate", case, result["children"], env))
        for variant, (case, invariant) in CONTROLS.items():
            evidence = measured(binary, variant, case, result["children"], env)
            evidence["designated_invariant"] = invariant
            evidence["detected"] = evidence["healthy"] and any(
                failure["invariant"] == invariant for failure in evidence["failures"])
            if variant in ("gated_retained", "unbroken_cycle"):
                evidence["detected"] = evidence["detected"] and evidence["public_pass"]
            result["cases"].append(evidence)
        result["candidate_pass"] = all(case["passed"] for case in result["cases"]
                                       if case["variant"] == "candidate")
        result["all_controls_detected"] = all(case["detected"] for case in result["cases"]
                                             if case["variant"] != "candidate")
    except Exception as error:
        result["runner_error"] = f"{type(error).__name__}: {error}"
    finally:
        result["finished_utc"] = datetime.now(timezone.utc).isoformat()
        with output:
            json.dump(result, output, indent=2, allow_nan=False)
            output.write("\n")
    passed = result["candidate_pass"] and result["all_controls_detected"]
    print(json.dumps({"output": str(args.output), "candidate_pass": result["candidate_pass"],
                      "all_controls_detected": result["all_controls_detected"]}, allow_nan=False))
    return 0 if passed else 1


if __name__ == "__main__":
    raise SystemExit(main())
