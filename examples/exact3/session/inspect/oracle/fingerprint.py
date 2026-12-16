"""Content provenance for sampled mutants. Never re-label an old sweep."""
from hashlib import sha256
from pathlib import Path
import json
import os
import sys


def fingerprint(name):
    paths = [Path(name+".lsrk"), Path("../types.lsrk"), Path("sources.order"),
             Path("oracle/render.py"), Path("oracle/state.lsrk"), Path("oracle/positions.json"),
             Path("oracle/sweep.py"), Path("oracle/wasm.js"), Path("oracle/assemble.py"), Path("sweep.sh")]
    if Path("inspect_model.lsrk").exists():
        paths.append(Path("inspect_model.lsrk"))
    edge=Path("oracle/edges",name+".lsrk")
    if edge.is_file(): paths.append(edge)
    paths.extend(Path("oracle").glob("*.jsonl"))
    paths.extend(Path("oracle").glob("test*.lsrk"))
    paths.extend(Path("vendor").rglob("*"))
    paths.extend(Path(p) for p in Path("sources.order").read_text().splitlines())
    files = {str(p): sha256(p.read_bytes()).hexdigest() for p in sorted(set(paths)) if p.is_file()}
    return {"compiler": os.environ["K_PIN"], "files": files}


if __name__ == "__main__":
    for name in sys.argv[1:]:
        path = Path("oracle/mutations", name+".tsv")
        result = fingerprint(name)
        result["sweep"] = sha256(path.read_bytes()).hexdigest()
        path.with_suffix(".json").write_text(json.dumps(result, indent=2)+"\n")

def counts():
    import csv
    records={}
    remaining=set()
    with Path("mutation-survivors.tsv").open() as f:
        for row in csv.DictReader(f,delimiter="\t"):
            assert row["reason"].strip()
            remaining.add((row["file"],row["line"],row["change"]))
    for path in sorted(Path("oracle/mutations").glob("*.tsv")):
        name=path.stem
        orig=json.loads(path.with_suffix(".json").read_text())
        assert orig.pop("sweep")==sha256(path.read_bytes()).hexdigest()
        with path.open() as f:
            rows=list(csv.DictReader(f,delimiter="\t"))
        same=orig==fingerprint(name)
        assert same, "stale mutation evidence for "+name
        assert len(rows)==40 and all(row["file"]==name+".lsrk" for row in rows)
        for row in rows:
            if row["result"]=="SURVIVED":
                remaining.remove((row["file"],row["line"],row["was"]+" to "+row["became"]))
        records[name]=dict(compiler=orig["compiler"],current=same,
            sampled=len(rows),refused=sum(row["result"]=="refused" for row in rows),
            survivors=sum(row["result"]=="SURVIVED" for row in rows))
        assert all(row["result"] in ("refused","SURVIVED") for row in rows)
    assert not remaining,remaining
    assert set(records)==set("position property style lookup select studio development".split())
    return records
