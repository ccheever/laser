"""Freeze and run the bounded learnability cohort; no import-time calls."""

import argparse
from contextlib import ExitStack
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

from providers import call, error_details, stamp, write_json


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


def failed_trial(case, provider, stage, error):
    return {"provider": provider, **{key: case[key] for key in ("id", "task", "study", "arm")},
            "status": "harness_error", "passed": False, "turns": [],
            "elapsed_seconds": None, "first_accepted_edit_seconds": None,
            "prompt_bytes": len(case["prompt"].encode()),
            "prompt_sha256": hashlib.sha256(case["prompt"].encode()).hexdigest(),
            "grade": {"passed": False, "details": {"reason": "harness_error"}},
            "harness_errors": [error_details(stage, error)], "finished_at": stamp()}


def trial(root, cohort, case, provider, timeout, max_turns):
    started = time.monotonic()
    prompt = case["prompt"]
    result = {"provider": provider, **{key: case[key] for key in ("id", "task", "study", "arm")},
              "started_at": stamp(), "prompt_bytes": len(prompt.encode()),
              "prompt_sha256": hashlib.sha256(prompt.encode()).hexdigest(),
              "turns": [], "first_accepted_edit_seconds": None, "status": "running",
              "harness_errors": []}
    directory = cohort / "trials" / provider / case["id"]
    stage, created = "trial_directory", False
    try:
        directory.mkdir(parents=True, exist_ok=False)
        created = True
        write_json(directory / "result.json", result)
        stage = "suite_load"
        suite = load_suite(root, case["study"])
        interactive = case["study"] == "construction"
        stage = "suite_begin"
        state = suite.begin(case["id"]) if interactive else None
        history = prompt
        for turn in range(max_turns if interactive else 1):
            remaining = timeout - (time.monotonic() - started)
            if remaining < 1:
                result["status"] = "timeout"
                break
            stage = "provider_call"
            response = call(provider, history, directory / ("turn-" + str(turn + 1)), remaining)
            entry = {"turn": turn + 1, "status": response["status"],
                     "elapsed_seconds": response["elapsed_seconds"], "parsed": response["parsed"]}
            result["turns"].append(entry)
            result["harness_errors"].extend(response.get("harness_errors", []))
            if response["status"] != "completed":
                result["status"] = response["status"]
                break
            if not interactive:
                stage = "suite_grade"
                result["grade"] = suite.grade(case["id"], response["answer"])
                result["status"] = "completed"
                break
            stage = "suite_step"
            checked_at = time.monotonic()
            update = suite.step(case["id"], state, response["answer"])
            entry["checker_seconds"] = time.monotonic() - checked_at
            state = update["state"]
            entry.update({key: update[key] for key in ("feedback", "complete", "accepted_move")})
            if update["accepted_move"] and result["first_accepted_edit_seconds"] is None:
                result["first_accepted_edit_seconds"] = time.monotonic() - started
            stage = "state_write"
            write_json(directory / ("state-" + str(turn + 1) + ".json"), state)
            if update["complete"] and update["accepted_move"]:
                result["status"] = "completed"
                break
            history += ("\n\nYOUR PREVIOUS RESPONSE:\n" + response["answer"] +
                        "\n\nPUBLIC CHECKER FEEDBACK:\n" + update["feedback"] +
                        "\nReturn the next JSON response for your assigned arm. "
                        "No hidden behavioral grading has been supplied.")
        if interactive:
            stage = "suite_finish"
            result["grade"] = suite.finish(case["id"], state)
            if result["status"] == "running":
                result["status"] = "turn_budget_exhausted"
        stage = "grade_contract"
        if "grade" in result and (not isinstance(result["grade"], dict) or type(result["grade"].get("passed")) is not bool):
            raise ValueError("grader must return an object with boolean passed")
    except Exception as error:
        result["status"] = "harness_error"
        result["harness_errors"].append(error_details(stage, error))
    if "grade" not in result:
        result["grade"] = {"passed": False, "details": {"reason": result["status"]}}
    # Harness faults cannot become passes even if a partial/earlier grade was true.
    if result["harness_errors"]:
        result["status"] = "harness_error"
    result["passed"] = result["status"] == "completed" and isinstance(result["grade"], dict) and result["grade"].get("passed") is True
    result.update(elapsed_seconds=time.monotonic() - started, finished_at=stamp())
    if created:
        try:
            write_json(directory / "result.json", result)
        except Exception as error:
            result["status"], result["passed"] = "harness_error", False
            result["harness_errors"].append(error_details("trial_result_finalize", error))
    print(json.dumps({key: result[key] for key in ("provider", "id", "status", "passed", "elapsed_seconds")}), flush=True)
    return result


def run(root, cohort):
    manifest = verify(root, cohort)
    if (cohort / "run.json").exists():
        raise ValueError("run already launched; retain it rather than retrying outcomes")
    cases = json.loads((cohort / "cases.json").read_text())
    providers = manifest["providers"]
    scheduled = [(provider, case) for provider in providers for case in cases]
    intended = len(scheduled)
    started_at = stamp()
    write_json(cohort / "run.json", {"pid": os.getpid(), "started_at": stamp(),
                                   "status": "running", "intended_trials": intended})
    # Each family has its own two-worker queue; no family can consume the other's capacity.
    results, futures, run_errors = {}, {}, []
    def collect(future, provider, case):
        try:
            result = future.result()
            if (not isinstance(result, dict) or result.get("provider") != provider or
                    result.get("id") != case["id"] or type(result.get("passed")) is not bool or
                    not isinstance(result.get("status"), str)):
                raise ValueError("trial returned an invalid or mismatched result record")
        except Exception as error:
            result = failed_trial(case, provider, "future_result", error)
        results[(provider, case["id"])] = result
    try:
        with ExitStack() as stack:
            pools = {provider: stack.enter_context(ThreadPoolExecutor(max_workers=2)) for provider in providers}
            for provider, case in scheduled:
                try:
                    future = pools[provider].submit(trial, root, cohort, case, provider,
                                                    manifest["trial_timeout_seconds"], manifest["construction_max_turns"])
                    futures[future] = (provider, case)
                except Exception as error:
                    results[(provider, case["id"])] = failed_trial(case, provider, "trial_submit", error)
            for future in as_completed(futures):
                collect(future, *futures[future])
    except Exception as error:
        run_errors.append(error_details("cohort_dispatch", error))
        # ExitStack has drained any owned queues; recover their outcomes too.
        for future, (provider, case) in futures.items():
            if (provider, case["id"]) not in results:
                collect(future, provider, case)
        for provider, case in scheduled:
            if (provider, case["id"]) not in results:
                results[(provider, case["id"])] = failed_trial(case, provider, "cohort_dispatch", error)
    try:
        verify(root, cohort)
    except Exception as error:
        run_errors.append(error_details("post_run_verify", error))
    rows = sorted(results.values(), key=lambda row: (row["provider"], row["id"]))
    write_json(cohort / "results.json", rows)
    harness_errors = sum(row["status"] == "harness_error" for row in rows)
    write_json(cohort / "run.json", {"pid": os.getpid(), "started_at": started_at, "finished_at": stamp(),
                                   "status": "harness_error" if harness_errors or run_errors else "completed",
                                   "intended_trials": intended, "recorded_trials": len(rows),
                                   "passed_trials": sum(row["passed"] for row in rows),
                                   "harness_error_trials": harness_errors, "harness_errors": run_errors})
    return rows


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
