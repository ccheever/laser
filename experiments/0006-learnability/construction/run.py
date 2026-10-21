"""Local deterministic validation and descriptive checker-only timings."""

import argparse
from datetime import datetime, timezone
import hashlib
import json
import math
import os
from pathlib import Path
import platform
import resource
import subprocess
import sys
import time

import suite


def percentile(values, quantile):
    ordered = sorted(values)
    return ordered[max(0, math.ceil(quantile * len(ordered)) - 1)]


def summary(samples):
    return {"count": len(samples), "p50_ms": percentile(samples, .50) / 1000000,
            "p95_ms": percentile(samples, .95) / 1000000, "p99_ms": percentile(samples, .99) / 1000000,
            "min_ms": min(samples) / 1000000, "max_ms": max(samples) / 1000000,
            "method": "nearest-rank descriptive percentiles; nanosecond raw samples"}


def metadata(root):
    try:
        commit = subprocess.run(["git", "rev-parse", "HEAD"], cwd=root, capture_output=True, text=True, check=True).stdout.strip()
    except (OSError, subprocess.CalledProcessError):
        commit = None
    try:
        memory = int(subprocess.run(["sysctl", "-n", "hw.memsize"], capture_output=True, text=True, check=True).stdout)
    except (OSError, ValueError, subprocess.CalledProcessError):
        memory = None
    return {"python": sys.version, "platform": platform.platform(), "machine": platform.machine(),
            "processor": platform.processor(), "cpu_count": os.cpu_count(), "memory_bytes": memory,
            "load_average": os.getloadavg(), "git_commit": commit, "queue_depth": 1,
            "source_sha256": {name: hashlib.sha256((root / name).read_bytes()).hexdigest()
                              for name in ("engine.py", "suite.py", "run.py", "README.md")}}


def benchmark(repetitions):
    e = suite._engine()
    scenarios = []
    for task in suite.tasks():
        initial = e.start(task)
        good = suite.reference(task["id"])
        checked = suite._edit(task["id"], initial, good)["state"]
        partial = e.binary("add", e.hole(), e.lit(0)) if task["output_type"] == "Int" else {"op": "map", "xs": e.var(), "body": e.hole()}
        for kind, state, candidate, expected in (
            ("complete", initial, good, True),
            ("incomplete", checked, partial, True),
            ("bad-type", initial, e.lit("wrong") if task["output_type"] == "Int" else e.lit(2), False),
            ("changed-body", checked, suite.wrong_reference(task["id"]), True),
        ):
            scenarios.append({"id": task["id"] + "/" + kind, "task": task, "state": state,
                              "expr": candidate, "expected_accepted": expected})
    # First invocation is reported, not called cold process startup.
    first_expr = suite.reference("clamp")
    first_start = time.perf_counter_ns()
    e.check(first_expr, "Int", "Int")
    first_ns = time.perf_counter_ns() - first_start
    for scenario in scenarios:
        try:
            e.check(scenario["expr"], scenario["task"]["input_type"], scenario["task"]["output_type"], scenario["task"]["resource"])
        except e.Rejected:
            pass
    rows = []
    for repeat in range(repetitions):
        # Rotate fixed order; no sleep, random timer expectation, subprocess/model work.
        order = scenarios[repeat % len(scenarios):] + scenarios[:repeat % len(scenarios)]
        for scenario in order:
            task = scenario["task"]
            cpu_start = time.process_time_ns()
            wall_start = time.perf_counter_ns()
            try:
                outcome = e.check(scenario["expr"], task["input_type"], task["output_type"], task["resource"])["status"]
            except e.Rejected:
                outcome = "rejected"
            checker_ns = time.perf_counter_ns() - wall_start
            checker_cpu_ns = time.process_time_ns() - cpu_start
            state = scenario["state"]
            actions = [{"revision": state["revision"], "path": [], "expr": scenario["expr"]}]
            feedback_start = time.perf_counter_ns()
            result = e.apply(task, state, actions)
            serialized_feedback = json.dumps(result["feedback"], sort_keys=True)
            feedback_ns = time.perf_counter_ns() - feedback_start
            if result["accepted"] != scenario["expected_accepted"]:
                raise AssertionError("benchmark semantic failure: " + scenario["id"] + ": " + serialized_feedback)
            rows.append({"repeat": repeat, "scenario": scenario["id"], "checker_wall_ns": checker_ns,
                         "checker_cpu_ns": checker_cpu_ns, "editor_feedback_wall_ns": feedback_ns,
                         "outcome": outcome, "accepted": result["accepted"], "batch_size": len(actions)})
    return {"scenario_count": len(scenarios), "repetitions": repetitions,
            "check_ns_after_scenario_setup": first_ns, "cold_process_startup": "not measured",
            "checker_wall": summary([row["checker_wall_ns"] for row in rows]),
            "checker_cpu": summary([row["checker_cpu_ns"] for row in rows]),
            "editor_feedback_wall": summary([row["editor_feedback_wall_ns"] for row in rows]),
            "samples": rows,
            "scope": "bounded checker and local editor response only; no model, transport, programming, or test-speed claim"}


