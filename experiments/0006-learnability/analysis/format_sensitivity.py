"""Post-hoc terminal-JSON sensitivity; never changes primary trial scores.

This diagnostic was chosen after seeing early format failures in cohort-1.
It tests one deterministic extraction on every one-shot cell, not retries.
"""

import argparse
import hashlib
import importlib.util
import json
from pathlib import Path


def terminal_json(text):
    """Take the first object only if it is the sole terminal JSON object.

    Allows preceding prose and a trailing Markdown closing fence. Does not
    change any JSON value, choose among alternative objects, or repair syntax.
    """
    start = text.find("{")
    if start < 0:
        return None
    try:
        value, end = json.JSONDecoder().raw_decode(text[start:])
    except (ValueError, RecursionError):
        return None
    if type(value) is not dict or text[start + end:].strip() not in ("", "```"):
        return None
    return text[start:start + end]


def load_suite(root, study):
    spec = importlib.util.spec_from_file_location(study + "_sensitivity", root / study / "suite.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def analyze(cohort):
    root = cohort / "frozen-source"
    rows = json.loads((cohort / "results.json").read_text())
    controls = [
        (terminal_json('explanation\n{"out":[1]}') == '{"out":[1]}'),
        (terminal_json('```json\n{"out":[1]}\n```') == '{"out":[1]}'),
        (terminal_json('{"out":[1]} {"out":[2]}') is None),
        (terminal_json('{"out":[1]} trailing prose') is None),
        (terminal_json('{bad json}') is None),
    ]
    if not all(controls):
        raise ValueError("extraction controls failed")
    analyzed = []
    for row in rows:
        if row["study"] == "construction":
            continue
        answer = (cohort / "trials" / row["provider"] / row["id"] / "turn-1" / "answer.txt").read_text()
        try:
            json.loads(answer)
            strict_json = True
        except (ValueError, RecursionError):
            strict_json = False
        extracted = terminal_json(answer)
        grade = load_suite(root, row["study"]).grade(row["id"], extracted if extracted is not None else answer)
        analyzed.append({key: row[key] for key in ("provider", "id", "study", "arm", "task", "passed")})
        analyzed[-1].update(strict_json=strict_json, extracted=extracted is not None and extracted != answer,
                            sensitivity_passed=row["status"] == "completed" and grade["passed"],
                            sensitivity_grade=grade)
    groups = []
    for provider, study, arm in sorted({(row["provider"], row["study"], row["arm"]) for row in analyzed}):
        group = [row for row in analyzed if (row["provider"], row["study"], row["arm"]) == (provider, study, arm)]
        groups.append({"provider": provider, "study": study, "arm": arm, "n": len(group),
                       "primary_passed": sum(row["passed"] for row in group),
                       "invalid_json": sum(not row["strict_json"] for row in group),
                       "sensitivity_passed": sum(row["sensitivity_passed"] for row in group)})
    result = {"analysis": "post-hoc deterministic terminal JSON extraction; primary scores unchanged",
              "source_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
              "results_sha256": hashlib.sha256((cohort / "results.json").read_bytes()).hexdigest(),
              "controls_passed": all(controls), "groups": groups, "rows": analyzed}
    (cohort / "format-sensitivity.json").write_text(json.dumps(result, indent=2) + "\n")
    for group in groups:
        print(json.dumps(group))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cohort", type=Path)
    analyze(parser.parse_args().cohort.resolve())
