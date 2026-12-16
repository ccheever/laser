"""Run independent faults on every local K file and check exact equivalence claims."""
import collections
import json
import os
from samples import fingerprints, outcomes, receipt
from pathlib import Path
import subprocess
import sys

work = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "clipboard_faults"
work.mkdir(exist_ok=True,parents=True)
env = dict(os.environ, TMPDIR=str(work))
command = "python3 -B oracle/fault.py"
allowed = collections.Counter()
for line in Path("mutation-survivors.tsv").read_text().splitlines()[1:]:
    file, number, old, new, reason = line.split("\t")
    assert reason.strip()
    allowed[file, number, old, new] += 1
incremental = sys.argv[1:] == ["--changed"]
previous = {}
if incremental:
    previous = json.loads(Path("evidence.json").read_text())["rung2"]["kmutate"].get("by_file", {})
header, recorded = outcomes()
rows = [header]
errors = []
by_file = {}
refreshed = []
for path, inputs in fingerprints():
    if not incremental and sys.argv[1:] and path.stem not in sys.argv[1:]:
        continue
    old = previous.get(path.name)
    prior = recorded[path.name]
    if old and old == receipt(inputs, prior, old["compiler_pin"]):
        print("Keeping", path, old["compiler_pin"], flush=True)
        lines = [header, *prior]
        by_file[path.name] = old
    else:
        print("Testing", path, flush=True)
        tsv = work / (path.stem+".tsv")
        tsv.unlink(missing_ok=True)
        r = subprocess.run(["kmutate",path.name,"--root",".","--max","40","--jobs","2",
                            "--seed","1","--run",command,"--out",tsv],env=env)
        assert r.returncode in (0,1) and tsv.exists(),path
        lines = tsv.read_text().splitlines()
        assert lines[0] == header
        refreshed.append(path.name)
        by_file[path.name] = receipt(inputs, lines[1:], env["K_PIN"])
    rows.extend(lines[1:])
    for line in lines[1:]:
        file,number,_,old,new,result,*_ = line.split("\t")
        if result == "refused":
            continue
        key = file,number,old,new
        if result == "SURVIVED" and allowed[key]>0:
            allowed[key]-=1
        else:
            errors.append(line)
assert by_file and not errors,errors
if incremental or len(sys.argv)==1:
    (work / "samples.json").write_text(json.dumps(dict(by_file=by_file,refreshed=refreshed),indent=2)+"\n")
    (work / "kmutate.tsv").write_text("\n".join(rows)+"\n")
