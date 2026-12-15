"""Audit the writer partition and index the lead run without duplicating coverage."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys


def inventory():
    tree=Path(os.environ["RUST_TREE"])
    sources={str(p.relative_to(tree)):p.read_bytes().count(b"\n")
             for d in ["src","tests"] for p in (tree/"session"/d).rglob("*.rs")}
    assigned=set()
    groups={}
    with open("GROUPS.tsv") as f:
        rows=csv.DictReader(f,delimiter="\t")
        assert rows.fieldnames==["group","paths","needs","ready","state"]
        for row in rows:
            name=row["group"]
            assert re.fullmatch("[a-z0-9_]+",name) and name not in groups
            assert row["ready"] in ("yes","no") and row["state"] in ("lead","done","open")
            assert row["needs"]=="-" or set(row["needs"].split(","))<=groups.keys()
            files=row["paths"].split(",")
            assert len(set(files))==len(files) and assigned.isdisjoint(files)
            assigned.update(files)
            groups[name]=dict(state=row["state"],files=len(files),lines=sum(sources[p] for p in files))
            if name=="checks":
                coverage=list(csv.DictReader(Path(name,"coverage.csv").read_text().splitlines()))
                assert sorted(item["rust_path"] for item in coverage)==sorted(files)
                for item in coverage:
                    assert int(item["rust_lines"])==sources[item["rust_path"]]
                    for code in item["k_paths"].split():
                        assert Path(name,code).is_file()
    assert assigned==sources.keys()
    return dict(files=len(sources),lines=sum(sources.values()),groups=groups)


def collect(summary):
    evidence=Path("checks/evidence.json")
    data=json.loads(evidence.read_text())
    for key in ["host","rust_pin","compiler_pin","rustc"]:
        summary[key]=data[key]
    assert data["compiler_pin"]==os.environ["K_PIN"]
    assert data["rust_pin"]==os.environ["EXACT3_PIN"]
    summary["lead"]=dict(path=str(evidence),sha256=hashlib.sha256(evidence.read_bytes()).hexdigest(),
        command="./checks/check.sh",rung1=data["rung1"],
        rung2={k:v for k,v in data["rung2"].items() if k not in ("commands","rejected")},
        seeds_rejected=len(data["rung2"]["rejected"]))
    for phase in ["stock","rung3"]:
        summary["lead"][phase]={package:{k:v for k,v in row.items()
            if k in ("passed","failed","ignored","exit","only_with_k","only_in_stock")}
            for package,row in data[phase].items() if isinstance(row,dict)}
    summary["crate_rung3"]=False
    Path("evidence.json").write_text(json.dumps(summary,indent=2)+"\n")
    print(summary["files"],"files,",summary["lines"],"lines,",len(summary["groups"]),"groups")
    print(json.dumps(summary["lead"]["rung3"],indent=2))


if __name__=="__main__":
    summary=inventory()
    if sys.argv[1:]==["--collect"]:
        collect(summary)
    else:
        path=Path("checks/evidence.json")
        prev=path.stat().st_mtime_ns if path.exists() else None
        status=subprocess.call(["./checks/check.sh"])
        if path.exists() and prev!=path.stat().st_mtime_ns:
            collect(summary)
        else:
            raise SystemExit("The lead check did not publish new evidence")
        raise SystemExit(status)
