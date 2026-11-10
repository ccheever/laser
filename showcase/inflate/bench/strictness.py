#!/usr/bin/env python3
"""Directed API witnesses. They distinguish the proposed strict profile from incumbents."""
import hashlib
import json
from pathlib import Path
import struct
import subprocess
import zlib

HERE = Path(__file__).resolve().parent
EXT = HERE.parents[2].parent / "_src/a0"


class Bits:
    def __init__(self): self.bits = []
    def field(self, x, n): self.bits.extend((x >> i) & 1 for i in range(n))
    def code(self, x, n): self.bits.extend((x >> i) & 1 for i in reversed(range(n)))
    def sym(self, s):
        if s <= 143: self.code(0x30 + s, 8)
        elif s <= 255: self.code(0x190 + s - 144, 9)
        elif s <= 279: self.code(s - 256, 7)
        else: self.code(0xC0 + s - 280, 8)
    def bytes(self):
        bits = self.bits + [0] * ((-len(self.bits)) % 8)
        return bytes(sum(bits[i + j] << j for j in range(8)) for i in range(0, len(bits), 8))


def fixed(symbols):
    b = Bits(); b.field(1, 1); b.field(1, 2)
    for s in symbols: b.sym(s)
    return b


def wrap(raw, decoded=b"", header=b"\x78\x9c"):
    return header + raw + struct.pack(">I", zlib.adler32(decoded))


def main():
    folder = EXT / "witnesses"; folder.mkdir(exist_ok=True)
    witnesses = []
    def add(name, framed, output, strict, reason):
        witnesses.append((name, framed, output, strict, reason))
    empty = wrap(bytes.fromhex("0300"))
    add("empty-fixed", empty, b"", True, "valid empty block")
    add("nonzero-final-padding", wrap(bytes.fromhex("03fc")), b"", True, "unused final bits have no zero requirement")
    add("trailing-byte", empty + b"\x42", b"", False, "the one-stream API requires exact consumption")
    add("concatenated-zlib", empty + empty, b"", False, "the one-stream API excludes concatenated members")
    add("wrong-adler", empty[:-1] + bytes([empty[-1] ^ 1]), b"", False, "tier ii checks Adler-32")
    add("missing-adler", empty[:-4], b"", False, "tier ii requires its trailer")
    add("reserved-block", wrap(b"\x07"), b"", False, "BTYPE 3")
    add("bad-stored-nlen", wrap(bytes.fromhex("010100ffff41"), b"A"), b"A", False, "LEN complement mismatch")
    b = fixed([286, 256])
    add("reserved-litlen-286", wrap(b.bytes()), b"", False, "reserved literal/length symbol")
    b = fixed([65, 257]); b.code(30, 5); b.sym(256)
    add("reserved-distance-30", wrap(b.bytes(), b"AAAA"), b"AAAA", False, "reserved distance symbol")
    b = fixed([257]); b.code(0, 5); b.sym(256)
    add("distance-before-history", wrap(b.bytes(), b"AAA"), b"AAA", False, "match before output start")
    b = fixed([65, 284]); b.field(31, 5); b.code(0, 5); b.sym(256)
    add("length284-extra31", wrap(b.bytes(), b"A" * 259), b"A" * 259, False,
        "proposed canonical length profile: RFC 1951 table lists 284 as 227..257; use 285 for 258")
    plain = bytes(i % 251 for i in range(300))
    b = fixed(list(plain) + [257]); b.code(16, 5); b.field(43, 7); b.sym(256)
    decoded = plain + plain[:3]
    add("window256-distance300", wrap(b.bytes(), decoded, b"\x08\x1d"), decoded, False,
        "distance exceeds RFC 1950 CINFO's 256-byte window")
    records = []
    for name, framed, output, strict, reason in witnesses:
        inp, out = folder / (name + ".zlib"), folder / (name + ".out")
        inp.write_bytes(framed); out.write_bytes(output)
        run = subprocess.run([str(EXT / "build/inflate-bench"), "--witness", str(inp), str(out)],
                             capture_output=True, text=True, check=True)
        arms = [json.loads(l) for l in run.stdout.splitlines()]
        assert all(r["canary"] for r in arms)
        if strict: assert all(r["matches"] for r in arms), (name, arms)
        records.append({"name": name, "hex": framed.hex(), "decoded_bytes": len(output),
                        "input_sha256": hashlib.sha256(framed).hexdigest(),
                        "strict_accept": strict, "reason": reason, "arms": arms})
        print(name, [(r["arm"], r["result"]) for r in arms])
    (HERE / "recorded/strictness.jsonl").write_text("".join(json.dumps(r) + "\n" for r in records))


if __name__ == "__main__":
    main()
