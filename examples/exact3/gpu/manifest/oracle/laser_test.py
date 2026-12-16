"""Require every selected test to finish on all three arms."""
import json
import os
from pathlib import Path
import subprocess
import sys

path = Path(sys.argv[1])
cmd = [os.environ["LASER"], "test", path, "--json", "--native-timeout-ms", "3600000"]
run = subprocess.run(cmd + sys.argv[2:], stdout=subprocess.PIPE)
path.with_suffix(".test.json").write_bytes(run.stdout)
if run.returncode:
    sys.stderr.buffer.write(run.stdout)
    run.check_returncode()
report = json.loads(run.stdout)
assert report["ok"] and not report["entry_errors"] and not report["fuel_exhausted"]
assert set(report["arms"]) == {"native-o3", "native-asan-ubsan", "pilot"}
entry, = report["entries"]
assert entry["status"] == "complete" and Path(entry["path"]).resolve() == path.resolve()
assert entry["tests"] and all(t["status"] == "passed" for t in entry["tests"])
print(f'{path.name} {report["passed"]}/{len(entry["tests"])} passed')
