"""Check the real lead-generated sibling module and the flat production graph."""
from pathlib import Path
import csv, hashlib, json, os, shutil


def verify(c, work):
    root = Path.cwd()
    dest = work/"published"
    dest.mkdir(exist_ok=True)
    with open("GROUPS.tsv") as f:
        storage = next(r for r in csv.DictReader(f, delimiter="\t") if r["group"]=="storage")
    ledger = Path("storage/coverage.csv")
    staging = storage["state"]=="open" and ledger.exists() and len(ledger.read_text().splitlines())==1
    if staging:
        # groups.py accepts a missing ledger for an open group. Copy every source
        # and omit only the empty placeholder while the lead prepares its rows.
        tree = work/"style"
        if tree.exists():
            shutil.rmtree(tree)
        shutil.copytree(root,tree,ignore=lambda base,names: ["coverage.csv"] if Path(base)==root/"storage" else [])
        os.chdir(tree)
    try:
        c.run("python3","-B","shared/vendor.py",dest/"api.lsrk","entry_parsers","effect_link")
        joined = c.production(c.prepare(work,{},False))
        c.declared(joined)
    finally:
        os.chdir(root)
    c.stage["style_join"] = dict(sha256=hashlib.sha256(joined.encode()).hexdigest(),
                                 omitted_empty_open_ledger=staging)
    candidate = work/"style_join.lsrk"
    candidate.write_text(joined)
    assert json.loads(c.run(c.laser,"check",candidate,"--json"))["ok"]
    c.stage["style_join"]["ok"]=True
    probe = dest/"api_probe.lsrk"
    shutil.copy("shapes/oracle/api_probe.lsrk",probe)
    tests=json.loads(c.run(c.laser,"test",probe,"--json"))
    assert tests["ok"] and tests["arms"]==c.arms
    wasm=dest/"probe.wasm"
    c.run(c.laser,"build",probe,"--release","--lean","--target=wasm32","-o",wasm,"--json")
    names=json.loads(c.run("node","oracle/wasm.mjs",wasm))
    assert tests["passed"]==len(names)>0
    c.stage["callbacks"]=dict(sha256=hashlib.sha256((dest/"api.lsrk").read_bytes()).hexdigest(),
                              arms=tests["arms"],passed=tests["passed"],wasm=names)
    print("Shared callbacks",names,flush=True)
