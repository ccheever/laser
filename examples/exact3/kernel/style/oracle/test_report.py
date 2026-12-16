"""Require a finished test report even when deliberately testing a fault."""
from pathlib import Path


def complete(report, paths, refused=False):
    assert report["test_report_version"] == 2, report.get("test_report_version")
    entries = report["entries"]
    assert [Path(e["path"]).resolve() for e in entries] == [Path(p).resolve() for p in paths]
    passed = failed = 0
    for entry in entries:
        if entry["status"] != "complete" or entry["error"] is not None:
            raise RuntimeError(f'{entry["path"]} {entry["status"]} {entry["error"]}')
        assert entry["tests"], entry["path"]
        for test in entry["tests"]:
            assert test["status"] in ("passed", "failed"), (entry["path"], test)
            passed += test["status"] == "passed"
            failed += test["status"] == "failed"
    assert report["entry_errors"] == 0
    assert (passed, failed) == (report["passed"], report["failed"]), paths
    assert report["ok"] == (failed == 0) and (failed > 0) == refused, paths
