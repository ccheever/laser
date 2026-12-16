"""Identify a sample by its actual compiler, source, replay and dependencies."""
import csv
import hashlib
import json
from pathlib import Path
from render import replay

MANIFEST=Path("oracle/mutation-inputs.json")
SAMPLES=Path("oracle/mutations.tsv")


def digest(data):
    return hashlib.sha256(data).hexdigest()


def inputs(name,pin,rows,legacy=False,stopped=True):
    expanded=not legacy
    files=[Path(name),Path("../types.lsrk"),*sorted(Path("vendor").rglob("*.lsrk"))]
    files+=[Path("oracle")/f for f in ("layout.tsv","private.tsv","messages.txt","sessions.jsonl")]
    if expanded:
        files.append(Path("../shared/hits.lsrk"))
    parts={str(f):digest(f.read_bytes()) for f in files}
    parts["rendered"]=digest(replay(with_state=expanded,with_stop=stopped).encode())
    parts["compiler"]=pin
    parts["observations"]=digest(json.dumps(rows,sort_keys=True).encode())
    result=dict(compiler=pin,legacy=legacy,sha256=digest(json.dumps(parts,sort_keys=True).encode()))
    if stopped: result["stopped"]=True
    return result


def records():
    with SAMPLES.open() as stream:
        return list(csv.DictReader(stream,delimiter="\t"))


def validate():
    manifest=json.loads(MANIFEST.read_text())
    rows=records()
    names=set(Path("sources.order").read_text().split())
    assert {r["file"] for r in rows}==set(manifest)==names
    for name in names:
        item=manifest[name]
        group=[r for r in rows if r["file"]==name]
        assert group and all(r["result"]=="refused" for r in group),name
        assert item==inputs(name,item["compiler"],group,item["legacy"],item.get("stopped",False)),f"rerun sweep for {name}"
    return manifest
