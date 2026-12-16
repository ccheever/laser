"""Replay only the selected module's fixed vectors and private protocol tests."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
import sys

group=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(group.parent/"oracle"))
import section
from groups import fragment
from run import compiler_pin, scratch
from assemble import link_contracts

section.folder=group/"oracle"
plan=runpy.run_path(str(section.folder/"stage.py"))
tags={"hyphen":"hyphens","balance":"choices","lines":"offers","driver":"driver","intrinsic":"intrinsic"}
units=["vendor/layout/unit/types.lsrk","vendor/layout/unit/lib.lsrk"]
runner='cat support.txt "$1" replay.txt > unit.lsrk && "$LASER" test unit.lsrk --target=native64 --json'
def prepare(name):
    tag=tags[name]
    base=scratch/("sweep-"+name)
    base.mkdir(exist_ok=True)
    unit=base/(name+".lsrk")
    unit.write_text(fragment(group/unit.name))
    support=units[:]
    if name=="lines": support+=["vendor/base/007/libm/remainder.lsrk"]
    if name=="intrinsic": support+=["vendor/base/007/libm/integral.lsrk"]
    if name=="hyphen": support+=["shared.lsrk","shared/flow.lsrk","vendor/base/007/text.lsrk","flow/whitespace.lsrk"]
    if name=="driver": support+=["shared.lsrk","selection/lines.lsrk","vendor/base/007/libm/remainder.lsrk"]
    joined="\n".join(fragment(group.parent/p) for p in support)
    if "fn base_m_mod(" in joined: joined=link_contracts(joined)
    (base/"support.txt").write_text(joined+"\n")
    body,_,_=section.replay(dict(probes=[tag]))
    tests=[]
    for block in re.split(r'(?m)(?=^@export_abi\n|^fn (?!test_te_))',body):
        if not block.strip(): continue
        fun=re.search(r'fn (\w+)\(',block)[1]
        if (fun=="te_check_"+tag or fun.startswith("test_te_"+tag+"_") or
            (name=="hyphen" and fun.startswith("test_te_selection_hyphen")) or
            (name=="lines" and fun=="test_te_offer_capacity") or
            (name=="balance" and fun in ["te_selection_test_state","te_selection_event","test_te_selection_balance","test_te_selection_fallback"])):
            tests.append(block)
    (base/"replay.txt").write_text("\n"+"\n".join(tests))
    return base,unit

def sweep(name):
    base,unit=prepare(name)
    cmd=runner.replace('"$1"',unit.name)
    digest=hashlib.sha256()
    for data in [compiler_pin().encode(),cmd.encode(),unit.read_bytes(),(base/"support.txt").read_bytes(),
                 (base/"replay.txt").read_bytes()]:
        digest.update(hashlib.sha256(data).digest())
    dest=group/"oracle/sweeps"
    dest.mkdir(exist_ok=True)
    ledger=dest/(name+".tsv")
    receipt=dest/(name+".sha256")
    def key():
        return digest.hexdigest()+" "+hashlib.sha256(ledger.read_bytes()).hexdigest()+"\n"
    # Accept a prior full replay only for identical compiler, command,
    # fragment, dependencies, vectors, old driver and ledger bytes.
    previous=digest.copy()
    previous.update(bytes.fromhex("aa24ec393281f42f26fcd5fe50307a597852e44da3007fabed87b780fe69e416"))
    helper=(group.parent/"oracle/fast_replay.py").read_bytes()
    (base/"fast_replay.py").write_bytes(helper)
    (base/"quick.py").write_text("from fast_replay import run,Path,sys\nsys.exit(run(Path('unit.lsrk')))\n")
    fast=cmd.split(" && ")[0]+" && python3 quick.py"
    digest.update(hashlib.sha256(Path(__file__).read_bytes()+helper).digest())
    if receipt.exists() and ledger.exists() and receipt.read_text()==key().replace(digest.hexdigest(),previous.hexdigest()):
        digest=previous
    if not (receipt.exists() and ledger.exists() and receipt.read_text()==key()):
        output=scratch/(name+".tsv")
        result=subprocess.run(["kmutate",unit.name,"--root",".","--jobs","2","--max","40",
            "--seed","1","--fast",fast,"--run",cmd,"--out",str(output)],cwd=base,env=dict(os.environ,TE_BASE=str(base)))
        assert result.returncode in (0,1) and output.exists()
        rows=output.read_text().replace(str(base)+"/","")
        assert len(rows.splitlines())>1
        ledger.write_text(rows)
        receipt.write_text(key())
    rows=list(csv.DictReader(ledger.open(),delimiter="\t"))
    assert all(r["result"] in ("refused","SURVIVED") for r in rows)
    survivors=[r for r in rows if r["result"]!="refused"]
    print(name,len(rows),len(survivors),flush=True)
    return dict(sha256=digest.hexdigest(),faults=len(rows),survived=len(survivors))

if __name__=="__main__":
    results={name:sweep(name) for name in (sys.argv[1:] or tags)}
    if not sys.argv[1:]:
        path=group/"evidence.json"
        data=json.loads(path.read_text())
        data["rungs"]["2"]["sweeps"]=results
        path.write_text(json.dumps(data,indent=2)+"\n")
