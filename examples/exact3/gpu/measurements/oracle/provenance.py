"""Bind each retained mutation sample to its own executable source and inputs."""
import csv,hashlib,json
from pathlib import Path

def fingerprint(pin,name):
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
    for path in sorted(files):
        digest.update(str(path).encode()+b"\0"+hashlib.sha256(path.read_bytes()).digest())
    return digest.hexdigest()

def inventory(pin):
    samples={}
    for log in ("kmutate","kmutate-text","kmutate-update7","kmutate-audit"):
        path=Path("oracle",log+".tsv")
        rows=list(csv.DictReader(path.open(),delimiter="\t"))
        for name in sorted(set(r["file"] for r in rows)):
            cases=[r for r in rows if r["file"]==name]
            assert len(cases)==3 and all(r["result"] in ("refused","SURVIVED") for r in cases)
            samples[name]=dict(log=str(path),sha256=fingerprint(pin,name),
                results_sha256=hashlib.sha256(json.dumps(cases,sort_keys=True).encode()).hexdigest(),
                refused=sum(r["result"]=="refused" for r in cases),sampled=len(cases))
    assert set(samples)=={p.name for p in Path(".").glob("*.lsrk") if "fn " in p.read_text()}
    return dict(compiler_pin=pin,files=samples)

def verify(pin):
    recorded=json.loads(Path("oracle/sweep.json").read_text())
    actual=inventory(recorded["compiler_pin"])
    # A changed input invalidates its archived sample. Only semantic
    # comparisons, never a source digest, can reject a seeded K fault.
    if pin!=recorded["compiler_pin"] or actual!=recorded:
        stale=[name for name,entry in actual["files"].items()
               if pin!=recorded["compiler_pin"] or entry!=recorded["files"].get(name)]
        return dict(current=False,archived_pin=recorded["compiler_pin"],stale=stale)
    return dict(current=True,**actual)
