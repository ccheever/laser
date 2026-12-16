"""Require complete Laser test entries, including for an expected failure."""
import os

TIMEOUT=["--native-timeout-ms","3600000"]


def complete(result,*paths):
    assert result["test_report_version"]==2 and not result["entry_errors"],result
    entries=result["entries"]
    assert [e["path"] for e in entries]==[os.fspath(p) for p in paths],entries
    counts={"passed":0,"failed":0}
    for entry in entries:
        assert entry["status"]=="complete" and entry["error"] is None,entry
        assert entry["tests"],entry
        for test in entry["tests"]:
            counts[test["status"]]+=1
    assert all(result[key]==value for key,value in counts.items()),result
    assert result["ok"]==(counts["failed"]==0),result
    return result
