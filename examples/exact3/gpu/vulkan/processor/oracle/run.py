"""Keep all generated files in the target directory, including the shared runner's output."""
import csv
import json
import re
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
with (work/"coverage.csv").open() as handle:
    rows = list(csv.DictReader(handle))
counts = {row["rust_path"]: (Path(env["RUST_TREE"]) / row["rust_path"]).read_bytes().count(b"\n")
          for row in rows}
assert len(counts) == len(rows) and all(counts[row["rust_path"]] == int(row["rust_lines"]) for row in rows)
data["rust_lines"] = counts
symbols = sorted(name for path in work.glob("*.lsrk")
                 for name in re.findall(r"@export_abi\npub fn (gv_\w+)", path.read_text()))
typed = data["observations"]
skipped = data["native"]["bypasses_refused"] + typed["native"]["bypasses_refused"]
damaged = typed["suite"]["damaged_results_refused"]
assert symbols and sorted(skipped) == symbols == sorted(damaged)
data["controls"] = dict(entries=len(symbols), skips_refused=len(skipped), corruptions_refused=len(damaged))
with (work/"mutation-survivors.tsv").open() as handle:
    listed = [[row[k] for k in ("line", "was", "became")] + ["SURVIVED", row["source"]]
              for row in csv.DictReader(handle, delimiter="\t")
              if row["file"] == "processor.lsrk" and row["reason"].strip()]
assert listed == data["mutations"]["equivalent"]
(s/"evidence.json").write_text(json.dumps(data, indent=2)+"\n")
print("Processor evidence", s/"evidence.json")
