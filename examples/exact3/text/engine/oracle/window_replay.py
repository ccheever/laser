"""Repack the recorded stock bytes without deriving answers in the adapter."""
import hashlib
import json
import struct
from run import (assemble, commands, compiler_pin, here, laser, literal, oracle,
                 pin, run, rust_pin, scratch, test)


def cases(name):
    data = (scratch/(name+".bin")).read_bytes()
    p = 0
    while p < len(data):
        steps = credit = events = 0
        seed = (0xffffffff, 0xffffffff, 63)
        if name == "schedule":
            steps, polls, credit, size, count = struct.unpack_from("<5I", data, p)
            mode, events = 1, polls-1
            p += 20
        elif name == "tokens":
            steps, credit, size, events, count = struct.unpack_from("<5I", data, p)
            mode = 4
            p += 20
        elif name.startswith("line"):
            size, count, *seed = struct.unpack_from("<5I", data, p)
            mode = 3
            p += 20
        else:
            size, count = struct.unpack_from("<2I", data, p)
            mode = 1
            p += 8
        text = data[p:p+size]
        p += size
        trace = b"\xff" * (4*events)
        if mode == 4:
            trace = data[p:p+4*events]
            p += len(trace)
        n = count*{1:1, 3:8, 4:2}[mode]
        expected = data[p:p+4*n]
        p += len(expected)
        assert len(expected)==4*n
        if name in ("grapheme", "corpus"):
            p += len(text.decode())
        scheduled = int(name in ("tokens","schedule"))
        yield struct.pack("<10I", mode, steps, scheduled, credit, events, size, n, *seed)+trace+text+expected
        if mode == 3 and seed[0] == 0xffffffff:
            offsets = b"".join(expected[i:i+4] for i in range(0,len(expected),32))
            yield struct.pack("<10I", 2, 0, 0, 0, 0, size, count, *seed)+text+offsets
    assert p == len(data)


def replay():
    dest = here/"window-replay.json"
    dest.write_text('{"ok":false}\n')
    source = assemble() + "\n" + (oracle/"window_vectors.lsrk").read_text()
    results = {}
    for stream in ("grapheme","corpus","line","line_corpus","schedule","tokens"):
        rows = list(cases(stream))
        # Bound the fuel of each test independently of corpus size.
        suite = source
        for i in range(0,len(rows),64):
            part = rows[i:i+64]
            data = literal(b"".join(part))
            suite += (f"\n@export_abi\nfn test_te_window_{stream}_{i}() -> bool:\n\tfacets no_gc, fuel\n"
                      f"\treturn te_window_vectors(data: {data}, count: {len(part)})\n")
        name = "loan_"+stream
        passed = test(suite,name)
        run(laser,"build",name+".lsrk","--lean","--release","--target=wasm32","-o","replay.wasm")
        wasm = int(run("node",oracle/"wasm.mjs"))
        assert passed == wasm == (len(rows)+63)//64
        results[stream] = dict(passed_per_arm=passed, wasm=wasm, runs=len(rows),
                               sha256=hashlib.sha256((scratch/(stream+".bin")).read_bytes()).hexdigest())
    assert pin == compiler_pin()
    dest.write_text(json.dumps(dict(ok=True,compiler_pin=pin,rust_pin=rust_pin,
                    source=hashlib.sha256(source.encode()).hexdigest(),commands=commands,
                    streams=results),indent=2)+"\n")


if __name__ == "__main__":
    replay()
