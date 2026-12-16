"""Verify saved trials against their own joined source, tests and toolchain."""
from pathlib import Path
import csv
import hashlib
import json
import os

here = Path(__file__).resolve().parent
root = here.parents[1]

def digest(data):
    return hashlib.sha256(data).hexdigest()

def inputs(calc, binary, actions):
    # The original unit replays predate the combined operations. They
    # depend only on the core. The additional replay depends on both.
    body = calc["code" if actions else "core"]()
    files = [here/"run.py", root/"oracle/focus.py", root/"oracle/test_report.py",
             here/"vectors.txt", here/"replay.lsrk"]
    if actions:
        files += [here/"actions/replay.lsrk", here/"actions/sweep.py",
                  root/"oracle/wasm.mjs"]
    else:
        files += [here/"faults.py", here/"mutations.tsv", here/"boundaries/replay.lsrk",
                  here/"boundaries/mutations.tsv", root/"oracle/writers.py"]
    files += list((root/"vendor").rglob("*.lsrk"))
    files += list((root/"shared").rglob("*.lsrk"))
    files += [here.parent/name for name in (here.parent/"SOURCES.txt").read_text().splitlines()
              if actions or name!="actions.lsrk"]
    return dict(pin=os.environ["K_PIN"], compiler=digest(Path(binary).read_bytes()),
                body=digest(body.encode()), replay=digest(calc["tests"]().encode()),
                files={str(f.relative_to(root)):digest(f.read_bytes()) for f in sorted(files)})

def historical(text):
    # Reconstruct the old hash input only. Never compile this string.
    # The current spelling and the entire current join are independently
    # covered by the value sweep. All other bytes must still agree.
    typed = "let zero: f32=0.0\n\treturn f32_to_bits(f64_to_f32(v)+zero)"
    assert text.count(typed) == 1
    return text.replace(typed, "return f32_to_bits(f64_to_f32(v)+0.0)")


def verify_inputs(key, old, src):
    # The same compiler commit has different executable bytes on macOS
    # and Linux. Preserve the seed host's digest with that trial.
    assert len(bytes.fromhex(old["compiler"])) == 32
    assert dict(key, compiler=old["compiler"]) == old, (src, "mutation inputs changed",
        sorted(p for p,v in key["files"].items() if old["files"].get(p) != v))
    return dict(pin=old["pin"], compiler=old["compiler"], body=old["body"],
                same_binary=old["compiler"] == key["compiler"])


def value_inputs(calc, binary):
    key = inputs(calc, binary, True)
    for name in ("value/replay.lsrk", "value/sweep.py", "actions/sweep.json", "controls.json"):
        key["files"]["calc/oracle/"+name] = digest((here/name).read_bytes())
    return key


def value(calc, binary):
    src = here/"value/sweep.json"
    saved = json.loads(src.read_text())
    trial = verify_inputs(value_inputs(calc, binary), saved["inputs"], src)
    report = here/"value/sweep.tsv"
    assert digest(report.read_bytes()) == saved["report"]
    with report.open() as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
    assert 0 < len(rows) <= 40
    refused, survivors = [], []
    notes = (here.parent/"mutation-survivors.tsv").read_text().splitlines()
    for r in rows:
        assert r["file"] == "calc/value.lsrk"
        change = [r["line"], r["was"], r["became"]]
        if r["result"] == "refused":
            refused.append(change)
        else:
            assert r["result"] == "SURVIVED", r
            prefix = "value.lsrk\t{}\t{} becomes {}\t".format(*change)
            assert any(line.startswith(prefix) for line in notes), r
            survivors.append(change)
    return dict(trial, report=saved["report"], refused=refused, survivors=survivors,
                receipt_sha256=digest(src.read_bytes()))


def read(calc, binary, actions=False):
    key = inputs(calc,binary,actions)
    src = here/("actions/sweep.json" if actions else "controls.json")
    data = json.loads(src.read_text())
    old = data.pop("inputs")
    key["body"] = digest(historical(calc["code" if actions else "core"]()).encode())
    key["files"]["calc/value.lsrk"] = digest(historical((here.parent/"value.lsrk").read_text()).encode())
    data["historical_trial"] = verify_inputs(key, old, src)
    data["receipt_sha256"] = digest(src.read_bytes())
    if actions:
        assert data["report"] == digest((here/"actions/sweep.tsv").read_bytes())
        return data
    tests = calc["tests"]()
    body = historical(calc["core"]())
    extra = (here/"boundaries/replay.lsrk").read_text()
    assert data["source"] == digest((body+tests).encode())
    compiler = bytes.fromhex(old["compiler"])
    with (here/"mutations.tsv").open() as f:
        rows = list(csv.reader(f,delimiter="\t"))
    assert sorted(n for n,_,_ in rows)==sorted(data["mismatches"])
    for name,a,b in rows:
        assert body.count(a)==1 and data["mismatches"][name]>0, name
        source = body.replace(a,b)+tests+(extra if name in data["extended"] else "")
        assert digest(source.encode()+compiler)==data["negative_sha256"][name], name
    with (here/"boundaries/mutations.tsv").open() as f:
        assert [r[0] for r in csv.reader(f,delimiter="\t")]==data["boundaries"]["refused"]
    return data
