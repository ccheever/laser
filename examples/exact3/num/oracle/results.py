"""Validate the one joined entry supplied to each laser test invocation."""
from pathlib import Path
import json
import re
import sys


def complete(path, report):
    assert report["test_report_version"] == 2
    assert not report["entry_errors"]
    entry, = report["entries"]
    assert Path(entry["path"]).resolve() == path.resolve() and entry["status"] == "complete"
    names = re.findall(rb"^(?:pub )?fn (test_\w+)\(", path.read_bytes(), re.M)
    assert sorted(n.decode() for n in names) == sorted(t["name"] for t in entry["tests"])
    assert all(t["status"] in ("passed", "failed") for t in entry["tests"])
    assert report["passed"] + report["failed"] == len(names) > 0
    assert report["arms"] == ["native-o3", "native-asan-ubsan", "pilot"]
    return entry["tests"]


def validate(path, report):
    tests = complete(path, report)
    assert report["ok"] and not report["failed"] and not report["fuel_exhausted"]
    assert all(t["status"] == "passed" for t in tests)
    return len(tests)


if __name__ == "__main__":
    count = validate(Path(sys.argv[1]), json.loads(Path(sys.argv[2]).read_text()))
    print(f"{sys.argv[1]}: {count}/{count} passed on three arms")
