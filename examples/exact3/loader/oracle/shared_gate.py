"""Check the staged loader provider and its reviewed mutation sample."""
import collections
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import sys
import tempfile
from shared import check, laser, run
from stage_shared import stage

names = ("loaded", "request", "exchange")
ledger = Path("shared/mutations.tsv")
pins = Path("shared/mutation-inputs.json")
survivors = Path("shared/mutation-survivors.tsv")

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def inputs():
    files = [Path("oracle/shared.py"), Path("oracle/stage_shared.py"), ledger, survivors]
    files.extend(Path("shared/tests")/(name+".lsrk") for name in names)
    hashes = {str(p):digest(p) for p in files}
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)/"vendor"
        stage(folder)
        for p in sorted(folder.glob("*.lsrk")):
            if p.name != "loader_drive_ops.lsrk":  # Imported only by the cross-crate client.
                hashes["staged/"+p.name] = digest(p)
    version = run(laser, "--version")
    return dict(laser=re.search(r"git=([a-f0-9]{40})",version)[1], sha256=hashes)

def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))

def capture(directory):
    fields = ("file", "line", "class", "was", "became", "result", "source")
    reports = [read(directory/(name+".tsv")) for name in names]
    with ledger.open("w") as out:
        print(*fields, sep="\t", file=out)
        for report in reports:
            for row in report:
                print(*(row[k] for k in fields), sep="\t", file=out)
    pins.write_text(json.dumps(inputs(), indent=2, sort_keys=True)+"\n")

def verify():
    def key(r):
        return tuple(r[k] for k in ("file","line","was","became"))
    rows = read(ledger)
    assert collections.Counter(r["file"] for r in rows) == {
        "shared/loader_"+name+".lsrk":40 for name in names}
    assert all(r["result"] in ("refused","SURVIVED") for r in rows)
    actual = collections.Counter(key(r) for r in rows if r["result"]=="SURVIVED")
    assert actual == collections.Counter(map(key,read(survivors))), actual
    recorded = json.loads(pins.read_text())
    current = inputs()
    assert current["sha256"] == recorded["sha256"], "shared mutation inputs changed"
    if recorded["laser"] != current["laser"]:
        return dict(historical_only=recorded["laser"])
    return dict(laser=current["laser"],seeded=len(rows),equivalent=actual.total(),
                refused=len(rows)-actual.total(),seed=1,max_per_file=40)

if __name__=="__main__":
    if sys.argv[1:2]==["--capture"]:
        capture(Path(sys.argv[2]))
        print(verify())
        sys.exit()
    assert sys.argv[1:] in ([],["--record"])
    with tempfile.TemporaryDirectory() as tmp:
        result = check(Path(tmp)/"vendor", (*names, "consumers"), True)
    result["mutations"] = verify()
    result["command"] = "./check.sh shared"
    path = Path(os.environ["TMPDIR"])/"shared.json"
    path.write_text(json.dumps(result, indent=2)+"\n")
    if "--record" in sys.argv:
        ev = path.with_name("evidence.json")
        evidence = json.loads(ev.read_text())
        assert evidence["laser"] == inputs()["laser"]
        evidence["shared"] = result
        ev.write_text(json.dumps(evidence, indent=2)+"\n")
