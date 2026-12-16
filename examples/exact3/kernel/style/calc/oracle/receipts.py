"""Use only completed negative controls on the identical K input."""
from pathlib import Path
import csv
import hashlib
import json
import os

here = Path(__file__).resolve().parent
root = here.parents[1]

def digest(data):
    return hashlib.sha256(data).hexdigest()

def inputs(calc, binary, actions):
    # The original unit replays predate the combined operations. They
    # depend only on the core. The additional replay depends on both.
    body = calc["code" if actions else "core"]()
    files = [here/"run.py", root/"oracle/focus.py", root/"oracle/test_report.py",
             here/"vectors.txt", here/"replay.lsrk"]
    if actions:
        files += [here/"actions/replay.lsrk", here/"actions/sweep.py",
                  root/"oracle/wasm.mjs"]
    else:
        files += [here/"faults.py", here/"mutations.tsv", here/"boundaries/replay.lsrk",
                  here/"boundaries/mutations.tsv", root/"oracle/writers.py"]
    files += list((root/"vendor").rglob("*.lsrk"))
    files += list((root/"shared").rglob("*.lsrk"))
    files += [here.parent/name for name in (here.parent/"SOURCES.txt").read_text().splitlines()
              if actions or name!="actions.lsrk"]
    return dict(pin=os.environ["K_PIN"], compiler=digest(Path(binary).read_bytes()),
                body=digest(body.encode()), replay=digest(calc["tests"]().encode()),
                files={str(f.relative_to(root)):digest(f.read_bytes()) for f in sorted(files)})

def read(calc, binary, actions=False):
    key = inputs(calc,binary,actions)
    src = here/("actions/sweep.json" if actions else "controls.json")
    data = json.loads(src.read_text())
    old = data.pop("inputs")
    assert old == key, (src, "mutation inputs changed", sorted(
        p for p,v in key["files"].items() if old["files"].get(p)!=v))
    data["receipt_sha256"] = digest(src.read_bytes())
    if actions:
        assert data["report"] == digest((here/"actions/sweep.tsv").read_bytes())
        return data
    tests = calc["tests"]()
    body = calc["core"]()
    extra = (here/"boundaries/replay.lsrk").read_text()
    assert data["source"] == digest((body+tests).encode())
    compiler = bytes.fromhex(key["compiler"])
    with (here/"mutations.tsv").open() as f:
        rows = list(csv.reader(f,delimiter="\t"))
    assert sorted(n for n,_,_ in rows)==sorted(data["mismatches"])
    for name,a,b in rows:
        assert body.count(a)==1 and data["mismatches"][name]>0, name
        source = body.replace(a,b)+tests+(extra if name in data["extended"] else "")
        assert digest(source.encode()+compiler)==data["negative_sha256"][name], name
    with (here/"boundaries/mutations.tsv").open() as f:
        assert [r[0] for r in csv.reader(f,delimiter="\t")]==data["boundaries"]["refused"]
    return data
