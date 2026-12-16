"""Check the sampled mutation records against the programs they exercised."""
from collections import Counter
import csv, hashlib, json, os, sys
from pathlib import Path
import run, faults

def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))

def manifest():
    base=run.here
    previous=json.loads((base/"pre-shared-state.json").read_text())
    archive=base/"pre-shared-results.tsv"
    assert previous["records_sha256"]==hashlib.sha256(archive.read_bytes()).hexdigest()
    before=read(archive)
    rows=read(base/"sweep-results.tsv")
    units=(base.parent/"SOURCES.txt").read_text().splitlines()
    current=units[units.index("projection.lsrk"):]
    fresh=units[units.index("compose.lsrk"):]
    ledger=read(base/"sweeps.tsv")
    assert [r["file"] for r in ledger]==units
    assert {Path(r["file"]).name for r in rows}==set(fresh)
    reasons=read(base.parent/"mutation-survivors.tsv")
    counts=Counter()
    for entry in ledger:
        name=entry["file"]
        n=int(entry["seeded"])
        assert n==int(entry["refused"])+int(entry["survived"]) and int(entry["timeout"])==0
        assert int(entry["survived"])==int(entry["refused_after_new_tests"])+int(entry["equivalent"])
        if name not in current:
            continue
        actual=rows if name in fresh else before
        records=[r for r in actual if Path(r["file"]).name==name]
        assert len(records)==n and n>0
        assert sum(r["result"]=="refused" for r in records)==int(entry["refused"])
        assert Counter(r["line"] for r in records if r["result"]=="SURVIVED")==Counter(
            r["line"] for r in reasons if r["file"]==name)
        source=(base.parent/name).read_text().splitlines()
        for row in records:
            assert row["source"].strip()==source[int(row["line"])-1].strip()
            if name in fresh:
                counts[row["result"]]+=1
    assert set(counts)=={"refused","SURVIVED"}
    return dict(compiler_pin=os.environ["K_PIN"],command="kmutate tree/FILE --root . --jobs 2 --max 40 "
                "--run 'python3 -B tree/oracle/run.py retained'", cases=len(rows),
                earlier_inputs=previous["inputs_sha256"],
                detected=counts["refused"], equivalent=counts["SURVIVED"],
                inputs_sha256=faults.inputs("retained")[-1],
                records_sha256=hashlib.sha256((base/"sweep-results.tsv").read_bytes()).hexdigest())

def verify():
    actual=manifest()
    assert actual==json.loads((run.here/"sweep-state.json").read_text()), "tree sweep inputs changed"
    return actual

if __name__=="__main__":
    if sys.argv[1:]==["--record"]:
        (run.here/"sweep-state.json").write_text(json.dumps(manifest(),indent=2)+"\n")
    else:
        print(verify())
