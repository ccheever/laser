"""Accept a complete entry for the requested file in the v2 test report."""
from pathlib import Path


def complete(report, source, mutation=False):
    assert report["test_report_version"] == 2 and not report["entry_errors"], report
    entry, = report["entries"]
    assert Path(entry["path"]) == Path(source), (entry["path"], source)
    assert entry["status"] == "complete", (source, entry["status"], entry.get("error"))
    tests = entry["tests"]
    assert tests and all(t["status"] in ("passed", "failed") for t in tests), source
    assert report["passed"] == sum(t["status"] == "passed" for t in tests)
    assert report["failed"] == sum(t["status"] == "failed" for t in tests)
    if mutation:
        assert not report["ok"] and report["failed"] > 0, source
    else:
        assert report["ok"] and not report["failed"], source
    return report