def response_controls():
    e = suite._engine()
    malformed = ["not json", '```json\n{}\n```', '{"expr":NaN}', '{"expr":{},"expr":{}}', '[]', '{"expr":null}',
                 '{"expr":{"op":"lit","value":true}}', '{"expr":{"op":"__import__"}}',
                 json.dumps({"expr": {"op": "lit", "value": "x" * 40000}})]
    rejected = []
    for text in malformed:
        result = suite.step("clamp/whole", suite.begin("clamp/whole"), text)
        rejected.append(not result["accepted_move"])
    for task in suite.tasks():
        for arm in ("whole", "batch"):
            case_id = task["id"] + "/" + arm
            state = suite.begin(case_id)
            candidate = suite.reference(task["id"])
            payload = {"expr": candidate} if arm == "whole" else {"actions": [{"revision": state["revision"], "path": [], "expr": candidate}]}
            if not suite.grade(case_id, json.dumps(payload))["passed"]:
                raise AssertionError("reference response failed " + case_id)
    # Both interfaces receive real public rejection feedback and can repair.
    repair_rows = []
    for arm in ("whole", "batch"):
        case_id = "clamp/" + arm
        state = suite.begin(case_id)
        payload = {"expr": e.lit("bad")} if arm == "whole" else {"actions": [{"revision": state["revision"], "path": [], "expr": e.lit("bad")}]}
        bad = suite.step(case_id, state, json.dumps(payload))
        payload = {"expr": suite.reference("clamp")} if arm == "whole" else {"actions": [{"revision": bad["state"]["revision"], "path": [], "expr": suite.reference("clamp")}]}
        repaired = suite.step(case_id, bad["state"], json.dumps(payload))
        passed = not bad["accepted_move"] and repaired["accepted_move"] and repaired["complete"] and suite.finish(case_id, repaired["state"])["passed"]
        repair_rows.append({"arm": arm, "passed": passed, "first_feedback": bad["feedback"], "calls": 2,
                            "scope": "scripted protocol check, not subject-model repair evidence"})
    return {"passed": all(rejected) and all(row["passed"] for row in repair_rows),
            "malformed_response_count": len(malformed), "rejected_count": sum(rejected),
            "successful_reference_response_count": 12, "scripted_repairs": repair_rows}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", default="raw/validation.json")
    parser.add_argument("--repetitions", type=int, default=30)
    args = parser.parse_args()
    if not 1 <= args.repetitions <= 200:
        parser.error("repetitions must be 1..200")
    root = Path(__file__).resolve().parent
    started = time.perf_counter_ns()
    validation = suite.validate()
    responses = response_controls()
    validation_wall_ns = time.perf_counter_ns() - started
    report = {"version": suite._engine().VERSION, "timestamp_utc": datetime.now(timezone.utc).isoformat(),
              "metadata": metadata(root), "validation": validation, "response_controls": responses,
              "validation_wall_ns": validation_wall_ns, "timings": benchmark(args.repetitions),
              "max_rss_native_units": resource.getrusage(resource.RUSAGE_SELF).ru_maxrss,
              "passed": validation["passed"] and responses["passed"],
              "model_measurements": "none in this file; parent records actual subject trials separately"}
    output = root / args.output
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
    print(json.dumps({"passed": report["passed"], "output": str(output), "sequences": validation["sequence_count"],
                      "controls": len(validation["controls"]), "checker_wall": report["timings"]["checker_wall"],
                      "editor_feedback_wall": report["timings"]["editor_feedback_wall"]}, indent=2))
    return 0 if report["passed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
