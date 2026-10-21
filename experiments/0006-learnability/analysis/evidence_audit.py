"""Offline replay of the original cohort against its preserved frozen sources."""

import argparse
import hashlib
import importlib.util
import json
from pathlib import Path


def load(path, name):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def audit(cohort):
    manifest = json.loads((cohort / "manifest.json").read_text())
    frozen = cohort / "frozen-source"
    checks = []

    def record(label, passed):
        checks.append({"check": label, "passed": bool(passed)})

    for name, expected in manifest["source_sha256"].items():
        record("frozen-source/" + name, sha(frozen / name) == expected)
    record("cases-hash", sha(cohort / "cases.json") == manifest["cases_sha256"])
    cases = {case["id"]: case for case in json.loads((cohort / "cases.json").read_text())}
    suites = {name: load(frozen / name / "suite.py", name + "_audit")
              for name in ("semantics", "boundaries", "construction")}
    provider = load(frozen / "providers.py", "frozen_provider_audit")
    rows = json.loads((cohort / "results.json").read_text())
    keys = [(row["provider"], row["id"]) for row in rows]
    intended = {(name, case) for name in manifest["providers"] for case in cases}
    record("complete-unique-denominator", len(keys) == len(set(keys)) == len(intended) and set(keys) == intended)
    calls = 0
    for row in rows:
        case = cases[row["id"]]
        suite = suites[row["study"]]
        base = cohort / "trials" / row["provider"] / row["id"]
        prefix = row["provider"] + "/" + row["id"]
        record(prefix + "/case-metadata", all(row[key] == case[key] for key in ("id", "task", "study", "arm")))
        record(prefix + "/prompt-hash", row["prompt_sha256"] == hashlib.sha256(case["prompt"].encode()).hexdigest())
        interactive = row["study"] == "construction"
        state = suite.begin(row["id"]) if interactive else None
        history = case["prompt"]
        for index, turn in enumerate(row["turns"], 1):
            calls += 1
            directory = base / ("turn-" + str(index))
            receipt = json.loads((directory / "receipt.json").read_text())
            parsed = provider.parse_events((directory / "events.jsonl").read_text())
            answer = (directory / "answer.txt").read_text()
            record(prefix + f"/turn-{index}/raw-answer", answer == parsed["answer"])
            record(prefix + f"/turn-{index}/prompt-history", (directory / "prompt.txt").read_text() == history)
            expected_model = "claude-fable-5-1" if row["provider"] == "claude" else "grok-4.7"
            record(prefix + f"/turn-{index}/protocol", not parsed["tool_calls"] and not parsed["declared_tools"] and
                   not parsed["errors"] and parsed["models"] == [expected_model] and receipt["effort"] == "low" and
                   receipt["status"] == turn["status"] == "completed")
            if interactive:
                update = suite.step(row["id"], state, answer)
                state = update["state"]
                record(prefix + f"/turn-{index}/state-replay", state == json.loads((base / ("state-" + str(index) + ".json")).read_text()))
                record(prefix + f"/turn-{index}/public-feedback", all(turn[key] == update[key] for key in ("feedback", "complete", "accepted_move")))
                history += ("\n\nYOUR PREVIOUS RESPONSE:\n" + answer +
                            "\n\nPUBLIC CHECKER FEEDBACK:\n" + update["feedback"] +
                            "\nReturn the next JSON response for your assigned arm. "
                            "No hidden behavioral grading has been supplied.")
            else:
                grade = suite.grade(row["id"], answer)
        if interactive:
            grade = suite.finish(row["id"], state)
        record(prefix + "/grade-replay", grade == row["grade"])
        record(prefix + "/acceptance", row["passed"] == (row["status"] == "completed" and grade["passed"]))
    result = {"passed": all(check["passed"] for check in checks), "checks": checks,
              "trial_count": len(rows), "model_cli_invocations": calls,
              "passed_trials": sum(row["passed"] for row in rows),
              "source_sha256": sha(Path(__file__)), "results_sha256": sha(cohort / "results.json"),
              "scope": "offline frozen-source replay; no new model calls, no score changes"}
    (cohort / "evidence-audit.json").write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps({key: value for key, value in result.items() if key != "checks"}))
    print(json.dumps({"checks": len(checks), "failures": [check for check in checks if not check["passed"]]}))
    if not result["passed"]:
        raise SystemExit(1)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cohort", type=Path)
    audit(parser.parse_args().cohort.resolve())
