"""Check ownership, joined inputs and the evidence for each published group."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import sys

from isolated import suite


def inputs():
    """Logical names stay stable for Rust adapters and focused mutations."""
    names={}
    for item in Path("join").read_text().splitlines():
        path=Path(item)
        name=str(path.with_suffix("")) if item.startswith("vendor/") else path.stem
        assert path.suffix==".lsrk" and name not in names,item
        names[name]=path
    return names


def table(file):
    with file.open() as f:
        rows=csv.DictReader(f)
        assert rows.fieldnames=="rust_path rust_lines kind status rung k_paths notes".split(),file
        return list(rows)


def inventory():
    groups={}
    seen=set()
    lead=table(Path("coverage.csv"))
    with open("GROUPS.tsv") as f:
        manifest=csv.reader(f,delimiter="\t")
        assert next(manifest)==["group","paths","needs","ready","state"]
        for name,paths,needs,ready,state in manifest:
            assert re.fullmatch("[a-z0-9_]+",name) and name not in groups,name
            deps=[] if needs=="-" else needs.split(",")
            assert len(set(deps))==len(deps) and set(deps)<=groups.keys(),(name,deps)
            assert state=="done" and ready=="yes",name
            files=paths.split(",")
            assert len(files)==len(set(files)) and seen.isdisjoint(files),name
            seen.update(files)
            root=Path(name)
            rows=table(root/"coverage.csv") if root.is_dir() else [r for r in lead if r["rust_path"] in files]
            assert len(rows)==len(files) and {r["rust_path"] for r in rows}==set(files),name
            if root.is_dir():
                assert (root/"check.sh").is_file() and not any(r["rust_path"] in files for r in lead),name
            lines=sum(int(r["rust_lines"]) for r in rows)
            assert 800<=lines<=6000,(name,lines)
            groups[name]=dict(files=len(files),rust_lines=lines,dependencies=deps,
                              state=state,ready=ready,rows=rows)
    assert len(lead)==sum(g["files"] for n,g in groups.items() if not Path(n).is_dir())
    assert {p.parent.name for p in Path(".").glob("*/coverage.csv")}<=groups.keys()
    rust=Path(os.environ["MOTION_RUST"])
    actual={str(p.relative_to(rust)) for folder in ("src","tests")
            for p in (rust/"motion"/folder).rglob("*.rs")}
    assert seen==actual,seen^actual
    return groups


def validate(name,details):
    rust=Path(os.environ["MOTION_RUST"])
    paths=set(inputs().values())
    owned=set()
    for row in details["rows"]:
        src=row["rust_path"]
        assert len((rust/src).read_bytes().split(b"\n"))==int(row["rust_lines"]),src
        assert row["kind"] in ("src","test") and row["rung"]=="3",src
        assert row["status"]==("complete" if row["kind"]=="src" else "replayed"),src
        links=[Path(f) for f in row["k_paths"].split()]
        assert links and all(p.exists() for p in links),(src,links)
        if row["kind"]=="src" and src!="motion/src/lib.rs":
            stem=src.removeprefix("motion/src/").removesuffix(".rs").replace("/","_")
            path=Path(name if Path(name).is_dir() else ".")/(stem+".lsrk")
            assert path in paths and path in links,(src,path)
            owned.add(path)
    if name=="engine":
        owned.add(Path(name if Path(name).is_dir() else ".")/"engine_index.lsrk")
    if Path(name).is_dir():
        assert owned==set(Path(name).glob("*.lsrk")) and owned<=paths,name
    return sorted(owned)


def checks(call):
    groups=inventory()
    for name,g in groups.items():
        g.pop("rows")
        if Path(name).is_dir():
            print("Checking group",name,flush=True)
            print(call("bash","check.sh","--validate",cwd=Path(name)),end="",flush=True)
            g["check"]="passed"
        else:
            g["check"]="combined"
    return groups


def publish(report):
    # Failed runs must also invalidate the per-group claims.
    ok=report["crate_rung3"] and not report["failures"]
    groups=inventory() if ok else {}
    for folder in sorted(Path(".").glob("*/coverage.csv")):
        root=folder.parent
        name=root.name
        result={k:report[k] for k in ("compiler_pin","rust_pin","host","crate_rung3","failures")}
        result.update(group=name,rustc=report.get("rustc"),combined="../evidence.json",
                      command="../"+report["command"].removeprefix("./"))
        if ok:
            g=groups[name]
            paths=validate(name,g)
            names={p.stem for p in paths}
            if name=="foundation":
                names.add("types")
            r=report["rung2"]
            g3=report["rung3"]
            owned=[x["rust_path"] for x in g["rows"]]
            bypassed=[x for x in owned if x in g3["bypassed"]]
            assert set(bypassed)=={x["rust_path"] for x in g["rows"] if x["kind"]=="src"}
            faults=[x for x in r["refused"] if x.split("/")[0] in names]
            captures=sorted({suite(x.split("/")) for x in faults})
            assert faults and captures,name
            result.update(paths=owned,needs=g["dependencies"],rust_lines=g["rust_lines"])
            result["rung1"]=dict(sources={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in paths},
                                 joined=report["rung1"]["sha256"],native64=report["rung1"]["native64"],
                                 wasm32=report["wasm32"]["wasm32"])
            result["rung2"]=dict(arms=r["arms"],vectors={k:r["vectors"][k] for k in captures},
                                 refused=faults,joined_passed=r["passed"],wasm_passed=len(report["wasm32"]["tests"]))
            result["rung3"]=dict(bypassed=bypassed,combined_passed=g3["passed"],
                                 omitted_modules=sorted(names & g3["adapter_omission"]["refused_by_module"].keys()))
        (root/"evidence.json").write_text(json.dumps(result,indent=2)+"\n")


def layout():
    # A path-only reorganization can be checked against a completed build.
    # This never runs in place of the default clean rebuild.
    report=json.loads(Path("evidence.json").read_text())
    assert report["compiler_pin"]==os.environ["K_PIN"] and report["rust_pin"]==os.environ["EXACT3_PIN"]
    assert report["crate_rung3"] and not report["failures"]
    data="\n".join(p.read_text() for p in inputs().values())+"\n"
    assert hashlib.sha256(data.encode()).hexdigest()==report["rung1"]["sha256"],"joined source changed"
    groups=inventory()
    for name,g in groups.items():
        validate(name,g)
    publish(report)
    print("Unchanged library,",len(groups),"groups,",sum(g["files"] for g in groups.values()),"distinct paths")


if __name__=="__main__":
    if len(sys.argv)==1:
        layout()
    else:
        name=sys.argv[1]
        validate(name,inventory()[name])
