"""Validate published ownership before running group checks in dependency order."""
import csv
from pathlib import Path
import re


def checks(call):
    with open("coverage.csv") as ledger:
        sizes={r["rust_path"]:int(r["rust_lines"]) for r in csv.DictReader(ledger)}
    seen=set()
    groups={}
    with open("GROUPS.tsv") as manifest:
        rows=csv.reader(manifest,delimiter="\t")
        assert next(rows)==["group","paths","needs","ready","state"]
        for name,paths,needs,ready,state in rows:
            assert re.fullmatch("[a-z0-9_]+",name) and name not in groups,name
            deps=[] if needs=="-" else needs.split(",")
            assert len(set(deps))==len(deps) and set(deps)<=groups.keys(),(name,deps)
            assert state in ("lead","done","open") and ready in ("yes","no")
            files=paths.split(",")
            for file in files:
                assert file in sizes and file not in seen,(name,file)
                seen.add(file)
            lines=sum(sizes[file] for file in files)
            assert 800<=lines<=6000,(name,lines)
            groups[name]=dict(files=len(files),rust_lines=lines,dependencies=deps,state=state,ready=ready)
    assert seen==sizes.keys(),sorted(sizes.keys()-seen)
    for name,details in groups.items():
        root=Path(name)
        if (root/"check.sh").is_file():
            print("Checking group",name,flush=True)
            output=call("bash","check.sh",cwd=root)
            print(output,end="",flush=True)
            details["check"]="passed"
        elif (root/"coverage.csv").exists() or any(root.glob("*.lsrk")):
            raise RuntimeError(f"{name}/check.sh is missing from a landed group")
        else:
            details["check"]="combined" if details["state"]=="done" else "not landed"
    return groups
