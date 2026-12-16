"""Group evidence including vector provenance, storage and seeded failures."""
from collections import Counter
import json
import os
from pathlib import Path
import platform
import runpy
import sys
# The shared workspace helper resolves its input path during import.
# In K-only mode point it at a nonexistent directory and use no Rust files.
only_k=sys.argv[1:]==["k"]
if only_k:
    assert "RUST_TREE" not in os.environ
    os.environ["RUST_TREE"]=str(Path(os.environ["TMPDIR"])/"absent-tree")
    assert not Path(os.environ["RUST_TREE"]).exists()
sys.path.insert(0,str(Path(__file__).resolve().parents[2]/"oracle"))
from run import run, scratch, here, laser, compiler_pin, rust_pin, commands, test
from groups import fragment, members
from integrate import flags_for
import section
import runtime_calls
import storage
import owner
import seed
import sample
import itemize_generated as generated

folder=Path(__file__).resolve().parent
section.folder=folder
plan=runpy.run_path(str(folder/"stage.py"))
evidence=scratch/"evidence.json"

def provenance(pin):
    version=run(laser,"--version").strip()
    assert "git="+pin in version.split(),version
    snapshots=here.parents[1]/"base/snapshot"
    newest=max(p for p in snapshots.iterdir() if p.name.isdigit())
    vendor=here/"vendor/base/007"
    files={}
    for path in sorted(vendor.rglob("*")):
        if path.is_file():
            rel=path.relative_to(vendor)
            assert path.read_bytes()==(newest/rel).read_bytes(),path
            files[str(rel)]=newest.name
    assert "text.lsrk" in files
    print("base",files,flush=True)
    return dict(compiler=version,base=files,release_lto=os.environ["CARGO_PROFILE_RELEASE_LTO"])

def stock():
    section.record(plan)
    for name in plan["probes"]:
        path=name+".bin"
        assert (scratch/path).read_bytes()==(folder/"vectors"/path).read_bytes(),path

def build():
    evidence.unlink(missing_ok=True)
    pin=compiler_pin()
    inputs=provenance(pin)
    if only_k:
        section.scratch=folder/"vectors"
    else:
        rustc=run("rustc","--version").strip()
        assert rustc.startswith("rustc 1.100.1 ")
        stock()
    source="\n".join(fragment(here/p) for p in plan["support"])+"\n"
    source+="\n".join(fragment(p) for p in members("itemize"))+"\n"
    body,counts,digests=section.replay(plan)
    section.scratch=scratch
    passed=test(source+body,"cases")
    replay_commands=commands.copy()
    commands.clear()
    proof=section.build(source)
    run(laser,"build","cases.lsrk","--target=wasm32","--lean","--release","-o","replay.wasm")
    wasm=int(run("node",here/"oracle/wasm.mjs"))
    assert wasm==passed
    storage_check=storage.check()
    if only_k: owner.build()
    else: owner.test_owner()
    storage_check["owner"]=json.loads((scratch/"buffer.json").read_text())
    checks=dict(lean=proof,wasm=wasm,storage=storage_check,commands=commands.copy())
    commands.clear()
    if only_k:
        print("K only",counts,proof,storage_check,flush=True)
        return
    tests=section.integrate(plan)
    extra=runtime_calls.extra(run,scratch/"stock",scratch/"integrated",True)
    extra["supplement"]=runpy.run_path(str(folder/"faults.py"))["check"](run,commands,scratch/"integrated",flags_for(True))
    native=runtime_calls.audit(["itemize"])
    extra["generated"]=generated.check()
    integration=dict(extra=extra,native=native,commands=commands.copy(),tests=tests,bypassed=plan["bypassed"])
    assert compiler_pin()==pin
    differential=dict(commands=replay_commands,passed_per_arm=passed,vectors=counts,sha256=digests)
    result=dict(ok=True,group="itemize",compiler_pin=pin,rust_pin=rust_pin,rustc=rustc,host=platform.platform(),inputs=inputs,
                rungs={"1":checks,"2":differential,"3":integration})
    (scratch/"linked.json").write_text(json.dumps(result,indent=2)+"\n")
    return result

def finish(result):
    assert result["compiler_pin"]==compiler_pin()
    differential=result["rungs"]["2"]
    # Import the previous fixed results only under their original keys.
    # seed.faults reconstructs each complete mutated program and its hash.
    fixed=json.loads((folder/"fixed.json").read_text())
    cache=scratch/"mutants"
    cache.mkdir(exist_ok=True)
    if fixed["compiler"]==compiler_pin():
        for data in fixed["results"]:
            assert data["count"]>0
            key=data["sha256"]
            assert len(key)==64 and key.isalnum()
            (cache/(key+".json")).write_text(json.dumps(data))
    records=seed.faults()
    assert records.pop("control")["count"]==differential["passed_per_arm"]
    differential["mutations_refused"]={name:value["count"] for name,value in records.items()}
    differential["mutation_commands"]=[value["command"] for value in records.values()]
    differential["reused_fixed"]=sum(value in fixed["results"] for value in records.values())
    differential["mutation_sha256"]={name:value["sha256"] for name,value in records.items()}
    digest=sample.verified()
    rows=(folder.parent/"mutation-sample.tsv").read_text().splitlines()[1:]
    paths=[*members("itemize"),folder.parent/"storage.lsrk",folder.parent/"buffer.lsrk"]
    counts=Counter(line.split("\t")[0] for line in rows)
    assert set(counts)=={path.name for path in paths} and min(counts.values())>=6
    assert all(line.split("\t")[5]=="refused" for line in rows)
    differential["kmutate"]=dict(refused=len(rows),per_file=counts,hashes=digest,command="./check.sh sweep")
    evidence.write_text(json.dumps(result,indent=2)+"\n")
    print("itemize",differential["vectors"],"per arm",differential["passed_per_arm"],
          "mutations",len(records),"sample",len(rows),result["rungs"]["3"]["tests"])

if __name__=="__main__":
    result=build()
    if not only_k: finish(result)
