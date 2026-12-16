"""Keep all generated files in the target directory, including the shared runner's output."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

root = Path.cwd()
s = Path(os.environ["S"])
copy = s / "checkout"
if copy.exists():
    shutil.rmtree(copy)
copy.mkdir()
for name in ["processor", "oracle", "shared"]:
    shutil.copytree(root.parent / name, copy / name, ignore=shutil.ignore_patterns("__pycache__"))
shutil.copyfile("../shared.lsrk", copy/"shared.lsrk")
work = copy / "processor"
env = os.environ.copy()
env.pop("RUST_TREE")
subprocess.run([sys.executable, "oracle/project.py"], cwd=work, env=env, check=True)
env["RUST_TREE"] = str(Path(os.environ["RUST_TREE"]).resolve())
subprocess.run([sys.executable, "../oracle/group.py"], cwd=work, env=env, check=True)
subprocess.run([sys.executable, "oracle/check.py", *sys.argv[1:]], cwd=work, env=env, check=True)
data = json.loads((work/"evidence.json").read_text())
data["standalone"] = json.loads((s/"standalone/evidence.json").read_text())
assert data["compiler"] == data["standalone"]["compiler"]
data["compiler"] = data["standalone"]["compiler"]
(s/"evidence.json").write_text(json.dumps(data, indent=2)+"\n")
print("Processor evidence", s/"evidence.json")
