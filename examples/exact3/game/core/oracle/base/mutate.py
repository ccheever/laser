"""Reject each single edit by a failing test, never a build error."""
import os
from pathlib import Path
import subprocess
import sys

edits = [
    ("mix", "x>>30", "x>>29"),
    ("index", "word: as_u64(index)", "word: 0"),
    ("fnv", "0x100000001b3", "0x100000001b5"),
    ("entity", "as_u64(entity.generation)<<32", "as_u64(entity.generation)<<31"),
    ("numeric", "GcRollKey(kind: 2,", "GcRollKey(kind: 1,"),
    ("text", "GcRollKey(kind: 3,", "GcRollKey(kind: 2,"),
    ("custom", "GcRollKey(kind:, value:)", "GcRollKey(kind: 3, value:)"),
    ("id", "0x14819e0325ef024d", "0x14819e0325ef024e"),
    ("utf8", "high=159", "high=160"),
    ("selector", "selector!=0", "selector==0"),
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
