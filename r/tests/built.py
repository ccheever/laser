"""Loops with blocks as they ship, against the same loops without: python3 -B tests/built.py

What is wrong in the plain loop is told, and a second build is like the first. Every length up to 100 and every place for the first hit, with memory on both sides that nobody may touch. One of them is a text of 17 bytes with its
only hit last: there two loads of 16 look at 32 bytes in 17 places. And where the plain loop stops, the other one stops with the same words."""
import ctypes, itertools, mmap, os, random, re, subprocess as sp, sys, tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
MORE = """
pub fn adds(edit to: u32[], a, b: u32[]):
	assert to.len == a.len and a.len == b.len
	for i in 0..<to.len: to[i] = a[i] + b[i]
fast adds 16:
	let x = u32x16(a[i..+16])
	let sum = x +% u32x16(b[i..+16])
	assert not sum.lt(x).any()
	to[i..+16] = sum
"""
LOOP = """pub fn f(xs: u32[]) -> u32:
	var n: u32 = 0
	for i in 0..<xs.len:
%s
	return n
fast f 16: pass
"""
WRONG = {"\t\tn = n +% xs[i]\n\t\txs[i] = 0": "xs may not change", "\t\tlet x = xs[i]\n\t\tif x > 7:\n\t\t\tlet x = 3\n\t\t\tn = n +% x\n\t\tn = n +% x *% 1000": "x is already the name of something here"}
PAGE = mmap.PAGESIZE
libc = ctypes.CDLL(None, use_errno=True)


class Fenced:
    """Memory whose last or first byte lies next to a page that nobody may touch."""

    def __init__(self):
        self.map = mmap.mmap(-1, 3 * PAGE)
        self.at = ctypes.addressof(ctypes.c_char.from_buffer(self.map))
        for page in (0, 2):
            assert libc.mprotect(ctypes.c_void_p(self.at + page * PAGE), ctypes.c_size_t(PAGE), 0) == 0

    def put(self, data, last):
        off = 2 * PAGE - len(data) if last else PAGE
        self.map[off:off + len(data)] = data
        return ctypes.c_void_p(self.at + off), off

    def get(self, off, n):
        return self.map[off:off + n]


def library(d, name, text):
    (d / f"{name}.lsr").write_text(text)
    made = sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", d / f"{name}.lsr", "-o", d / f"{name}.dylib"], capture_output=True, text=True)
    assert made.returncode == 0 and "plain" not in made.stderr, made.stderr
    return ctypes.CDLL(str(d / f"{name}.dylib"))


def told(d):
    """What is not said of a loop with a mistake in it, and what a second build of the same file says."""
    bad = []
    for turn, want in WRONG.items():
        (d / "wrong.lsr").write_text(LOOP % turn)
        made = sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", d / "wrong.lsr", "-o", d / "wrong.dylib"], capture_output=True, text=True)
        if made.returncode != 2 or not re.search(rf"^wrong\.lsr:\d+: {want}", made.stderr, re.M) or (d / "wrong.dylib").exists():
            bad.append((want, made.returncode, made.stderr[-300:]))
    for _ in range(2):                                      # there is no element in this one
        library(d, "again", "pub fn f(k: u32) -> u64:\n\tvar s: u64 = 1\n\tfor i in 0..<k: s = s +% s\n\treturn s\nfast f 32: pass\n")
    return bad


def run(lib, seed):
    """What the functions give, for the same inputs with each library."""
    r, out, fences, u = random.Random(seed), [], [Fenced() for _ in range(3)], ctypes.c_uint32
    for n in range(101):
        for last in (0, 1):
            for hit in [*range(n), None]:
                text = bytearray(b"a" * n)
                if hit is not None:
                    text[hit] = r.choice(b'"\\\n')
                    text[hit + 1:] = bytes(r.choice(b'"\\\nab') for _ in text[hit + 1:])
                p, _ = fences[0].put(bytes(text), last)
                got = lib.find(p, u(n))
                assert got == (n if hit is None else hit), (n, hit, got)
                out.append(got)
                zero = text.replace(b"\\", b"\0")
                q, _ = fences[1].put(bytes(zero), last)
                to, off = fences[2].put(bytes([7]) * n, last)
                out.append((lib.copy(to, u(n), q, u(n)), fences[2].get(off, n)))
                if hit is not None and hit % 5 == 0:
                    out.append(lib.count(p, u(n)))
            x = bytes(r.choice((0, 1, 127, 128, 254, 255, r.randrange(256))) for _ in range(4 * n))
            y = bytes(r.choice((0, 1, 127, 128, 254, 255, r.randrange(256))) for _ in range(4 * n))
            p, off = fences[0].put(x, last)
            q, _ = fences[1].put(y, last)
            lib.blend(p, u(n), q, u(n))
            out.append(fences[0].get(off, 4 * n))
            p, off = fences[0].put(x, last)
            lib.bump(p, u(4 * n))
            out.append(fences[0].get(off, 4 * n))
            low = lambda b: bytes(v & 127 if k % 4 == 3 else v for k, v in enumerate(b))
            p, _ = fences[0].put(low(x), last)
            q, _ = fences[1].put(low(y), last)
            to, off = fences[2].put(bytes(4 * n), last)
            lib.adds(to, u(n), p, u(n), q, u(n))
            out.append(fences[2].get(off, 4 * n))
    return out


def stopped(d, name, call):
    """What it says when it stops."""
    done = sp.run([sys.executable, "-c", f"import ctypes, sys\nlib = ctypes.CDLL({str(d / name)!r} + '.dylib')\nu = ctypes.c_uint32\n{call}"], capture_output=True, text=True)
    return done.returncode, re.sub(r"\w+\.lsr", "X", done.stderr)


if __name__ == "__main__":
    text = (HERE / "blocks.lsr").read_text() + MORE
    blank = re.sub(r"(?m)^fast .*\n(\t.*\n)*", lambda m: "\n" * m[0].count("\n"), text)     # every line stays where it was
    with tempfile.TemporaryDirectory() as d:
        d = Path(d)
        libs = library(d, "blocks", text), library(d, "plain", blank)
        one, two = (run(lib, 5) for lib in libs)
        assert one == two, next((k, a, b) for k, (a, b) in enumerate(zip(one, two)) if a != b)
        full = "a = (u * {n})(*[1] * {n}); b = (u * {n})(*[1] * {n}); b[{k}] = 2**32 - 1; to = (u * {n})(); lib.adds(to, u({m}), a, u({n}), b, u({n}))"
        calls = [full.format(n=n, m=m, k=k) for n, m, k in ((40, 40, 39), (40, 40, 3), (40, 40, 20), (16, 16, 15), (5, 5, 0), (40, 30, 2))] + ["lib.find(None, u(3))"]
        said = [(stopped(d, "blocks", c), stopped(d, "plain", c)) for c in calls]
        for c, (a, b) in zip(calls, said):
            assert a == b and a[0] and a[1], (c, a, b)
        assert not told(d), told(d)
    print(f"{len(one)} answers the same as without blocks, and {len(said)} stops: {sorted({a[1].strip() for a, _ in said})}")
