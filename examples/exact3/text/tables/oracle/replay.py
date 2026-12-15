"""Losslessly encode all Rust answers as bounded K test inputs."""
import os
from pathlib import Path
import struct

d = Path(os.environ["TMPDIR"])
here = Path(__file__).resolve().parent
raw = (d / "expected.bin").read_bytes()
# Use the same test-only bool conversion as the UCD reader.
lib = (d / "tables.lsrk").read_text()
ucd = (here.parent / "ucd.lsrk").read_text()
lib += ucd[ucd.index("fn tt_flag"):ucd.index("fn tt_lookup")]
lib += (here / "replay.lsrk").read_text()


def blob(data):
    return 'b"' + "".join(f"\\x{x:02x}" for x in data) + '"'


def encode(rows):
    data = bytearray()
    limit = 0
    prev = None
    for cp, answer in rows:
        if cp == limit and answer == prev:
            repeat += 1
            struct.pack_into("<I", data, offset, repeat)
        else:
            offset = len(data) + 4
            repeat = 1
            data.extend(struct.pack("<II", cp, repeat))
            data.extend(answer)
        prev = answer
        limit = cp + 1
    return blob(data)


def test(index, rows):
    return (f"\n@export_abi\nfn test_tt_vectors_{index}() -> bool:\n"
            f"\treturn tt_replay(data: {encode(rows)}, count: {len(rows)})\n")


def read(count):
    global pos
    for _ in range(count):
        cp, = struct.unpack_from("<I", raw, pos)
        n, = struct.unpack_from("<I", raw, pos + 56)
        end = pos + 64 + 4 * n
        yield cp, raw[pos+4:end]
        pos = end


pos = 36
fixtures = list(read(91))
meta = f"\n@export_abi\nfn test_tt_metadata() -> bool:\n\treturn tt_metadata({blob(raw[:36])})\n"
extras = (d / "tests.lsrk").read_text()
recorded = meta + test(0, fixtures)
assert recorded == (here / "vectors.lsrk").read_text(), "pinned fixture vectors changed"
(d / "fixtures.lsrk").write_text(extras + (here / "replay.lsrk").read_text() + recorded)
random = list(read(10000))
(d / "random.lsrk").write_text(lib + "".join(test(i, random[i:i+128]) for i in range(0, 10000, 128)))
for part in range(4):
    chunks = []
    for i in range(34):
        rows = list(read(8192))
        assert rows[0][0] == (part * 34 + i) * 8192
        chunks.append(test(i, rows))
    (d / f"full{part}.lsrk").write_text(lib + "".join(chunks))
assert pos == len(raw)
