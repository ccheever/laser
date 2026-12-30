"""Restore and verify the exact precommitted maintenance artifacts."""
import argparse
import gzip
import hashlib
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
COMBINED = "e28658e5065c73778db8b822152d76558cdd034a81ffea6269e30342dd777e40"
PHASES = ["17a302e3d79baf2831fa2ac53f7513be756954fdb677139e04c4619daf8adcf5",
          "cb1f96a6080c3d8146f5d3966d046abec11ee8ab319c5f40b2df424860965ea4"]


def digest(files, names):
    h = hashlib.sha256(b"laser-0068.037.maintenance.v1\0")
    for name in sorted(names):
        data = files[name]
        h.update(name.encode() + b"\0" + str(len(data)).encode() + b"\0" + data)
    return h.hexdigest()


def verified():
    receipt = json.loads((HERE / "receipt.json").read_bytes())
    files = {}
    for name, expected in receipt["file_sha256"].items():
        if Path(name).name != name:
            raise ValueError("receipt contains a nonlocal filename")
        data = gzip.decompress((HERE / (name + ".gz")).read_bytes()) if name.startswith("outcomes") else (HERE / name).read_bytes()
        if hashlib.sha256(data).hexdigest() != expected:
            raise ValueError(f"artifact differs: {name}")
        files[name] = data
    if receipt["combined_sha256"] != COMBINED or digest(files, files) != COMBINED:
        raise ValueError("combined commitment differs")
    for phase, expected in enumerate(PHASES, 1):
        names = ["checker.py", "protocol.json", f"brief{phase}.txt", f"outcomes{phase}.json"]
        if receipt[f"phase{phase}_sha256"] != expected or digest(files, names) != expected:
            raise ValueError(f"phase {phase} commitment differs")
    return files


def restore(destination):
    files = verified()
    destination = Path(destination)
    destination.mkdir(mode=0o700)  # require a never-existing output directory
    for name, data in files.items():
        (destination / name).write_bytes(data)
    (destination / "receipt.json").write_bytes((HERE / "receipt.json").read_bytes())
    return destination


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("destination", type=Path, nargs="?", help="new directory for exact originals; omitted means verify only")
    a = p.parse_args()
    files = verified()
    if a.destination:
        restore(a.destination)
    print(json.dumps({"verified": True, "files": len(files), "combined_sha256": COMBINED}))
