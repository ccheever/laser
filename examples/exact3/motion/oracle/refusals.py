"""Content-addressed negative Laser reports for the permanent K replays."""
import gzip
import hashlib
import json
from pathlib import Path

from groups import inputs
from test_report import complete, TIMEOUT

ARCHIVE=Path("oracle/refusals.json.gz")


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def fingerprint(context,rust_pin):
    # The isolated sources below also contain the exact K functions, tests
    # and vector bytes after selection. Cover unused vendor declarations too.
    files=[Path("join"),*(Path("oracle")/name for name in
            ("groups.py","isolated.py","schemas.py","test_report.py"))]
    files.extend(p for p in inputs().values() if p.parts[0] in ("shared","vendor"))
    return dict(tools=context,rust_pin=rust_pin,command=["test",*TIMEOUT,"--json"],
                sources={str(p):digest(p) for p in files})


def key(fingerprint,row,original,control,mutant):
    values=[fingerprint,row,original,control,mutant]
    return hashlib.sha256(json.dumps(values,sort_keys=True).encode()).hexdigest()


def portable(result,path):
    complete(result,path)
    assert result["failed"]>0 and not result["ok"] and not result["fuel_exhausted"]
    # Only the path is machine-local. Retain individual statuses and arm outputs.
    for entry in result["entries"]+result["failures"]:
        assert entry["path"]==str(path)
        entry["path"]=path.name
    return result


def load():
    if ARCHIVE.is_file():
        return json.loads(gzip.decompress(ARCHIVE.read_bytes()))
    return {}


def save(reports):
    data=json.dumps(reports,sort_keys=True,separators=(",",":")).encode()
    tmp=ARCHIVE.with_suffix(".tmp")
    tmp.write_bytes(gzip.compress(data,mtime=0))
    tmp.replace(ARCHIVE)
