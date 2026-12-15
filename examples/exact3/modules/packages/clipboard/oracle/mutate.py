"""Run independent faults on every local K file and check exact equivalence claims."""
import collections
import os
from pathlib import Path
import subprocess
import sys

work = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "clipboard_faults"
work.mkdir(exist_ok=True,parents=True)
env = dict(os.environ, TMPDIR=str(work))
command = 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; . oracle/sdk.sh; python3 -B oracle/fault.py'
allowed = collections.Counter()
for line in Path("mutation-survivors.tsv").read_text().splitlines()[1:]:
    file, number, old, new, reason = line.split("\t")
    assert reason.strip()
    allowed[file, number, old, new] += 1
rows = []
errors = []
for path in sorted(Path(".").glob("*.lsrk")):
    if sys.argv[1:] and path.stem not in sys.argv[1:]:
        continue
    print("Testing",path,flush=True)
    tsv = work / (path.stem+".tsv")
    tsv.unlink(missing_ok=True)
    r = subprocess.run(["kmutate",path.name,"--root",".","--max","40","--jobs","2",
                        "--seed","1","--run",command,"--out",tsv],env=env)
    assert r.returncode in (0,1) and tsv.exists(),path
    lines = tsv.read_text().splitlines()
    rows.extend(lines if not rows else lines[1:])
    for line in lines[1:]:
        file,number,_,old,new,result,*_ = line.split("\t")
        if result == "refused":
            continue
        key = file,number,old,new
        if result == "SURVIVED" and allowed[key]>0:
            allowed[key]-=1
        else:
            errors.append(line)
assert rows
if len(sys.argv)==1:
    Path("oracle/kmutate.tsv").write_text("\n".join(rows)+"\n")
assert not errors,errors
