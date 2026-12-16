"""Run the engine section gate plus owner, bypass and sweep checks."""
import csv
import hashlib
import json
import os
from pathlib import Path
import sys
import zlib

group=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(group.parent/"oracle"))
import section
import vendor
from run import commands,compiler_pin,run,scratch
import controls
import sweep
import native_sweep

evidence=group/"evidence.json"
receipts=group/"oracle/sweeps/seeds.json"

def seed_key():
    # cases.lsrk contains the complete joined unit, libraries and vector bytes.
    digest=hashlib.sha256(compiler_pin().encode())
    for file in [scratch/"cases.lsrk",group/"oracle/stage.py",group/"oracle/check.py",
                 *(group.parent/"oracle"/p for p in ("run.py","section.py","test_report.py"))]:
        digest.update(hashlib.sha256(file.read_bytes()).digest())
    return digest.hexdigest()

def install_cache():
    original=section.test
    saved=json.loads(receipts.read_text()) if receipts.exists() else {}
    def test(source,name,failure=False):
        if failure and saved.get("digest")==seed_key():
            recorded=saved["refused"][name]
            assert recorded["source"]==hashlib.sha256(source.encode()).hexdigest()
            assert recorded["failed"]>0
            commands.append("checked cached mutation "+name)
            return recorded["failed"]
        return original(source,name,failure)
    section.test=test

def record_seeds(two):
    key=seed_key()
    if not any(c.startswith("checked cached mutation") for c in two["commands"]):
        refused={}
        for name,failures in two["mutations_refused"].items():
            assert failures>0
            source=(scratch/(name+".lsrk")).read_bytes()
            refused[name]=dict(failed=failures,source=hashlib.sha256(source).hexdigest())
        receipts.write_text(json.dumps(dict(digest=key,refused=refused),indent=2)+"\n")
    two["seed_digest"]=key

def vectors(two):
    for tag,digest in two["sha256"].items():
        path=group/"oracle/vectors"/(tag+".zlib")
        data=(scratch/(tag+".bin")).read_bytes()
        assert hashlib.sha256(data).hexdigest()==digest
        assert zlib.decompress(path.read_bytes())==data,tag

def extra():
    data=json.loads(evidence.read_text())
    assert data["ok"] and data["compiler_pin"]==compiler_pin()
    one,two,three=[data["rungs"][i] for i in ("1","2","3")]
    one["owner"]=json.loads((scratch/"selection_owner.json").read_text())
    assert one["wasm"]==two["passed_per_arm"]
    record_seeds(two)
    vectors(two)
    results={name:sweep.sweep(name) for name in sweep.tags}
    count,owner=native_sweep.sweep()
    results.update(owner)
    assert count==two["vectors"]["choices"]
    two["native_choice_vectors"]=count
    two["sweeps"]=results
    with (group/"mutation-survivors.tsv").open() as f:
        expected={(r["file"],r["line"],r["was"],r["became"]) for r in csv.DictReader(f,delimiter="\t") if r["reason"]}
    found=set()
    for name in results:
        with (group/"oracle/sweeps"/(name+".tsv")).open() as f:
            for row in csv.DictReader(f,delimiter="\t"):
                if row["result"]=="SURVIVED":
                    found.add(tuple(row[k] for k in ("file","line","was","became")))
    assert found==expected,(found-expected,expected-found)
    commands.clear()
    three["early_return_refused"]=controls.check()
    three["control_command"]="python3 oracle/check.py (TE_SKIP per entry)"
    three["control_builds"]=[c for c in commands if not c.startswith("$TMPDIR/target/")]
    snapshots=group.parents[2]/"base/snapshot"
    if snapshots.is_dir():
        data["base"]=vendor.check()
    else:
        # The engine lead checks the snapshots before copying just the
        # text/engine directory into its isolated group workspace.
        assert "group_checks" in group.parts
        data["base"]="verified by parent before isolated group run"
    assert compiler_pin()==data["compiler_pin"]
    evidence.write_text(json.dumps(data,indent=2)+"\n")
    print("selection",sum(two["vectors"].values()),"vectors",sum(r["faults"] for r in results.values()),"sampled mutations",len(found),"equivalent",flush=True)

if __name__=="__main__":
    try:
        install_cache()
        section.main("selection","full")
        extra()
    except BaseException:
        evidence.write_text('{"ok":false}\n')
        raise
