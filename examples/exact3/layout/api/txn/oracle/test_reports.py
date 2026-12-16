"""Validate the exact entry and every terminal test status in a v2 report."""
from pathlib import Path
import re

def complete(result,source):
    assert result["test_report_version"]==2 and result["entry_errors"]==0
    entry,=result["entries"]
    assert entry["status"]=="complete" and Path(entry["path"]).resolve()==source.resolve()
    tests=entry["tests"]
    expected=re.findall(r"^(?:pub )?fn (test_\w+)\(",source.read_text(),re.M)
    assert expected and sorted(t["name"] for t in tests)==sorted(expected)
    for status in ("passed","failed"):
        assert sum(t["status"]==status for t in tests)==result[status]
    assert result["passed"]+result["failed"]==len(expected)
    assert result["ok"]==(result["failed"]==0)
