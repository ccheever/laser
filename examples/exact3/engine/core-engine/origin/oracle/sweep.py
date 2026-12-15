"""Invoke with the same environment as check.sh, once per changed K file."""
import os, subprocess, sys
from pathlib import Path as P

def sweep():
    tmp=P(os.environ["CARGO_TARGET_DIR"])/"ce-origin"/"mutations"
    tmp.mkdir(parents=True,exist_ok=True)
    env=dict(os.environ,TMPDIR=str(tmp),CE_ROOT=os.environ.get("CE_ROOT",str(P.cwd().parent)))
    for name in sys.argv[1:] or P("join.list").read_text().splitlines():
        if "/" in name: continue
        out=tmp/(name+".tsv")
        subprocess.run(["kmutate",name,"--root",".","--run",
            'TMPDIR="$KMUTATE_ROOT" python3 -B oracle/check.py quick',
            "--out",out],env=env,check=True)
        print(out.read_text()[-600:])

if __name__=="__main__":
    sweep()
