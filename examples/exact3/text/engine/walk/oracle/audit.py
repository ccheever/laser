"""Check group-specific proofs and invalidate a sweep if any replay input changes."""
import os
import csv
import hashlib
import json
import re
from pathlib import Path
from unittest.mock import patch

import groups
import owner
import seams
import stage
from assemble import link_contracts
from run import commands, compiler_pin, here, laser, run, scratch, test

root = here / "walk"
oracle = root / "oracle"


def checksum(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def inputs(name):
    paths = [here / name for name in stage.support] + groups.members("walk")
    paths += [oracle / name for name in ("stage.py","mutant.py","sweep.sh","replay.lsrk")]
    paths += [here/"oracle"/name for name in ("section.py","assemble.py","groups.py","run.py","wasm.mjs","test_report.py")]
    paths += [root/"join.txt"] + [here/name/"join.txt" for name in stage.dependencies]
    paths += [oracle/"vectors"/(name+".bin") for name in stage.probes]
    if name=="owner":
        paths.extend([root/"owner.lsrk",oracle/"owner_cases.rs",oracle/"owner.py",oracle/"owner_sweep.py"])
        paths.extend(here/path for path in owner.shared)
    if name=="arena":
        paths.extend([root/"arena.lsrk", oracle/"arena_test.lsrk"])
        paths.extend(here / name for name in stage.arena_support)
    return {str(p.relative_to(here)):checksum(p) for p in paths}


def sweeps(pin, refresh=()):
    folder = root/"sweeps"
    receipt = folder/"inputs.json"
    old = json.loads(receipt.read_text()) if receipt.exists() else {}
    new = {}
    result = {}
    survivors = set()
    for file in groups.members("walk",native=True):
        name=file.stem
        path=folder/(name+".tsv")
        data=dict(compiler=pin,inputs=inputs(name))
        if path.exists(): data["report"]=checksum(path)
        historical = name != "owner" and name not in refresh
        if historical:
            # The seams update leaves the earlier four implementations and
            # their tests intact. Keep the original manifests and pins.
            data = old[name]
            assert checksum(path) == data["report"]
            retained = ["walk/"+file.name]
            if name == "arena":
                retained += ["walk/oracle/arena_test.lsrk", *stage.arena_support]
            else:
                retained += [k for k in data["inputs"] if k.endswith((".lsrk",".bin","join.txt"))]
            for item in retained:
                assert checksum(here/item) == data["inputs"][item], item
        elif name not in refresh:
            assert data == old[name], "refresh mutated inputs for " + name
        with path.open() as f:
            rows=list(csv.DictReader(f, delimiter="\t"))
        assert len(rows)==40 and all(r["file"]==file.name and r["result"] in ("refused","SURVIVED") for r in rows)
        for row in rows:
            assert row["source"].strip()==file.read_text().splitlines()[int(row["line"])-1].strip()
            if row["result"]=="SURVIVED":
                survivors.add((file.name,row["line"],row["was"]+" to "+row["became"]))
        new[name]=data
        result[name]=dict(historical=historical,refused=sum(r["result"]=="refused" for r in rows),
                          total=len(rows),sha256=data["report"], compiler=data["compiler"], command="bash oracle/sweep.sh "+name)
    with (root/"mutation-survivors.tsv").open() as f:
        expected={(r["file"],r["line"],r["change"]) for r in csv.DictReader(f,delimiter="\t") if r["reason"]}
    assert expected==survivors,(expected,survivors)
    if old!=new:
        receipt.write_text(json.dumps(new,indent=2,sort_keys=True)+"\n")
    return result


def arena_checks():
    source = "\n".join(groups.fragment(here / path) for path in stage.support+stage.arena_support)
    source += "\n"+"\n".join(groups.fragment(path) for path in [*groups.members("walk"),root/"arena.lsrk"])+"\n"
    source = link_contracts(source)
    (scratch/"arena.lsrk").write_text(source)
    proof = {t:seams.verify(run,laser,"arena.lsrk",t) for t in ("native64","wasm32")}
    body=source+(oracle/"arena_test.lsrk").read_text()
    passed=test(body,"retained")
    run(laser,"build","retained.lsrk","--target=wasm32","--lean","--release","-o","replay.wasm")
    wasm=int(run("node",here/"oracle/wasm.mjs"))
    assert wasm==passed
    return dict(proof=proof,passed_per_arm=passed,wasm=wasm)


def joined_engine(order):
    # The itemize manifest currently omits its buffer owner. Add it to
    # this join only. Keep the lead's source, import and duplicate checks.
    members = groups.members
    additional = []

    def including_buffer(group, native=False):
        paths = members(group, native)
        buffer = here / "itemize/buffer.lsrk"
        if group == "itemize" and native and buffer.is_file() and buffer not in paths:
            paths.append(buffer)
            additional.append(str(buffer.relative_to(here)))
        return paths

    with patch.object(groups, "members", including_buffer):
        joined = groups.joined(order)
    joined["additional_owners"] = additional
    return joined


def main():
    version=run(laser,"--version").strip()
    pin=re.search(r"git=([0-9a-f]{40})",version)[1]
    assert pin==compiler_pin()
    path=root/"evidence.json"
    data=json.loads(path.read_text())
    assert data["ok"] and data["compiler_pin"]==pin
    path.write_text('{"ok":false}\n')
    data["compiler_version"]=version
    data["compiler_pin"]=pin
    assert data["rungs"]["1"]["wasm"] == data["rungs"]["2"]["passed_per_arm"]
    data["rungs"]["1"]["source_sha256"]=checksum(scratch/"engine.lsrk")
    assert data["rustc"] == run("rustc","--version").strip()
    with (root/"coverage.csv").open() as f:
        rows = list(csv.DictReader(f))
    assert len(rows) == 2
    data["coverage"] = {}
    for row in rows:
        rust_file = Path(os.environ["RUST_TREE"]) / row["rust_path"]
        assert int(row["rust_lines"]) == rust_file.read_bytes().count(b"\n")
        data["coverage"][row["rust_path"]] = dict(lines=int(row["rust_lines"]), sha256=checksum(rust_file))
        assert row["status"] == ("replayed" if row["kind"] == "test" else "complete")
    for tag, digest in data["rungs"]["2"]["sha256"].items():
        assert checksum(oracle/"vectors"/(tag+".bin"))==digest,(tag,digest)
    snapshot=Path(os.environ["WALK_BASE"])
    if snapshot.is_dir():
        newest=max(p.name for p in snapshot.iterdir() if p.is_dir() and p.name.isdigit())
        for f in stage.support:
            if f.startswith("vendor/base/"):
                assert (here/f).read_bytes()==(snapshot/newest/f.split("/",3)[3]).read_bytes(), f
        data["base_snapshot"]=newest
        print("base",newest)
    data["rungs"]["2"]["sweeps"]=sweeps(pin)
    proof=json.loads((scratch/"walk_owner.json").read_text())
    run("rustc","--edition=2021","-O","-L","native=.","-l","static=te_walk",
        oracle/"owner_cases.rs","-o","owner_cases")
    offset_cases=int(run("./owner_cases"))
    assert offset_cases==data["rungs"]["2"]["vectors"]["advance"]
    data["rungs"]["1"]["owner"]=dict(approved=proof["approved"],residual=proof["total"]-proof["approved"],
                                         sha256=checksum(scratch/"te_walk.lsrk"),offset_cases=offset_cases)
    data["rungs"]["1"]["retained"]=arena_checks()
    with (here/"GROUPS.tsv").open() as f:
        order=[r["group"] for r in csv.DictReader(f,delimiter="\t")]
    joined=joined_engine(order)
    joined["proof"]={t:seams.verify(run,laser,"joined.lsrk",t) for t in ("native64","wasm32")}
    data["rungs"]["1"]["joined"]=joined
    data["rungs"]["1"]["commands"].extend(commands)
    assert compiler_pin()==pin
    path.write_text(json.dumps(data,indent=2)+"\n")
    print("verified",pin,joined["symbols"],"symbols")


if __name__=="__main__":
    import sys
    if sys.argv[1:2] == ["--record"]:
        sweeps(compiler_pin(), sys.argv[2:])
    else:
        main()
