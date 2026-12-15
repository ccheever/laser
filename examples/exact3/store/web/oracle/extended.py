"""Run selected scheduled cases separately from the active suites."""
import csv
import json
import os
from pathlib import Path
import re
import shlex
import subprocess as sp

def file_evidence(evidence,schedule):
    # The original Rust names distinguish test execution from a code-path claim.
    log=(d/"integrated.log").read_text()
    ordinary=set(re.findall(r"^test (\S+)(?: - should panic)? \.\.\. ok$",log,re.M))
    scheduled=set(schedule)
    replayed={}
    totals={}
    for row in csv.DictReader(Path("coverage.csv").read_text().splitlines()):
        key=row["rust_path"]
        status=row["status"]
        count=totals.setdefault(row["rung"],{})
        count[status]=count.get(status,0)+1
        if status!="replayed":
            continue
        name=Path(key).stem
        if name=="allocations":
            prefix=""
        elif "/src/native/" in key:
            prefix={"group_tests":"native::group::tests"}.get(name,"native::"+name)
        elif name=="pointer_hits":
            prefix="run::levels::pointer_hits"
        elif name=="blocks":
            prefix="native::runs::blocks::allocation_tests"
        elif name=="advice":
            prefix="native::runs::values::advice_tests"
        elif name=="cache":
            prefix="native::runs::read::cache_tests"
        elif "/native_parts/" in key:
            prefix="native::parts::checks::"+name
        else:
            prefix="checks::"+"::".join(Path(key.split("/tests/checks/")[1]).with_suffix("").parts)
        cases=[t for t in ordinary if t.rpartition("::")[0]==prefix]
        extra=sorted(t for t in scheduled if t.rpartition("::")[0]==prefix)
        expected=(lane/"rust"/key).read_text().count("#[test]")
        assert len(cases)+len(extra)==expected>0,(key,expected,cases,extra)
        replayed[key]={"ordinary":sorted(cases),"scheduled":extra}
    evidence["rung3"]["replayed_files"]=replayed
    evidence["inventory"]["by_rung"]=totals


lane=Path(os.environ["LANE_ROOT"])
d=lane/"scratch/web"
env=dict(os.environ,SW_BINDINGS=str(d/"web.rs"),SW_LIB=str(d))
args=["cargo","test","--release","--offline","--locked","-p","exact-store-web",
      "-p","exact-store-web-host","--","--ignored","--test-threads=1",
      "checks::open_law::","checks::replay_law::","checks::run_law::",
      "checks::ahead::","checks::law::","checks::room::","checks::upgrade::",
      "checks::cycle::","checks::full::","checks::jobs::long_keys::","checks::six::"]
# Exercise the upgrade writer in its normal comparison mode.
env.pop("EXACT_STORE_WRITE_FIXTURE",None)
log=d/"extended.log"
with log.open("w") as out:
    p=sp.run(args,cwd=d/"overlay",stdout=out,stderr=sp.STDOUT,env=env)
data=log.read_text()
if p.returncode:
    raise RuntimeError(data[-3000:])
tests=re.findall(r"^test (checks::(?:open_law|replay_law|run_law|ahead|law|room|upgrade|cycle|full|jobs::long_keys|six)::\w+) \.\.\. ok$",data,re.M)
assert len(tests)==24,tests
path=d/"evidence.next.json"
evidence=json.loads(path.read_text())
assert evidence["compiler_pin"]==(Path(os.environ["KPORT"])/"compiler-pin").read_text().strip()
evidence["rung3"]["extended"]={"commands":[shlex.join(args)],"passed":len(tests),"cases":tests}
file_evidence(evidence,tests)
# Scratch may be on a different filesystem. Rename beside the destination.
output=Path("evidence.json")
temporary=output.with_suffix(".json.tmp")
temporary.write_text(json.dumps(evidence,indent=2)+"\n")
temporary.replace(output)
print("Additional ignored-by-default cases",len(tests))
