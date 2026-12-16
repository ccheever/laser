"""Each named fault must build with Lean and fail an actual expected answer."""
import csv, hashlib, json, os, runpy, subprocess
from pathlib import Path

here=Path("roles/oracle")
sweep=runpy.run_path(str(here/"sweep.py"))
work=Path(os.environ["CARGO_TARGET_DIR"])/"roles-named"
result=here/"named.json"

def signature():
    return dict(sweep["identity"](), **{p.name:hashlib.sha256(p.read_bytes()).hexdigest()
            for p in (here/"faults.py",here/"mutations.tsv")})

def trial(body,tests,name):
    src=work/"trial.lsrk"
    wasm=work/"trial.wasm"
    src.write_text(body+"\n"+tests)
    cmd=[os.environ["LASER"],"build",src,"--lean","--target=wasm32","-o",wasm,"--json"]
    build=json.loads(subprocess.check_output(cmd))
    assert build["ok"] and build["verification_mode"]=="lean4"
    p=subprocess.run(["node","oracle/wasm.mjs",wasm],capture_output=True,text=True)
    if name is None:
        assert p.returncode==0 and json.loads(p.stdout),p.stderr
        return len(json.loads(p.stdout))
    if p.returncode==0: return None
    assert "ERR_ASSERTION" in p.stderr or "RuntimeError:" in p.stderr,p.stderr
    import re
    return re.search(r'laser_test_ks_\w+',p.stderr)[0]

def named():
    stamp=signature()
    if result.exists():
        data=json.loads(result.read_text())
        if data["hashes"]==stamp:
            assert data["refused"] and all(data["refused"].values())
            return data
    work.mkdir(exist_ok=True)
    runner=runpy.run_path(str(here/"run.py"))
    body,tests=runner["code"](),runner["tests"]()
    data=dict(hashes=stamp,command="python3 -B roles/oracle/faults.py",
              replay="$LASER build trial.lsrk --lean --target=wasm32 -o trial.wasm --json && node oracle/wasm.mjs trial.wasm",
              passed=trial(body,tests,None),refused={})
    for name,before,after in csv.reader((here/"mutations.tsv").read_text().splitlines(),delimiter="\t"):
        assert name not in data["refused"] and before!=after and body.count(before)==1,name
        found=trial(body.replace(before,after),tests,name)
        print(name,found,flush=True)
        data["refused"][name]=found
    assert all(data["refused"].values()),[n for n,v in data["refused"].items() if not v]
    assert signature()==stamp
    result.write_text(json.dumps(data,indent=2)+"\n")
    return data

if __name__=="__main__": named()
