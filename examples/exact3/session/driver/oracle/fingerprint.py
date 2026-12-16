"""Bind each sample to the program and the exact tests its commands ran."""
import csv
import hashlib
import json
from pathlib import Path
from render import focused, replay

MANIFEST=Path("oracle/mutation-inputs.json")
SAMPLES=Path("oracle/mutations.tsv")
EQUIVALENT=Path("mutation-survivors.tsv")


def digest(data):
    return hashlib.sha256(data).hexdigest()


def inputs(name,pin,rows):
    paths=[Path("check.sh"),Path("sources.order"),Path("../types.lsrk"),Path("../shared/hits.lsrk")]
    paths.extend(Path(f) for f in Path("sources.order").read_text().split())
    paths.extend(Path("vendor").rglob("*.lsrk"))
    for f in Path("oracle").rglob("*"):
        if not f.is_file() or f==SAMPLES:continue
        if f.parent.name=="edges" and f.name!=name:continue
        if f.suffix in (".py",".rs",".js",".tsv",".txt",".jsonl",".lsrk"):paths.append(f)
    parts={str(f):digest(f.read_bytes()) for f in sorted(paths)}
    tests=replay(name)
    parts["rendered"]=digest(tests.encode())
    parts["fast"]=digest(focused(name,tests).encode())
    parts["compiler"]=pin
    parts["observations"]=digest(json.dumps(rows,sort_keys=True).encode())
    return dict(compiler=pin,sha256=digest(json.dumps(parts,sort_keys=True).encode()),inputs=parts)


def records():
    with SAMPLES.open() as stream:
        return list(csv.DictReader(stream,delimiter="\t"))


def key(r):
    return tuple(r[k] for k in ("file","line","was","became"))


def validate():
    manifest=json.loads(MANIFEST.read_text())
    rows=records()
    names=set(Path("sources.order").read_text().split())
    assert {r["file"] for r in rows}==set(manifest)==names
    with EQUIVALENT.open() as stream:
        explanations=list(csv.DictReader(stream,delimiter="\t"))
    allowed={key(r) for r in explanations if r["reason"].strip()}
    survivors={key(r) for r in rows if r["result"]=="SURVIVED"}
    assert allowed==survivors and len(allowed)==len(explanations),allowed^survivors
    for name in names:
        item=manifest[name]
        group=[r for r in rows if r["file"]==name]
        assert 0<len(group)<=40 and all(r["result"] in ("refused","SURVIVED") for r in group),name
        assert item==inputs(name,item["compiler"],group),f"rerun sweep for {name}"
    return manifest
