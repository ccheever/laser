"""Verify the retained per-file samples. A historical pin stays historical."""
import csv
import hashlib
from pathlib import Path
from modules import local
from subset import subset

def read(name):
    with open(name) as f:
        return list(csv.DictReader(f,delimiter="\t",quoting=csv.QUOTE_NONE))

def digest(parts):
    h=hashlib.sha256()
    for block in parts:
        h.update(len(block).to_bytes(8,"little"))
        h.update(block)
    return h.hexdigest()

def manifest():
    vendor=sorted(p for p in Path("vendor").rglob("*") if p.is_file())
    files=sorted(Path().glob("*.lsrk"))
    scripts=[Path("oracle")/s for s in ("modules.py","fault.py","recheck.py","replay.py","subset.py",
                                       "native_fault.py","sweeps.py")]
    def inputs(paths):
        return digest(b for p in paths for b in (str(p).encode(),p.read_bytes()))
    dependencies=inputs(vendor+scripts+[Path("shared.lsrk")])
    code=local("\n".join(p.read_text() for p in sorted(Path().glob("vendor/*/**/*.lsrk"))+files))
    vectors=Path("oracle/vectors.txt").read_text()
    samples=read("oracle/ownership-sample.tsv")
    rechecks=read("oracle/ownership-rechecks.tsv")
    reasons=read("mutation-survivors.tsv")
    pins=read("oracle/ownership-pins.tsv")
    assert sorted(r["file"] for r in pins)==[str(f) for f in files]
    result={}
    for row in pins:
        path=Path(row["file"])
        assert hashlib.sha256(path.read_bytes()).hexdigest()==row["sha256"],path
        def rows(table):
            return [r for r in table if r["file"]==str(path)]
        raw=rows(samples)
        checked=rows(rechecks)
        assert len(raw)==int(row["sample"])<=40
        for r in raw:
            if r["result"]!="refused":
                assert any(c["line"]==r["line"] and c["was"]==r["was"] and
                           c["became"]==r["became"].replace("(removed)","") for c in checked),r
        for c in checked:
            line=path.read_text().splitlines()[int(c["line"])-1]
            assert line[int(c["column"])-1:].startswith(c["was"]),c
            if c["result"]!="refused":
                assert c["result"]=="passed" and any(r["line"]==c["line"] and
                    r["change"].endswith("column "+c["column"]) for r in rows(reasons)),c
        tests=subset(code,vectors,path.stem) if path.stem!="shared" else ""
        result[path.name]=digest([path.read_bytes(),dependencies.encode(),tests.encode(),
            repr([row,raw,checked,rows(reasons)]).encode()])
    return {"modules":result,"dependencies":dependencies,
            "vectors":inputs([Path("oracle/vectors.txt")]),
            "full_replay":inputs(files+sorted(Path("oracle").glob("*.lsrk")))}

def verify():
    import json
    current=manifest()
    expected=json.loads(Path("oracle/sweep-inputs.json").read_text())
    assert current==expected, "mutation evidence changed, check per-file digests"
    return {"inputs":current,"recorded_pins":{r["file"]:r["compiler"] for r in read("oracle/ownership-pins.tsv")}}

if __name__=="__main__":
    import json
    print(json.dumps(manifest(),indent=2,sort_keys=True))
