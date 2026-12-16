"""Check provenance before using any per-file mutation sample."""
import csv
import hashlib
import json
import os
from pathlib import Path

manifest=Path("oracle/sweeps.json")


def sha(data):
    return hashlib.sha256(data).hexdigest()


# These samples predate removal of two unused engine records. Keep their
# original input hashes and independently check today's assembly context.
retained={"names.lsrk","journal.lsrk","paths.lsrk","diagnostics.lsrk"}
previous_model="e29ea8490cbd743dffde92db4eced4d6bd4a58c6bcb890ed3f662472d19b7c75"


def fingerprint(name,pin,historical=False):
    inputs=[Path(name),Path("../types.lsrk")]
    inputs+=sorted(p for p in Path("vendor").rglob("*") if p.is_file())
    test=Path("oracle",name)
    if name=="releases.lsrk":
        test=Path("oracle/hosts.lsrk")
    if name not in ("hosts.lsrk","releases.lsrk"):
        inputs.append(test)
    if name=="tables.lsrk":
        inputs.append(Path("../host_edits/lookup.lsrk"))
    for vector in {"journal.lsrk":["journal","live"],"replay.lsrk":["candidate"]}.get(name,[]):
        inputs.append(Path("oracle",vector+".tsv"))
    hashes={str(path):sha(path.read_bytes()) for path in inputs}
    if name=="releases.lsrk":
        text=test.read_text()
        hashes["rendered"]=sha(text[text.index("@export_abi\npub fn test_ses_host_releases"):text.index("@export_abi\npub fn test_ses_host_wait")].encode())
    if name=="hosts.lsrk":
        text=test.read_text()
        a=text.index("@export_abi\npub fn test_ses_host_releases")
        b=text.index("@export_abi\npub fn test_ses_host_wait")
        hashes["rendered"]=sha((text[:a]+text[b:]).encode())
    if name=="journal.lsrk":
        from render import journal,live
        hashes["rendered"]=sha((journal()+live()).encode())
    if name=="replay.lsrk":
        from render import replay
        hashes["rendered"]=sha(replay().split(Path("oracle/hosts.lsrk").read_text())[0].encode())
    if historical:
        hashes["vendor/engine/model.lsrk"]=previous_model
    else:
        for path in ["sources.order","../host_edits/lookup.lsrk","oracle/wasm.js",
                     "oracle/render.py","oracle/providers.py","oracle/sweep.py",
                     *Path("sources.order").read_text().split()]:
            hashes[path]=sha(Path(path).read_bytes())
    return sha(json.dumps([pin,hashes],sort_keys=True).encode())


def sample(name,pin,historical=False):
    path=Path("oracle",name+".tsv")
    rows=list(csv.DictReader(path.read_text().splitlines(),delimiter="\t"))
    lines=Path(name).read_text().splitlines()
    assert rows
    for row in rows:
        assert row["file"]==name and row["result"] in ("refused","SURVIVED"),row
        assert lines[int(row["line"])-1].strip()==row["source"].strip(),row
    result=dict(pin=pin,inputs=fingerprint(name,pin,historical),result=sha(path.read_bytes()),
                seeded=len(rows),refused=sum(r["result"]=="refused" for r in rows))

    if historical:
        assert name in retained
        result["current_context"]=fingerprint(name,pin)
    return result


def save(name):
    samples=json.loads(manifest.read_text()) if manifest.exists() else {}
    samples[name]=sample(name,os.environ["K_PIN"])
    manifest.write_text(json.dumps(samples,indent=2,sort_keys=True)+"\n")


def verify():
    samples=json.loads(manifest.read_text())
    files={f for f in Path("sources.order").read_text().split() if "/" not in f and f!="imports.lsrk"}
    assert files==samples.keys()
    for name,result in samples.items():
        assert result["pin"]==os.environ["K_PIN"],(name,"different compiler")
        assert result==sample(name,result["pin"],"current_context" in result),(name,"stale inputs or result")
    return samples
