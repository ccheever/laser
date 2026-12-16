"""Reuse the lead's recorder, linked test runner and evidence format."""
import json
import os
from pathlib import Path
import platform
import re
import runpy
import sys

folder=Path(__file__).resolve().parent
sys.path.insert(0,str(folder.parents[1]/"oracle"))
import section
from run import commands, compiler_pin, laser, run, rust_pin, scratch, test
from groups import fragment, here, members

section.folder=folder
plan=runpy.run_path(str(folder/"stage.py"))

def main(mode):
    evidence=scratch/"evidence.json"
    if mode=="full": evidence.unlink(missing_ok=True)
    pin=compiler_pin()
    from standalone import vendor
    snapshot=vendor()
    version=run("rustc","--version").strip()
    assert version.startswith("rustc 1.100.1 ")
    if mode in ("record","full"): section.record(plan)
    if mode=="record": return
    source="\n".join(fragment(here/p) for p in plan["support"])+"\n"
    source+="\n".join(fragment(p) for p in members("bidi"))+"\n"
    if mode=="bench":
        from timing import bench
        return bench(source,plan)
    if mode not in ("full","record"):
        import gzip
        for tag in plan["probes"]:
            (scratch/(tag+".bin")).write_bytes(gzip.decompress((folder/"vectors"/(tag+".bin.gz")).read_bytes()))
    body,counts,digests=section.replay(plan)
    body+="\n"+(folder/"guards.lsrk").read_text()
    ending=(folder/"termination.lsrk").read_text()
    body+="\n"+ending
    from guard_faults import faults,phases
    plan['mutations'].extend([*phases,*faults])
    print(counts,flush=True)
    for name,old,new in plan["mutations"]:
        assert source.count(old)==1,(name,source.count(old))
    if mode=="full":
        import gzip
        for tag in counts:
            data=(scratch/(tag+".bin")).read_bytes()
            assert data==gzip.decompress((folder/"vectors"/(tag+".bin.gz")).read_bytes()),tag
    if mode=="integrate":
        section.build(source)
        print(section.integrate(plan))
        return
    from mutations import mutants
    if mode=="mutations":
        print(mutants(source,body,plan["mutations"]))
        return
    passed=test(source+body,"cases")
    if mode=="test": return
    records=commands.copy()
    commands.clear()
    proof=section.build(source)
    run(laser,"build","cases.lsrk","--target=wasm32","--lean","--release","-o","replay.wasm")
    wasm=int(run("node",folder/"wasm.mjs"))
    assert wasm==passed
    proof_commands=commands.copy()
    commands.clear()
    refused={}
    if mode=="full":
        refused=mutants(source,body,plan["mutations"])
        guard="while size>1:\n\t\tlet half=size/2"
        assert source.count(guard)==1
        stuck=source.replace(guard,guard.replace(">1",">=1"))
        (scratch/"stuck.lsrk").write_text(stuck+"\n"+ending)
        run(laser,"build","stuck.lsrk","--target=wasm32","--lean","--release","-o","stuck.wasm")
        assert run("node",folder/"termination.mjs").strip()=="single_word_nontermination"
    differential=dict(commands=records+commands,word_nontermination_detected=mode=="full",passed_per_arm=passed,mutations_refused=refused,
                      vectors=counts,sha256=digests)
    commands.clear()
    tests=section.integrate(plan)
    import runtime_calls
    expected=set((folder/"native.txt").read_text().split())
    observed={event.name for event in (scratch/"called").iterdir()}
    assert expected
    runtime_calls.verify(expected,observed)
    integration=dict(tests=tests,native=dict(successful=sorted(observed)),commands=commands.copy(),
                     bypassed=plan["bypassed"])
    for cfg in ("direction","css"):
        run("rustc","--edition=2021","--cfg",cfg,"-O","-L","native=.","-l","static=te_"+cfg,
            folder/"owners.rs","-o","owner_"+cfg)
        result=list(map(int,run("./owner_"+cfg).split()))
        expected=[counts["paragraph"],counts["visual"]] if cfg=="direction" else [counts["tailor"]]
        assert result==expected+[16],result
        integration.setdefault("owner_replay",{})[cfg]=dict(cases=sum(expected),cancellations=result[-1])
        run("rustc","--edition=2021","--cfg",cfg,"--test","-O","-L","native=.","-l","static=te_"+cfg,
            folder/"owner_guards.rs","-o","guards_"+cfg)
        log=run("./guards_"+cfg)
        done,=re.findall(r"test result: ok. (\d+) passed",log)
        assert int(done)>0
        integration["owner_replay"][cfg]["extra_tests"]=int(done)
    from owner_recheck import probe
    probe("scarce",[],False)
    integration["low_memory_order"]=True
    from generate import check
    integration["generated_per_entry"]=check()
    from adapter_faults import check as negatives
    integration["adapter_faults"]=negatives()
    run("rustc","--edition=2021","-O","-L","native=.","-L","dependency=.",
        "--extern","engine_k=libengine_k.rlib","--extern","te_direction=libte_direction.rlib",
        "--extern","te_css=libte_css.rlib",folder/"invalid.rs","-o","invalid")
    invalid=int(run("./invalid"))
    assert invalid>=1_000_000
    integration["invalid_per_entry"]=invalid
    run("rustc","--edition=2021","-O","-L","native=.","-L","dependency=.",
        "--extern","te_direction=libte_direction.rlib",folder/"wide.rs","-o","wide")
    wide=int(run("./wide"))
    assert wide==1<<32
    integration["compact_ascii_bytes"]=wide
    integration["commands"]=commands.copy()
    proof["owners"]=json.loads((scratch/"bidi_owners.json").read_text())
    if mode=="full":
        from provenance import verify
        differential["sweep"]=verify(pin)
        assert compiler_pin()==pin
        evidence.write_text(json.dumps(dict(ok=True,group="bidi",base_snapshot=snapshot,compiler_pin=pin,rust_pin=rust_pin,
            rustc=version,host=platform.platform(),rungs={
                "1":dict(lean=proof,wasm=wasm,commands=proof_commands),
                "2":differential,"3":integration}),indent=2)+"\n")
    print(counts,passed,wasm,len(refused),integration["tests"])

if __name__=="__main__": main(sys.argv[1] if len(sys.argv)>1 else "full")
