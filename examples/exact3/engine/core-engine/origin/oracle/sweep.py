"""Run from the group directory with check.sh's environment."""
import csv, os, subprocess, sys
from pathlib import Path as P

def read(path):
    with path.open() as stream:
        return list(csv.DictReader(stream,delimiter="\t"))

def key(row):
    return tuple(row[k] for k in ("file","line","was","became"))

def sweep():
    tmp=P(os.environ["CARGO_TARGET_DIR"])/"ce-origin"/"mutations"
    tmp.mkdir(parents=True,exist_ok=True)
    env=dict(os.environ,TMPDIR=str(tmp),CE_ROOT=os.environ.get("CE_ROOT",str(P.cwd().parent)))
    known={key(r) for r in read(P("mutation-survivors.tsv")) if r["reason"]}
    for name in sys.argv[1:] or P("join.list").read_text().splitlines():
        if "/" in name: continue
        out=tmp/(name+".tsv")
        out.unlink(missing_ok=True)
        status=subprocess.run(["kmutate",name,"--root",".","--run",
            'TMPDIR="$KMUTATE_ROOT" python3 -B oracle/check.py sweep',
            "--out",out],env=env)
        rows=read(out)
        assert rows and all(r["result"] in ("refused","SURVIVED") for r in rows)
        survivors={key(r) for r in rows if r["result"]=="SURVIVED"}
        assert not survivors-known,survivors-known
        if status.returncode and not (status.returncode==1 and survivors):
            status.check_returncode()
        print(name,len(rows),"checked,",len(survivors),"equivalent",flush=True)

if __name__=="__main__":
    sweep()
