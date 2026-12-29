"""Floats of 16 bits against Python's own: all 65,536 of them, and an f32 at, just below and just above every place where the answer changes. Both forms, one at a time and as lanes."""
import ctypes
import math
import struct
import subprocess as sp
import sys
import tempfile
from array import array
from pathlib import Path

HERE = Path(__file__).resolve().parent
TEXT = """pub fn widen(from: u16[], edit to: u32[]):
	for i in 0..<from.len:
		to[i] = bits(of_bits16(from[i]))
pub fn shorten(from: u32[], edit to: u16[]):
	for i in 0..<from.len:
		to[i] = bits16(of_bits(from[i]))
""" + "".join(f"""pub fn widen{n}(from: u16[], edit to: u32[]):
	for i in 0..<from.len / {n}:
		var x: f32[{n}]
		x[0..+{n}] = of_bits16(u16x{n}(from[i * {n}..+{n}]))
		for k in 0..<{n}:
			to[i * {n} + k] = bits(x[k])
pub fn shorten{n}(from: u32[], edit to: u16[]):
	for i in 0..<from.len / {n}:
		var x: f32[{n}]
		for k in 0..<{n}:
			x[k] = of_bits(from[i * {n} + k])
		to[i * {n}..+{n}] = bits16(f32x{n}(x[0..+{n}]))
""" for n in (4, 8, 16))
f32 = lambda b: struct.unpack("<f", struct.pack("<I", b))[0]


def wide(h):
    x = struct.unpack("<e", struct.pack("<H", h))[0]
    return 0x7fc00000 if x != x else struct.unpack("<I", struct.pack("<f", x))[0]


def short(b):
    x = f32(b)
    if x != x:
        return 0x7e00
    try:
        return struct.unpack("<H", struct.pack("<e", x))[0]
    except OverflowError:
        return 0x7c00 | (0x8000 if x < 0 else 0)


def main():
    halves = list(range(65536))
    edges = set()
    for h in range(0x7c00):                                 # between two neighbors, and at each of them
        a, b = (struct.unpack("<e", struct.pack("<H", x))[0] if x < 0x7c00 else 65536.0 for x in (h, h + 1))
        for x in (a, (a + b) / 2):
            at = struct.unpack("<I", struct.pack("<f", x))[0]
            edges |= {at, at + 1, max(at - 1, 0)}
    edges |= {0x7f800000, 0x7f7fffff, 0x7fc00000, 0x7f800001, 0x7fffffff, 1, 0x7fffff}
    edges = sorted(edges | {e | 1 << 31 for e in edges})
    edges += [0] * (-len(edges) % 16)
    want = {"widen": [wide(h) for h in halves], "shorten": [short(b) for b in edges]}
    with tempfile.TemporaryDirectory() as d:
        Path(d, "h.lsrr").write_text(TEXT)
        for flags in ([], ["--flags=-O2 -DPLAIN"]):         # the instruction, and the loop that says what it means
            out = Path(d, f"h{len(flags)}.dylib")
            sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", Path(d, "h.lsrr"), "-o", out, *flags], check=True)
            lib = ctypes.CDLL(str(out))
            for name, given, (a, b) in (("widen", halves, "HI"), ("shorten", edges, "IH")):
                for n in ("", 4, 8, 16):
                    x, y = array(a, given), array(b, bytes(len(given) * struct.calcsize(b)))
                    getattr(lib, f"{name}{n}")(ctypes.c_void_p(x.buffer_info()[0]), len(x), ctypes.c_void_p(y.buffer_info()[0]), len(y))
                    for i, (got, right) in enumerate(zip(y, want[name])):
                        if got != right:
                            sys.exit(f"{name}{n} {flags}: {given[i]:#x} gives {got:#x} and not {right:#x}")
    print(f"{len(halves)} floats of 16 bits and {len(edges)} of 32 are what they should be")


main()
