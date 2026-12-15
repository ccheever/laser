"""Audit the writer partition, join session K and run every landed group's check."""
import csv
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys
import tempfile
from combined import joined


def plan():
    with open("GROUPS.tsv") as f:
        rows=csv.DictReader(f,delimiter="\t")
        assert rows.fieldnames==["group","paths","needs","ready","state"]
        return {r["group"]:r for r in rows}


def inventory(rows):
    tree=Path(os.environ["RUST_TREE"])
    sources={str(p.relative_to(tree)):p.read_bytes().count(b"\n")
             for d in ["src","tests"] for p in (tree/"session"/d).rglob("*.rs")}
    assigned=set()
    groups={}
    for name,row in rows.items():
        assert re.fullmatch("[a-z0-9_]+",name) and name not in groups
        assert row["ready"] in ("yes","no") and row["state"] in ("lead","done","open")
        assert row["needs"]=="-" or set(row["needs"].split(","))<=groups.keys()
        files=row["paths"].split(",")
        assert len(set(files))==len(files) and assigned.isdisjoint(files)
        assigned.update(files)
        groups[name]=dict(state=row["state"],files=len(files),lines=sum(sources[p] for p in files))
    assert assigned==sources.keys()
    return dict(files=len(sources),lines=sum(sources.values()),groups=groups,
                host=platform.platform(),compiler_pin=os.environ["K_PIN"],rust_pin=os.environ["EXACT3_PIN"],
                rustc=subprocess.check_output(["rustc","--version"],text=True).strip())


def read_group(name,row):
    path=Path(name,"coverage.csv")
    evidence=Path(name,"evidence.json")
    data=json.loads(evidence.read_text())
    coverage=list(csv.DictReader(path.read_text().splitlines()))
    assert sorted(item["rust_path"] for item in coverage)==sorted(row["paths"].split(","))
    for item in coverage:
        f=Path(os.environ["RUST_TREE"])/item["rust_path"]
        assert int(item["rust_lines"])==f.read_bytes().count(b"\n"), f
    stats=dict(path=str(evidence),sha256=hashlib.sha256(evidence.read_bytes()).hexdigest(),
               command=f"./{name}/check.sh",rungs=Counter(item["rung"] for item in coverage),
               status=Counter(item["status"] for item in coverage))
    lines=Counter()
    for item in coverage:
        assert item["rung"] in ("0","1","2","3","4")
        lines[item["rung"]]+=int(item["rust_lines"])
    stats["rust_lines_by_rung"]=lines
    if name in ("checks","sources"):
        assert data["compiler_pin"]==os.environ["K_PIN"]
        assert data["rust_pin"]==os.environ["EXACT3_PIN"]
        stats.update(rung1=data["rung1"],rung2={k:v for k,v in data["rung2"].items() if k not in ("commands","rejected")},
                     seeds_rejected=len(data["rung2"]["rejected"]))
    if name=="checks":
        stats["adapter_groups"]=data["rung3"].get("joined_groups",["checks"])
        for phase in ["stock","rung3"]:
            stats[phase]={pkg:{k:v for k,v in result.items()
                if k in ("passed","failed","ignored","exit","only_with_k","only_in_stock","pinned_cases")}
                for pkg,result in data[phase].items() if isinstance(result,dict)}
    return stats


def check(rows,mode,library):
    landed=[name for name in rows if Path(name).is_dir()]
    if mode=="joined":
        return joined(landed)["ok"]
    if mode in ("replay","k-only","bench"):
        outcomes=[subprocess.call([f"./{name}/check.sh",mode]) if Path(name,"check.sh").is_file() else 1
                  for name in landed]
        return not any(outcomes)
    assert mode in ("all","--collect")
    previous={}
    if mode=="--collect" and Path("evidence.json").exists():
        previous=json.loads(Path("evidence.json").read_text())
    summary=inventory(rows)
    print(summary["files"],"files,",summary["lines"],"lines,",len(rows),"groups",flush=True)
    build=joined(landed,library) if mode=="all" else json.loads(Path("joined.json").read_text())
    assert build["groups"]==landed and build["compiler_pin"]==os.environ["K_PIN"]
    summary["joined"]={k:v for k,v in build.items() if k not in ("commands","inputs","modules")}
    ok=build["ok"]
    totals=Counter()
    lines=Counter()
    for name,row in rows.items():
        entry=summary["groups"][name]
        if name not in landed:
            totals["0"]+=entry["files"]
            lines["0"]+=entry["lines"]
            continue
        try:
            path=Path(name,"evidence.json")
            if mode=="all":
                prev=path.stat().st_mtime_ns if path.exists() else None
                env=os.environ.copy()
                env.pop("SES_JOINED",None)
                if name=="checks" and build["ok"] and "sources" in landed:
                    env["SES_JOINED"]=str(library)
                status=subprocess.call([f"./{name}/check.sh"],env=env)
                entry["exit"]=status
                ok=ok and not status
                if path.stat().st_mtime_ns==prev:
                    raise RuntimeError("no new group evidence")
            stats=read_group(name,row)
            if mode=="--collect":
                earlier=previous.get("groups",{}).get(name,{})
                prior=previous.get("lead",{}) if name=="checks" else earlier.get("evidence",{})
                if "exit" in earlier and prior.get("sha256")==stats["sha256"]:
                    entry["exit"]=earlier["exit"]
                    ok=ok and not entry["exit"]
                else:
                    ok=False
            if name=="checks":
                summary["lead"]=stats
                print(json.dumps(stats["rung3"],indent=2))
            else:
                entry["evidence"]=stats
            totals.update(stats["rungs"])
            lines.update(stats["rust_lines_by_rung"])
        except (OSError,ValueError,AssertionError,KeyError,RuntimeError) as e:
            entry["error"]=str(e) or "group inventory or evidence mismatch"
            print(name,entry["error"],flush=True)
            totals["0"]+=entry["files"]
            lines["0"]+=entry["lines"]
            ok=False
    assert sum(totals.values())==summary["files"] and sum(lines.values())==summary["lines"]
    summary["rungs"]=totals
    summary["rust_lines_by_rung"]=lines
    summary["crate_rung3"]=False
    Path("evidence.json").write_text(json.dumps(summary,indent=2)+"\n")
    return ok


if __name__=="__main__":
    with tempfile.TemporaryDirectory(prefix="ses_lib_",dir=os.environ["CARGO_TARGET_DIR"]) as lib:
        raise SystemExit(0 if check(plan(),sys.argv[1] if len(sys.argv)>1 else "all",Path(lib)) else 1)
