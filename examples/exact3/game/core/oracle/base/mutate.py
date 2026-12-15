"""Reject each single edit by a failing test, never a build error."""
import os
from pathlib import Path
import subprocess
import sys

edits = [
    ("span", "span.count<=limit-first", "span.count<limit-first"),
    ("phase", "bits>65535", "bits>65536"),
    ("late", "tick: at.value", "tick: clock.tick"),
    ("clock", "tick: clock.tick", "tick: 0"),
]
source = Path("tests.lsrk").read_text()
failed = []
for name, original, changed in edits:
    assert source.count(original) == 1, original
    path = Path(name + ".lsrk")
    path.write_text(source.replace(original, changed))
    trial = subprocess.run([os.environ["LASER"], "test", str(path), "--target=native64"],
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    Path(name + ".log").write_text(trial.stdout)
    if trial.returncode == 0 or "FAIL test_gc_" not in trial.stdout:
        print(name, trial.stdout)
        failed.append(name)
if failed:
    sys.exit(f"surviving or invalid mutations: {failed}")
print(f"rejected {len(edits)} mutations")
