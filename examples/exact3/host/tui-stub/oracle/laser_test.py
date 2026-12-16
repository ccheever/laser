"""Only a complete test entry is evidence, including for a seeded fault."""
import json
from pathlib import Path


def report(output, *files, negative=False):
    data = json.loads(output)
    assert data["test_report_version"] == 2 and data["entry_errors"] == 0, data
    assert set(data["arms"]) == {"pilot", "native-o3", "native-asan-ubsan"}
    assert data["fuel_exhausted"] == 0
    entries = data["entries"]
    assert [Path(e["path"]) for e in entries] == list(map(Path, files))
    total = failed = 0
    for entry in entries:
        assert entry["status"] == "complete" and entry["error"] is None, entry
        assert entry["tests"] and not entry["fuel_exhausted"]
        for test in entry["tests"]:
            assert test["status"] in ("passed", "failed"), test
            total += 1
            failed += test["status"] == "failed"
    assert total == data["passed"] + data["failed"] and failed == data["failed"]
    assert (failed > 0) == negative and data["ok"] == (not negative), data
    return data
