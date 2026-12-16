"""Index kmutate output after a fresh sample. Normal checks verify this index."""
import json
import os
from pathlib import Path
from sweeps import digest, inputs, verify


def inventory():
    return {str(p):digest(p) for p in sorted(Path("vendor").rglob("*")) if p.is_file()}


def checked_sweeps(pin, raw):
    sample = json.loads(Path("oracle/sweep.json").read_text())
    assert inventory() == sample["vendor"], "vendored inputs changed"
    assert digest("oracle/directed.json") == sample["directed_sha256"]
    return verify(pin,raw)


if __name__=="__main__":
    import sys
    from replay import joined
    pin = os.environ.get("K_PIN") or os.environ["LASER_PIN"]
    rows = []
    for path in map(Path,sys.argv[1:]):
        header, *results = path.read_text().splitlines()
        assert len(results)==6 and len({r.split("\t")[0] for r in results})==1
        rows.extend(results)
    out = Path("oracle/review971.tsv")
    out.write_text("\n".join([header,*rows])+"\n")
    data = inputs(pin)
    data.update(seed=971, jobs=2, maximum=6, faults=len(rows),
                fast="python3 -B oracle/replay.py --fast FILE.lsrk",
                run="python3 -B oracle/replay.py",
                results_sha256=digest(out), vendor=inventory(),
                directed_sha256=digest("oracle/directed.json"))
    Path("oracle/sweep.json").write_text(json.dumps(data,indent=2)+"\n")
    checked_sweeps(pin,joined())
