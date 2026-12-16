"""Check the invocation-scoped line owner, including private refusals."""
import csv
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

group=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(group.parent/"oracle"))
from groups import fragment,here
from run import compiler_pin,run,scratch,laser
from test_report import checked

def check():
    base=scratch/"payload-check"
    base.mkdir(exist_ok=True)
    owner=fragment(group/"payload.lsrk")
    support="\n".join(fragment(here/p) for p in ("shared.lsrk","shared/placements.lsrk","shared/flow.lsrk","shared/columns.lsrk","shared/runs.lsrk","shared/levels.lsrk","shared/discretionary.lsrk","shared/item_rows.lsrk","shared/mapped_sources.lsrk")).replace("pub fn ","fn ")
    tests=(group/"oracle/payload.lsrk").read_text()
    (base/"support").write_text(support+"\n")
    (base/"payload.lsrk").write_text(owner)
    (base/"cases").write_text("\n"+tests)
    (base/"test.lsrk").write_text(support+"\n"+owner+"\n"+tests)
    def local(*args,**kwargs):
        return run(*args,cwd=base,**kwargs)
    n=checked(local,laser,"test.lsrk")
    fast='cat support payload.lsrk cases > test.lsrk && "$LASER" test test.lsrk --target=native64 --json'
    full=fast+' && cat support payload.lsrk > owner.lsrk && "$LASER" build owner.lsrk --owner TeSelectionLines --lean --release --emit-abi api --static-lib libowner.a --json'
    digest=hashlib.sha256()
    for raw in (compiler_pin().encode(),Path(__file__).read_bytes(),full.encode(),
                *(p.read_bytes() for p in (base/"support",base/"payload.lsrk",base/"cases"))):
        digest.update(hashlib.sha256(raw).digest())
    ledger=group/"oracle/sweeps/payload.tsv"
    receipt=ledger.with_suffix(".sha256")
    def key():
        return digest.hexdigest()+" "+hashlib.sha256(ledger.read_bytes()).hexdigest()+"\n"
    if not (receipt.exists() and ledger.exists() and receipt.read_text()==key()):
        output=scratch/"payload.tsv"
        result=subprocess.run(["kmutate","payload.lsrk","--root",".","--jobs","2","--max","40",
            "--seed","1","--fast",fast,"--run",full,"--out",str(output)],cwd=base)
        assert result.returncode in (0,1)
        ledger.write_text(output.read_text().replace(str(base)+"/",""))
        receipt.write_text(key())
    rows=list(csv.DictReader(ledger.open(),delimiter="\t"))
    assert rows and all(r["result"] in ("refused","SURVIVED") for r in rows)
    return dict(tests=n,sha256=digest.hexdigest(),faults=len(rows),
                survived=sum(r["result"]=="SURVIVED" for r in rows))

if __name__=="__main__": print(check())
