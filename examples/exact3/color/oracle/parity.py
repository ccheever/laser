"""Check every test selected for the single joined K replay, including mutants."""
import json
import re


def inspect(path, log):
    report = json.loads(log)
    assert report["test_report_version"] == 2
    assert report["arms"] == ["native-o3", "native-asan-ubsan", "pilot"]
    assert report["entry_errors"] == report["fuel_exhausted"] == 0
    entry, = report["entries"]
    assert entry["path"] == str(path) and entry["status"] == "complete"
    assert entry["error"] is None and not entry["imported_tests"]
    expected = re.findall(r"^(?:pub )?fn (test_\w+)\(", path.read_text(), re.M)
    tests = entry["tests"]
    assert expected and sorted(t["name"] for t in tests) == sorted(expected)
    assert report["passed"] == sum(t["status"] == "passed" for t in tests)
    assert report["failed"] == sum(t["status"] == "failed" for t in tests)
    assert report["failed"] == len(report["failures"])
    assert report["passed"] + report["failed"] == len(tests)
    assert report["ok"] == (report["failed"] == 0)
    return report
