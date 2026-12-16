"""Check the inputs of the saved kmutate samples, including the whole K join."""
import csv
import hashlib
import json
import os
from pathlib import Path
import runpy
import sys

folder=Path(__file__).resolve().parent
root=folder.parent
engine=root.parent
manifest=root/"mutation-provenance.json"
sample=root/"mutation-sample.tsv"
survivors=root/"mutation-survivors.tsv"

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter="\t"))

def key(row):
    return tuple(row[k] for k in ("file","line","was","became"))

def describe(pin):
    plan=runpy.run_path(str(folder/"stage.py"))
    scripts=["stage.py","owners.rs","sweep.py","replay.lsrk","wasm.mjs"]
    paths={root/"join.txt",root/"native.txt",folder/"native.txt"}
    paths.update(folder/s for s in scripts)
    paths.update(engine/p for p in plan["support"])
    paths.update(root.glob("*.lsrk"))
    paths.update((engine/"vendor").rglob("*.lsrk"))
    paths.update(folder.glob("vectors/*.bin.gz"))
    # The parent provides the join, byte-literal and vector-record format.
    paths.update(engine/"oracle"/n for n in ("groups.py","section.py","run.py"))
    records=rows(sample)
    equivalent=rows(survivors)
    attempts={}
    for r in records:
        assert r["result"] in ("refused","SURVIVED"),r
        path=root/r["file"]
        assert path in paths and r["was"] in path.read_text().splitlines()[int(r["line"])-1],r
        file=attempts.setdefault(r["file"],dict(refused=0,SURVIVED=0))
        file[r["result"]]+=1
    pending=[r for r in records if r["result"]=="SURVIVED"]
    for r in equivalent:
        assert r["reason"] and key(r) in {key(item) for item in pending}
        pending.remove(next(item for item in pending if key(item)==key(r)))
    assert attempts and all(sum(counts.values())==40 for counts in attempts.values())
    return dict(compiler_pin=pin, sample_sha256=sha(sample),equivalences_sha256=sha(survivors),
                files={str(p.relative_to(engine)):sha(p) for p in sorted(paths)},
                outcomes=attempts, named_equivalences=len(equivalent), followup_cases=len(pending))

def verify(pin):
    saved=json.loads(manifest.read_text())
    actual=describe(pin)
    if actual!=saved:
        old=saved.get("files",{})
        changed=[p for p,h in actual["files"].items() if old.get(p)!=h]
        raise ValueError(f"stale sweep pin, sample or inputs {changed}")
    return dict(manifest_sha256=sha(manifest),outcomes=actual["outcomes"],
                named_equivalences=actual["named_equivalences"],followup_cases=actual["followup_cases"])

if __name__=="__main__":
    # Only import raw results explicitly. A full check never replaces them.
    assert sys.argv[1:]==["--record"]
    base=Path(os.environ["TMPDIR"])/"mutations"
    reports=sorted(base.glob("*/results.tsv"))
    assert reports
    with sample.open("w") as f:
        writer=csv.DictWriter(f,fieldnames="file line class was became result seconds".split(),
                              delimiter="\t",lineterminator="\n",extrasaction="ignore")
        writer.writeheader()
        for report in reports:
            writer.writerows(rows(report))
    manifest.write_text(json.dumps(describe(os.environ["K_PIN"]),indent=2)+"\n")
