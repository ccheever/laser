"""Run source faults in private copies and reject any unexplained survivor."""
import csv
import json
import os
from pathlib import Path
import subprocess

def automatic(identity, execute=True):
    fields=("file","line","was","became")
    def signature(row):
        return tuple(row[k] for k in fields)
    with Path("mutation-survivors.tsv").open() as src:
        allowed={signature(row) for row in csv.DictReader(src,delimiter="\t")}
    totals={}
    seen=set()
    folder=Path(os.environ["CARGO_TARGET_DIR"])/"symbols/mutations"
    for path in Path("order").read_text().splitlines():
        file=Path(path).stem
        report=folder/(file+".tsv")
        limit=40 if file=="v0" else 12
        if execute:
            report.unlink(missing_ok=True)
            result=subprocess.run(["bash","oracle/mutate.sh",file],env=dict(os.environ,SAMPLES=str(limit)))
            if result.returncode not in (0,1): raise RuntimeError(file)
        with report.open() as src:
            rows=list(csv.DictReader(src,delimiter="\t"))
        if len(rows)!=limit and file!="escape": raise RuntimeError("incomplete audit "+file)
        survivors=[]
        for row in rows:
            if row["result"]=="refused": continue
            key=signature(row)
            if row["result"]!="SURVIVED" or key not in allowed: raise RuntimeError(str(row))
            seen.add(key)
            survivors.append(int(row["line"]))
        totals[path]=dict(seeded=len(rows),refused=len(rows)-len(survivors),equivalent_lines=survivors)
    if seen!=allowed: raise RuntimeError("stale equivalence "+str(allowed-seen))
    result=dict(identity=identity,command="./check.sh mutate",files=totals,
                seeded=sum(r["seeded"] for r in totals.values()),refused=sum(r["refused"] for r in totals.values()))
    Path("mutations.json").write_text(json.dumps(result,indent=2)+"\n")
    return result
