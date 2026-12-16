"""Reuse completed fault rejections only for the exact inputs of a sweep."""
import hashlib
import json
import os
from pathlib import Path
import platform
import tempfile

from run import API, OUT, check_pin, provenance


def digest(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True).encode()).hexdigest()


def file_digest(path):
    h = hashlib.sha256()
    with Path(path).open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def snapshot(cases, source, paths):
    pins = provenance()
    check_pin(pins)
    files = {}
    for path in paths:
        path = Path(path).resolve()
        name = path.relative_to(API).as_posix() if path.is_relative_to(API) else path.name
        if name in files:
            raise ValueError(f"duplicate sweep input {name}")
        files[name] = file_digest(path)
    return {
        "compiler_pin": pins["compiler_pin"], "exact3_pin": pins["exact3_pin"],
        "platform": [platform.system(), platform.machine()],
        "source_sha256": hashlib.sha256(source.encode()).hexdigest(),
        "seeds_sha256": digest(cases), "files": files,
    }


def cached(path, inputs, names):
    if os.environ.get("LA_FORCE_SWEEPS") == "1":
        return None
    try:
        record = json.loads(path.read_text())
    except (FileNotFoundError, ValueError):
        return None
    if not isinstance(record, dict) or record.get("inputs") != inputs:
        return None
    results = record.get("results")
    if not isinstance(results, dict) or set(results) != names:
        return None
    if record.get("sha256") != digest([inputs, results]):
        return None
    return results


def sweep(label, cases, source, files, execute, evidence):
    # The unmodified controls run outside this function on every invocation.
    names = {name for name, old, new in cases}
    if not names or len(names) != len(cases):
        raise ValueError(f"empty or duplicate fault list in {label}")
    paths = ["check.sh", "oracle/gate.py", "oracle/run.py", "oracle/laser_tests.py",
             "oracle/sweeps.py", *files]
    path = OUT / "sweeps" / (label + ".json")
    inputs = snapshot(cases, source, paths)
    results = cached(path, inputs, names)
    reused = results is not None
    if not reused:
        # A failed forced rerun must invalidate the old result as well.
        path.unlink(missing_ok=True)
        results = execute()
        if set(results) != names or inputs != snapshot(cases, source, paths):
            raise RuntimeError(f"incomplete {label} sweep or changed inputs")
        # A failed run must never leave a partial set of rejections for reuse.
        path.parent.mkdir(exist_ok=True)
        record = dict(inputs=inputs, results=results, sha256=digest([inputs, results]))
        with tempfile.NamedTemporaryFile("w", dir=path.parent, delete=False) as tmp:
            json.dump(record, tmp, indent=2)
        Path(tmp.name).replace(path)
    evidence[label] = dict(inputs=inputs, reused=reused, sha256=digest([inputs, results]))
    print(label, "reused" if reused else "verified", len(names), "rejections", flush=True)
    return {name: results[name] for name, old, new in cases}
