"""The earlier sweeps keep their original compiler and input digests.

The live lock checks the graph that consumes those results. New focused
sweeps also verify the exact per-file inputs in trials.py.
"""
from pathlib import Path
import hashlib
import json
import os
import sys

here = Path(__file__).resolve().parent
group = here.parent
root = group.parent


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def tree(path):
    entries={str(p.relative_to(path)):sha(p) for p in sorted(path.rglob("*"))
             if p.is_file() and "__pycache__" not in p.parts}
    return hashlib.sha256(json.dumps(entries,sort_keys=True).encode()).hexdigest()


def inputs():
    history=json.loads((here/"history.json").read_text())
    ledgers={}
    for source in sorted(group.glob("*.lsrk")):
        name=source.stem
        result=here/(name+".tsv")
        fresh=here/(name+"-mutations.json")
        if fresh.exists():
            saved=json.loads(fresh.read_text())
            assert saved["inputs"][source.name]==sha(source)
        else:
            saved=history[name]
            assert saved["source"]==sha(source), "new sweep required for "+name
        assert saved["results"]==sha(result),name
        ledgers[name]=saved["compiler"]
    paths=[group/"join.txt",group/"check.sh",root/"types.lsrk",group/"mutation-survivors.tsv"]
    paths+=[root/"oracle"/p for p in ("group.py","group.lsrk","group.js","check.py","combined.py","review.py")]
    paths+=[here/p for p in ("history.json","replay.lsrk","vectors.txt","stage.py","trial.js","trials.py")]
    paths.extend(p.resolve() for p in (group/x for x in (group/"join.txt").read_text().splitlines() if x))
    return dict(pins=ledgers, vendor=tree(group/"vendor"), shared=tree(root/"shared"),
                parent_vendor=tree(root/"vendor"), files={str(p.relative_to(root)):sha(p) for p in paths})


def verify():
    live=inputs()
    assert live==json.loads((here/"inputs.json").read_text()), "sweep graph changed"
    return dict(pins=live["pins"], lock=sha(here/"inputs.json"), historical=sha(here/"history.json"))


if __name__=="__main__":
    if sys.argv[1:]==["record"]:
        (here/"inputs.json").write_text(json.dumps(inputs(),indent=2)+"\n")
        keys={p.name:sha(p) for p in sorted(group.glob("*.lsrk"))}
        (here/"mutation-key.json").write_text(json.dumps(keys,indent=2)+"\n")
    print(verify())
