"""One owner per native library. Each mutant runs only its own observer."""
from pathlib import Path
import os
import sys
import tempfile
import hashlib
import json
import subprocess
import shutil
if sys.argv[1:2] in (["quick"],["full"]):
    tmp=tempfile.TemporaryDirectory()
    os.environ["TMPDIR"]=tmp.name
import bridge
from run import compiler_pin, scratch, run, laser

folder=Path(__file__).resolve().parent
group=folder.parent
def digest(data):
    return hashlib.sha256(data).hexdigest()

def fingerprint(name):
    root=bridge.engine
    return dict(compiler=compiler_pin(),program=digest(bridge.source(name).encode()),
        inputs={p.name:digest(p.read_bytes()) for p in (folder/(name+"_owner.rs"),folder/"bridge.py",
            Path(__file__),root/"oracle/run.py",root/"oracle/groups.py")})

def observe(name,fast=False):
    unit="itemize_"+name
    if fast:
        (scratch/(unit+".lsrk")).write_text(bridge.source(name))
        run(laser,"build",unit+".lsrk","--owner",bridge.sessions[name][0],"--dev","--lean",
            "--emit-abi",unit,"--static-lib","lib"+unit+".a")
    else:
        info=bridge.build(name)
    shutil.copyfile(scratch/unit/(unit+".rs"),scratch/"binding.rs")
    shutil.copyfile(folder/(name+"_owner.rs"),scratch/"probe.rs")
    run("rustc","--edition=2021","-Awarnings","-L","native=.","-l","static="+unit,
        "probe.rs","-o","owner_probe")
    assert run("./owner_probe").strip()==name+" ok"
    if not fast: return info

def sample(name):
    out=scratch/(name+".tsv")
    env=dict(os.environ,ITEMIZE_ENGINE=str(bridge.engine))
    code=subprocess.run(["kmutate",name+".lsrk","--root",".","--jobs","2","--max","40",
        "--fast","python3 oracle/seam_sample.py quick "+name,
        "--run","python3 oracle/seam_sample.py full "+name,"--out",out],cwd=group,env=env).returncode
    rows=out.read_text().splitlines()[1:]
    assert not code and rows and all(r.split("\t")[5]=="refused" for r in rows),name
    info=dict(fingerprint(name),sample=digest(out.read_bytes()),refused=len(rows))
    (scratch/(name+".json")).write_text(json.dumps(info,indent=2)+"\n")

def verify(name):
    meta=json.loads((folder/(name+".json")).read_text())
    path=folder/(name+".tsv")
    assert all(meta[k]==v for k,v in fingerprint(name).items()),name
    assert meta["sample"]==digest(path.read_bytes())
    rows=path.read_text().splitlines()[1:]
    assert len(rows)==meta["refused"] and all(r.split("\t")[5]=="refused" for r in rows)
    return meta

if __name__=="__main__":
    mode,name=sys.argv[1:]
    if mode=="sample": sample(name)
    else: observe(name,mode=="quick")
