"""Run the engine section gate plus owner, bypass and sweep checks."""
import csv
import re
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
import native_sweep,challenge,payload,paragraphs,seeds
import runpy

evidence=group/"evidence.json"
receipts=group/"oracle/sweeps/seeds.json"

def vectors(two):
    for tag,digest in two["sha256"].items():
        path=group/"oracle/vectors"/(tag+".zlib")
        data=(scratch/(tag+".bin")).read_bytes()
        assert hashlib.sha256(data).hexdigest()==digest
        assert zlib.decompress(path.read_bytes())==data,tag

def coverage(three):
    import groups
    from workspace import src
    assigned=groups.inventory()["selection"]
    with (group/"coverage.csv").open() as stream:
        rows=list(csv.DictReader(stream))
    assert sorted(r["rust_path"] for r in rows)==sorted(assigned)
    for row in rows:
        path=row["rust_path"]
        assert int(row["rust_lines"])==(src/path).read_bytes().count(b"\n")
        if row["kind"]=="test":
            assert row["status"]=="replayed"
    # The two classifiers are called inside K. Only the flat-array
    # lookup has no integrated caller, which uses te_break_lower.
    portable=set()
    for file in groups.members("selection"):
        portable.update(re.findall(r"(?m)^pub fn (te_\w+)\(",file.read_text()))
    indirect={"te_following":"te_hyphen_step","te_balance_kind":"te_selection_candidate"}
    direct=set(three["stock_return_refused"])
    assert set(indirect.values())<=direct
    assert portable-direct-set(indirect)=={"te_selection_lookup"}
    for file,prefix in [("owner","te_selection_"),("payload","te_payload_")]:
        methods=re.findall(r"(?m)^\tfn (\w+)\(",(group/(file+".lsrk")).read_text())
        assert methods and {prefix+m for m in methods}<=direct
    three["coverage"]={"paths":assigned,"internal":indirect,
        "replay_only":["te_selection_lookup"],"owner_probe":["te_selection_switch_queue"]}

def extra():
    data=json.loads(evidence.read_text())
    assert data["ok"] and data["compiler_pin"]==compiler_pin()
    one,two,three=[data["rungs"][i] for i in ("1","2","3")]
    one["owner"]=json.loads((scratch/"selection_owner.json").read_text())
    assert one["wasm"]==two["passed_per_arm"]
    one["payload_owner"]=json.loads((scratch/"payload_owner.json").read_text())
    two["seed_digest"]=hashlib.sha256(receipts.read_bytes()).hexdigest()
    vectors(two)
    results={name:sweep.sweep(name) for name in sweep.tags}
    count,owner=native_sweep.sweep()
    results.update(owner)
    results["payload"]=payload.check()
    results["payload"]["tests"]=results["payload"]["tests"]["passed"]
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
    commands.clear()
    refs=challenge.check()
    assert set(refs)==set(three["early_return_refused"])
    three["stock_return_refused"]=refs
    three["entry_count"]=len(refs)
    coverage(three)
    # The controls compile the binding boundary separately. Pin the three
    # staged Rust callers as well, so an edit that discards the result
    # after a successful binding return invalidates that audit.
    audit=json.loads((group/"oracle/callers.json").read_text())
    assert set(audit)=={"lines.rs","lines/hyphen.rs","lines/balance.rs"}
    for name,expected in audit.items():
        body=(scratch/"integrated/text/engine/src"/name).read_bytes()
        assert hashlib.sha256(body).hexdigest()==expected,name
    three["audited_callers"]=audit
    commands.clear()
    two["generated"]=paragraphs.compare(1000000)
    two["numbers"]=runpy.run_path(str(group/"oracle/float_cases.py"))["check"](1000000)
    two["generated_commands"]=commands.copy()
    print(two["generated"],two["numbers"],flush=True)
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
        seeds.install()
        section.main("selection","full")
        extra()
    except BaseException:
        evidence.write_text('{"ok":false}\n')
        raise
