"""Pin discovery samples to their own inputs, independently of live checks."""
import csv
import hashlib
import json
from pathlib import Path


def digest(data):
    return hashlib.sha256(data).hexdigest()


def inputs(root):
    paths = {root/"modules", root/"oracle/vectors.txt", root/"oracle/mutate.py",
             root/"oracle/wasm.mjs", root/"oracle/mutations.tsv"}
    paths.update(root/f for f in (root/"modules").read_text().split())
    paths.update(p for p in (root/"vendor").rglob("*") if p.is_file())
    paths.update((root/"oracle").glob("*.lsrk"))
    paths.update((root/"oracle").glob("join.py"))
    return {str(p.relative_to(root)): digest(p.read_bytes()) for p in sorted(paths)}


def key(pin, files):
    return digest(json.dumps([pin, files], sort_keys=True).encode())


def check(pin):
    root = Path("oracle")
    manifest = json.loads((root/"sweeps.json").read_text())
    current = inputs(Path("."))
    assert current == manifest["inputs"], "changed K, providers, vectors or mutation tests"
    records = {}
    with (root/"kmutate-pins.tsv").open() as f:
        for name, result, compiler in list(csv.reader(f, delimiter="\t"))[1:]:
            sample = manifest["files"][name]
            assert name not in records and sample["record"] == result
            run = manifest["runs"][sample["revision"]]
            assert key(compiler, run["inputs"]) == run["key"]
            assert run["inputs"][name] == current[name], name
            rows = [line for line in (root/result).read_bytes().splitlines(True)
                    if line.split(b"\t")[0] == name.encode()]
            assert rows and digest(b"".join(rows)) == sample["sha256"]
            # The next freeze run replaces historical samples. Never
            # credit them to the compiler or providers selected today.
            records[name] = dict(pin=compiler, key=run["key"], rows=len(rows),
                                 current=run["key"] == key(pin, current))
    assert records.keys() == manifest["files"].keys()
    return records


def fixed_key(pin):
    files = inputs(Path("."))
    script = Path("oracle/check.py").read_text()
    files["replay"] = digest(script[script.index("def replay("):script.index("binaries={}")].encode())
    return key(pin, files)


def receipt_for(pin, refused, stage):
    return dict(pin=pin, key=fixed_key(pin), stage=stage, rejected=refused)


def fixed(pin):
    import os
    if os.getenv("K_REFRESH_FIXED") == "1":
        return None
    path = Path("oracle/fixed.json")
    if not path.exists():
        return None
    sample = json.loads(path.read_text())
    if sample["key"] != fixed_key(pin):
        return None
    tags = [s.split("\t")[0] for s in Path("oracle/mutations.tsv").read_text().splitlines()]
    assert sample["pin"] == pin and sample["rejected"] == tags
    return sample
