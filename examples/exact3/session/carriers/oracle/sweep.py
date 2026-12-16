"""A stale sample loses credit. Only a behavioural test can reject an edit."""
from hashlib import sha256
from pathlib import Path
import csv
import json
import re

KM = Path("oracle/km")
DIRECTED = KM / "directed.inputs.json"


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def inputs(pin):
    paths = [Path("sources.order"), Path("../types.lsrk")]
    for entry in Path("sources.order").read_text().splitlines():
        source = Path(entry)
        paths.append(source)
        paths.extend(Path(name) for name in re.findall(
            r'^from "(\.\./shared/[^"]+)"', source.read_text(), re.M))
    paths.extend(Path("oracle", name) for name in (
        "assembly.py", "render.py", "generate.py", "wasm.js", "wake.tsv",
        "trace.tsv", "replay.lsrk", "factory_tests.lsrk", "startup_tests.lsrk"))
    return dict(compiler_pin=pin, files={str(p):digest(p) for p in paths})


def sample_inputs(pin, name, sample):
    record = inputs(pin)
    paths = [sample, Path("oracle/mutate.py")]
    if name == "channel":
        paths.append(Path("oracle/channel_mutate.py"))
    record["files"].update({str(p):digest(p) for p in paths})
    return record


def verify(pin):
    results = {}
    for name, sample in [("startup", KM/"startup-3214567e.tsv"), ("channel", KM/"channel-audit.tsv")]:
        receipt = KM / (name + ".inputs.json")
        if not receipt.exists() or not sample.exists():
            results[name] = {"status":"absent"}
            continue
        record = json.loads(receipt.read_text())["sample"]
        actual = sample_inputs(pin, name, sample)
        if record != actual:
            changed = [k for k,v in actual["files"].items() if record["files"].get(k) != v]
            results[name] = dict(status="historical", compiler_pin=record["compiler_pin"], changed=changed)
            print(name, "sample excluded, inputs changed", changed, flush=True)
            continue
        with sample.open() as f:
            rows = list(csv.DictReader(f, delimiter="\t"))
        assert rows and all(r["file"] == name+".lsrk" and r["result"] in ("refused","SURVIVED") for r in rows)
        with Path("mutation-survivors.tsv").open() as f:
            explained = list(csv.DictReader(f, delimiter="\t"))
        survivors = [r for r in rows if r["result"] == "SURVIVED"]
        for row in survivors:
            assert any(all(row[key]==r[key] for key in ("file","line","was","became"))
                       and r["reason"].strip() for r in explained), row
        results[name] = dict(status="verified", path=str(receipt), sha256=digest(receipt),
                             refused=len(rows)-len(survivors), survivors=len(survivors), sample=str(sample))
    return results


def directed_inputs(pin, seed_source):
    key = inputs(pin)
    for p in (Path("oracle/faults.py"), Path("oracle/seeds.tsv")):
        key["files"][str(p)] = digest(p)
    key["sha256"] = sha256(seed_source.encode()).hexdigest()
    return key


def directed(key):
    if DIRECTED.is_file():
        record = json.loads(DIRECTED.read_text())
        if record["inputs"] == key:
            return record
    return None
