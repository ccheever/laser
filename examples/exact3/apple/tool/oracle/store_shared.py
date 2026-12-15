"""Run the public store calls between separate K modules, including on Wasm."""
from collections import Counter
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import compiler_guard

root=Path(__file__).resolve().parents[1]
work=Path(os.environ["AT_WORK"]).resolve()/"shared"
env=os.environ.copy()
if env.get("AT_SDKROOT"):
    env["SDKROOT"]=env["AT_SDKROOT"]
files=["types.lsrk","shared/store_rows.lsrk","shared/store_tests.lsrk"]


def prepare(folder):
    folder.mkdir(exist_ok=True,parents=True)
    for name in files:
        shutil.copyfile(root/name,folder/Path(name).name)


def run(folder, args):
    p=subprocess.run(args,cwd=folder,env=env,capture_output=True,text=True)
    log=p.stdout+p.stderr
    if p.returncode:
        raise RuntimeError(log[:1200])
    return log


def native(folder):
    log=run(folder,[env["LASER"],"test","store_tests.lsrk"])
    if "3-arm parity" not in log or "2/2 passed" not in log:
        raise RuntimeError(log[:1200])
    return log


def verify():
    pin=compiler_guard.identity()
    prepare(work)
    (work/"native.log").write_text(native(work))
    cmd=[env["LASER"],"build","store_tests.lsrk","--release","--lean","--target=wasm32","-o","store.wasm"]
    log=run(work,cmd)
    (work/"wasm.log").write_text(log)
    a,n=map(int,re.search(r"LEAN (\d+)/(\d+)",log).groups())
    run(work,["node",root/"oracle/wasm.js","store.wasm","2"])
    compiler_guard.verify(pin)
    return dict(**pin,files={k:hashlib.sha256((root/k).read_bytes()).hexdigest() for k in files},
                native=2,wasm=2,wasm_lean=dict(approved=a,residual=n-a))


def sweep():
    output=work/"mutations.tsv"
    output.unlink(missing_ok=True)
    command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/store_shared.py once'
    cmd=["kmutate",files[1],"--root",".","--max","1000","--seed","1","--jobs","1","--out",output,"--run",command]
    status=subprocess.call(cmd,cwd=root)
    assert status in (0,1)
    rows=list(csv.DictReader(output.open(),delimiter="\t",quoting=csv.QUOTE_NONE))
    assert 0<len(rows)<1000 and all(x["result"] in ("refused","SURVIVED") for x in rows)
    reasons=list(csv.DictReader((root/"shared/mutation-survivors.tsv").open(),delimiter="\t",quoting=csv.QUOTE_NONE))
    def key(r):
        return tuple(r[k] for k in ("file","line","was","became"))
    actual=Counter(key(r) for r in rows if r["result"]=="SURVIVED")
    expected=Counter(key(r) for r in reasons if r["reason"].strip() and r["file"]==files[1])
    if actual!=expected:
        raise ValueError((actual-expected,expected-actual))
    return dict(seeded=len(rows),refused=len(rows)-sum(actual.values()),equivalent=sum(actual.values()))


if __name__=="__main__":
    if sys.argv[1:]==["once"]:
        with tempfile.TemporaryDirectory(dir=work) as tmp:
            prepare(Path(tmp))
            native(Path(tmp))
    else:
        pin=compiler_guard.identity()
        result=verify()
        if sys.argv[1:]==["sweep"]:
            result["kmutate"]=sweep()
            compiler_guard.verify(pin)
            (root/"shared/evidence.json").write_text(json.dumps(result,indent=2)+"\n")
        print(result)
