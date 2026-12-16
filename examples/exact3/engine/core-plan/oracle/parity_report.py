"""Require a completed three-arm result for every requested test on compiler 3214567e."""
from collections import Counter
import json
from pathlib import Path
import re


def command(laser, path):
    return [laser, "test", str(path), "--json", "--native-timeout-ms", "3600000"]


def counts(output, status, cwd, path):
    report = json.loads(output)
    if report["test_report_version"] != 2 or report["entry_errors"]:
        raise ValueError(f"{path} has incomplete entries {output[-600:]}")
    entry, = report["entries"]
    if entry["path"] != str(path) or entry["status"] != "complete" or entry["error"] is not None:
        raise ValueError(f"{path} was not run to completion")
    source = (Path(cwd) / path).read_text()
    expected = Counter(re.findall(r"^(?:pub )?fn (test_\w+)\(", source, re.M))
    actual = Counter(t["name"] for t in entry["tests"])
    if not expected or actual != expected:
        raise ValueError(f"{path} test selection missing {expected-actual}, extra {actual-expected}")
    states = Counter(t["status"] for t in entry["tests"])
    passed, failed = states["passed"], states["failed"]
    if (passed + failed != len(entry["tests"]) or passed != report["passed"]
            or failed != report["failed"] or report["ok"] != (failed == 0)
            or status != int(failed != 0)):
        raise ValueError(f"{path} inconsistent test outcomes {states}, exit {status}")
    return passed, passed + failed
