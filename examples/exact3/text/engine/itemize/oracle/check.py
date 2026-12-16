"""Group evidence including vector provenance, storage and seeded failures."""
from collections import Counter
import json
import os
from pathlib import Path
import platform
import runpy
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[2]/"oracle"))
from run import run, scratch, here, laser, compiler_pin, rust_pin, commands, test
from groups import fragment, members
from integrate import flags_for
import section
import runtime_calls
import storage
import owner
import seed
import sweep

folder=Path(__file__).resolve().parent
section.folder=folder
plan=runpy.run_path(str(folder/"stage.py"))
evidence=folder.parent/"evidence.json"

def stock():
    section.record(plan)
    for name in plan["probes"]:
        path=name+".bin"
        assert (scratch/path).read_bytes()==(folder/"vectors"/path).read_bytes(),path

def build():
    evidence.write_text('{"ok":false}\n')
    pin=compiler_pin()
    rustc=run("rustc","--version").strip()
    assert rustc.startswith("rustc 1.100.1 ")
    stock()
    source="\n".join(fragment(here/p) for p in plan["support"])+"\n"
    source+="\n".join(fragment(p) for p in members("itemize"))+"\n"
    body,counts,digests=section.replay(plan)
    passed=test(source+body,"cases")
    replay_commands=commands.copy()
    commands.clear()
    proof=section.build(source)
    run(laser,"build","cases.lsrk","--target=wasm32","--lean","--release","-o","replay.wasm")
    wasm=int(run("node",here/"oracle/wasm.mjs"))
    assert wasm==passed
    storage_check=storage.check()
    owner.test_owner()
    storage_check["owner"]=json.loads((scratch/"buffer.json").read_text())
    checks=dict(lean=proof,wasm=wasm,storage=storage_check,commands=commands.copy())
    commands.clear()
    tests=section.integrate(plan)
    extra=runtime_calls.extra(run,scratch/"stock",scratch/"integrated",True)
    extra["supplement"]=runpy.run_path(str(folder/"faults.py"))["check"](run,commands,scratch/"integrated",flags_for(True))
    integration=dict(extra=extra,native=runtime_calls.audit(["itemize"]),commands=commands.copy(),tests=tests,bypassed=plan["bypassed"])
    assert compiler_pin()==pin
    differential=dict(commands=replay_commands,passed_per_arm=passed,vectors=counts,sha256=digests)
    result=dict(ok=True,group="itemize",compiler_pin=pin,rust_pin=rust_pin,rustc=rustc,host=platform.platform(),
                rungs={"1":checks,"2":differential,"3":integration})
    (scratch/"linked.json").write_text(json.dumps(result,indent=2)+"\n")
    return result

def finish(result):
    assert result["compiler_pin"]==compiler_pin()
    differential=result["rungs"]["2"]
    records=seed.faults()
    assert records.pop("control")["count"]==differential["passed_per_arm"]
    differential["mutations_refused"]={name:value["count"] for name,value in records.items()}
    differential["commands"].extend(value["command"] for value in records.values())
    differential["mutation_sha256"]={name:value["sha256"] for name,value in records.items()}
    digest=json.loads((folder.parent/"mutation.json").read_text())
    for name in ("replay","arena","owner"):
        assert digest[name]==sweep.fingerprint(name),"rerun ./check.sh sweep"
    rows=(folder.parent/"mutation-sample.tsv").read_text().splitlines()[1:]
    paths=[*members("itemize"),folder.parent/"storage.lsrk",folder.parent/"buffer.lsrk"]
    assert Counter(line.split("\t")[0] for line in rows)=={path.name:6 for path in paths}
    assert all(line.split("\t")[5]=="refused" for line in rows)
    differential["kmutate"]=dict(refused=len(rows),hashes=digest,command="./check.sh sweep")
    evidence.write_text(json.dumps(result,indent=2)+"\n")
    print("itemize",differential["vectors"],"per arm",differential["passed_per_arm"],
          "mutations",len(records),"sample",len(rows),result["rungs"]["3"]["tests"])

if __name__=="__main__":
    finish(build())
