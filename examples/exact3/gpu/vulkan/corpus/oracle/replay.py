"""Preserve ordered Rust vectors, replay each distinct synchronous loan once."""
import hashlib
import json
import lzma
import os
import re
import struct
from collections import Counter
from itertools import groupby

import probes


def encode(line):
    name, before, after, status = json.loads(line)
    if name != "gv_commands_classify":
        op = ["gv_queue_reap", "gv_queue_faults"].index(name)
        n = len(before)
        assert n == len(after)
        return name, n, struct.pack(f"<BBI{n*2}I", op, status, n, *before, *after)
    assert status == 0 and before[:4] == [99]*4 and before[4:] == after[4:]
    assert len(before) % 3 == 1 and not any(before[6::3])
    n = (len(before)-4)//3
    block = bytearray(struct.pack("<I4B", n, *after[:4]))
    # The packed upload frame repeats one write 64,000 times. Expand
    # every command before classification, including the zero length case.
    for (tag, value), run in groupby(zip(before[4::3], before[5::3])):
        block.extend(struct.pack("<BII", tag, value, sum(1 for _ in run)))
    return name, len(before), bytes(block)


def batch(kind, rows, start):
    size = max(n for n, _ in rows)
    literal = "".join("\\x%02x" % b for _, data in rows for b in data)
    return f'''pub fn test_gv_corpus_{kind}_{start}() -> bool:
	var q: FixedArray[u64, {size}]=fixed_new()
	return gv_corpus_{kind}(data:b"{literal}", edit q:q.as_mut_slice())
'''


def vectors(g, here, capture):
    saved = here/"oracle/frames.xz"
    if capture is not None:
        fresh = bytearray()
        with capture.open("rb") as f:
            for line in f:
                name, _, row = encode(line)
                fresh.extend(struct.pack("<BI", int(name != "gv_commands_classify"), len(row)))
                fresh.extend(row)
        if g.mode == "record":
            saved = g.S/saved.name
            saved.write_bytes(lzma.compress(fresh))
    raw = lzma.decompress(saved.read_bytes())
    if capture is not None:
        assert raw == fresh, "work or queue vector mismatch"
    blocks = {"replay":{}, "queue":{}}
    counts = Counter()
    pos = 0
    while pos < len(raw):
        op, length = struct.unpack_from("<BI", raw, pos)
        pos += 5
        row = raw[pos:pos+length]
        pos += length
        if op == 0:
            kind = "replay"
            name = "gv_commands_classify"
            size = 4+3*struct.unpack_from("<I", row)[0]
        else:
            assert op == 1
            kind = "queue"
            name = ["gv_queue_reap", "gv_queue_faults"][row[0]]
            size = struct.unpack_from("<I", row, 2)[0]
            assert length == 6+8*size
        counts[name] += 1
        blocks[kind][size, row] = None
    assert pos == len(raw) and all(blocks.values())
    return blocks, dict(calls=counts, sha256=hashlib.sha256(raw).hexdigest())


def additional_vectors(g, here, info, fixed):
    saved = here/"oracle/inputs.xz"
    if not fixed:
        raw = (g.S/"shaders").read_bytes()
        fresh = struct.pack("<I", len(raw))+raw+(g.S/"device").read_bytes()
        if g.mode == "record":
            saved = g.S/saved.name
            saved.write_bytes(lzma.compress(fresh))
    payload = lzma.decompress(saved.read_bytes())
    if not fixed:
        assert fresh == payload, "shader or device vector mismatch"
    end = 4+struct.unpack_from("<I", payload)[0]
    raw = payload[4:end]
    device = payload[end:]
    assert len(device.splitlines()) == info["calls"]["gv_commands_classify"]
    keys = {}
    count = 0
    pos = 0
    while pos < len(raw):
        n, = struct.unpack_from("<I", raw, pos)
        pos += 4
        text = raw[pos:pos+n]
        key = raw[pos+n:pos+n+32]
        pos += n+32
        assert len(key) == 32 and keys.setdefault(text, key) == key
        count += 1
    assert keys and pos == len(raw)
    info.update(shader_calls=count, shader_sources=len(keys),
                device_sha256=hashlib.sha256(device).hexdigest(),
                shader_sha256=hashlib.sha256(raw).hexdigest())
    def literal(data):
        return "".join("\\x%02x" % b for b in data)
    return [f'pub fn test_gv_corpus_key_{i}() -> bool:\n\treturn gv_corpus_key(text:b"{literal(t)}", expected:b"{literal(k)}")\n'
            for i,(t,k) in enumerate(keys.items())]


