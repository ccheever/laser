"""Preserve original receipts and independently challenge the current join."""
from pathlib import Path
import csv
import hashlib
import json
import os

here = Path(__file__).resolve().parent
root = here.parents[1]
linked = here/"linked"


def digest(data):
    return hashlib.sha256(data).hexdigest()


def trials(src, target):
    with src.open() as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
    assert 0 < len(rows) <= 40
    refused, survivors = [], []
    notes = (here.parent/"mutation-survivors.tsv").read_text().splitlines()
    for r in rows:
        assert r["file"] == "calc/"+target
        change = [r["line"], r["was"], r["became"]]
        if r["result"] == "refused":
            refused.append(change)
        else:
            assert r["result"] == "SURVIVED", r
            prefix = target+"\t{}\t{} becomes {}\t".format(*change)
            assert any(line.startswith(prefix) for line in notes), r
            survivors.append(change)
    return dict(report=digest(src.read_bytes()), refused=refused, survivors=survivors)


def archive(calc, binary, name):
    # The environment provider and combined action source have changed.
    # Authenticate the old reports, never count them as current runs.
    hashes = {
        "controls.json": "2db16f34f09aea2262c974a7f2bd8e57772c0024c30ad1ff498a446afd5d27b0",
        "actions/sweep.json": "976fe344e156866ace69c658b983ad015cc29e72f3508009e14b496919b3c981",
        "value/sweep.json": "272dbc3a86fc7e412d3f3f1299757241aa038107f9b181bc5ccd7fc18c17989b",
    }
    src = here/name
    assert digest(src.read_bytes()) == hashes[name]
    data = json.loads(src.read_text())
    old = data.pop("inputs")
    assert old["pin"] == os.environ["K_PIN"]
    assert old["replay"] == digest(calc["tests"]().encode())
    for path, sha in old["files"].items():
        if path.startswith("calc/") and path not in (
                "calc/actions.lsrk", "calc/oracle/run.py", "calc/oracle/actions/sweep.py",
                "calc/value.lsrk"):
            assert digest((root/path).read_bytes()) == sha, path
    if name == "controls.json":
        with (here/"mutations.tsv").open() as f:
            names = [r[0] for r in csv.reader(f, delimiter="\t")]
        assert sorted(names) == sorted(data["mismatches"]) == sorted(data["negative_sha256"])
        assert all(data["mismatches"].values())
        with (here/"boundaries/mutations.tsv").open() as f:
            assert [r[0] for r in csv.reader(f, delimiter="\t")] == data["boundaries"]["refused"]
    else:
        trial = trials(src.with_suffix(".tsv"), src.parent.name+".lsrk")
        assert trial["report"] == data["report"]
        data = trial
    data["historical_trial"] = dict(pin=old["pin"], compiler=old["compiler"], body=old["body"],
                                   same_binary=old["compiler"] == digest(Path(binary).read_bytes()))
    data["receipt_sha256"] = hashes[name]
    return data


def inputs(calc, binary):
    # code() is the exact focused unit, including every selected shared
    # declaration. New clients outside its dependency closure are irrelevant.
    files = [here/"run.py", here/"actions/sweep.py", root/"oracle/focus.py",
             root/"oracle/test_report.py", root/"oracle/wasm.mjs", here/"vectors.txt",
             here/"replay.lsrk", here/"actions/replay.lsrk", linked/"replay.lsrk",
             here.parent/"SOURCES.txt"]
    files += [here.parent/name for name in (here.parent/"SOURCES.txt").read_text().splitlines()]
    if (here/"provider.py").exists():
        files.append(here/"provider.py")
    def inventory(paths):
        return {str(p.relative_to(root)):digest(p.read_bytes()) for p in sorted(paths) if p.is_file()}
    vendor = inventory((root/"vendor").rglob("*"))
    assert vendor
    return dict(pin=os.environ["K_PIN"], compiler=digest(Path(binary).read_bytes()),
                body=digest(calc["code"]().encode()), replay=digest(calc["tests"]().encode()),
                vendor=digest(json.dumps(vendor,sort_keys=True).encode()), files=inventory(files))


def current(calc, c):
    now = inputs(calc, c.laser)
    saved = json.loads((linked/"sweep.json").read_text())
    assert saved["first_report"] == digest((linked/"first.tsv").read_bytes())
    original = (linked/"replay.lsrk").read_bytes()[:saved["first_replay_length"]]
    assert saved["first_replay_sha256"] == digest(original)
    old = saved["inputs"]
    assert now["pin"] == old["pin"]
    run = trials(linked/"sweep.tsv", "actions.lsrk")
    assert run == saved["trials"]
    changed = sorted(k for k in now if old[k] != now[k])
    # Always replay local controls, including when a platform binary or a
    # vendor update invalidates the historical fast sweep.
    body = calc["code"]()
    extra = "".join((here/p/"replay.lsrk").read_text() for p in ("actions","linked","value"))
    refused = {}
    with (linked/"controls.tsv").open() as f:
        faults = list(csv.reader(f, delimiter="\t"))
    for name, a, b in [("positive",None,None), *faults]:
        assert name not in refused
        src = c.work/("linked_"+name+".lsrk")
        if a is not None:
            assert a != b and body.count(a) == 1, name
        src.write_text((body if a is None else body.replace(a,b))+extra)
        wasm = src.with_suffix(".wasm")
        c.run(c.laser,"build",src,"--target=wasm32","-o",wasm,"--json")
        result = json.loads(c.run("node","calc/oracle/linked/control.mjs",wasm))
        if a is None:
            tests = result["tests"]
            assert tests and not result["failed"]
        else:
            assert tests == result["tests"]
            assert result["failed"], name
            refused[name] = dict(failed=result["failed"], sha256=digest(src.read_bytes()))
    assert refused
    return dict(inputs=now, controls=refused, fixture=digest(extra.encode()),
                changed=changed, sweep=run if not changed else None,
                historical_sweep=run if changed else None, receipt=digest((linked/"sweep.json").read_bytes()))
