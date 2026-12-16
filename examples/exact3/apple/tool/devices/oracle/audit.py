"""Keep the original sweep identity with each unchanged implementation."""
import hashlib
import json
import os
from pathlib import Path
import check
import survey


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def audit(reuse=False):
    vectors=list(map(json.loads,open("oracle/vectors.jsonl")))
    tests=check.replay(vectors).replace("pub fn test_","@export_abi\npub fn test_")
    paths=Path("order").read_text().splitlines()+["oracle/fixtures.lsrk","oracle/observations.lsrk","oracle/url.lsrk"]
    identity=dict(compiler=os.environ["K_PIN"], tests=hashlib.sha256(tests.encode()).hexdigest(),
                  vectors=digest("oracle/vectors.jsonl"), shared=digest("../types.lsrk"),
                  vendor={p.name:digest(p) for p in sorted(Path("vendor/base").glob("*.lsrk"))},
                  runner={p:digest("oracle/"+p) for p in ["survey.py","wasm.js","audit.py"]},
                  sources={name:digest(name) for name in paths},
                  joined=hashlib.sha256(check.join().encode()).hexdigest())
    modules={name:digest(source) for p in paths for name,source in check.publications(Path(p).read_text()).items()}
    identity["publications"]=modules
    out=Path("survey.json")
    old=json.loads(out.read_text()) if out.exists() else {}
    previous=old.get("identity",{})
    stamps=old.get("sweeps",{})
    origins=old.get("origins",{})
    def stamp(info):
        key=hashlib.sha256(json.dumps(info,sort_keys=True).encode()).hexdigest()
        stamps[key]=info
        return key
    prior=stamp(previous)
    rows={}
    for path, result in old.get("results",{}).items():
        if path not in paths: continue
        key=origins.get(path,prior)
        info=stamps[key]
        if any(info.get(k)!=identity[k] for k in ("compiler","shared","vendor")): continue
        if info["sources"].get(path)!=identity["sources"][path]: continue
        if any(info.get("publications",{}).get(m)!=modules[m] for m in check.publications(Path(path).read_text())): continue
        rows[path]=result
        origins[path]=key
    requested=check.mode[1:]
    selected=[p for p in paths if p not in rows or (not reuse and (not requested or p in requested))]
    if selected:
        rows.update(survey.survey(check.work,selected))
        for path in selected: origins[path]=stamp(identity)
    print("kmutate refreshed",selected,"retained",len(rows)-len(selected),flush=True)
    assert set(rows)==set(paths)
    survivors=[]
    for path,cases in rows.items():
        assert len(cases)==survey.SAMPLE, path
        for row in cases:
            row.pop("seconds",None)
            if row["result"]!="refused":
                print(row)
                survivors.append(row)
    if survivors: raise SystemExit(1)
    out.write_text(json.dumps(dict(identity=identity,origins=origins,sweeps={k:stamps[k] for k in sorted(set(origins.values()))},results=rows),indent=2)+"\n")
    return dict(command="./check.sh survey",tool=f"kmutate --max {survey.SAMPLE} --jobs 1 --seed 1",
                files=len(rows),refused=sum(len(cases) for cases in rows.values()),results=out.name)


if __name__=="__main__":
    audit()
