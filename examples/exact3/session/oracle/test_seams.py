"""Cross-check the published inventory, coverage and current mutation samples."""
from collections import Counter
import csv
import hashlib
import json
import re
from pathlib import Path
import runpy


def table(path,delimiter="\t"):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter=delimiter))


def check():
    coverage={}
    for group in table(Path("GROUPS.tsv")):
        path=Path(group["group"])/"coverage.csv"
        if path.exists():
            for row in table(path,","):
                assert row["rust_path"] not in coverage
                coverage[row["rust_path"]]=row
    needs=0
    for line in Path("NEEDS.md").read_text().splitlines():
        if line.startswith("| ") and "session/src/" in line:
            owner,types,operation,paths,count=map(str.strip,line.split("|")[1:-1])
            files=paths.split(", ")
            assert owner and types and operation and len(files)==len(set(files))
            assert sum(int(coverage[p]["rust_lines"]) for p in files)==int(count),line
            needs+=1
    print("Dependency requests",needs)
    seams=table(Path("SEAMS.tsv"))
    assert list(seams[0])==["seam","kind","rows waiting","lines waiting","state"]
    assert len({r["seam"] for r in seams})==len(seams)
    assert any(r["seam"]=="exact-image-api" for r in seams)
    waiting=set()
    counts=Counter()
    for row in seams:
        assert row["kind"] in {"object","callback","payload","storage","map"}
        assert row["state"] in {"open","published","adopted"}
        paths=row["rows waiting"].split(",")
        assert len(paths)==len(set(paths))
        counts[row["state"]]+=1
        if row["seam"]=="CliOutcome":
            assert paths==["cli/src/ops/verify.rs","cli/src/build_why.rs"]
            external={r["rust_path"]:int(r["rust_lines"]) for r in table(Path("../cli/release/coverage.csv"),",")}
            assert sum(external[p] for p in paths)==int(row["lines waiting"])==143
            assert row["kind"]=="storage" and row["state"] in ("published","adopted")
            continue
        if row["seam"]=="exact-image-api":
            # Consumer lines are in the engine inventory, never session credit.
            assert paths==["engine/core-engine/src/image_sizes.rs"]
            assert row["kind"]=="payload" and row["lines waiting"]=="0"
            assert row["seam"] in Path("EXPORTS.md").read_text()
            assert row["state"] in {"published","adopted"}
            continue
        assert sum(int(coverage[p]["rust_lines"]) for p in paths)==int(row["lines waiting"]),row
        waiting.update(paths)
    sizes=[int(r["lines waiting"]) for r in seams]
    assert sizes==sorted(sizes,reverse=True)
    complete=[p for p in waiting if coverage[p]["status"]=="complete"]
    print("Seams",dict(counts))
    for label,paths in (("Referenced",waiting),("Complete among these",complete)):
        print(label,len(paths),"files",sum(int(coverage[p]["rust_lines"]) for p in paths),"lines")
    shared=Path("shared")
    report=json.loads((shared/"evidence.json").read_text())
    from outcome_sweep import verify
    verify()
    outcome=json.loads(Path("oracle/cli_outcome.json").read_text())
    assert outcome["compiler_pin"]==report["compiler_pin"]
    assert outcome["passed"]==outcome["wasm"]==2*outcome["cases"]>=210
    assert set(outcome["arms"])==set(report["arms"])
    assert outcome["sha256"]["cli_outcome.lsrk"]==report["inputs"]["cli_outcome.lsrk"]
    assert outcome["sha256"]["verify.jsonl"]==hashlib.sha256(Path("../cli/release/oracle/verify.jsonl").read_bytes()).hexdigest()
    projection=json.loads(Path("oracle/image_projection.json").read_text())
    assert projection["compiler_pin"]==report["compiler_pin"]
    assert projection["sha256"]["image_projection.lsrk"]==report["inputs"]["image_projection.lsrk"]
    assert projection["cases"]==projection["wasm"]==sum(projection["verdicts"].values())>=50
    assert set(projection["arms"])==set(report["arms"])
    refused=[name for f in (shared/"negative").glob("*.lsrk")
             for name in re.findall(r"^pub fn (test_\w+)",f.read_text(),re.M)]
    assert sorted(refused)==sorted(report["refused"])
    builder=runpy.run_path("shared/check.py")
    assert report["inputs"]=={f.name:hashlib.sha256(f.read_bytes()).hexdigest()
                              for f in [Path("types.lsrk"),*shared.glob("*.lsrk"),*builder["base_files"](shared)]}
    exports=Path("EXPORTS.md").read_text()
    survivors=table(shared/"mutation-survivors.tsv")
    mutations=Counter()
    names=set()
    for provider,public in builder["providers"](shared):
        assert str(provider) in exports,provider
        for symbol in public:
            assert re.search(r"\b"+symbol+r"\b",exports) and symbol not in names,symbol
            names.add(symbol)
        assert (shared/"tests"/provider.name).is_file()
        sample=table(shared/"mutations"/(provider.stem+".tsv"))
        assert sample
        lines=provider.read_text().splitlines()
        for row in sample:
            assert Path(row["file"]).name==provider.name
            assert row["source"]==lines[int(row["line"])-1].strip(),row
            if row["result"]!="refused":
                assert row["result"]=="SURVIVED"
                assert any(s["file"]==provider.name and s["line"]==row["line"] and s["reason"] for s in survivors),row
            mutations[row["result"]]+=1
    assert len(survivors)==mutations["SURVIVED"]
    print(len(names),"public names, mutation samples",dict(mutations))


if __name__=="__main__":
    check()
