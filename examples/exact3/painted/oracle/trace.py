"""Optional runtime coverage probe. Run from the crate without a Rust tree."""
from io import BytesIO
from pathlib import Path
import os
import re
import subprocess
import tempfile

from replay import cases, join


def leb(n):
    if n < 128:
        return bytes([n])
    return bytes([(n & 127) | 128]) + leb(n >> 7)


def number(stream):
    n = 0
    for shift in range(0, 35, 7):
        byte = stream.read(1)[0]
        n |= (byte & 127) << shift
        if byte < 128:
            return n
    raise ValueError("invalid unsigned LEB128")


def packet(data):
    return leb(len(data)) + data


def read_packet(stream):
    return stream.read(number(stream))


def sections(stream):
    while True:
        tag = stream.read(1)
        if not tag:
            return
        yield tag[0], read_packet(stream)


def functions(table):
    for tag, data in table:
        stream = BytesIO(data)
        if tag == 2:
            assert number(stream) == 0, "expected a freestanding module without imports"
        if tag == 0 and read_packet(stream) == b"name":
            for kind, payload in sections(stream):
                if kind == 1:
                    names = BytesIO(payload)
                    for _ in range(number(names)):
                        index = number(names)
                        yield index, read_packet(names).decode()


def instrument(binary, wanted):
    # Append globals and exports, preserving all original module indices.
    stream = BytesIO(binary)
    result = bytearray(stream.read(8))
    table = list(sections(stream))
    names = {i: n[6:] for i, n in functions(table) if n.startswith("laser_") and n[6:] in wanted}
    assert set(names.values()) == wanted, wanted - set(names.values())
    for tag, data in table:
        stream = BytesIO(data)
        if tag == 6:
            count = number(stream)
            hits = {i: count + j for j, i in enumerate(names)}
            # Mutable i32 initialized to zero.
            data = leb(count + len(hits)) + stream.read() + b"\x7f\x01\x41\x00\x0b" * len(hits)
        elif tag == 7:
            data = leb(number(stream) + len(hits)) + stream.read()
            data += b"".join(packet(("hit_" + names[i]).encode()) + b"\x03" + leb(g)
                             for i, g in hits.items())
        elif tag == 10:
            count = number(stream)
            code = bytearray(leb(count))
            for i in range(count):
                body = read_packet(stream)
                if i in hits:
                    # Insert i32.const 1, global.set just after the local declarations.
                    cursor = BytesIO(body)
                    for _ in range(number(cursor)):
                        number(cursor)
                        cursor.read(1)
                    body = body[:cursor.tell()] + b"\x41\x01\x24" + leb(hits[i]) + cursor.read()
                code.extend(packet(body))
            data = bytes(code)
        result.extend(bytes([tag]) + packet(data))
    return result


if __name__ == "__main__":
    local = {name for p in Path(".").glob("*.lsrk")
             for name in re.findall(r"^(?:pub )?fn (\w+)\(", p.read_text(), re.M)}
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as tmp:
        src = Path(tmp) / "trace.lsrk"
        wasm = src.with_suffix(".wasm")
        tests = cases()
        src.write_text(join() + "\n" + tests)
        subprocess.run([os.environ["LASER"], "build", src, "--target=wasm32",
                        "--wasm-ld-arg", "-zstack-size=1048576", "-o", wasm], check=True)
        wasm.write_bytes(instrument(wasm.read_bytes(), local))
        subprocess.run(["node", "oracle/trace.js", wasm, str(len(local)),
                        str(tests.count("pub fn test_"))], check=True)
