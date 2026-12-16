"""Run from the group directory with check.sh's environment."""
import csv, hashlib, json, os, subprocess, sys
from pathlib import Path as P
import vectors

directory=P("oracle/mutations")
def read(path):
    with path.open() as stream:
        return list(csv.DictReader(stream,delimiter="\t"))

def key(row):
    return tuple(row[k] for k in ("file","line","was","became"))

def digest(data):
    return hashlib.sha256(data).hexdigest()

def files():
    return [s for s in P("join.list").read_text().splitlines() if "/" not in s]

def identity(name):
    parts=P("join.list").read_text().splitlines()
    common=parts+["join.list","oracle/sweep.py","oracle/vectors.py","oracle/empty_reader.js",
                  "oracle/capture.tsv","../oracle/wasm_test.js","../oracle/publication_link.py"]
    paths=list(map(P,common))+sorted(P("oracle").glob("*.lsrk"))+sorted(P("vendor").rglob("*.lsrk"))
    return dict(compiler=os.environ["K_PIN"],laser_sha256=digest(P(os.environ["LASER"]).read_bytes()),
                inputs={str(p):digest(p.read_bytes()) for p in paths},
                fast_sha256=digest(vectors.focus(name).encode()),
                full_sha256=digest((vectors.join()+vectors.tests()).encode()))

def validate(name,out):
    rows=read(out)
    assert len(rows)==40 and all(r["result"] in ("refused","SURVIVED") for r in rows)
    lines=P(name).read_text().splitlines()
    assert all(r["file"]==name and lines[int(r["line"])-1].strip()==r["source"] for r in rows),name
    survivors={key(r) for r in rows if r["result"]=="SURVIVED"}
    known={key(r) for r in read(P("mutation-survivors.tsv")) if r["file"]==name and r["reason"]}
    assert survivors==known,(name,survivors,known)
    return dict(faults=len(rows),refused=len(rows)-len(survivors),equivalent=len(survivors))

def verify():
    results={}
    for name in files():
        table=directory/(name+".tsv")
        meta=json.loads((directory/(name+".json")).read_text())
        assert meta["table_sha256"]==digest(table.read_bytes()),name
        counts=validate(name,table)
        if "archive" in meta:
            # Preserved pre-audit tables are historical only. Check the
            # original implementation and pin, never reuse their verdict
            # as a sweep of today's joined program.
            assert meta["inputs"][name]==digest(P(name).read_bytes())
            assert meta["compiler"]==os.environ["K_PIN"]
            counts["archive"]=meta["archive"]
        else:
            recorded=meta["run"]
            current=identity(name)
            # Tool binaries are host-specific. Always match the compiler
            # pin and record whether this is also the original binary.
            counts["same_binary"]=recorded.pop("laser_sha256")==current.pop("laser_sha256")
            if "verifier_update" in meta:
                assert current["inputs"]["oracle/sweep.py"]==meta["verifier_update"]
                del current["inputs"]["oracle/sweep.py"],recorded["inputs"]["oracle/sweep.py"]
            assert recorded==current,"stale sweep: "+name
        counts["manifest_sha256"]=digest((directory/(name+".json")).read_bytes())
        results[name]=counts
    return results

def sweep():
    tmp=P(os.environ["CARGO_TARGET_DIR"])/"ce-origin"/"mutations"
    tmp.mkdir(parents=True,exist_ok=True)
    env=dict(os.environ,TMPDIR=str(tmp),CE_ROOT=os.environ.get("CE_ROOT",str(P.cwd().parent)))
    for name in sys.argv[1:]:
        assert name in files()
        out=tmp/(name+".tsv")
        out.unlink(missing_ok=True)
        run=identity(name)
        command='TMPDIR="$KMUTATE_ROOT" python3 -B oracle/vectors.py'
        status=subprocess.run(["kmutate",name,"--root",".","--max","40","--jobs","2",
            "--fast",command+" "+name,"--run",command,"--out",out],env=env)
        counts=validate(name,out)
        if status.returncode and not (status.returncode==1 and counts["equivalent"]):
            status.check_returncode()
        assert identity(name)==run
        (directory/out.name).write_bytes(out.read_bytes())
        meta=dict(run=run,table_sha256=digest(out.read_bytes()))
        (directory/(name+".json")).write_text(json.dumps(meta,sort_keys=True,indent=2)+"\n")
        print(name,counts,flush=True)

if __name__=="__main__":
    assert sys.argv[1:],"name only the files whose K or vectors changed"
    sweep()
