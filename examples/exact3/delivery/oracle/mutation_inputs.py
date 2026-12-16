"""Verify retained external samples separately from the fresh seeded checks."""
from pathlib import Path
import collections, csv, hashlib, json


def digest(data):
    return hashlib.sha256(data).hexdigest()


def vendor_manifest():
    return {str(p):digest(p.read_bytes()) for p in sorted(Path("vendor").rglob("*")) if p.is_file()}


def sample_key(row,modules,suite_tests,vendor):
    name=row["module"]
    join={file+".lsrk":digest(Path(file+".lsrk").read_bytes()) for file in modules[name]}
    if name in ("store","handoff"):
        join["blob_rows.lsrk"]=digest(Path("blob_rows.lsrk").read_bytes())
    if name in ("store","handoff","boot","startup","record","evolution","faults"):
        for p in ("check.sh","oracle/check.py","oracle/wasm.js"):
            join[p]=digest(Path(p).read_bytes())
    vectors=Path("oracle",name+".vectors").read_bytes()
    tests=suite_tests(name,vectors.decode()).encode()
    log=Path("oracle",Path(row["file"]).stem+".kmutate.tsv")
    inputs=dict(pin=row["compiler_pin"],file=row["file"],sources=join,vendor=vendor,
                vectors=digest(vectors),tests=digest(tests),log=digest(log.read_bytes()))
    return digest(json.dumps(inputs,sort_keys=True).encode())


def verify(modules,suite_tests):
    manifests=json.loads(Path("oracle/mutation-vendors.json").read_text())
    current=vendor_manifest()
    inventory={}
    survivors=set()
    with Path("oracle/mutation-runs.tsv").open() as f:
        rows=list(csv.DictReader(f,delimiter="\t"))
    for row in rows:
        path=Path(row["file"])
        assert path.name not in inventory and path.stem in modules[row["module"]]
        assert digest(path.read_bytes())==row["sha256"]
        vendor=manifests[row["vendor_revision"]]
        # An older sample remains historical. It only covers a join
        # whose used sources, tests and vectors still match exactly.
        for file in modules[row["module"]]:
            if file.startswith("vendor/"):
                assert vendor[file+".lsrk"]==current[file+".lsrk"]
        assert sample_key(row,modules,suite_tests,vendor)==row["sample_sha256"],path
        counts=collections.Counter()
        with Path("oracle",path.stem+".kmutate.tsv").open() as f:
            for fault in csv.DictReader(f,delimiter="\t"):
                assert fault["file"]==path.name
                counts[fault["result"]]+=1
                if fault["result"]=="SURVIVED":
                    survivors.add(tuple(fault[k] for k in ("file","line","was","became")))
        assert sum(counts.values())==int(row["sampled"])>0
        assert counts["timeout"]==int(row["timeout"])==0
        assert counts["refused"]==int(row["refused"])
        assert counts["SURVIVED"]==int(row["equivalent"])==sum(counts.values())-counts["refused"]
        inventory[path.name]=dict(compiler_pin=row["compiler_pin"],sample_sha256=row["sample_sha256"],counts=counts)
    with Path("mutation-survivors.tsv").open() as f:
        assert survivors=={tuple(r[k] for k in ("file","line","was","became"))
                          for r in csv.DictReader(f,delimiter="\t") if r["equivalence"].strip()}
    # The imported record is data only. Both client keys include it.
    assert "fn " not in Path("blob_rows.lsrk").read_text()
    assert set(inventory)|{"blob_rows.lsrk"}=={p.name for p in Path(".").glob("*.lsrk")}
    return inventory
