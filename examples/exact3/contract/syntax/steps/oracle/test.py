"""Refuse incomplete runs even when a test file is intended to fail."""
import json
import os
from pathlib import Path
import subprocess
import sys

source = sys.argv[1]
negative = source in ("mutant.lsrk", "seedtests.lsrk")
run = subprocess.run([os.environ["LASER"], "test", source, "--json",
                      "--native-timeout-ms", "3600000", *sys.argv[2:]],
                     stdout=subprocess.PIPE)
Path(source + ".json").write_bytes(run.stdout)
report = json.loads(run.stdout)
assert report["test_report_version"] == 2 and not report["entry_errors"], run.stdout[:500]
assert report["arms"] == ["native-o3", "native-asan-ubsan", "pilot"]
entry, = report["entries"]
assert entry["path"] == source and entry["status"] == "complete", entry["status"]
tests = entry["tests"]
assert tests and all(t["status"] in ("passed", "failed") for t in tests)
failed = [t["name"] for t in tests if t["status"] == "failed"]
assert len(failed) == report["failed"] and len(tests) == report["passed"] + len(failed)
for name in failed:
    print(f"FAIL {name}: see {source}.json")
print(source, f"{report['passed']}/{len(tests)} passed")
assert (run.returncode, report["ok"], bool(failed)) == (
    int(negative), not negative, negative), run.stdout[:500]
