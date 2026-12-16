"""Preserve the frozen sweep and exercise new owners independently."""
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from stage import stage

laser=os.environ["LASER"]
target=Path(os.environ["CARGO_TARGET_DIR"])
base=Path("oracle/base.order")
frozen=json.loads(Path("oracle/sweep.json").read_text())
renamed={"sources.order":str(base),"oracle/render.py":"oracle/frozen.py"}


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def manifest():
    assert subprocess.check_output([laser,"--version"],text=True).strip()==frozen["compiler"]
    for name,value in frozen["files"].items():
        assert digest(renamed.get(name,name))==value,name
    assert digest("oracle/sweep.tsv")==frozen["results"]
    names=Path("sources.order").read_text()
    assert names.startswith(base.read_text())
    return names[len(base.read_text()):].splitlines()


def stamp(name):
    files=[renamed.get(f,f) for f in frozen["files"]]
    files+=["oracle/sweep.json","oracle/units.py","oracle/render.py",name,"oracle/tests/"+name]
    return dict(compiler=frozen["compiler"],order=base.read_text().splitlines()+[name],
                files={f:digest(f) for f in files})


def trial(fast):
    with tempfile.TemporaryDirectory(dir=target) as tmp:
        dest=Path(tmp)
        src=dest/"trial.lsrk"
        wasm=dest/"trial.wasm"
        unit=Path("sources.order").read_text().splitlines()[-1]
        if fast:
            tests=Path("oracle/tests",unit).read_text()
        else:
            from render import replay
            tests=replay()
        src.write_text(stage(dest,"replay",{})+"\n"+tests)
        subprocess.run([laser,"build",src,"--lean","--dev","--target=wasm32","-o",wasm],
                       check=True,stdout=subprocess.DEVNULL)
        n=subprocess.check_output(["node","../checks/oracle/wasm.js",wasm],text=True)
        assert int(n)==tests.count("pub fn test_")>0


def sweep():
    for name in manifest():
        record=Path("oracle",name+".json")
        log=record.with_suffix(".tsv")
        state=stamp(name)
        if record.exists() and log.exists() and json.loads(record.read_text())==dict(state,results=digest(log)):
            print("Unchanged",name,flush=True)
            continue
        with tempfile.TemporaryDirectory(dir=target) as tmp:
            root=Path(tmp)/"work"
            group=root/"sources"
            for filename in state["files"]:
                dst=group/filename
                dst.parent.mkdir(exist_ok=True,parents=True)
                shutil.copyfile(filename,dst)
            (group/"sources.order").write_text(base.read_text()+name+"\n")
            run='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh" || exit 1; fi; cd sources && python3 oracle/units.py '
            out=Path(tmp)/"faults.tsv"
            p=subprocess.run(["kmutate","sources/"+name,"--root",".","--max","8","--jobs","2",
                              "--fast",run+"fast","--run",run+"vectors","--out",out],cwd=root,
                              env=dict(os.environ,TMPDIR=tmp))
            assert p.returncode in (0,1) and len(out.read_text().splitlines())>1
            assert state==stamp(name)
            shutil.copyfile(out,log)
            record.write_text(json.dumps(dict(state,results=digest(log)),indent=2)+"\n")


def evidence():
    results=[]
    for name in manifest():
        record=Path("oracle",name+".json")
        log=record.with_suffix(".tsv")
        assert json.loads(record.read_text())==dict(stamp(name),results=digest(log)),name
        rows=list(csv.DictReader(log.read_text().splitlines(),delimiter="\t"))
        assert rows and all(r["result"]=="refused" for r in rows),rows
        results.append(dict(file=name,snapshot=str(record),seeded=len(rows),refused=len(rows)))
    return results


if __name__=="__main__":
    assert sys.argv[1] in ("fast","vectors")
    trial(sys.argv[1]=="fast")
