"""Check that Laser actually ran the selected file on every requested arm."""
from pathlib import Path


def completed(report, path, *, negative=False):
    assert report["test_report_version"] == 2 and report["entry_errors"] == 0
    entry, = report["entries"]
    assert Path(entry["path"]).resolve() == Path(path).resolve()
    assert entry["status"] == "complete" and entry["error"] is None, entry
    assert set(report["arms"]) == {"native-o3", "native-asan-ubsan", "pilot"}
    statuses = [case["status"] for case in entry["tests"]]
    assert statuses and set(statuses) <= {"passed", "failed"}, statuses
    assert report["passed"] == statuses.count("passed")
    assert report["failed"] == statuses.count("failed")
    assert report["ok"] == (not negative) and (report["failed"] > 0) == negative
