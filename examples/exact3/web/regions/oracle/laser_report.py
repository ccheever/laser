"""Validate a single Laser test entry and discard its temporary prefix."""
from pathlib import Path

def complete(report, source):
    assert report["test_report_version"]==2 and not report["entry_errors"],report.get("entry_errors")
    entry,=report["entries"]
    assert Path(entry["path"]).resolve()==source.resolve(),entry["path"]
    assert entry["status"]=="complete" and not entry["error"],entry["error"]
    assert not report["fuel_exhausted"] and not entry["fuel_exhausted"]
    tests=entry["tests"]
    for outcome in ("passed","failed"):
        assert sum(t["status"]==outcome for t in tests)==report[outcome]
    assert len(tests)==report["passed"]+report["failed"]>0
    entry["path"]=source.name
    return report