def replay(g, here, capture):
    blocks, info = vectors(g, here, capture)
    source = (g.S/"owners.lsrk").read_text()
    helper = (here/"oracle/replay.lsrk").read_text()
    tests = additional_vectors(g, here, info, capture is None)
    negative = probes.negatives(blocks)
    tests.extend(negative)
    for kind, items in blocks.items():
        # Isolate exceptionally large arrays to keep stack loans small on other cases.
        rows = sorted(items, key=lambda row: row[0])
        for start in range(0, len(rows), 96):
            tests.append(batch(kind, rows[start:start+96], start))
    path = g.S/"replay.lsrk"
    path.write_text("\n".join([source, helper, *tests]))
    result = json.loads(g.run([g.laser, "test", path, "--json", "--pilot-fuel", "200000000"], "arms"))
    assert result["passed"] == len(tests)
    info.update(tests=result["passed"], arms=result["arms"],
                distinct={k:len(v) for k,v in blocks.items()})
    wasm = g.S/"portable.lsrk"
    wasm.write_text(path.read_text().replace("pub fn test_", "@export_abi\npub fn test_"))
    out = g.run([g.laser, "build", wasm, "--target=wasm32", "--release", "--lean",
                 "--wasm-ld-arg", "-zstack-size=4194304", "-o", g.S/"portable.wasm"], "wasm")
    passed = int(g.run(["node", "../oracle/wasm.cjs", g.S/"portable.wasm"], "node"))
    assert passed == len(tests)
    info["wasm"] = dict(tests=passed, lean=list(map(int, re.search(r"LEAN (\d+)/(\d+)", out).groups())))
    info["mutations"] = mutations(g, here, blocks, source, helper, tests[0])
    subset = [batch(kind, list(rows)[:64], 0) for kind,rows in blocks.items()]
    info['sweep'] = probes.sweep(g, here, source, helper, [tests[0], *subset, *negative])
    return info


def mutations(g, here, blocks, source, helper, key_test):
    import fault_run as faults
    files = {"prefix":b"", "source":source.encode(), "wasm.cjs":(here.parent/"oracle/wasm.cjs").read_bytes()}
    cases = [batch(kind, list(rows)[:64], 0) for kind,rows in blocks.items()]
    files["tests"] = "\n".join([helper, key_test, *cases]).encode()
    edits = {
        "shader": ("if mode==5:", "if mode==0:"),
        "commands_classify": ("q[2]=records", "q[2]=0"),
        "queue_reap": ("if code!=1:", "if code==1:"),
        "queue_faults": ("if q[i]>q[0]:", "if q[i]>=q[0]:"),
    }
    for filename in ("frames.xz", "inputs.xz", "replay.py", "build.py"):
        files[filename] = (here/"oracle"/filename).read_bytes()
    files["fault_run.py"] = (here.parent/"oracle/fault_run.py").read_bytes()
    key = faults.record(os.environ["K_PIN"], files, edits)
    saved = here/"oracle/mutations.json"
    if saved.exists():
        previous = json.loads(saved.read_text())
        if (previous.get("compiler") and previous["sha256"] == faults.record(previous["compiler"], files, edits)
                and previous["files"] == faults.inputs(files) and previous["edits"] == edits
                and set(previous["refused"]) == set(edits)):
            return previous
    refused = faults.targeted("core/corpus", files, edits)
    record = dict(compiler=os.environ["K_PIN"], sha256=key, refused=refused, edits=edits, files=faults.inputs(files))
    (g.S/saved.name).write_text(json.dumps(record, indent=2)+"\n")
    return record
