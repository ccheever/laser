"""Check group-specific proofs and invalidate a sweep if any replay input changes."""
import csv
import hashlib
import json
import os
import re
import subprocess
import sys
from pathlib import Path

import groups
import seams
import stage
from assemble import link_contracts
from run import commands, compiler_pin, here, laser, run, scratch, test

root = here / "walk"
oracle = root / "oracle"


def checksum(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def inputs(arena):
    paths = [here / name for name in stage.support] + groups.members("walk")
    paths += [oracle / name for name in ("stage.py","mutant.py","sweep.sh","replay.lsrk")]
    paths += [here/"oracle"/name for name in ("section.py","assemble.py","groups.py","run.py","wasm.mjs")]
    paths += [root/"join.txt"] + [here/name/"join.txt" for name in stage.dependencies]
    paths += [oracle/"vectors"/(name+".bin") for name in stage.probes]
    if arena:
        paths.extend([root/"arena.lsrk", oracle/"arena_test.lsrk"])
        paths.extend(here / name for name in stage.arena_support)
    return {str(p.relative_to(here)):checksum(p) for p in paths}


def sweeps(pin):
    folder = root/"sweeps"
    receipt = folder/"inputs.json"
    old = json.loads(receipt.read_text()) if receipt.exists() else {}
    new = {}
    result = {}
    survivors = set()
    for file in groups.members("walk",native=True):
        name=file.stem
        path=folder/(name+".tsv")
        data=dict(compiler=pin,inputs=inputs(name=="arena"))
        if path.exists(): data["report"]=checksum(path)
        if data!=old.get(name) and "--record" not in sys.argv:
            subprocess.run(["bash","oracle/sweep.sh",name],check=True,cwd=root)
        data["report"]=checksum(path)
        with path.open() as f:
            rows=list(csv.DictReader(f, delimiter="\t"))
        assert len(rows)==40 and all(r["file"]==file.name and r["result"] in ("refused","SURVIVED") for r in rows)
        for row in rows:
            assert row["source"].strip()==file.read_text().splitlines()[int(row["line"])-1].strip()
            if row["result"]=="SURVIVED":
                survivors.add((file.name,row["line"],row["was"]+" to "+row["became"]))
        new[name]=data
        result[name]=dict(refused=sum(r["result"]=="refused" for r in rows),
                          total=len(rows),sha256=data["report"], command="bash oracle/sweep.sh "+name)
    with (root/"mutation-survivors.tsv").open() as f:
        expected={(r["file"],r["line"],r["change"]) for r in csv.DictReader(f,delimiter="\t") if r["reason"]}
    assert expected==survivors,(expected,survivors)
    if old!=new:
        receipt.write_text(json.dumps(new,indent=2,sort_keys=True)+"\n")
    return result


def arena_checks():
    source = "\n".join(groups.fragment(here / path) for path in stage.support+stage.arena_support)
    source += "\n"+"\n".join(groups.fragment(path) for path in groups.members("walk",native=True))+"\n"
    source = link_contracts(source)
    (scratch/"arena.lsrk").write_text(source)
    proof = {t:seams.verify(run,laser,"arena.lsrk",t) for t in ("native64","wasm32")}
    body=source+(oracle/"arena_test.lsrk").read_text()
    passed=test(body,"retained")
    run(laser,"build","retained.lsrk","--target=wasm32","--lean","--release","-o","replay.wasm")
    wasm=int(run("node",here/"oracle/wasm.mjs"))
    assert wasm==passed
    return dict(proof=proof,passed_per_arm=passed,wasm=wasm)


def main():
    version=run(laser,"--version").strip()
    pin=re.search(r"git=([0-9a-f]{40})",version)[1]
    assert pin==compiler_pin()
    if "--record" in sys.argv:
        print(sweeps(pin))
        return
    if "--arena" in sys.argv:
        print(arena_checks())
        return
    path=root/"evidence.json"
    data=json.loads(path.read_text())
    assert data["ok"] and data["compiler_pin"]==pin
    path.write_text('{"ok":false}\n')
    data["compiler_version"]=version
    for tag, digest in data["rungs"]["2"]["sha256"].items():
        assert checksum(oracle/"vectors"/(tag+".bin"))==digest,(tag,digest)
    snapshot=here.parents[1]/"base/snapshot"
    if snapshot.is_dir():
        newest=max(p.name for p in snapshot.iterdir() if p.is_dir() and p.name.isdigit())
        for f in stage.support:
            if f.startswith("vendor/base/"):
                assert (here/f).read_bytes()==(snapshot/newest/f.split("/",3)[3]).read_bytes(), f
        data["base_snapshot"]=newest
        print("base",newest)
    data["rungs"]["2"]["sweeps"]=sweeps(pin)
    data["rungs"]["1"]["retained"]=arena_checks()
    with (here/"GROUPS.tsv").open() as f:
        order=[r["group"] for r in csv.DictReader(f,delimiter="\t")]
    joined=groups.joined(order)
    joined["proof"]=seams.verify(run,laser,"joined.lsrk","native64")
    data["rungs"]["1"]["joined"]=joined
    data["rungs"]["1"]["commands"].extend(commands)
    assert compiler_pin()==pin
    path.write_text(json.dumps(data,indent=2)+"\n")
    print("verified",pin,joined["symbols"],"symbols")


if __name__=="__main__":
    main()
