"""Only record rungs whose commands have returned success."""
import json
import os
from pathlib import Path
import platform
import re
import sys

kind, phase, command, logfile = sys.argv[1:]
path = Path("evidence.json")
log = Path(logfile).read_text()
data = dict(rust_pin=os.environ["EXACT3_PIN"],
            compiler_pin=(Path(os.environ["KPORT"])/"compiler-pin").read_text().strip(),
            host=platform.platform(), rungs={})
if phase != "reference":
    old = json.loads(path.read_text())
    assert old["compiler_pin"] == data["compiler_pin"]
    data = old

def counts():
    totals = re.findall(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored; 0 measured; 0 filtered out",log)
    assert totals and sum(int(p) for p,i in totals)>0
    return dict(passed=sum(int(p) for p,i in totals),ignored=sum(int(i) for p,i in totals))

if phase=="reference":
    data["reference"]=dict(command=command,**counts())
elif phase=="build":
    arms = re.search(r"(\d+)/(\d+) passed \(Native -O3 == ASan/UBSan == Pilot\)",log)
    assert arms[1]==arms[2]
    wasm = int(re.search(r"(\d+) Wasm tests passed",log)[1])
    pairs = re.findall(r"LEAN (\d+)/(\d+)",log)
    assert len(pairs)==2
    data["rungs"]["1"]=dict(command=command,**{
        target:dict(approved=int(x),residual=int(y)-int(x))
        for target,(x,y) in zip(["native64","wasm32"],pairs)})
    data["replay"]=dict(command=command,three_arm_passed=int(arms[1]),wasm_passed=wasm,
        vectors=int(re.search(r"(\d+) vector operations",log)[1]),
        differential=[line for line in log.splitlines() if "comparisons" in line or "draws," in line or "distinct verifier calls" in line or "origins passed" in line])
elif phase=="mutate":
    killed=log.count("mutation refused")
    assert killed>0
    data["rungs"]["2"]=dict(replay=data["replay"],command=command,mutations_refused=killed)
elif phase=="integrate":
    assert "2" in data["rungs"]
    crate,dependent,own = ("exact-data-crypto","exact-js-ibex",4) if kind=="crypto" else ("exact-trust","exact-delivery",6)
    totals=counts()
    assert totals['passed']>own and f"{own} passed; 0 failed" in log
    data["rungs"]["3"]=dict(command=command,crate=crate,crate_passed=own,dependent=dependent,
        dependent_passed=totals['passed']-own,ignored=totals['ignored'])
else:
    raise ValueError(phase)
path.write_text(json.dumps(data,indent=2)+"\n")
