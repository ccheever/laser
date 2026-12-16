"""Challenge the replay comparisons independently of the positive rows."""
import json
import struct


def literal(row):
    return 'b"' + "".join("\\x%02x" % b for b in row) + '"'


def negatives(blocks):
    # A single-bit error in any answer column must be visible, even at
    # the end of a batch and even if both calls use identical inputs.
    tests = []
    for kind, rows in blocks.items():
        n, row = next((n, row) for n, row in rows if n >= 10 and n < 64)
        offsets = list(range(4, 8)) if kind == "replay" else [1, *range(6+4*n, len(row), 4)]
        bad = []
        for offset in offsets:
            changed = bytearray(row)
            changed[offset] ^= 1
            bad.append(row+changed)
        if kind == "replay":
            # Empty runs and runs extending past the last command are invalid.
            for count in [0, (n-4)//3+1]:
                bad.append(row[:13]+struct.pack("<I", count)+row[17:])
        body = [f"pub fn test_gv_corpus_{kind}_mismatch() -> bool:",
                f"\tvar q: FixedArray[u64, {n}]=fixed_new()"]
        for data in bad:
            body.append(f"\tif gv_corpus_{kind}(data:{literal(data)}, edit q:q.as_mut_slice()): return false")
        tests.append("\n".join(body+["\treturn true\n"]))
    tests.append(f'''pub fn test_gv_corpus_bad_key() -> bool:
\tif gv_corpus_key(text:b"", expected:b""): return false
\treturn !gv_corpus_key(text:b"", expected:{literal(bytes(32))})
''')
    # Zeroed answers alone would agree with the unchanged loan. Require
    # the classifier response too, on both shapes it can reject.
    tests.append(f'''pub fn test_gv_corpus_bad_loan() -> bool:
\tvar q: FixedArray[u64, 5]=fixed_new()
\tif gv_corpus_classified(edit q:q.as_mut_slice(), data:{literal(bytes(4))}, expected:0): return false
\treturn !gv_corpus_classified(edit q:q.as_mut_slice().take_mut(3), data:{literal(bytes(4))}, expected:0)
''')
    return tests


def sweep(g, here, source, helper, tests):
    import fault_run as faults
    files = {"owners":source.encode(), "replay.lsrk":helper.encode(),
             "tests":faults.test_exports("\n".join(tests).encode()),
             "wasm.cjs":(here.parent/"oracle/wasm.cjs").read_bytes(),
             "fault_run.py":(here.parent/"oracle/fault_run.py").read_bytes()}
    for name in ("probes.py", "replay.py", "build.py", "frames.xz", "inputs.xz"):
        files[name] = (here/"oracle"/name).read_bytes()
    # Both commands join the file inside kmutate's copy. No Rust invocation.
    init = 'if [ -n "$CORPUS_ENV" ]; then . "$CORPUS_ENV" || exit 1; fi; '
    join = init + 'cat owners replay.lsrk tests > mutated.lsrk && '
    commands = (join + '"$LASER" build mutated.lsrk --target=wasm32 --dev --lean && node wasm.cjs mutated.wasm',
                join + '"$LASER" test mutated.lsrk --json')
    saved = here/"oracle/sweep.json"
    if saved.exists():
        old = json.loads(saved.read_text())
        if (old["inputs_sha256"] == faults.record(old["compiler"], files, commands)
                and old["files"] == faults.inputs(files) and old["seeded"] == old["refused"] and 0 < old["seeded"] <= 40):
            return old
    result, survivors = faults.campaign("corpus", "replay.lsrk", files, commands)
    (g.S/saved.name).write_text(json.dumps(result, indent=2)+"\n")
    assert not survivors, survivors
    return result
