"""Require a complete kmutate report and explain every surviving change."""
import csv
import os
from pathlib import Path
import re
import subprocess


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def verify(file,out,code):
    tests=rows(out)
    assert tests,out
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
        command+='"$LASER" build entry.lsrk --lean --release --target=wasm32 -o entry.wasm && node wasm.js entry.wasm'
    else:
        command+='"$LASER" test entry.lsrk --json'
    p=subprocess.run(["kmutate",file+".lsrk","--root",".","--run",command,
                      "--jobs","1","--out",str(out)],cwd=dest,env={**os.environ,"TMPDIR":str(dest.parent)},
                     stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    print(p.stdout,flush=True)
    count=re.search(r"(\d+) seeded, (\d+) refused, (\d+) timed out, (\d+) SURVIVED",p.stdout)
    assert count,p.stdout[-500:]
    seeded,refused,timeout,survived=map(int,count.groups())
    assert timeout==0 and seeded==len(rows(out))==refused+survived
    verify(file,out,p.returncode)
