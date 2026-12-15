"""Sweep production sources or verify the recorded sweep for this replay."""
import hashlib
import json
import os
from pathlib import Path
import check
import survey


def audit(reuse=False):
    vectors = list(map(json.loads,open("oracle/vectors.jsonl")))
    tests=check.replay(vectors).replace("pub fn test_","@export_abi\npub fn test_")
    paths=Path("order").read_text().splitlines()
    identity=dict(compiler=os.environ["K_PIN"], tests=hashlib.sha256(tests.encode()).hexdigest(),
                  sources={name:hashlib.sha256(Path(name).read_bytes()).hexdigest() for name in paths},
                  joined=hashlib.sha256(check.join().encode()).hexdigest())
    out=Path("survey.json")
    old=json.loads(out.read_text()) if out.exists() else {}
    saved=old.get("identity",{})
    # Update 6 permits retaining unedited files at the pin of their last sweep.
    selected=[p for p in paths if saved.get("sources",{}).get(p)!=identity["sources"][p]]
    if not reuse and not selected:
        selected=[p for p in paths if p in check.mode[1:]]
    fresh=survey.survey(check.work,tests,selected) if selected else {}
    rows={p:fresh[p] if p in fresh else old["results"][p] for p in paths}
    origins={}
    for p in paths:
        if p in fresh:
            origins[p]=dict(compiler=identity["compiler"],tests=identity["tests"])
        else:
            origins[p]=old.get("origins",{}).get(p,dict(compiler=saved["compiler"],tests=saved["tests"]))
    print("kmutate refreshed",selected,"retained",len(rows)-len(selected),flush=True)
    assert list(rows)==paths
    failures=[r for cases in rows.values() for r in cases if r["result"]!="refused"]
    if failures:
        for item in failures: print(item)
        raise SystemExit(1)
    for cases in rows.values():
        assert len(cases)==4
        for row in cases: row.pop("seconds",None)
    out.write_text(json.dumps(dict(identity=identity,origins=origins,results=rows),indent=2)+"\n")
    return dict(command="./check.sh survey",tool="kmutate --max 4 --jobs 1 --seed 1",
                files=len(rows),refused=sum(len(cases) for cases in rows.values()),results=out.name)


if __name__=="__main__":
    audit()
