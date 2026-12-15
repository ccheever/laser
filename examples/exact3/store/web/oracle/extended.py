"""Run all scheduled cases separately from the active suites."""
import csv
import json
import os
from pathlib import Path
import re
import shlex
import subprocess as sp

def file_evidence(evidence,schedule,observed):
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
        helpers={
            "tests/checks/crash_schedules.rs":["explorer","cycle"],
            "tests/checks/full_schedule.rs":["full"],
            "tests/checks/mod.rs":["conformance","next","jobs"],
            "tests/checks/upgrade_fixture.rs":["upgrade"],
            "tests/measure/mod.rs":["allocations"],
            "tests/native_parts/mod.rs":["fills","jobs","tables","layout"],
            "tests/native_parts/model.rs":["fills","jobs","tables"]
        }
        consumers=helpers.get(key.removeprefix("store/web/"))
        if consumers is not None:
            assert "#[test]" not in (lane/"rust"/key).read_text()
            directory="native_parts" if "/native_parts/" in key else "checks"
            replayed[key]={"fixture_consumers":[
                "store/web/tests/"+("" if name=="allocations" else directory+"/")+name+".rs"
                for name in consumers]}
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
        profile=sorted(t for t in observed-ordinary if t.rpartition("::")[0]==prefix)
        expected=(lane/"rust"/key).read_text().count("#[test]")
        assert len(cases)+len(extra)+len(profile)==expected>0,(key,expected,cases,extra)
        replayed[key]={"ordinary":sorted(cases),"scheduled":extra,"observe_only":profile}
    for row in replayed.values():
        for key in row.get("fixture_consumers",[]):
            assert replayed[key]["ordinary"] or replayed[key]["scheduled"],key
    evidence["rung3"]["replayed_files"]=replayed
    evidence["inventory"]["by_rung"]=totals


lane=Path(os.environ["LANE_ROOT"])
d=lane/"scratch"/("web-"+os.environ["K_PIN"][:8])
env=dict(os.environ,SW_BINDINGS=str(d/"guarded.rs"),SW_LIB=str(d))
args=["cargo","test","--release","--offline","--locked","-p","exact-store-web",
      "-p","exact-store-web-host","--","--ignored","--test-threads=2"]
env.pop("EXACT_WEB_TEST_SKIP_K",None)
env["EXACT_STORE_DRAIN"]="j1 64000:3000:10:d"
# Exercise the upgrade writer in its normal comparison mode.
for key in ["EXACT_STORE_WRITE_FIXTURE","EXACT_STORE_PARTS_DUMP","EXACT_STORE_BURST_ROWS"]:
    env.pop(key,None)
log=d/"extended.log"
with log.open("w") as out:
    p=sp.run(args,cwd=d/"overlay",stdout=out,stderr=sp.STDOUT,env=env)
data=log.read_text()
if p.returncode:
    raise RuntimeError(data[-3000:])
tests=re.findall(r"^test ((?:checks|pool_tests)::\S+) \.\.\. ok$",data,re.M)
ordinary=(d/"integrated.log").read_text()
scheduled=set(re.findall(r"^test ((?:checks|pool_tests)::\S+) \.\.\. ignored",ordinary,re.M))
assert tests and len(set(tests))==len(tests) and set(tests)==scheduled,(tests,scheduled)
assert len(tests)==sum(map(int,re.findall(r"test result: ok. \d+ passed; 0 failed; (\d+) ignored",ordinary)))
profile=args[:args.index("--")]+["--features","exact-store-web/observe","--","--test-threads=2"]
with (d/"profile.log").open("w") as out:
    p=sp.run(profile,cwd=d/"overlay",stdout=out,stderr=sp.STDOUT,env=env)
log=(d/"profile.log").read_text()
if p.returncode:
    raise RuntimeError(log[-3000:])
observed=set(re.findall(r"^test (\S+)(?: - should panic)? \.\.\. ok$",log,re.M))
counts=re.findall(r"test result: ok. (\d+) passed; 0 failed; (\d+) ignored",log)
assert len(counts)==4 and all(int(n)>0 for n,_ in counts[:3]),counts
normal=set(re.findall(r"^test (\S+)(?: - should panic)? \.\.\. ok$",ordinary,re.M))
assert normal<=observed,(normal-observed)
assert "checks::read_checksum::writing_log_record_spans_uses_the_processor_checksum" in observed
path=d/"evidence.next.json"
evidence=json.loads(path.read_text())
pin=Path(os.environ["KPORT"])/"compiler-pin"
assert evidence["compiler_pin"]==os.environ["K_PIN"]
if pin.exists():
    assert evidence["compiler_pin"]==pin.read_text().strip()
evidence["rung3"]["extended"]={"commands":["EXACT_STORE_DRAIN='j1 64000:3000:10:d' "+shlex.join(args)],"passed":len(tests),"cases":tests}
evidence["rung3"]["observe"]={"commands":[shlex.join(profile)],
    "passed":sum(int(n) for n,_ in counts),
    "targets":{key:{"passed":int(n),"ignored":int(i)}
               for key,(n,i) in zip(["store","allocations","web_host","docs"],counts)}}
file_evidence(evidence,tests,observed)
# Scratch may be on a different filesystem. Rename beside the destination.
output=Path("evidence.json")
temporary=output.with_suffix(".json.tmp")
temporary.write_text(json.dumps(evidence,indent=2)+"\n")
temporary.replace(output)
print("Additional ignored-by-default cases",len(tests))
