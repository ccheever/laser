"""Require Update 7 to run each requested test, including in negative controls."""
import json
from collections import Counter
import re


def report(process, path, source, reject=False):
    assert process.returncode == int(reject), (path, process.returncode, process.stdout[-1200:])
    data = json.loads(process.stdout)
    assert data["test_report_version"] == 2 and data["entry_errors"] == 0
    assert data["ok"] == (not reject) and bool(data["failed"]) == reject
    assert set(data["arms"]) == {"native-o3", "native-asan-ubsan", "pilot"}
    entry, = data.pop("entries")
    assert entry["path"] == str(path) and entry["status"] == "complete"
    names = re.findall(r"^(?:pub )?fn (test_\w+)\(",source,re.M)
    tests = entry["tests"]
    assert names and Counter(names) == Counter(t["name"] for t in tests)
    assert Counter(t["status"] for t in tests) == +Counter(passed=data["passed"],failed=data["failed"])
    assert data["failed"] + data["passed"] == len(names)
    del data["elapsed_ms"]
    data["entries"] = [dict(path=str(path),status="complete",tests=len(names))]
    return data
