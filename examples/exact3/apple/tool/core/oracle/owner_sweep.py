"""Only the changed unit is mutated. All inputs to both stages are pinned."""
from pathlib import Path
import csv, hashlib, json, os, shutil, subprocess, sys

def digest(data):
    return hashlib.sha256(data).hexdigest()

def recorded(body,suite,extra,pin,work):
    import mutations
    old=json.loads(Path("oracle/sweeps.json").read_text())
    assert old["sha256"]==mutations.digest(body,suite,pin) and old["compiler_pin"]==pin
    challenges=json.loads(Path("oracle/challenges.json").read_text())
    assert challenges["suite_sha256"]==digest(extra.encode())
    assert challenges["equivalences"]==Path("mutation-survivors.tsv").read_text().splitlines()[1:]
    assert challenges["sweep"]==digest(Path("oracle/sweeps.json").read_bytes())
    assert challenges["driver"]==digest(Path("oracle/regressions.py").read_bytes())
    return old,challenges

def survey(body,suite,pin,work):
    name="owner.lsrk"
    raw=Path(name).read_text()
    src="\n".join(x for x in raw.splitlines() if not x.startswith("from "))+"\n"
    assert body.endswith(src)
    before=body[:-len(src)]
    fixed=Path("oracle/owner_cases.lsrk").read_text()
    hashes={k:digest(data.encode()) for k,data in dict(prefix=before,source=raw,fast=fixed,full=suite,driver=Path(__file__).read_text(),types=Path("../types.lsrk").read_text()).items()}
    saved=Path("oracle/owner_sweep.json")
    if saved.exists():
        old=json.loads(saved.read_text())
        if old["hashes"]==hashes and old["compiler_pin"]==pin: return old
    root=work/"sweep-owner"
    root.mkdir(exist_ok=True)
    shutil.copyfile("../types.lsrk",root/"types.lsrk")
    shutil.copyfile(__file__,root/"driver.py")
    for k,v in [("before",before),("fixed",fixed),("full",suite),(name,raw)]: (root/k).write_text(v)
    cmd='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B driver.py '
    path=work/"owner.tsv"
    path.unlink(missing_ok=True)
    args=["kmutate",name,"--root",".","--max","40","--jobs","2","--seed","11","--fast",cmd+"fixed","--run",cmd+"full"]
    r=subprocess.run([*args,"--out",str(path)],cwd=root,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/"owner.mutations.log").write_text(r.stdout)
    if r.returncode not in (0,1) or not path.exists(): raise RuntimeError(r.stdout[-1200:])
    with path.open() as f: rows=list(csv.DictReader(f,delimiter="\t",quoting=csv.QUOTE_NONE))
    assert rows and len(rows)<=40 and all(x["result"] in ("refused","SURVIVED") for x in rows)
    result=dict(compiler_pin=pin,command=args,hashes=hashes,rows=rows)
    saved.write_text(json.dumps(result,indent=2)+"\n")
    return result

if __name__=="__main__":
    code=Path("owner.lsrk").read_text()
    body="\n".join(x for x in code.splitlines() if not x.startswith("from "))+"\n"
    Path("audit.lsrk").write_text(Path("before").read_text()+body+Path(sys.argv[1]).read_text())
    e=os.environ.copy()
    if e.get("AT_SDKROOT"): e["SDKROOT"]=e["AT_SDKROOT"]
    sys.exit(subprocess.run([e["LASER"],"test","audit.lsrk","--json","--pilot-fuel","50000000"],env=e,stdout=subprocess.DEVNULL).returncode)
