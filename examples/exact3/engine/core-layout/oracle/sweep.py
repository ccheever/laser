"""Check every implementation file against the reviewed equivalences."""
from collections import Counter
import csv
import json
import os
from pathlib import Path
import subprocess


def key(row):
    return tuple(row[x] for x in ('file', 'line', 'was', 'became'))


def sweep(run=True):
    files = [str(p) for pat in ("*.lsrk", "leaf/*.lsrk") for p in sorted(Path(".").glob(pat))
             if p.name != "types.lsrk"]
    out = Path(os.environ["CARGO_TARGET_DIR"]).parent/"audit"
    commands = []
    results = {}
    with open("mutation-survivors.tsv") as src:
        expected = {key(r) for r in csv.DictReader(src, delimiter="\t") if r['reason']}
    actual = set()
    for file in files:
        path = out/(file[:-5].replace("/", "_")+".tsv")
        limit = 40 if file in ("lib.lsrk","templates.lsrk","leaf/select.lsrk") else 12
        commands.append(f"MAX_FAULTS={limit} ./oracle/audit.sh {file}")
        if run:
            path.unlink(missing_ok=True)
            # kmutate returns nonzero for a survivor. Check the full TSV below.
            subprocess.run(["./oracle/audit.sh", file],env=dict(os.environ,MAX_FAULTS=str(limit)))
        with path.open() as src:
            rows = list(csv.DictReader(src,delimiter="\t"))
        counts = Counter(row["result"] for row in rows)
        assert set(counts) <= {"refused","SURVIVED"}, (file, counts)
        assert len(rows)=={"lib.lsrk":31, "unmount.lsrk":11}.get(file,limit), file
        for row in rows:
            assert row["file"]==file and Path(file).read_text().splitlines()[int(row["line"])-1].strip()==row["source"]
            if row["result"] == "SURVIVED":
                actual.add(key(row))
        results[file] = counts
    assert actual==expected, (actual-expected, expected-actual)
    return dict(commands=commands,counts=results,equivalent=len(actual))


if __name__ == "__main__":
    result=sweep()
    path=Path("evidence.json")
    receipt=json.loads(path.read_text())
    receipt["rungs"]["2"]["kmutate"]=result
    path.write_text(json.dumps(receipt,indent=2)+"\n")
