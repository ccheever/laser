"""An empty, rejected or invalidated entry cannot prove or disprove a change."""
from collections import Counter
from pathlib import Path


def complete(report, path):
    assert report["test_report_version"] == 2 and report["entry_errors"] == 0
    entry, = report["entries"]
    assert Path(entry["path"]).resolve() == Path(path).resolve()
    assert entry["status"] == "complete" and entry["error"] is None, entry
    statuses = Counter(t["status"] for t in entry["tests"])
    assert statuses and not (set(statuses) - {"passed", "failed"}), statuses
    assert statuses["passed"] == report["passed"] and statuses["failed"] == report["failed"]
    assert report["ok"] == (not report["failed"])
