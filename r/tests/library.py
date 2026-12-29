"""The library against Python, on random and on odd input: library.py [SEED] [COUNT] [OTHER]. Texts to numbers, sorting and the heap. OTHER is a library that was built
of library.lsrr with another version of `std`: then both have to say the same of each text, whether it is a number or not."""
import ctypes as c
import heapq
import math
import random
import re
import struct
import subprocess as sp
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
SIZE, U64 = c.c_size_t, 2 ** 64
NUMBER = re.compile(rb"[-+]?(\d+\.?\d*|\.\d+)([eE][-+]?\d+)?")
ODD = [b"inf", b"nan", b"in", b"infinity", b"", b".", b"e", b"e5", b".e5", b"1e", b"1e+", b"..", b"1..2", b"1.2.3", b"0x10", b"-", b"--1", b"+-1", b"1 ", b" 1", b"18446744073709551615",
       b"18446744073709551616", b"9999999999999999999", b"9223372036854775807", b"9223372036854775808", b"5e-324", b"2.4703282292062327e-324", b"1.7976931348623159e308"]
LENGTHS = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 15, 16, 17, 31, 32, 33, 34, 63, 64, 65, 100, 255, 256, 257, 300, 1000]


def array(kind, xs):
    return (kind * max(1, len(xs)))(*xs)


def some_text(r):
    k, sign = r.random(), r.choice([b"", b"", b"", b"-", b"+"])
    digits = lambda most: bytes(r.choice(b"0123456789" if r.random() < 0.8 else b"0") for _ in range(r.randrange(most)))
    if k < 0.15:
        t = sign + digits(24)
    elif k < 0.5:
        t = sign + digits(20) + b"." * (r.random() < 0.8) + digits(20)
    elif k < 0.7:
        t = sign + digits(9) + b"." * (r.random() < 0.5) + digits(12) + r.choice([b"e", b"E"]) + r.choice([b"", b"-", b"+"]) + digits(5)
    elif k < 0.8:
        t = repr(struct.unpack("d", struct.pack("Q", r.getrandbits(64)))[0]).encode()
    elif k < 0.85:
        t = repr(r.random() * 10 ** r.randrange(-20, 20)).encode()
    else:
        t = sign + r.choice(ODD) if k < 0.88 else b"0" * r.randrange(20) + digits(20)
    if r.random() < 0.15 and t:                             # one byte is another one, or one more
        i = r.randrange(len(t))
        t = t[:i] + bytes([r.choice([r.randrange(256), 47, 58, 46, 45, 43, 101, 48, 0, 255])]) + t[i + r.randrange(2):]
    return t


def numbers(r, count, new, other):
    bad = []
    for _ in range(count):
        t = some_text(r)
        room, got = array(c.c_uint8, t), {}
        for lib in filter(None, (new, other)):
            for name, kind in ("u", c.c_uint64), ("i", c.c_int64), ("f", c.c_uint64):
                out = kind(77)
                ok = getattr(lib, name)(room, SIZE(len(t)), c.byref(out))
                got.setdefault(name, []).append(out.value if ok else None)
        bad += [f"{name}({t}) gives {x[0]}, and before {x[1]}" for name, x in got.items() if x[1:] and x[0] != x[1]]
        u = int(t) if re.fullmatch(rb"\d+", t) and int(t) < U64 else None
        if got["u"][0] != u:
            bad.append(f"u({t}) gives {got['u'][0]}, not {u}")
        if NUMBER.fullmatch(t):
            f = struct.unpack("Q", struct.pack("d", float(t)))[0]
            if got["f"][0] != f:
                bad.append(f"f({t}) gives {got['f'][0]}, not {f}, which is {float(t)}")
        elif got["f"][0] is not None and t.lstrip(b"+-") not in (b"inf", b"nan"):
            bad.append(f"f({t}) gives {got['f'][0]}, and that is no number")
    return bad


def orders(r, new):
    bad, n, few = [], r.choice([*LENGTHS, r.randrange(3000)]), r.choice([2, 10, 1 << 15])
    for name, kind, bits in ("sort_u32", c.c_uint32, 32), ("sort_u64", c.c_uint64, 64), ("sort_i16", c.c_int16, 16), ("sort_u8", c.c_uint8, 8):
        xs = array(kind, [r.randrange(few) if r.random() < 0.7 else r.getrandbits(bits) for _ in range(n)])
        want = sorted(xs[:n])
        getattr(new, name)(xs, SIZE(n))
        bad += [f"{name} of {n}"] * (xs[:n] != want)
    texts = [bytes(r.choice(b"ab\0\xff") for _ in range(r.choice([0, 1, 7, 8, 9, 12]))) if r.random() < 0.7 else b"sameprefix" + bytes(r.randrange(256) for _ in range(r.randrange(4))) for _ in range(n)]
    ends, h, want, out, all_ = [0], 0, [], array(c.c_uint64, [0] * n), b"".join(texts)
    for t in texts:
        ends.append(ends[-1] + len(t))
    new.sort_texts(out, SIZE(n), array(c.c_uint8, all_), SIZE(len(all_)), array(c.c_uint32, ends), SIZE(n + 1))
    for t in sorted(texts):
        for x in t:
            h = (h * 31 + x) % U64
        h = (h * 1000003 + 7) % U64
        want.append(h)
    bad += [f"{n} texts"] * (out[:n] != want)
    pairs = [(r.randrange(few), r.randrange(-few, few)) for _ in range(n)]      # equal ones stay in order
    for name, key in ("sort_pairs", lambda x: x[0]), ("sort_back", lambda x: -x[1]):
        a, b = array(c.c_uint16, [x for x, _ in pairs]), array(c.c_int64, [y for _, y in pairs])
        getattr(new, name)(a, SIZE(n), b, SIZE(n))
        bad += [f"{name} of {n}"] * (list(zip(a, b))[:n] != sorted(pairs, key=key))
    xs, every, h, want = [r.randrange(few) for _ in range(n)], r.choice([1, 2, 3, 50]), [], []
    a = array(c.c_uint64, xs)
    new.heaped(a, SIZE(n), every)
    for i, x in enumerate(xs):
        heapq.heappush(h, x)
        if i % every == 0:
            want.append(heapq.heappop(h))
    want += [heapq.heappop(h) for _ in range(len(h))]
    return bad + [f"a heap of {n}, and every {every} one leaves"] * (a[:n] != want)


def main(seed=1, count=20000, other=None):
    r = random.Random(int(seed))
    with tempfile.TemporaryDirectory() as d:
        sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", HERE / "library.lsrr", "-o", Path(d, "new.dylib")], check=True)
        new = c.CDLL(str(Path(d, "new.dylib")))
        bad = numbers(r, int(count), new, c.CDLL(other) if other else None)
        for _ in range(int(count) // 200):
            bad += orders(r, new)
    print("\n".join(bad[:9]))
    print(f"{count} texts and {int(count) // 200} orders, {len(bad)} mistakes")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
