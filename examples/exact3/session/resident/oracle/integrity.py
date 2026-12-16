"""Bind the recorded fault results to the inputs used by the replay."""
from collections import Counter
import csv
import hashlib
import json
import os
import sys
from pathlib import Path
from render import replay


def sha(data):
    return hashlib.sha256(data).hexdigest()


def inputs(pin):
    session = Path(os.environ.get("RESIDENT_SESSION",".."))
    files = [Path(s) for s in Path("sources.order").read_text().split()]
    files += sorted(Path("vendor").rglob("*.lsrk"))
    files += sorted(Path("oracle").glob("*.lsrk"))
    files += [Path(p) for p in ("oracle/sweep.sh","oracle/fault.py","oracle/render.py","oracle/run.py",
              "oracle/wasm.js","oracle/vectors.jsonl","sources.order","sweeps.tsv","mutation-survivors.tsv")]
    files += sorted(Path("mutations").glob("*.tsv"))
    return dict(compiler_pin=pin,shared_types=sha((session/"types.lsrk").read_bytes()),
                registry=sha((session/"shared/engine_registry.lsrk").read_bytes()),
                publication=sha((session/"registry_join.lsrk").read_bytes()),
                rendered_suite=sha(replay().encode()),files={str(p):sha(p.read_bytes()) for p in files})


def verify_sweeps(pin):
    # Iteration and independent fault injection need to execute the
    # candidate tests even when its K differs from the published sweep.
    # Neither of these modes writes evidence or claims a cached result.
    if sys.argv[1:] in (["sample"], ["replay"]):
        return None
    actual = inputs(pin)
    saved = json.loads(Path("mutations/inputs.json").read_text())
    assert actual==saved, "sweep inputs changed, review affected modules and refresh the manifest"
    rows = list(csv.DictReader(Path("sweeps.tsv").open(),delimiter="\t"))
    assert [r["source"] for r in rows]==Path("sources.order").read_text().split()
    survivors = Counter()
    total = Counter()
    for row in rows:
        file = row["source"]
        assert row["compiler_pin"]==pin and row["source_sha256"]==actual["files"][file]
        table = Path("mutations")/Path(file).with_suffix(".tsv")
        faults = list(csv.DictReader(table.open(),delimiter="\t"))
        counts = Counter(r["result"] for r in faults)
        assert [len(faults),counts["refused"],counts["SURVIVED"]]==[int(row[k]) for k in ("seeded","refused","survived")]
        for fault in faults:
            if fault["result"]=="SURVIVED": survivors[file,fault["line"]]+=1
        total.update(counts)
    explained = list(csv.DictReader(Path("mutation-survivors.tsv").open(),delimiter="\t"))
    assert survivors==Counter((item["file"],item["line"]) for item in explained)
    return dict(results=total,files=len(rows),manifest=sha(Path("mutations/inputs.json").read_bytes()))
