"""Check the lead production join without altering any group's ledger."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import sys


def scan(src):
    seen=set()
    sizes={}
    for line in src.splitlines():
        line=line.split("//")[0]
        decl=re.match(r"^(?:pub )?(fn|record|slab|sum|owner|const) +(\w+)",line)
        if decl:
            kind,name=decl.groups()
            assert name not in seen, name
            seen.add(name)
            sizes[name]=0
        for el,count in re.findall(r'FixedArray\[([ufi]\d+), *(\d+)\] *= *fixed_new',line):
            sizes[name]+=int(count)*int(el[1:])//8
    return dict(symbols=len(seen),max_fixed_bytes=max(sizes.values()))


def check(api,here,out,laser,run):
    sys.path.insert(0,str(api/"oracle"))
    old=os.environ["TMPDIR"]
    try:
        from groups import assignments, inventory, names, production, SOURCES
        groups=assignments()
        files=list(SOURCES)
        for name in groups:
            if name!="core":
                files.extend(production(name))
        files.extend(["projection.lsrk","boundary.lsrk"])
        symbols=names(files)
        src="\n".join(Path(p).read_text() for p in files)
        assert len(set(files))==len(files)
        assert all("jobs/"+p in files for p in (here/"SOURCES").read_text().split())
        scope=inventory()
        with open("GROUPS.tsv") as f:
            expected=next(r["paths"].split(",") for r in csv.DictReader(f,delimiter="\t") if r["group"]=="jobs")
        with open(here/"coverage.csv") as f:
            rows=list(csv.DictReader(f))
        assert sorted(expected)==sorted(r['rust_path'] for r in rows)
        for row in rows:
            p=row['rust_path']
            assert row["kind"]==scope[p]["kind"]
            # The lead counts the trailing empty segment in scope.tsv.
            assert int(row["rust_lines"])==int(scope[p]["rust_lines"])-1, p
            if os.environ.get("RUST_TREE") and sys.argv[1:] in ([],["check"]):
                assert (Path(os.environ["RUST_TREE"])/p).read_bytes().count(b"\n")==int(row["rust_lines"]),p
        owners=[Path("coverage.csv"),*Path(".").glob("*/coverage.csv")]
        claimed=[r["rust_path"] for path in owners for r in csv.DictReader(path.open())]
        assert all(claimed.count(p)==1 for p in expected)
    finally:
        os.chdir(here)
        os.environ["TMPDIR"]=old
        sys.path.pop(0)
    path=out/"jobs_combined.lsrk"
    path.write_text(src)
    start=len(run.commands)
    targets={}
    for target,options in [("native64",["--static-lib","libjobs_combined.a"]),("wasm32",["-o","jobs_combined.wasm"])]:
        flag="--target="+target
        d=json.loads(run(laser,"verify",path,flag,"--lean","--json"))
        assert d["ok"] and d["lean_certify_ok"]
        a,t=d["lean_approved_sites"],d["lean_total_sites"]
        targets[target]=dict(approved=a,residual=t-a,total=t)
        assert json.loads(run(laser,"build",path,flag,"--release","--lean",*options,"--json"))["ok"]
    return src,dict(sha256=hashlib.sha256(src.encode()).hexdigest(),targets=targets,
                    commands=run.commands[start:],symbols=symbols,owned_rows=len(rows))
