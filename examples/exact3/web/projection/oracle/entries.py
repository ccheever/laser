"""Require an executed entry even in a deliberately failing mutation run."""
from pathlib import Path

def complete(report,src):
    assert report["test_report_version"]==2 and not report["entry_errors"]
    entry,=report["entries"]
    assert Path(entry["path"]).resolve()==src.resolve()
    assert entry["status"]=="complete",entry.get("error")
    tests=entry["tests"]
    assert len(tests)==report["passed"]+report["failed"]>0
    assert all(row["status"] in ("passed","failed") for row in tests)
