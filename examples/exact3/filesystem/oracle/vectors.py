"""Recreate each stock image, run real kernel calls, retain completions for Pilot."""
import base64
import fcntl
import json
import os
import re
from pathlib import Path
import struct
import subprocess
import sys
import tempfile

s = Path(os.environ["TMPDIR"])


def image(root):
    result = {}
    for p in root.rglob("*"):
        key = str(p.relative_to(root))
        if p.is_symlink():
            result[key] = "link"
        elif p.is_dir():
            result[key] = "dir"
        elif p.is_fifo():
            result[key] = "fifo"
        else:
            result[key] = {"file": base64.b64encode(p.read_bytes()).decode()}
    return result


def pack(blob):
    return struct.pack("<I", len(blob)) + blob


def run(case, tmp):
    root = tmp / "r"
    root.mkdir()
    for key, v in sorted(case["before"].items()):
        path = root / key
        if v == "link":
            path.symlink_to(tmp / "outside")
        elif v == "dir":
            path.mkdir()
        elif v == "fifo":
            os.mkfifo(path)
        else:
            path.write_bytes(base64.b64decode(v["file"]))
    if case.get("busy"):
        held = (root / ".retained/.lock").open("rb")
        fcntl.flock(held, fcntl.LOCK_EX | fcntl.LOCK_NB)
    fatal = case.get("fatal", False)
    req = dict(case["request"])
    if not fatal or req.get("root") == "$fixture":
        req["root"] = str(root)
    if req.get("op") == "copy":
        target = root / req["target"] if req["target"] else tmp / "copied"
        req["target"] = str(target)
    reads = bool(case.get("reads"))
    trace = tmp / "trace"
    cmd = [s / "filesystem"] + (["--serve-reads"] if reads else [])
    requests, answers = [req], [case["answer"]]
    if case.get("lock"):
        requests.insert(0, dict(case["lock"], root=str(root)))
        answers.insert(0, {"value": True})
    lines = [json.dumps(x, separators=(",", ":")).encode() for x in requests]
    wire = b"\n".join(lines)+b"\n"
    if fatal:
        stock = subprocess.run([s / "rust-filesystem"], input=wire, capture_output=True)
        assert stock.returncode == 1 and not stock.stdout
    proc = subprocess.Popen(cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                            env=dict(os.environ, FS_TRACE=str(trace)))
    output, err = proc.communicate(wire, timeout=20)
    expected = [json.dumps(x, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode()+b"\n"
                for x in answers]
    if fatal:
        assert (proc.returncode, output, err) == (stock.returncode, stock.stdout, stock.stderr), (output, err, stock.stderr)
        expected = [re.search(rb'error: "([^"]+)"', stock.stderr)[1]]
    else:
        assert not proc.returncode and not err and output == b"".join(expected), (output[:200], expected[-1][:200], err)
    after = image(root)
    assert after == case["after"], (list(after), list(case["after"]))
    if req.get("op") == "copy":
        assert image(target) == case["copy"]
    # Reconstruct only bytes supplied by the kernel. K must rebuild all
    # other state including parsed JSON, names, candidate data and reply.
    data = trace.read_bytes()
    pos = 0
    packed = struct.pack("<III", proc.pid, (2 if fatal else reads) + 4*(sys.platform == "darwin"), len(lines))
    for line, answer in zip(lines, expected):
        rows = bytearray()
        inputs = bytearray()
        while data[pos]:
            op = data[pos]
            pos += 1
            n = struct.unpack_from("<Q", data, pos)[0]
            rows.extend(data[pos:pos+48])
            pos += 48
            if op in (8, 12, 18, 24):
                inputs.extend(struct.pack("<I", len(rows)//8 - 6 if op == 24 else 0))
                inputs.extend(data[pos:pos+4])
                pos += 4
                inputs.extend(pack(data[pos:pos+n]))
                pos += n
        pos += 1
        packed += pack(line) + pack(answer) + pack(rows) + pack(inputs)
    return packed


def literal(data):
    return 'b"' + ''.join('\\x%02x' % byte for byte in data) + '"'


def generate(cases):
    harness = Path("oracle/replay.lsrk").read_text()
    code = (s / "fs.lsrk").read_text() + '\n' + harness
    for i, data in enumerate(cases):
        code += f"\npub fn test_fs_vector_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn fs_replay({literal(data)})\n"
    (s / "vectors.lsrk").write_text(code)


from fixtures import verify
verify(s / "answers.jsonl")

cases, race, stable = [], set(), set()
failures = 0
for i, line in enumerate((s / "answers.jsonl").read_text().splitlines()):
    case = json.loads(line)
    request = json.dumps(case["request"], sort_keys=True)
    if case.get("race"):
        race.add(request)
        continue
    if "vector_stable_sides" in case["case"]:
        stable.add(request)
    if "--early" in sys.argv and case["request"].get("op") in ("retain", "release"):
        continue
    with tempfile.TemporaryDirectory(dir=s) as d:
        try:
            cases.append(run(case, Path(d)))
        except Exception as e:
            print("mismatch", i, case["case"], str(e)[:500])
            failures += 1
for line in Path("oracle/fatal.jsonl").read_text().splitlines():
    with tempfile.TemporaryDirectory(dir=s) as d:
        cases.append(run(dict(fatal=True, request=json.loads(line), answer=None, before={}, after={}), Path(d)))
print(len(cases), "native vectors matched,", failures, "failed")
assert race and race <= stable, race - stable
print(len(race), "distinct race inputs verified on stable fixtures")
assert not failures
(s / "vectors.bin").write_bytes(b"".join(pack(c) for c in cases))
generate(cases[:1] if "--one" in sys.argv else cases)
