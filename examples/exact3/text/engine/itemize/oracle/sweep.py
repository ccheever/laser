"""Sample kmutate faults against the same committed answers as check.sh."""
from pathlib import Path
import hashlib
import json
import os
import runpy
import subprocess
import sys
import tempfile

group = Path(__file__).resolve().parents[1]
here = Path(os.environ.get("ITEMIZE_ENGINE",group.parent))
sys.path.insert(0,str(here/"oracle"))
from groups import fragment
from run import compiler_pin, laser
import section

plan=runpy.run_path(str(group/"oracle/stage.py"))
members=[group/name for name in (group/"join.txt").read_text().splitlines()]
support=[here/p for p in plan["support"]]
vectors=group/"oracle/vectors"

def source(arena):
    if arena:
        from storage import assembly
        return assembly()+(group/"oracle/arena.lsrk").read_text()+(group/"oracle/limits.lsrk").read_text()
    section.folder=group/"oracle"
    section.scratch=vectors
    replay,_,_=section.replay(plan)
    return "\n".join(fragment(p) for p in support+members)+"\n"+replay+(group/"oracle/limits.lsrk").read_text()

def fingerprint(mode):
    arena=mode=="arena"
    digest=hashlib.sha256(compiler_pin().encode())
    paths=[group/"oracle/stage.py",Path(__file__),here/"oracle/section.py",
           here/"oracle/run.py",here/"oracle/groups.py"]
    if arena: paths.append(group/"oracle/storage.py")
    for path in paths:
        digest.update(hashlib.sha256(path.read_bytes()).digest())
    if mode=="owner":
        for path in [group/"buffer.lsrk",group/"oracle/owner.py",group/"oracle/owner.rs"]:
            digest.update(hashlib.sha256(path.read_bytes()).digest())
    else:
        digest.update(source(arena).encode())
    return digest.hexdigest()

def check(arena):
    with tempfile.TemporaryDirectory() as tmp:
        path=Path(tmp)/"sweep.lsrk"
        path.write_text(source(arena))
        result=subprocess.run([laser,"test",path.name,"--target=native64","--json"],cwd=tmp,capture_output=True,text=True)
        if result.returncode:
            print(result.stdout[-1000:],result.stderr[-500:])
            return 1
        data=json.loads(result.stdout)
        assert data["ok"] and data["passed"]>0 and data["entries"][0]["status"]=="complete"
    return 0

def run_sweep():
    results=[]
    hashes={mode:fingerprint(mode) for mode in ("arena","replay","owner")}
    bad=[]
    for path in [group/"buffer.lsrk",group/"storage.lsrk",*members]:
        mode={"storage.lsrk":"arena","buffer.lsrk":"owner"}.get(path.name,"replay")
        output=Path(os.environ["TMPDIR"])/(path.stem+".tsv")
        env=dict(os.environ,ITEMIZE_ENGINE=str(here))
        code=subprocess.run(["kmutate",path.name,"--root",".","--jobs","2","--max","6",
                        "--run","python3 oracle/sweep.py "+mode,"--out",output],cwd=group,env=env).returncode
        if code: bad.append(path.name)
        rows=output.read_text().splitlines()
        assert len(rows)==7
        if not results: results.append(rows[0])
        results.extend(rows[1:])
        (group/"mutation-sample.tsv").write_text("\n".join(results)+"\n")
    assert not bad,bad
    assert all(value==fingerprint(mode) for mode,value in hashes.items())
    (group/"mutation.json").write_text(json.dumps(hashes,indent=2)+"\n")

if __name__=="__main__":
    if sys.argv[1:]==["run"]: run_sweep()
    elif sys.argv[1:]==["owner"]:
        import run
        with tempfile.TemporaryDirectory() as tmp:
            import owner
            owner.scratch=Path(tmp)
            owner.run=lambda *cmd: run.run(*cmd,cwd=Path(tmp))
            owner.test_owner()
    else: sys.exit(check(sys.argv[1]=="arena"))
