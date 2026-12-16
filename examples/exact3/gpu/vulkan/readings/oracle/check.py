"""Keep the lead's group runner and extend it with the readings checks."""
import json
import csv
from pathlib import Path
import sys

sys.path.insert(0, str(Path("../oracle").resolve()))
import group

if sys.version_info < (3, 10):
    def paired(a, b, *, strict=False):
        if strict and len(a) != len(b):
            raise ValueError("unequal numbers of call names and vectors")
        return zip(a, b)
    group.zip = paired

import judge
import flow
import join
saved = Path("evidence.json")
old = json.loads(saved.read_text()) if saved.exists() else {}
group.main()
data = json.loads(saved.read_text()) if group.mode!="test" else {}
if old and group.mode!="test":
    saved.write_text(json.dumps(old,indent=2)+"\n")
data["joined"] = join.build()
data["cache"] = flow.cache(old.get("cache",{}))
data["launch"] = flow.launches(old.get("launch",{}))
data["frames"] = flow.frames(old.get("frames",{}))
data["attempt"] = flow.attempts(old.get("attempt",{}))
data["admission"] = judge.check()
data["commands"] = group.commands
with Path("coverage.csv").open() as f:
    rows = list(csv.DictReader(f))
with Path("../GROUPS.tsv").open() as f:
    paths = next(r["paths"] for r in csv.DictReader(f,delimiter="\t") if r["group"]=="readings").split(",")
assert sorted(paths)==sorted(r["rust_path"] for r in rows)
for row in rows:
    assert len((group.rust/row["rust_path"]).read_bytes().splitlines())==int(row["rust_lines"])
    assert all(Path(p).is_file() for p in row["k_paths"].split())
data["coverage"] = {}
for rung in range(4):
    lengths = [int(r["rust_lines"]) for r in rows if int(r["rung"])==rung]
    data["coverage"][rung] = dict(files=len(lengths),lines=sum(lengths))
if group.mode!="test":
    saved.write_text(json.dumps(data,indent=2)+"\n")
