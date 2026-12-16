"""Use the same Rust vectors as check.sh inputs and check.sh expansion."""
import csv
import os
import subprocess
import shutil
from pathlib import Path
import sys

import expand_check
import input_tests
import run

def seed(name):
    dst=run.work/name
    dst.mkdir()
    shutil.copy("oracle/input_mutant.py",dst)
    source=Path("inputs",name+".lsrk")
    if name=="expansion":
        expand_check.stage(run,Path("oracle/expansion-vectors.txt").read_text())
        for p in run.work.glob("*.lsrk"):
            shutil.copy(p,dst/("template" if p.name=="probe.lsrk" else p.name))
    else:
        shutil.copy(source,dst)
        template=input_tests.program(run.lit)
        assert template.count(source.read_text())==1
        (dst/"template").write_text(template.replace(source.read_text(),"// MUTATION SOURCE"))
    command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh" || exit 1; fi; '
    command+='python3 input_mutant.py '+name
    env=dict(os.environ,CT_MUTATION_ERRORS=str(run.work/(name+"-invalid.log")))
    out=run.work/(name+".tsv")
    p=subprocess.run(["kmutate",source.name,"--root",".","--max","40","--seed","1","--jobs","1",
                      "--run",command,"--out",out],env=env,cwd=dst)
    if p.returncode not in (0,1) or not out.is_file():raise ValueError(name)

def summarize(name,work):
    with (work/(name+".tsv")).open() as f:
        rows=list(csv.DictReader(f,delimiter="\t",quoting=csv.QUOTE_NONE))
    assert len(rows)==(23 if name=="roster" else 40)
    assert all(r["file"]==name+".lsrk" and r["result"] in {"refused","SURVIVED"} for r in rows)
    def keys(records):
        return {(r["line"],r["was"],r["became"]) for r in records}
    with Path("inputs/mutation-survivors.tsv").open() as f:
        accepted=[r for r in csv.DictReader(f,delimiter="\t",quoting=csv.QUOTE_NONE) if r["file"]==name+".lsrk"]
    assert all(r["reason"] for r in accepted)
    survivors=[r for r in rows if r["result"]=="SURVIVED"]
    assert keys(survivors)==keys(accepted),(name,keys(survivors),keys(accepted))
    bad=work/(name+"-invalid.log")
    errors=bad.read_text().splitlines() if bad.exists() else []
    assert all('"entry_errors":1' in line and '"status":"rejected"' in line for line in errors),errors
    failed=len(rows)-len(survivors)-len(errors)
    assert failed>0
    return name,len(rows),failed,len(errors),len(survivors),run.sha(Path("inputs",name+".lsrk"))

if __name__=="__main__":
    for name in (sys.argv[1:] or ("roster","route_loan","branches","expansion")):
        assert name in ("roster","route_loan","branches","expansion")
        seed(name)
        print(*summarize(name,run.work),flush=True)
