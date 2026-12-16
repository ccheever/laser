"""Only a complete run of every requested file supplies differential evidence."""
import json


def checked(run, laser, path, *, failure=False, **kwargs):
    result = json.loads(run(laser, "test", path, "--target=native64",
                            "--native-timeout-ms", "3600000", "--json",
                            failure=failure, **kwargs))
    assert result["test_report_version"] == 2 and result["entry_errors"] == 0, result
    entry, = result["entries"]
    assert entry["path"] == path and entry["status"] == "complete", entry
    tests = entry["tests"]
    assert tests and all(t["status"] in ("passed", "failed") for t in tests), entry
    assert result["passed"] == sum(t["status"] == "passed" for t in tests), entry
    assert result["failed"] == sum(t["status"] == "failed" for t in tests), entry
    assert set(result["arms"]) == {"native-o3", "native-asan-ubsan", "pilot"}
    assert result["ok"] == (not failure) and bool(result["failed"]) == failure, result
    return result
