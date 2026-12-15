"""Replay the surface owner's committed portion independently."""
from pathlib import Path
import json
import os
import shutil
import subprocess
from sources import SURFACE, focused, implementation, read

tmp = Path(os.environ["TMPDIR"])
shutil.copyfile("types.lsrk", tmp / "types.lsrk")
for name in SURFACE:
    prior, cases = focused(name, read("oracle/vectors.txt"))
    path = tmp / f"{name}.lsrk"
    path.write_text(prior + read(implementation(name)) + cases)
    r = json.loads(subprocess.check_output([os.environ["LASER"], "test", path, "--json"]))
    assert r["ok"] and r["passed"] > 0 and len(r["arms"]) == 3
    print(name, r["passed"], r["arms"])
