"""Replay a published P signature edit in K and O Ultra without running the images."""
import argparse
import csv
from hashlib import sha256
import json
import os
import runpy
from pathlib import Path
from string import Template
import struct
import subprocess as sp
import sys
import tempfile
import time

HERE = Path(__file__).resolve().parent
COMMON = HERE.parent.parent
P = "5045b8e5fdf0d2f0d0d893b6f4bf922d57088a87:p/blocks/results/"
O = "ae6124943888394a1a94c450483e6fc707277e0f:ultra/ibex/wire/observe/loop/Isa.lean"
TAGS = ("call0", "call1", "inline0", "inline1")


def archived(repo, path):
    return sp.check_output(["git", "show", path], cwd=repo)


def customer(repo, tmp):
    # Read the original, standalone one-row oracle at the same P revision.
    code = archived(repo, P.split(":")[0] + ":p/once/customer/oracle.py")
    assert sha256(code).hexdigest() == "73b0d1466df7b66748396238bee8024e3e075731adf0a520bf1250c59a6d278d"
    path = tmp / "oracle.py"
    path.write_bytes(code)
    decide = runpy.run_path(str(path))["customer"]
    m = 2**32-1
    cases = [[m, m, m, m, m, m, m, m], [0, 1, 0, m, 1, 0, 0, m],
             [0, 1, 2, 0, m, m, m, m], [0, 1, 2, 0, 0, 0, 7, 9],
             [0, 1, 0, 2, 1, 2, 2, 1], [0, 1, 0, 7, 1, 0, 1, 1],
             [11, 19, 11, 3, 0, 0, 8, 2], [11, 19, 11, 3, 0, 0, 8, 5]]
    tags = set()
    for fields in cases:
        row = [0] + fields[1:7]
        request = dict(stage="A", installed=fields[:1], rows=[row], available=fields[7], output=[])
        tag = request["output"][0] if decide(request) else 0
        tags.add(tag)
        yield f"#guard Controls.checkPrice {fields} {tag} {request['available']}\n"
    assert tags == set(range(5))


def source(repo, tmp):
    template = Template((HERE / "Check.lean.in").read_text())
    text = json.loads(archived(repo, P + "text.json"))
    traces = json.loads(archived(repo, P + "traces.json"))
    rows = csv.DictReader(archived(repo, P + "matrix.csv").decode().splitlines())
    digests = {r["edit"]: r["text_sha256"] for r in rows}
    assert set(text) == set(traces) == set(TAGS)
    result = """import Parcel
import Controls
open Binding Route Rows Pause Lap Walking Handoff
set_option maxHeartbeats 1500000
set_option maxRecDepth 16000

#guard [0xcb1f03e0,0xcb1f001f,0xcb1f0400,0xeb1f0000,0xb94003ff].all fun w =>
  (Handoff.parse 0 w).isNone
#guard Controls.narrow
#guard Controls.safeBase 48 && Controls.safeBase 0xfffffffffffffff0
#guard !Controls.safeBase 0 && !Controls.safeBase 16 && !Controls.safeBase 32 && !Controls.safeBase 49
#guard !Controls.allowed 4048 48 [.write 4050 1]
"""
    result += "".join(customer(repo, tmp))
    for tag in TAGS:
        raw = bytes.fromhex(text[tag])
        assert sha256(raw).hexdigest() == traces[tag]["text"] == digests[tag]
        words = [x for x, in struct.iter_unpack("<I", raw)]
        changed = words.copy()
        changed[78] += 3
        mutation = struct.pack(f"<{len(words)}I", *changed)
        assert sha256(mutation).hexdigest() == digests[tag + "-store"]
        inline = tag.startswith("inline")
        version = int(tag[-1])
        assert traces[tag]["stage"] == "A" and traces[tag]["version"] == version
        assert traces[tag]["mode"] == tag[:-1]
        call, entry, leaf = (93, 100, 100) if inline else (84, 91, 101)
        i = 83-version
        j = 93 if inline else 100
        for kind, edit in (("extra", words[:i]+[0xb94027e8]+words[i:]),
                           ("target", words[:j]+[words[j]+1]+words[j+1:])):
            check = struct.pack(f"<{len(edit)}I", *edit)
            assert sha256(check).hexdigest() == digests[tag + "-" + kind]
        reader = """have c : Reader a b l := by intro t v; rfl
    intro s v
    exact c (point b (prep b l s v)).s (prep b l s v).data"""
        result += template.substitute(
            tag=tag, words=words, call=4*call, entry=4*entry, leaf=4*leaf,
            before=call-72, after=leaf-entry, offset=4*version, count=8-version,
            reader="intro s v; rfl" if inline else reader,
            redirect="left; decide +kernel" if inline else "right; rfl",
            inlineTerms="point,prep," if inline else "")
    return result


def prove(tmp, p, ultra):
    sys.path.insert(0, str(COMMON))
    from cuts import audit, audit_probe

    def lean(*args):
        proc = sp.run(["lean", "-j2", "-M1400", "-DwarningAsError=true", *args],
                      cwd=tmp, env=dict(os.environ, LEAN_PATH=str(tmp)), text=True,
                      stdout=sp.PIPE, stderr=sp.STDOUT)
        if proc.returncode:
            print(proc.stdout[-3000:])
            proc.check_returncode()
        return proc.stdout

    def build(name):
        out = tmp / (name + ".olean")
        if out.exists() or name == "Std":
            return
        src = next(folder / (name + ".lean")
                   for folder in (tmp, HERE, HERE.parent, COMMON / "tally", COMMON)
                   if (folder / (name + ".lean")).is_file())
        for line in src.read_text().splitlines():
            if line.startswith("import "):
                build(line.split()[1])
        lean("-R", src.parent, "-o", out, src)

    start = time.perf_counter()
    (tmp / "Isa.lean").write_bytes(archived(ultra, O))
    query = source(p, tmp)
    build("Parcel")
    build("Controls")
    checks = tmp / "Check.lean"
    audit_probe(lean, checks)
    checks.write_text(query)
    ready = time.perf_counter()
    assert query.count("#guard ") == 29
    record = lean(checks)
    audit(record, 36)
    for tag in TAGS:
        for name in ("fromBatch", "shared", "wrong", "checked", "wrongSource",
                     "unexpectedRead", "wrongResult", "wrongTarget", "rights"):
            assert f"'T{tag}.{name}'" in record
    print(f"modules {ready-start:.3f}s, linked checks {time.perf_counter()-ready:.3f}s")
    print("4 P images, 12 archived edits, 36 axiom audits, 29 guards")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("replay requires Python assertions")
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("p", type=Path)
    cli.add_argument("ultra", type=Path)
    args = cli.parse_args()
    with tempfile.TemporaryDirectory() as scratch:
        prove(Path(scratch), args.p.resolve(), args.ultra.resolve())
