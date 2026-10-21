"""Freeze and run the bounded learnability cohort; no import-time calls."""

import argparse
from concurrent.futures import ThreadPoolExecutor, as_completed
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import platform
import random
import subprocess
import time

from providers import call, stamp, write_json


def load_suite(root, name):
    spec = importlib.util.spec_from_file_location(name + "_suite", root / name / "suite.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def sources(root):
    paths = list(root.glob("*.py")) + [root / "PLAN.md"]
    for name in ("semantics", "boundaries", "construction"):
        paths.extend((root / name).glob("*.py"))
        paths.append(root / name / "README.md")
    return {str(path.relative_to(root)): digest(path) for path in sorted(paths)}


def prepare(root, cohort):
    if cohort.exists():
        raise ValueError("cohort already exists; preserve prior evidence")
    suites = {name: load_suite(root, name) for name in ("semantics", "boundaries", "construction")}
    controls = {name: suite.validate() for name, suite in suites.items()}
    if not all(report.get("passed") is True for report in controls.values()):
        print(json.dumps(controls, indent=2))
        raise ValueError("instrument validation failed")
    cases = [case for suite in suites.values() for case in suite.cases()]
    if len(cases) != 62 or len({case["id"] for case in cases}) != 62:
        raise ValueError("unexpected or duplicate cases")
    random.Random(20261020).shuffle(cases)
    cohort.mkdir(parents=True)
    write_json(cohort / "controls.json", controls)
    write_json(cohort / "cases.json", cases)
    versions = {name: subprocess.check_output([name, "--version"], text=True).strip()
                for name in ("claude", "grok")}
    manifest = {"frozen_at": stamp(), "source_sha256": sources(root),
                "cases_sha256": digest(cohort / "cases.json"), "seed": 20261020,
                "cases_per_provider": len(cases), "providers": ["claude", "grok"],
                "cli_versions": versions, "python": platform.python_version(),
                "platform": platform.platform(), "cpu_count": os.cpu_count(),
                "max_calls_per_family": 2, "trial_timeout_seconds": 180,
                "construction_max_turns": 3}
    write_json(cohort / "manifest.json", manifest)
    print(json.dumps({"prepared": str(cohort), "cases": len(cases), "controls": "passed"}))


def verify(root, cohort):
    manifest = json.loads((cohort / "manifest.json").read_text())
    if sources(root) != manifest["source_sha256"]:
        raise ValueError("source changed since freeze; do not silently mix revisions")
    if digest(cohort / "cases.json") != manifest["cases_sha256"]:
        raise ValueError("frozen cases changed")
    return manifest


def trial(root, cohort, case, provider, timeout, max_turns):
    directory = cohort / "trials" / provider / case["id"]
    directory.mkdir(parents=True, exist_ok=False)
    suite = load_suite(root, case["study"])
    started = time.monotonic()
    interactive = case["study"] == "construction"
    state = suite.begin(case["id"]) if interactive else None
    prompt = case["prompt"]
    history = prompt
    result = {"provider": provider, **{key: case[key] for key in ("id", "task", "study", "arm")},
              "started_at": stamp(), "prompt_bytes": len(prompt.encode()),
              "prompt_sha256": hashlib.sha256(prompt.encode()).hexdigest(),
              "turns": [], "first_accepted_edit_seconds": None, "status": "running"}
    write_json(directory / "result.json", result)
    for turn in range(max_turns if interactive else 1):
        remaining = timeout - (time.monotonic() - started)
        if remaining < 1:
            result["status"] = "timeout"
            break
        response = call(provider, history, directory / ("turn-" + str(turn + 1)), remaining)
        entry = {"turn": turn + 1, "status": response["status"],
                 "elapsed_seconds": response["elapsed_seconds"], "parsed": response["parsed"]}
        result["turns"].append(entry)
        if response["status"] != "completed":
            result["status"] = response["status"]
            break
        if not interactive:
            result["grade"] = suite.grade(case["id"], response["answer"])
            result["status"] = "completed"
            break
        checked_at = time.monotonic()
        update = suite.step(case["id"], state, response["answer"])
        entry["checker_seconds"] = time.monotonic() - checked_at
        state = update["state"]
        entry.update({key: update[key] for key in ("feedback", "complete", "accepted_move")})
        if update["accepted_move"] and result["first_accepted_edit_seconds"] is None:
            result["first_accepted_edit_seconds"] = time.monotonic() - started
        write_json(directory / ("state-" + str(turn + 1) + ".json"), state)
        if update["complete"] and update["accepted_move"]:
            result["status"] = "completed"
            break
        history += ("\n\nYOUR PREVIOUS RESPONSE:\n" + response["answer"] +
                    "\n\nPUBLIC CHECKER FEEDBACK:\n" + update["feedback"] +
                    "\nReturn the next JSON response for your assigned arm. "
                    "No hidden behavioral grading has been supplied.")
    if interactive:
        result["grade"] = suite.finish(case["id"], state)
        if result["status"] == "running":
            result["status"] = "turn_budget_exhausted"
    if "grade" not in result:
        result["grade"] = {"passed": False, "details": {"reason": result["status"]}}
    result["passed"] = result["status"] == "completed" and result["grade"].get("passed") is True
    result.update(elapsed_seconds=time.monotonic() - started, finished_at=stamp())
    write_json(directory / "result.json", result)
    print(json.dumps({key: result[key] for key in ("provider", "id", "status", "passed", "elapsed_seconds")}), flush=True)
    return result


def run(root, cohort):
    manifest = verify(root, cohort)
    if (cohort / "run.json").exists():
        raise ValueError("run already launched; retain it rather than retrying outcomes")
    cases = json.loads((cohort / "cases.json").read_text())
    write_json(cohort / "run.json", {"pid": os.getpid(), "started_at": stamp(),
                                   "status": "running", "intended_trials": 124})
    # Each family has its own two-worker queue; no family can consume the other's capacity.
    results = []
    with ThreadPoolExecutor(max_workers=2) as claude_pool, ThreadPoolExecutor(max_workers=2) as grok_pool:
        futures = []
        for provider, pool in (("claude", claude_pool), ("grok", grok_pool)):
            for case in cases:
                futures.append(pool.submit(trial, root, cohort, case, provider,
                                           manifest["trial_timeout_seconds"], manifest["construction_max_turns"]))
        for future in as_completed(futures):
            results.append(future.result())
    verify(root, cohort)
    write_json(cohort / "results.json", sorted(results, key=lambda row: (row["provider"], row["id"])))
    write_json(cohort / "run.json", {"pid": os.getpid(), "finished_at": stamp(),
                                   "status": "completed", "intended_trials": 124,
                                   "recorded_trials": len(results)})


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=("prepare", "run"))
    parser.add_argument("cohort", type=Path)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent
    if args.action == "prepare":
        prepare(root, args.cohort.resolve())
    else:
        run(root, args.cohort.resolve())
