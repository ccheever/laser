"""Build each sibling contract with the same K runner on native and Wasm.

'seam' only reuses proofs for byte-identical inputs on the same host.
The normal check replays all of them. A weakened edit precondition is
challenged by a separate invalid-call probe before and after the edit.
"""
import csv
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
sys.path.insert(0, str(Path("oracle").resolve()))
from laser_test import report as test_report

shared=Path("shared")
tmp=Path(os.environ["CARGO_TARGET_DIR"])/"tui"/"contracts"
laser=os.environ["LASER"]
pin=os.environ["K_PIN"]
report=shared/"contracts.json"
env=dict(compiler=pin,rust=os.environ["EXACT3_PIN"],host=platform.platform(),
         rustc=subprocess.check_output(["rustc","--version"],text=True).strip())
catalog=shared/"catalog.tsv"

def files(key):
    return [Path("types.lsrk"),shared/"text.lsrk",shared/f"{key}.lsrk",shared/"tests"/f"{key}_test.lsrk"]

def stage(key,folder):
    folder.mkdir(exist_ok=True,parents=True)
    for p in files(key):
        shutil.copyfile(p,folder/p.name)
    shutil.copyfile("oracle/wasm.js",folder/"wasm.js")
    if key!="artifact":
        text=(folder/f"{key}_test.lsrk").read_text()
        first=text.split("pub fn test_")[0].splitlines()
        imports=[]
        for line in first:
            names=line.partition(" import ")[2].split(", ")
            if not names[0]:continue
            keep=[n for n in names if not n.endswith(("_create","_find","_request")) and n!="TuiRequest"]
            if keep:imports.append(line.partition(" import ")[0]+" import "+", ".join(keep))
        args=[line for line in text.splitlines() if line.startswith(("\tvar rows:","\tvar item="))][:2]
        trap="\n".join(imports+["pub fn test_tui_edge() -> bool:","\tfacets fuel"]+args+
                       [f"\treturn tui_{key}_edit(edit rows:,slot: 0,item:)",""])
        (folder/"invalid.lsrk").write_text(trap)

def boundary(d,expect):
    p=subprocess.run([laser,"test","invalid.lsrk","--json"],cwd=d,text=True,capture_output=True)
    assert p.returncode==1,p.stderr
    result=test_report(p.stdout,"invalid.lsrk",negative=True)
    failure,=result["failures"]
    status=4 if expect=="ContractViolation" else 1
    assert failure["test"]=="test_tui_edge" and expect in failure["pilot"],failure
    assert all(failure[arm]==f"test_tui_edge {status} 0" for arm in ("native-o3","native-asan-ubsan")), failure

def samples(key,rows,d):
    assert rows
    killed=0
    for row in rows:
        if row["result"]=="refused":continue
        assert (row["result"],row["was"],row["became"])==("SURVIVED","<","<="),row
        path=d/f"{key}.lsrk"
        text=path.read_text()
        assert text.splitlines()[int(row["line"])-1].strip()=="requires slot<rows.len"
        assert text.count("requires slot<rows.len")==1
        boundary(d,"ContractViolation")
        try:
            path.write_text(text.replace("requires slot<rows.len","requires slot<=rows.len"))
            boundary(d,"Bounds")
            killed+=1
        finally:
            path.write_text(text)
    return killed

def renew(key):
    d=tmp/("sweep-"+key)
    stage(key,d)
    dest=d/"trials.tsv"
    dest.unlink(missing_ok=True)
    cmd='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; "$LASER" test '+key+'_test.lsrk'
    p=subprocess.run(["kmutate",key+".lsrk","--root",".","--run",cmd,"--out",dest],cwd=d)
    assert p.returncode in (0,1)
    rows=list(csv.DictReader(dest.open(),delimiter="\t"))
    samples(key,rows,d)
    with (shared/"samples"/(key+".tsv")).open("w") as f:
        writer=csv.DictWriter(f,"file line class was became result".split(),delimiter="\t",lineterminator="\n",extrasaction="ignore")
        writer.writeheader()
        writer.writerows(rows)

def run(key):
    d=tmp/key
    stage(key,d)
    commands=[]
    def execute(*args):
        commands.append(" ".join(str(a).replace(laser,"laser") for a in args))
        return subprocess.check_output(args,cwd=d,text=True)
    test=key+"_test.lsrk"
    r=test_report(execute(laser,"test",test,"--json"), test)
    assert r["ok"] and r["passed"]>0 and not r["fuel_exhausted"]
    assert set(r["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    wasm=json.loads(execute(laser,"build",test,"--release","--lean","--target=wasm32","-o","run.wasm","--json"))
    n=int(execute("node","wasm.js","run.wasm"))
    assert n==r["passed"] and wasm["ok"]
    rows=list(csv.DictReader((shared/"samples"/(key+".tsv")).open(),delimiter="\t"))
    extra=samples(key,rows,d)
    if extra:commands.extend(["laser test invalid.lsrk --json (requires)","laser test invalid.lsrk --json (weakened requires)"])
    return dict(commands=commands,arms=r["arms"],per_arm=n,wasm=n,mutations=len(rows),
                boundary_refusals=extra,approved=wasm["lean_approved"],residual=wasm["lean_total"]-wasm["lean_approved"])

def verify(incremental=False):
    data=dict(**env,checks={})
    prior={}
    if incremental and report.is_file():
        previous=json.loads(report.read_text())
        if all(previous.get(k)==v for k,v in env.items()):
            prior=previous["checks"]
    if not catalog.exists():return {}
    seams={r["seam"]:r for r in csv.DictReader(open("SEAMS.tsv"),delimiter="\t")}
    for row in csv.DictReader(catalog.open(),delimiter="\t"):
        key=row["module"]
        assert key not in data["checks"] and seams[row["seam"]]["state"] in ("published","adopted")
        h=hashlib.sha256()
        for p in files(key)+[shared/"samples"/(key+".tsv"),Path(__file__),Path("oracle/wasm.js")]:
            h.update(hashlib.sha256(p.read_bytes()).digest())
        identity=h.hexdigest()
        result=prior.get(key)
        if not result or result["inputs"]!=identity:
            result=dict(inputs=identity,**run(key))
            print(key,result["per_arm"],result["wasm"],flush=True)
        data["checks"][key]=result
    report.write_text(json.dumps(data,indent=2)+"\n")
    return data["checks"]

if __name__=="__main__":
    if len(sys.argv)>1 and sys.argv[1]=="mutate":
        for key in sys.argv[2:]:renew(key)
    else:
        verify(sys.argv[1:]==["seam"])
