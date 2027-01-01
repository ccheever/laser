"""What `build` does with files: python3 -B tests/files.py. Their names may have anything in them, nobody else's file is written over, one that is no UTF-8 is told, and what stands behind `with` may come in any order."""
import os
import subprocess as sp
import sys
import tempfile
from pathlib import Path

R = Path(__file__).resolve().parent.parent
TEXT = "pub fn f(x: u32) -> u32:\n\treturn 7 / (x - 1)\n"
NAMES = ('quo"te', "back\\slash", "new\\n%d", "AT$5", "tri??'graph", "$", "ü b")
RING = "record Box: a: u32\nfn val(x: i32) -> i32: return x * 10 + N\nfn fl(x: f64) -> f64: return x + F\n"
ORDER = """use ring as a with N = 1, F = 1.5
use ring as b with F = 1.5, N = 1
fn first(x: a_Box) -> u32: return x.a
pub fn f(x: u32) -> u32:
	var y: b_Box
	y.a = x + u32(a_val(1) - b_val(1))
	return first(y)
"""
KINDS = """record X: a: u32
record Y: a: u32
record Z: a: u32
record X__Y: a: u32
record Y__Z: a: u32
record X_: a: u32
record _Y: a: u32
record X_l: a: u32
record X_4: a: u32
record Two[A, B]: p: A, q: B
record Row[A]: xs: A
record Two__X[A]: x: A
fn first(x: Two[A, B]) -> A: return x.p
fn by_1(x: u32) -> u32: return x + 1024
fn by(x: u32) -> u32: return x + 2048
fn use_it(f: fn(u32) -> u32, x: u32) -> u32: return f(x)
pub fn f(x: u32) -> u32:                                    // each of these has another name in C
	var a: Two[X, Y__Z]
	var b: Two[X__Y, Z]
	var c: Two[X_, Y]
	var d: Two[X, _Y]
	var e: Row[X[4]]
	var f: Row[X_4]
	var g: Row[X_l]
	var h: Row[X[+]]
	var i: Two[Two[X, Y], Z]
	var j: Two[X, Two[Y, Z]]
	var k: Row[Row[X][4]]
	var l: Row[Row[X[4]]]
	var m: Two__X[Y]
	a.p.a = 1
	b.p.a = 2
	c.p.a = 4
	d.p.a = 8
	e.xs[3].a = 16
	f.xs.a = 32
	g.xs.a = 64
	h.xs.add(X(a: 128))
	i.p.q.a = 256
	j.q.p.a = 512
	k.xs[1].xs.a = 8192
	l.xs.xs[1].a = 16384
	m.x.a = 32768
	return first(a).a + first(b).a + first(c).a + first(d).a + e.xs[3].a + f.xs.a + g.xs.a + h.xs[0].a + i.p.q.a + j.q.p.a + k.xs[1].xs.a + l.xs.xs[1].a + m.x.a + use_it(by_1, x) + use_it(by, x)
"""
LIB = "a.dylib" if sys.platform == "darwin" else "a.so"


def main():
    with tempfile.TemporaryDirectory(prefix="laser_files_") as d:
        bad, env = [], {**os.environ, "LASER_CACHE": str(Path(d, "cache"))}

        def build(*how):
            done = sp.run([sys.executable, "-B", R / "laser.py", "build", *how], cwd=d, env=env, capture_output=True, text=True)
            return done.returncode, done.stdout + done.stderr

        def gives(x):
            done = sp.run([sys.executable, "-c", f"import ctypes; print(ctypes.CDLL('./{LIB}').f({x}))"], cwd=d, capture_output=True, text=True)
            return (done.stdout + done.stderr).strip()

        def expect(what, got, want):
            if got != want:
                bad.append(f"{what}: {got}, and not {want}")

        for name in NAMES:
            Path(d, f"{name}.lsr").write_text(TEXT)
            for how in [], ["--whole"], ["--js"]:
                expect(f"{name}.lsr {how}", build(f"{name}.lsr", "-o", LIB, *how), (0, ""))
                if how != ["--js"]:
                    expect(f"{name}.lsr {how}, a stop", gives(1), f"stopped: the result does not fit, {name}.lsr:2")
        for name, text, want in ("order", ORDER, "5"), ("kinds", KINDS, "61449"):
            Path(d, "ring.lsr").write_text(RING)
            Path(d, f"{name}.lsr").write_text(text)
            expect(name, (build(f"{name}.lsr", "-o", LIB), gives(5)), ((0, ""), want))

        Path(d, "a.lsr").write_text(TEXT)                   # whatever is there, and whatever is built: one's own is written over, and nothing else
        ways = [("a.c", ["-o", "a.c"]), ("a.h", ["-o", "a.h"]), ("a.rs", ["-o", "a.rs"]), ("a.c", ["-o", "a.c", "--js"]), ("a.mjs", ["-o", LIB, "--js"])]
        for file, how in ways:
            at = Path(d, file)
            at.write_text("mine\n")
            expect(f"{how} over a file of somebody else", (build("a.lsr", *how), at.read_text()),
                   ((2, f"{file}: there is a file with this name that Laser hasn't written, so it stays as it is, and nothing is built. Take another name for one of the two\n"), "mine\n"))
            at.unlink()
            for _ in range(2):
                expect(f"{how} over what it made itself", build("a.lsr", *how), (0, ""))
        expect("-o a.lsr", (build("a.lsr", "-o", "a.lsr"), Path(d, "a.lsr").read_bytes()[:len(TEXT)]), ((2, "-o a.lsr: that is the name of a program. Say what is to be made, as in `-o a.dylib`, .so, .o or .c\n"), TEXT.encode()))

        Path(d, "latin.lsr").write_bytes(b"pub fn f(x: u32) -> u32:\n\treturn x // caf\xe9\n")
        Path(d, "uses.lsr").write_text("use latin\npub fn g(x: u32) -> u32: return f(x)\n")
        for file in "latin.lsr", "uses.lsr":
            expect(f"{file}, no UTF-8", build(file, "-o", LIB), (2, "latin.lsr:2: a program is UTF-8, and the byte 0xe9 behind `\treturn x // caf` is no part of that\n"))
    print(*bad or ["files are as they should be"], sep="\n")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main())
