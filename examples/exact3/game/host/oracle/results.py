"""Require every selected test and each native arm in the v2 report."""
from pathlib import Path
import json
import re
import sys


def parity(name):
    path = name + ".lsrk"
    data = json.loads(Path(name + ".json").read_text())
    assert data["test_report_version"] == 2 and data["ok"]
    assert not data["entry_errors"] and not data["failed"] and not data["fuel_exhausted"]
    assert set(data["arms"]) == {"native-o3", "native-asan-ubsan", "pilot"}
    entry, = data["entries"]
    assert entry["path"] == path and entry["status"] == "complete"
    tests = re.findall(r"^(?:pub )?fn (test_\w+)\(", Path(path).read_text(), re.M)
    assert tests and sorted(tests) == sorted(t["name"] for t in entry["tests"])
    assert all(t["status"] == "passed" for t in entry["tests"])
    assert data["passed"] == len(tests)
    return len(tests)


if __name__ == "__main__":
    for name in sys.argv[1:]:
        print(name, parity(name), "tests passed on all three arms")
