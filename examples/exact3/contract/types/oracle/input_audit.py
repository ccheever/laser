"""Use the same Rust vectors as check.sh inputs and check.sh expansion."""
import csv
import json
import os
import subprocess
import shutil
from pathlib import Path
import sys

import expand_check
import input_tests
import run

def stage(name):
    dst=run.work/name
    dst.mkdir()
    source=Path("inputs",name+".lsrk")
    if name=="expansion":
        shutil.copy("oracle/expansion_mutant.py",dst)
        shutil.copy("oracle/expansion.js",dst)
        expand_check.stage(run,Path("oracle/expansion-vectors.txt").read_text())
        for p in run.work.glob("*.lsrk"):
            shutil.copy(p,dst/("template" if p.name=="probe.lsrk" else p.name))
    else:
        shutil.copy("oracle/input_mutant.py",dst)
        shutil.copy(source,dst)
        template=input_tests.program(run.lit)
        assert template.count(source.read_text())==1
        (dst/"template").write_text(template.replace(source.read_text(),"// MUTATION SOURCE"))
    return dst

def seed(name,dst):
    source=Path("inputs",name+".lsrk")
    command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh" || exit 1; fi; '
    fast=[]
    if name=="expansion":
        command+="python3 expansion_mutant.py"
        fast=["--fast",command+" --fast"]
    else:
        command+="python3 input_mutant.py "+name
    env=dict(os.environ,CT_MUTATION_ERRORS=str(run.work/(name+"-invalid.log")))
    out=run.work/(name+".tsv")
    p=subprocess.run(["kmutate",source.name,"--root",".","--max","40","--seed","1","--jobs","1",
                      *fast,"--run",command,"--out",out],env=env,cwd=dst)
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

NAMES=("roster","route_loan","branches","expansion")

def fingerprint(name,dst):
    # The template contains complete selected declarations and the K
    # vector calls. Include whole upstream modules as well as that exact
    # staged program so edits outside the selected ranges are visible.
    if name=="expansion":
        files=[*expand_check.PROVIDER.glob("*.lsrk"),Path("oracle/expansion-vectors.txt"),
               Path("oracle/test_expansion.lsrk"),Path("inputs/expansion.lsrk")]
    else:
        files=[*input_tests.providers.FILES,*input_tests.pieces.ROUTE_INPUTS,
               input_tests.TESTS,input_tests.BRANCH,input_tests.VECTORS,
               Path("routes/table.lsrk"),Path("algebra/support.lsrk"),Path("vendor/base/text.lsrk")]
    return dict(compiler_pin=run.pin,compiler_sha256=run.report["compiler_sha256"],
                seed=1,maximum=40,inputs={str(p):run.sha(p) for p in sorted(files)},
                staged={p.name:run.sha(p) for p in sorted(dst.iterdir()) if p.is_file()})

def main(args):
    verify=args==["--verify"]
    if verify:
        ledger=json.loads(Path("inputs/audit-inputs.json").read_text())
        assert set(ledger)==set(NAMES)
        with open("inputs/audit.tsv") as f:
            expected={r[0]:r for r in list(csv.reader(f,delimiter="\t"))[1:]}
        assert set(expected)==set(NAMES)
    reports={}
    for name in (NAMES if verify or not args else args):
        assert name in NAMES
        dst=stage(name)
        key=fingerprint(name,dst)
        if verify and ledger[name]["key"]==key:
            row=ledger[name]["result"]
            assert list(map(str,row))==expected[name]
            print("Verified seeded audit",*row)
        else:
            seed(name,dst)
            row=summarize(name,run.work)
            print("Fresh seeded audit",*row,flush=True)
        reports[name]=dict(key=key,result=row)
    (run.work/"audit-inputs.json").write_text(json.dumps(reports,indent=2)+"\n")

if __name__=="__main__":
    main(sys.argv[1:])
