"""Bind each retained mutation sample to its own executable source and inputs."""
import csv,hashlib,json
from pathlib import Path

def fingerprint(pin,name,expanded=False):
    files=[Path(name)]+[p for p in Path("vendor").rglob("*") if p.is_file()]
    if name=="chunks.lsrk":
        inputs=["chunk_tests.lsrk"]
    elif name=="wire_pages.lsrk":
        inputs=["wire_pages.lsrk"]
    elif name=="pages.lsrk":
        inputs=["pages.lsrk"]
    elif name=="admit.lsrk":
        inputs=["api.lsrk","diagnostics.lsrk"]
    elif name=="wide.lsrk":
        inputs=["wide.lsrk"]
    elif name in Path("fixture.order").read_text().split():
        inputs=["samples.lsrk","session_tests.lsrk"]
        if name=="sessions.lsrk":inputs+=["overflow.lsrk"]
    else:
        inputs=["threshold.lsrk","replay.lsrk","reports.lsrk","records.xz","edges.lsrk","vectors.py"]
    if name=="evidence.lsrk":inputs+=["rows.lsrk"]
    files.extend(Path("oracle")/p for p in inputs)
    digest=hashlib.sha256(pin.encode())
    if expanded:
        order=Path("fixture.order" if name in Path("fixture.order").read_text().split() else "order")
        files.extend([order,*map(Path,order.read_text().split()),Path("oracle/vectors.py")])
        # Only assemble() from arms.py participates in mutation replay.
        import inspect
        from arms import assemble
        digest.update(inspect.getsource(assemble).encode())
        if name in ("admit.lsrk","stream.lsrk"):
            files.extend(map(Path,["pages.lsrk","admit.lsrk","stream.lsrk","oracle/quick.py",
                "oracle/stream_mutate.py","oracle/api.lsrk","oracle/diagnostics.lsrk",
                "oracle/stream.lsrk","oracle/stream_regress.lsrk"]))
        else:
            files.append(Path("oracle/mutate.py"))
            if name in ("admission.lsrk","text.lsrk"):
                files.extend(map(Path,["oracle/limits.lsrk","oracle/quick.py"]))
    for path in sorted(files):
        digest.update(str(path).encode()+b"\0"+hashlib.sha256(path.read_bytes()).digest())
    return digest.hexdigest()

def checked_rows(path):
    lines=path.read_bytes().splitlines()
    assert lines[0].endswith(b"\trow_sha256")
    for i,line in enumerate(lines[1:],2):
        raw,sha=line.rsplit(b"\t",1)
        assert hashlib.sha256(raw).hexdigest().encode()==sha,(path,i)
    with path.open() as f:
        rows=list(csv.DictReader(f,delimiter="\t",quoting=csv.QUOTE_NONE))
    for row in rows:
        del row["row_sha256"]
    return rows

def inventory(pin):
    samples={}
    logs=["kmutate","kmutate-text","kmutate-update7","kmutate-audit","kmutate-response"]
    for path in sorted(Path("oracle").glob("kmutate*-first.tsv")):
        checked_rows(path)
    for log in logs:
        path=Path("oracle",log+".tsv")
        rows=checked_rows(path)
        for name in sorted(set(r["file"] for r in rows)):
            cases=[r for r in rows if r["file"]==name]
            assert len(cases)==(40 if log=="kmutate-response" else 3)
            assert all(r["result"] in ("refused","SURVIVED","timeout") for r in cases)
            samples[name]=dict(log=str(path),sha256=fingerprint(pin,name),
                inputs_sha256=fingerprint(pin,name,True),
                results_sha256=hashlib.sha256(json.dumps(cases,sort_keys=True).encode()).hexdigest(),
                refused=sum(r["result"]=="refused" for r in cases),
                timeouts=sum(r["result"]=="timeout" for r in cases),sampled=len(cases))
    assert set(samples)=={p.name for p in Path(".").glob("*.lsrk") if "fn " in p.read_text()}
    return dict(compiler_pin=pin,files=samples)

def verify(pin):
    recorded=json.loads(Path("oracle/sweep.json").read_text())
    actual=inventory(recorded["compiler_pin"])
    # Staleness invalidates the sample, never a mutant's semantic result.
    if pin!=recorded["compiler_pin"] or actual!=recorded:
        stale=[name for name,entry in actual["files"].items()
               if pin!=recorded["compiler_pin"] or entry!=recorded["files"].get(name)]
        return dict(current=False,archived_pin=recorded["compiler_pin"],stale=stale)
    return dict(current=True,**actual)
