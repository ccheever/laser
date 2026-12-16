"""Index archived samples with the inputs at the end of each recheck.

This does not credit a historical run to a different compiler or reuse
it to skip any tests. Regenerate only after reviewing a new sweep.
"""
import csv
import hashlib
import json
import os
from pathlib import Path
import sys

from mutate import joined, source


def digest(data):
    return hashlib.sha256(data).hexdigest()


def key(items):
    return digest(json.dumps(items, sort_keys=True, separators=(",", ":")).encode())


def index():
    vendor = {str(p): digest(p.read_bytes()) for p in sorted(Path("vendor").rglob("*")) if p.is_file()}
    files = {}
    for path in sorted([*Path(".").glob("*.lsrk"), *Path("shared").glob("*.lsrk")]):
        name = path.stem
        program, count = joined(name, source(name))
        archive = "audit-sample"
        if name in ("reader", "bindings", "payloads", "methods"):
            archive = "storage-final"
        if name in ("carrier", "local"):
            archive = "serial-final"
        if name == "telemetry":
            archive = "meter-final"
        if name == "local_calls":
            archive = "paused-final"
        pin = ("3214567e49a7c269f30b969994aa3e2fde1541a2" if archive in ("serial-final", "meter-final", "paused-final")
               else "335a4d4504eec71fe52b2eec6c4cfcbad0c7b039")
        report = Path("oracle", archive + ".tsv")
        with report.open() as f:
            rows = [r for r in csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE)
                    if r["file"] == path.name]
        assert len(rows) == (10 if name == "methods" else 40)
        assert all(r["result"] in {"refused", "SURVIVED"} for r in rows)
        if archive in ("serial-final", "meter-final", "paused-final"):
            assert all(r["result"] == "refused" for r in rows)
        vectors = Path("oracle", "writer.bin" if name == "strings" else name + "_cases.txt")
        drivers = ["wasm.js"]
        boundary = {"wire": "wire_limit", "strings": "text_limit",
                    "names": "name_rows", "payloads": "label_rows"}
        if name in boundary:
            drivers.append(boundary[name] + ".js")
        if name == "capsec_carriers":
            drivers = []  # three-arm Laser run
        inputs = dict(pin=pin, implementation=digest(path.read_bytes()), tests=count,
                      replay=digest(program.encode()), vectors=digest(vectors.read_bytes()),
                      drivers={f: digest(Path("oracle", f).read_bytes()) for f in drivers},
                      vendor=key(vendor))
        files[name] = dict(inputs=inputs, sha256=key(inputs), sample=str(report),
                           sample_sha256=digest(report.read_bytes()), sampled=len(rows))
    return dict(vendor_files=len(vendor), vendor_sha256=key(vendor), files=files)


if __name__ == "__main__":
    data = index()
    if sys.argv[1:] == ["--print"]:
        print(json.dumps(data, indent=2))
    else:
        assert not sys.argv[1:]
        assert data == json.loads(Path("oracle/sweep.json").read_text()), "sample inputs changed"
        current = [k for k, v in data["files"].items() if v["inputs"]["pin"] == os.environ["K_PIN"]]
        print(len(data["files"]), "indexed, matching compiler:", *current)
