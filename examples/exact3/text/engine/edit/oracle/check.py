"""Use the engine harness with the edit group's own committed oracle."""
from pathlib import Path
import sys
import subprocess
import os
import csv
import json

root = Path(__file__).resolve().parents[1]
sys.path.insert(0,str(root.parent/"oracle"))
import section
from fixed_tests import checked
section.test=checked
from run import scratch
import runpy
local_bench=runpy.run_path(str(root/"oracle/bench.py"))

mode = sys.argv[1] if len(sys.argv)>1 else "full"
if mode not in ("full","record","test","link","bench"):
    raise SystemExit("usage: ./check.sh [bench|record|test|link]")
if mode == "bench":
    local_bench["prepare_benchmark"]()
    local_bench["bench"]()
else:
    section.main("edit",mode)
if mode=="full":
    evidence = root / "evidence.json"
    data = json.loads(evidence.read_text())
    evidence.write_text('{"ok":false}\n')
    with (root.parent/"GROUPS.tsv").open() as f:
        paths=next(r["paths"] for r in csv.DictReader(f,delimiter="\t") if r["group"]=="edit")
    with (root/"coverage.csv").open() as f:
        claims=list(csv.DictReader(f))
    assert sorted(paths.split(","))==sorted(row["rust_path"] for row in claims)
    for row in claims:
        origin=Path(os.environ["RUST_TREE"])/row["rust_path"]
        assert origin.read_bytes().count(b"\n")==int(row["rust_lines"])
        assert all((root.parent/k).exists() for k in row["k_paths"].split())
    for name in data["rungs"]["2"]["vectors"]:
        assert (scratch/(name+".bin")).read_bytes()==(root/"oracle/vectors"/(name+".bin")).read_bytes(),name
    data["rungs"]["1"]["native_owners"]=json.loads((scratch/"edit_owner.json").read_text())
    dest=scratch/"combined"
    dest.mkdir(exist_ok=True)
    env=dict(os.environ,TMPDIR=str(dest),CARGO_TARGET_DIR=str(dest/"target"))
    subprocess.run([sys.executable,str(root/"oracle/combined.py")],env=env,check=True)
    joined=(dest/"combined.json").read_bytes()
    (root/"combined.json").write_bytes(joined)
    data["rungs"]["3"]["combined"]=json.loads(joined)
    from verify_sweeps import verify
    data["rungs"]["2"]["sweeps"]=verify()
    evidence.write_text(json.dumps(data,indent=2)+"\n")
