"""Bind a controller sample to the exact K project and runner it exercised."""
import csv
from hashlib import sha256
import json
import os
from pathlib import Path
import re


def command(key):
    return f'cat {key}.lsrk tests > main.lsrk && "$LASER" test main.lsrk'


def test_input(units, key):
    return units.tests(key) + "\n".join(p.read_text() for p in units.dependencies(key))


def project(folder, units, key):
    source = Path(folder, key + ".lsrk")
    files = {source.name: source.read_text(), "tests": test_input(units, key)}
    todo = list(files.values())
    while todo:
        for name in re.findall(r'(?m)^from "([\w.]+)" import ', todo.pop()):
            if name in files:
                continue
            path = Path(name) if name == "types.lsrk" else Path("shared", name)
            files[name] = path.read_text()
            todo.append(files[name])
    return files


def fingerprint(folder, units, key, *, staged=True):
    contents = project(folder, units, key)
    ledger = Path(folder, key + "-mutations.tsv")
    contents.update(runner=command(key), results=ledger.read_text())
    if staged:
        for path in ("oracle/sweep.py", "oracle/wasm.js"):
            contents[path] = Path(path).read_text()
    return dict(compiler=os.environ["K_PIN"], sha256={
        k: sha256(v.encode()).hexdigest() for k, v in sorted(contents.items())})


def record(folder, units, key):
    path = Path(folder, "samples.json")
    items = json.loads(path.read_text()) if path.exists() else {}
    items[key] = fingerprint(folder, units, key)
    path.write_text(json.dumps(items, indent=2, sort_keys=True) + "\n")


def verify(folder, units):
    inputs = json.loads(Path(folder, "samples.json").read_text())
    result = {}
    for key in units.UNITS:
        if inputs.get(key, {}).get("compiler") != os.environ["K_PIN"]:
            print("Historical sample excluded", folder, key)
            continue
        staged = "oracle/sweep.py" in inputs[key]["sha256"]
        assert inputs[key] == fingerprint(folder, units, key, staged=staged), f"stale {folder} sample for {key}"
        with Path(folder, key + "-mutations.tsv").open() as src:
            rows = list(csv.DictReader(src, delimiter="\t"))
        assert 0 < len(rows) <= 40
        result[key] = dict(sampled=len(rows), refused=sum(r["result"] == "refused" for r in rows))
    return result


def current(folder, units, key):
    path = Path(folder, "samples.json")
    ledger = Path(folder, key + "-mutations.tsv")
    if not path.exists() or not ledger.exists():
        return False
    saved = json.loads(path.read_text()).get(key)
    if saved and saved == fingerprint(folder, units, key, staged="oracle/sweep.py" in saved["sha256"]):
        print(f"{folder}/{key}.lsrk verified existing sample", flush=True)
        return True
    return False
