"""Bind each historical sample to its actual revision and verify the live replay.

Authoring mode reconstructs input digests from the commit that first
recorded each TSV. Normal verification works in an exported source tree.
"""
import csv
from collections import Counter
from hashlib import sha256
import json
from pathlib import Path

ROOT = Path("oracle")
INDEX = ROOT/"sweeps.tsv"
LOCK = ROOT/"sweep-inputs.json"
REPLAY = {"sources.order", "oracle/render.py", "oracle/vectors.jsonl", "oracle/wasm.js"}
RUNNER = {"check.sh","oracle/run.py"}


def digest(files, pin):
    h = sha256(pin.encode())
    for name,value in sorted(files.items()):
        if name.endswith(".lsrk") or name in REPLAY:
            h.update(b"\0"+name.encode()+b"\0"+bytes.fromhex(value))
    return h.hexdigest()


def implementations():
    return [f for f in Path("sources.order").read_text().splitlines()
            if not f.startswith("vendor/") and f!="escapes.lsrk"]


def result(file):
    return ROOT/Path(file).with_suffix(".tsv")


def totals(file):
    with result(file).open() as src:
        counts=Counter(row["result"] for row in csv.DictReader(src,delimiter="\t"))
    assert set(counts)<= {"refused","timeout","SURVIVED"},counts
    return [sum(counts.values()),counts["refused"],counts["timeout"],counts["SURVIVED"]]


def current():
    names=REPLAY|RUNNER|{str(p) for p in Path(".").rglob("*.lsrk")}
    names.update(str(result(f)) for f in implementations())
    files={name:sha256(Path(name).read_bytes()).hexdigest() for name in sorted(names)}
    files["types.lsrk"]=sha256(Path("../types.lsrk").read_bytes()).hexdigest()
    return files


def verify(pin):
    lock=json.loads(LOCK.read_text())
    live=current()
    assert live==lock["current"],[n for n in live.keys()|lock["current"].keys()
                                   if live.get(n)!=lock["current"].get(n)]
    with INDEX.open() as stream:
        rows=list(csv.DictReader(stream,delimiter="\t"))
    assert [r["file"] for r in rows]==implementations()
    for row in rows:
        name=row["file"]
        rev=row["revision"]
        past=lock["snapshots"][rev]
        assert row["compiler"]==pin and digest(past,pin)==row["snapshot_sha256"],name
        assert live[name]==past[name],name
        for f in past:
            if f.startswith("vendor/"): assert past[f]==live[f],f
        counts=[int(row[key]) for key in ("sampled","refused","timed_out","survived")]
        assert counts==totals(name),name
    print("Verified sweep inputs",len(rows),flush=True)
    return {"files":len(rows),"input_sha256":sha256(LOCK.read_bytes()).hexdigest(),
            "index_sha256":sha256(INDEX.read_bytes()).hexdigest()}


def rebuild():
    # Run only in a full development clone, after committing a new sample.
    import io,subprocess,tarfile
    def git(*args):
        return subprocess.check_output(["git",*args])
    snapshots={}
    records=[]
    pin=json.loads(Path("evidence.json").read_text())["compiler_pin"]
    with INDEX.open() as stream:
        prior={r["file"]:r for r in csv.DictReader(stream,delimiter="\t")}
    for name in implementations():
        rev=git("log","-1","--format=%H","--",str(result(name))).decode().strip()
        if rev not in snapshots:
            with tarfile.open(fileobj=io.BytesIO(git("archive",rev,"."))) as tree:
                files={m.name:tree.extractfile(m).read() for m in tree if m.isfile() and
                       (m.name.endswith(".lsrk") or m.name in REPLAY|RUNNER|{"evidence.json"})}
            files["types.lsrk"]=git("show",rev+":examples/exact3/session/types.lsrk")
            assert json.loads(files.pop("evidence.json"))["compiler_pin"]==pin
            snapshots[rev]={n:sha256(b).hexdigest() for n,b in files.items()}
        fingerprint=digest(snapshots[rev],pin)
        if name in prior and prior[name]["revision"]==rev:
            assert prior[name]["snapshot_sha256"]==fingerprint,name
        vectors=git("show",rev+":./oracle/vectors.jsonl")
        records.append([name,rev,pin,fingerprint,len(vectors.splitlines()),*totals(name)])
    with INDEX.open("w") as dst:
        writer=csv.writer(dst,delimiter="\t",lineterminator="\n")
        writer.writerow("file revision compiler snapshot_sha256 vectors sampled refused timed_out survived".split())
        writer.writerows(records)
    LOCK.write_text(json.dumps({"current":current(),"snapshots":snapshots},indent=2,sort_keys=True)+"\n")
    verify(pin)


if __name__=="__main__":
    rebuild()
