"""Reject incomplete Laser v2 results, including invalidated negative controls."""
from pathlib import Path

def check(result, path, *, fault=False):
    assert result["test_report_version"] == 2
    assert result["entry_errors"] == 0 and len(result["entries"]) == 1, result["entries"]
    entry = result["entries"][0]
    assert Path(entry["path"]) == Path(path) and entry["status"] == "complete", entry
    statuses = [test["status"] for test in entry["tests"]]
    assert statuses and set(statuses) <= {"passed", "failed"}
    assert result["passed"] == statuses.count("passed")
    assert result["failed"] == statuses.count("failed")
    assert result["ok"] == (not fault) and (result["failed"] > 0) == fault
    assert result["arms"] == ["native-o3","native-asan-ubsan","pilot"]
    return result
