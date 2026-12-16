"""Require a completed three-arm run for every named K file, even for seeded failures."""
import json
import os
from pathlib import Path
import subprocess
import sys


def complete(report, paths, code, expect_failure):
    if report.get("test_report_version") != 2 or report["entry_errors"]:
        raise RuntimeError(("K test entry error", report.get("entries")))
    entries = report["entries"]
    if [Path(e["path"]).resolve() for e in entries] != [Path(p).resolve() for p in paths]:
        raise RuntimeError(("unexpected K test entry paths", paths, [e["path"] for e in entries]))
    passed = failed = 0
    for entry in entries:
        if entry["status"] != "complete" or entry["error"] or not entry["tests"]:
            raise RuntimeError((entry["path"], entry["status"], entry["error"]))
        for test in entry["tests"]:
            if test["status"] == "passed":
                passed += 1
            elif test["status"] == "failed":
                failed += 1
            else:
                raise RuntimeError((entry["path"], test))
    if (passed, failed) != (report["passed"], report["failed"]):
        raise RuntimeError(("inconsistent K test counts", passed, failed))
    if set(report["arms"]) != {"native-o3", "native-asan-ubsan", "pilot"} or report["fuel_exhausted"]:
        raise RuntimeError(("incomplete K test arms", report["arms"], report["fuel_exhausted"]))
    if code != int(expect_failure) or report["ok"] == expect_failure or bool(failed) != expect_failure:
        raise RuntimeError(("unexpected K test result", paths, code, passed, failed, report["failures"][:3]))
    return report


def laser_test(*paths, expect_failure=False, fuel=None):
    cmd = [os.environ["LASER"], "test", *paths, "--target=native64",
           "--native-timeout-ms", "3600000", "--json"]
    if fuel is not None:
        cmd.extend(["--pilot-fuel", str(fuel)])
    result = subprocess.run(cmd, capture_output=True, text=True)
    if not result.stdout:
        raise RuntimeError((paths, result.returncode, result.stderr))
    return complete(json.loads(result.stdout), paths, result.returncode, expect_failure)


if __name__ == "__main__":
    print(json.dumps(laser_test(*sys.argv[1:])))
