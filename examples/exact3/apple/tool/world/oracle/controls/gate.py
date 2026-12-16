"""Accept only completed Cargo runs and same-pin stock failures by name."""
import json
import os
from pathlib import Path
import platform

def controls():
    apple = json.loads(Path("oracle/controls/results.json").read_text())
    dependents = json.loads(Path("oracle/controls/dependents.json").read_text())
    for document in (apple, dependents):
        if document["exact3_pin"] != os.environ["EXACT3_PIN"]:
            raise ValueError("stale stock control")
    stock = {"apple": apple, "macos": dependents["macos_stock"]}
    for name, record in stock.items():
        if (len(set(record["failures"])) != record["failed"] or
                record["status"] != (101 if record["failed"] else 0)):
            raise ValueError("incomplete stock control " + name)
    return stock

def compare(case, allowed):
    failures = set(case.get("failures", []))
    new = failures - set(allowed)
    if new:
        raise ValueError("new integration failures " + ", ".join(sorted(new)))
    if (case["status"] != (101 if failures else 0) or case["failed"] != len(failures)
            or not case["suites"] or not case["passed"] or case["incomplete"]
            or case.get("infrastructure_errors")):
        raise ValueError("incomplete or inconsistent integration result " + case["command"])
    return sorted(failures)

def verify(tests):
    stock = controls()
    results = {}
    for case in tests:
        name = case["name"]
        if name in results or name not in {"world", "plant", "macos", "apple"}:
            raise ValueError("unexpected suite " + name)
        if "skipped" in case:
            if platform.system() == "Darwin" or name == "world":
                raise ValueError("missing required suite " + name)
            results[name] = dict(skipped=case["skipped"])
            continue
        allowed = stock.get(name, {}).get("failures", [])
        results[name] = dict(matched_stock=compare(case, allowed))
        # Minimum observed outer reports and executed cases at this Exact3 pin.
        # A successful filter, skipped binary or extra ignore must not hide loss.
        if platform.system() == "Darwin":
            suites, ran = {"world": (1,23), "plant": (1,1), "macos": (14,128),
                           "apple": (69,652)}[name]
            if case["suites"] < suites or case["passed"] + case["failed"] < ran:
                raise ValueError("incomplete suite " + name)
    if len(results) != 4:
        raise ValueError("missing integration suite")
    return results

def self_test():
    names = controls()["apple"]["failures"]
    case = dict(status=101, suites=1, passed=1, failed=len(names), failures=names,
                command="gate control", incomplete=0)
    assert compare(case, names) == sorted(names)
    assert compare(dict(case, status=0, failed=0, failures=[]), names) == []
    for change in [dict(failures=names[1:] + ["new_failure"]),
                   dict(failed=len(names)+1, failures=names+["new_failure"]),
                   dict(status=1), dict(status=0), dict(suites=0), dict(incomplete=1),
                   dict(failures=[]), dict(passed=0), dict(infrastructure_errors=["build failed"])]:
        try:
            compare(dict(case, **change), names)
        except ValueError:
            continue
        raise AssertionError("gate accepted " + repr(change))

if __name__ == "__main__":
    self_test()
