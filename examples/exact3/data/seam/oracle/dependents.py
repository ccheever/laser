"""Exercise two more direct seam dependents on the same integrated archive."""
import json
import os
from pathlib import Path
import re
import shlex
import subprocess

work = Path(os.environ["TMPDIR"])
os.environ["CARGO_TARGET_DIR"]=str(work/"overlay-target")
evidence = work/"evidence.json"
data = json.loads(evidence.read_text())
evidence.unlink()
cmd = ["cargo", "test", "--target-dir", os.environ["CARGO_TARGET_DIR"], "--offline", "--locked",
       "--manifest-path", str(work / "integrated/Cargo.toml"),
       "-p", "caltrain-data", "-p", "exact-plan-analysis"]
os.environ["SEAM_TRACE"]=str(work/"trace")
result = subprocess.run(cmd, text=True, capture_output=True)
counts = [int(n) for n in re.findall(r"test result: ok\. (\d+) passed", result.stdout)]
if result.returncode or counts != [5, 28, 0, 0]:
    print(result.stdout, result.stderr)
    raise SystemExit("Additional dependent tests failed")
data["commands"].append(shlex.join(cmd).replace(str(work), "$TMPDIR"))
data["rung3"]["additional_dependents"] = dict(packages=["caltrain-data", "exact-plan-analysis"], counts=counts)
# Report the executed subset separately from the installed overlay.
r=data["rung3"]
edges={}
for f in (work/"trace").iterdir():
    index,abi=f.name.split("-",1)
    edges.setdefault(int(index),set()).add(abi)
ids=set(edges)
assert ids, "No K returns observed in the overlay"
r["replacements"]=[name for i,name in enumerate(r["installed"]) if i in ids]
r["not_observed"]=[name for i,name in enumerate(r["installed"]) if i not in ids]
assert len(r["replacements"])==len(ids)
missing=set(Path("oracle/observed.txt").read_text().splitlines())-set(r["replacements"])
assert not missing, sorted(missing)
assert not r["not_observed"], r["not_observed"]
required=dict(line.split("\t") for line in Path("oracle/edges.tsv").read_text().splitlines())
assert set(required)==set(r["installed"])
r["abi_edges"]={}
for i,method in enumerate(r["installed"]):
    expected=set(required[method].split())
    assert expected and "seam_table_size" not in expected
    def covers(observed):
        return expected<=observed
    assert covers(edges[i]),(method,expected-edges[i],edges[i])
    # The edge check must also reject an instrumented early return and
    # a dummy K call followed by a Rust implementation for each method.
    assert not covers(set()) and not covers({"seam_table_size"}),method
    r["abi_edges"][method]=sorted(edges[i])
import csv
with open("coverage.csv") as f:
    for row in csv.DictReader(f):
        if row["kind"]=="src" and row["rung"]=="3":
            prefix=row["rust_path"].removeprefix("data/seam/src/").removesuffix(".rs")+"/"
            assert any(x.startswith(prefix) for x in r["replacements"]),prefix
print("Observed K return inside",len(ids),"of",len(r["installed"]),"installed methods")
evidence.write_text(json.dumps(data, indent=2) + "\n")
print("Additional dependents", counts)
