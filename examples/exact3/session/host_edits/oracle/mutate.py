"""Require a complete kmutate report and explain every surviving change."""
import csv
import os
from pathlib import Path
import shutil
import subprocess


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def verify(file,out,code):
    tests=rows(out)
    assert len(tests)==(20 if file=="lookup" else 40)
    def key(row):
        return tuple(row[col] for col in ["file","line","was","became"])
    equivalent={key(row) for row in rows(Path("mutation-survivors.tsv")) if row["reason"]}
    survivors=set()
    for row in tests:
        assert row["file"]==file+".lsrk"
        assert row["result"] in ("refused","SURVIVED"),row
        if row["result"]=="SURVIVED":
            survivors.add(key(row))
    assert code==int(bool(survivors)),code
    assert survivors<=equivalent,survivors-equivalent


def sweep(file,dest,wasm=False):
    out=dest.parent/(file+".tsv")
    out.unlink(missing_ok=True)
    command=(f'if [ -f "$LANE_ROOT/lane-env.sh" ]; then source "$LANE_ROOT/lane-env.sh"; fi && '
             f'cat {file}.lsrk tests > entry.lsrk && ')
    if wasm:
        shutil.copyfile("../checks/oracle/wasm.js",dest/"wasm.js")
        command+='"$LASER" build entry.lsrk --lean --release --target=wasm32 -o entry.wasm && node wasm.js entry.wasm'
    else:
        command+='"$LASER" test entry.lsrk --json'
    p=subprocess.run(["kmutate",file+".lsrk","--root",".","--run",command,
                      "--jobs","1","--out",str(out)],cwd=dest,env={**os.environ,"TMPDIR":str(dest.parent)})
    verify(file,out,p.returncode)
