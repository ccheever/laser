"""Check recorded samples without rerunning unchanged kmutate work."""
import csv, hashlib, json
from pathlib import Path as P

file = P("oracle/sweeps/inputs.json")
def digest(path):
    return hashlib.sha256(P(path).read_bytes()).hexdigest()

def current():
    paths = [P("order"), P("oracle/screen.py"), P("oracle/join.py"), P("oracle/recheck.py"),
             P("oracle/focused.py"), P("mutation-survivors.tsv")]
    paths.extend(map(P,P("order").read_text().split()))
    paths.extend(P("oracle").glob("*.lsrk"))
    paths.extend(P("oracle/sweeps").glob("*.tsv"))
    return {str(p):digest(p) for p in sorted(paths)}

def verify(pin):
    manifest=json.loads(file.read_text())
    files=current()
    assert files==manifest["sha256"], [p for p in set(files)|set(manifest["sha256"])
                                      if files.get(p)!=manifest["sha256"].get(p)]
    batches=manifest["batches"]
    assert batches["round2"]["pin"]==pin
    modules={p.stem for p in P(".").glob("*.lsrk")}
    names=[f for batch in batches.values() for f in batch["modules"]]
    assert sorted(names)==sorted(modules)
    def rows(path):
        with open(path) as f:
            return list(csv.DictReader(f,delimiter="\t"))
    notes=rows("mutation-survivors.tsv")
    def key(r):
        return (P(r["file"]).stem,r["line"],r["was"],r["became"])
    equivalent={key(r) for r in notes if r["reason"].strip()}
    results={}
    for group,batch in batches.items():
        samples=[]
        retries=[]
        for name in batch["modules"]:
            path="oracle/sweeps/"+name
            initial=rows(path+".tsv")
            checks=rows(path+".recheck.tsv")
            assert initial and all(r["result"] in ("refused","SURVIVED") for r in initial)
            assert {key(r) for r in initial if r["result"]=="SURVIVED"}=={key(r) for r in checks}
            for r in checks:
                assert int(r["failures"])>0 or key(r) in equivalent, r
            samples.extend(initial)
            retries.extend(checks)
        results[group]=dict(pin=batch["pin"],modules=batch["modules"],sampled=len(samples),
                            refused=sum(r["result"]=="refused" for r in samples),
                            rechecked=len(retries),equivalent=sum(r["failures"]=="0" for r in retries))
    return dict(manifest_sha256=digest(file),batches=results)
