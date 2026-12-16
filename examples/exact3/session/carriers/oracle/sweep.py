"""Bind the sampled Wasm sweep and the directed seeds to their inputs."""
from hashlib import sha256
from pathlib import Path
import csv
import json
import re

RECEIPT = Path("oracle/km/startup.inputs.json")
SAMPLE = Path("oracle/km/startup-3214567e.tsv")


def inputs(pin):
    paths = [Path("sources.order"), Path("../types.lsrk"), SAMPLE]
    for entry in Path("sources.order").read_text().splitlines():
        source = Path(entry)
        paths.append(source)
        paths.extend(Path(name) for name in re.findall(
            r'^from "(\.\./shared/[^"]+)"', source.read_text(), re.M))
    paths.extend(Path("oracle", name) for name in (
        "mutate.py", "assembly.py", "render.py", "generate.py", "wasm.js",
        "wake.tsv", "trace.tsv", "replay.lsrk", "factory_tests.lsrk", "startup_tests.lsrk"))
    return dict(compiler_pin=pin, files={str(p):sha256(p.read_bytes()).hexdigest() for p in paths})


def verify(pin):
    record = json.loads(RECEIPT.read_text())
    actual = inputs(pin)
    for name, digest in actual["files"].items():
        assert record["sample"]["files"].get(name) == digest, f"sweep input changed: {name}"
    assert record["sample"] == actual, "stale sweep, check compiler and dependencies"
    with SAMPLE.open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    assert rows and all(r["file"] == "startup.lsrk" and r["result"] == "refused" for r in rows)
    return dict(path=str(RECEIPT), sha256=sha256(RECEIPT.read_bytes()).hexdigest(),
                refused=len(rows), sample=str(SAMPLE))


def directed(seed_source):
    record = json.loads(RECEIPT.read_text())["directed"]
    if record["sha256"] != sha256(seed_source.encode()).hexdigest():
        return None
    if record["generator"] != sha256(Path("oracle/faults.py").read_bytes()).hexdigest():
        return None
    if record["seeds"] != sha256(Path("oracle/seeds.tsv").read_bytes()).hexdigest():
        return None
    return record
