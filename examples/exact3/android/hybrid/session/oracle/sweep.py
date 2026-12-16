"""Retain earlier receipts and sweep only a new or edited implementation."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import fast

def hashfile(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def prior(g):
    # The original combined test hash was checked before splitting
    # out the modified input file. Verify the unchanged test sources,
    # harness, vectors, both TSVs and exact original release prefix.
    old=json.loads((g.oracle/"retained-key.json").read_text())
    assert old["compiler"]==os.environ["K_PIN"]
    for key,expected in old["files"].items():
        data=(g.c.ROOT/key).read_bytes()
        if key=="session/join.txt":
            data=data.split(b"# Session stores")[0]
        assert hashlib.sha256(data).hexdigest()==expected,key
    for name,h in old["trials"].items():
        assert hashfile(g.oracle/(name+".tsv"))==h
    return old

def files(name):
    return ["session/"+name+".lsrk", "session/oracle/"+name+"_test.lsrk",
            "session/oracle/"+name+".txt","session/oracle/fast.py",
            "session/oracle/sweep.py","oracle/group.js"]+(
            ["shared/nodes.lsrk"] if name=="sets" else
            ["vendor/scene/bytes.lsrk","session/vendor/scene/read.lsrk","session/oracle/replay.lsrk",
             "session/oracle/vectors.txt","oracle/group.lsrk"] if name=="input" else [])

def digest(g,name):
    return dict(compiler=os.environ["K_PIN"], files={
        k:hashfile(g.c.ROOT/k) for k in files(name)})

def run(g,focus):
    for name in focus:
        assert name in NEW,name
        stamp=g.oracle/(name+"-key.json")
        key=digest(g,name)
        if stamp.exists() and json.loads(stamp.read_text())==key:
            print("unchanged",name,flush=True)
            continue
        with tempfile.TemporaryDirectory(dir=g.work) as tmp:
            box=Path(tmp)
            for k in files(name):
                dst=box/k
                dst.parent.mkdir(exist_ok=True,parents=True)
                shutil.copy2(g.c.ROOT/k,dst)
            cmd='TMPDIR="$KMUTATE_ROOT/work" python3 session/oracle/fast.py '+name
            dst=g.work/(name+".tsv")
            r=subprocess.run(["kmutate","session/"+name+".lsrk","--root",".",
                "--fast",cmd+" fast","--run",cmd+" full","--jobs","2","--max","40","--out",dst],cwd=box)
            trials=g.review.rows(dst)
            assert 0<len(trials)<=40 and r.returncode==int(any(t["result"]=="SURVIVED" for t in trials))
            assert all(t["result"] in ("refused","SURVIVED") for t in trials)
            shutil.copyfile(dst,g.oracle/dst.name)
        assert key==digest(g,name)
        g.review.audit(g.c,"session",False)
        stamp.write_text(json.dumps(key,indent=2)+"\n")

NEW=["sets","input"]

def verify(g):
    out={}
    for name in NEW:
        key=digest(g,name)
        assert json.loads((g.oracle/(name+"-key.json")).read_text())==key,name
        source=g.oracle/(name+"_vectors.rs")
        subprocess.run(["rustc","--edition=2021","-O",source,"-o",g.work/"vectors"],cwd=g.work,check=True)
        values=subprocess.check_output([g.work/"vectors"],cwd=g.work)
        assert values==(g.oracle/(name+".txt")).read_bytes()
        # Keep the focused wasm out of the group directory.
        with tempfile.TemporaryDirectory(dir=g.work) as d:
            old=os.environ["TMPDIR"]
            try:
                os.environ["TMPDIR"]=d
                fast.run(g.root,name,True)
                passed=fast.run(g.root,name,False)
            finally:
                os.environ["TMPDIR"]=old
        out[name]=dict(inputs=key,tests=passed,vectors=len(values.splitlines()),
                       command="rustc -O --edition=2021 oracle/"+name+"_vectors.rs; laser test focused.lsrk --json; node ../oracle/group.js "+name+" all")
    return out
