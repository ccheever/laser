"""Bounded coordinator sweep. Keep the reference and compiler out of each copy."""
from pathlib import Path
import csv, json, hashlib, os, shutil, subprocess, sys

def digest(source,suite,pin):
    h=hashlib.sha256()
    for data in [source.encode(),suite.encode(),pin.encode(),Path("../types.lsrk").read_bytes(),
                 Path("oracle/vectors.json").read_bytes(),Path(__file__).read_bytes()]:
        h.update(hashlib.sha256(data).digest())
    return h.hexdigest()

def survey(source,suite,pin,work):
    key=digest(source,suite,pin)
    saved=Path("oracle/sweeps.json")
    if saved.exists():
        old=json.loads(saved.read_text())
        if old["sha256"]==key: return old
    root=work/"sweep"
    root.mkdir(exist_ok=True)
    shutil.copyfile("../types.lsrk",root/"types.lsrk")
    shutil.copyfile(__file__,root/"mutate.py")
    files=[p for p in Path("order").read_text().splitlines() if not p.startswith("vendor/")]
    cmd='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B mutate.py'
    result=dict(compiler_pin=pin,sha256=key,command="kmutate FILE --root . --max 4 --jobs 1 --seed 11 --run "+cmd,rows={})
    for name in files:
        raw=Path(name).read_text()
        body="\n".join(x for x in raw.splitlines() if not x.startswith("from "))+"\n"
        assert source.count(body)==1,name
        before,after=source.split(body)
        (root/"before").write_text(before)
        (root/"after").write_text(after+suite)
        (root/name).write_text(raw)
        (root/"name").write_text(name)
        path=work/(name+".tsv")
        path.unlink(missing_ok=True)
        args=["kmutate",name,"--root",".","--max","4","--jobs","1","--seed","11","--out",str(path),"--run",cmd]
        r=subprocess.run(args,cwd=root,env={**os.environ,"TMPDIR":str(work/"tmp")},capture_output=True,text=True)
        (work/(name+".log")).write_text(r.stdout+r.stderr)
        if r.returncode not in [0,1] or not path.exists(): raise RuntimeError(r.stdout+r.stderr)
        with path.open() as fp: rows=list(csv.DictReader(fp,delimiter="\t",quoting=csv.QUOTE_NONE))
        assert len(rows)==4
        result["rows"][name]=rows
        print(name,[(x["line"],x["result"]) for x in rows],flush=True)
        (work/"sweep-progress.json").write_text(json.dumps(result,indent=2))
    saved.write_text(json.dumps(result,indent=2)+"\n")
    return result

if __name__=="__main__":
    root=Path(os.environ["KMUTATE_ROOT"])
    code=(root/(root/"name").read_text()).read_text()
    body="\n".join(x for x in code.splitlines() if not x.startswith("from "))+"\n"
    (root/"cases.lsrk").write_text((root/"before").read_text()+body+(root/"after").read_text())
    e=os.environ.copy()
    if e.get("AT_SDKROOT"): e["SDKROOT"]=e["AT_SDKROOT"]
    r=subprocess.run([e["LASER"],"test","cases.lsrk","--json","--pilot-fuel","50000000"],cwd=root,env=e,stdout=subprocess.PIPE)
    sys.exit(r.returncode)
