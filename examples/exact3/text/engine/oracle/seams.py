"""Check the sibling imports and the same implementations in the joined program."""
from assemble import here, scratch
import csv
import hashlib
import json
import os
import re
import shutil

def verify(run, laser, source, target):
    result = json.loads(run(laser, "verify", source, "--lean", "--target="+target, "--json"))
    if not result["ok"] or not result["lean_certify_ok"] or result["counterexamples"] != 0:
        raise RuntimeError(f"Lean verification failed for {source} on {target}: {result}")
    n = result["lean_approved_sites"]
    return dict(approved=n, residual=result["lean_total_sites"]-n)

def files():
    return sorted(p for p in (here/"shared").glob("*.lsrk") if not p.name.endswith("_test.lsrk"))

def published(ledger, groups, coverage):
    """Require a real sibling, test, export list and per-consumer instructions."""
    with (here/"shared/checks.tsv").open() as table:
        builds = list(csv.DictReader(table, delimiter="\t"))
    listed = [s for s in ledger if s["state"] != "open"]
    assert [b["seam"] for b in builds] == [s["seam"] for s in listed]
    exports = (here/"EXPORTS.md").read_text()
    notes = (here/"LEAD-NOTES.md").read_text().split("## Import by group", 1)[1]
    sources = {p.stem:p for p in files()}
    for seam, build in zip(listed, builds):
        module = build["module"]
        source = sources[module]
        assert (here/"shared"/(module+"_test.lsrk")).is_file(), module
        path = str(source.relative_to(here))
        assert path in exports, path
        for name in re.findall(r"^pub (?:fn|record) (\w+)", source.read_text(), re.M):
            assert re.search(r"\b"+name+r"\b", exports), name
        waiting = seam["rows waiting"].split(",")
        for group, assigned in groups.items():
            callers = set(assigned).intersection(waiting)
            if not callers:
                continue
            section = notes.split("### "+group+"\n", 1)[1].split("\n### ", 1)[0]
            instructions = [line for line in section.splitlines() if "("+path+")" in line]
            for caller in callers:
                assert any(caller.removeprefix("text/engine/") in line for line in instructions), (group, path, caller)
        if seam["state"] == "adopted":
            assert any(coverage[p]["status"] == "complete" and int(coverage[p]["rung"]) >= 3
                       and path in coverage[p]["k_paths"].split() for p in waiting), path


def check(run):
    from groups import inventory
    from workspace import src
    groups = inventory()
    rows = {}
    for table in [here/"coverage.csv", *here.glob("*/coverage.csv")]:
        with table.open() as f:
            for row in csv.DictReader(f):
                assert row["rust_path"] not in rows
                rows[row["rust_path"]] = row
    with (here/"SEAMS.tsv").open() as f:
        ledger = list(csv.DictReader(f, delimiter="\t"))
    totals = []
    covered = set()
    for row in ledger:
        paths = row["rows waiting"].split(",")
        assert len(paths)==len(set(paths)) and row["state"] in ("open","published","adopted")
        assert row["kind"] in ("storage","payload","map","object","callback")
        total = sum((src/p).read_bytes().count(b"\n") for p in paths)
        assert total==int(row["lines waiting"])
        totals.append(total)
        covered.update(paths)
    assert totals==sorted(totals,reverse=True)
    assert all(k in covered for k,v in rows.items() if v["status"]=="partial")
    published(ledger, groups, rows)
    directory = scratch / "siblings"
    if directory.exists():
        shutil.rmtree(directory)
    directory.mkdir()
    digests = {}
    for p in files():
        shutil.copyfile(p,directory/p.name)
        digests[p.name]=hashlib.sha256(p.read_bytes()).hexdigest()
    # Typed arena rows use the same frozen schema as the joined graph.
    shutil.copyfile(here/"shared.lsrk",directory/"shared.lsrk")
    shutil.copyfile(here/"paint/ends.lsrk",directory/"ends.lsrk")
    for target in ("native64","wasm32"):
        run(os.environ["LASER"],"check","siblings/ends.lsrk","--target="+target)
    # Each test runs independently during mutation checks. The aggregate
    # needs just one import per symbol even when several suites use a row.
    imports,tests = {},[]
    for p in sorted((here/"shared").glob("*_test.lsrk")):
        source=p.read_text()
        digests[p.name]=hashlib.sha256(source.encode()).hexdigest()
        for line in re.findall('^from .+$',source,re.M):
            module, names = line.split(" import ", 1)
            imports.setdefault(module, {}).update(dict.fromkeys(names.split(", ")))
        tests.append(re.sub('^from .+$','',source,flags=re.M))
    assert len(imports) and len(tests)
    main=directory/"suite.lsrk"
    header = [module+" import "+", ".join(names) for module,names in imports.items()]
    main.write_text("\n".join(header+tests))
    laser=os.environ["LASER"]
    from test_report import checked
    arms = checked(run, laser, "siblings/suite.lsrk")
    assert arms["ok"] and arms["passed"] and not arms["failed"]
    assert set(arms["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    result=dict(sha256=digests, passed_per_arm=arms["passed"])
    for target in ("native64","wasm32"):
        result[target]=verify(run,laser,"siblings/suite.lsrk",target)
    run(laser,"build","siblings/suite.lsrk","--target=wasm32","--lean","--release","-o","replay.wasm")
    result["wasm"]=int(run("node",here/"oracle/wasm.mjs"))
    assert result["wasm"]==arms["passed"]
    return result

if __name__=="__main__":
    from run import run, commands, groups, compiler_pin, pin, rust_pin
    path=here/"shared/evidence.json"
    path.write_text('{"ok":false}\n')
    result=check(run)
    joint=groups.build(run,groups.inventory())
    assert pin==compiler_pin()
    doc=dict(ok=True,compiler_pin=pin,rust_pin=rust_pin,commands=commands,siblings=result,joined=joint)
    path.write_text(json.dumps(doc,indent=2)+"\n")
    print("shared",result["passed_per_arm"],result["wasm"],joint["symbols"],flush=True)
