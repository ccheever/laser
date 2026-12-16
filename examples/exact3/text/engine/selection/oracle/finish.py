"""Keep the producer build isolated from the group-only adapter libraries."""
import json
import os
from pathlib import Path
import subprocess
import sys

group=Path(__file__).resolve().parents[1]
path=group/"evidence.json"
data=json.loads(path.read_text())
assert data["ok"]
path.write_text('{"ok":false}\n')
root=Path(os.environ["TMPDIR"])/"combined"
root.mkdir(exist_ok=True)
env=dict(os.environ,TMPDIR=str(root),CARGO_TARGET_DIR=str(root/"target"))
subprocess.run([sys.executable,"oracle/combined.py"],env=env,check=True)
combined=json.loads((root/"combined.json").read_text())
assert combined["compiler"]==data["compiler_pin"]
assert combined["tests"]==data["rungs"]["3"]["tests"]
data["rungs"]["3"]["producer_build"]=combined
path.write_text(json.dumps(data,indent=2)+"\n")
