"""Does a program of several C files say what one of a single C file says? Each door here goes wrong in its own way, in a function, in what a record says of its list, and in turns at once. And after a line more
at the top, where only the numbers of lines change, the answer still has the right ones."""
import os
import re
import shutil
import subprocess as sp
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
HELP = """const MOST = 40
record Tree:
	most: u32
	nodes: u32[+]
	each n in nodes: n < most
fn filled(edit t: Tree, x: u32):
	t.nodes.add(x)
fn at(xs: u32[], i: u32) -> u32:
	return xs[i]
record Red:
	n: u32
record Blue:
	n: u32
fn one(xs: T[], i: u32) -> T:
	return xs[i]
fn same(xs: T[], i: u32) -> T:
	return xs[i]
"""
TEXT = """use help

""" + "\n".join(f"""fn deep{i}(xs: u32[], n: u32) -> u32:
	var sum = {i}
	for i in 0..<n:
		sum += xs[i] *% {i + 3} +% (sum >> 3)
	return sum
pub fn over{i}(n: u32) -> u32:
	var xs: u32[{i + 1}]
	return deep{i}(xs, n) +% at(xs, n)
pub fn broken{i}(x: u32) -> u32:
	var t = Tree(most: {i + 2})
	filled(edit t, 1)
	filled(edit t, x)
	return t.nodes.len
pub fn red{i}(n: u32) -> u32:
	var xs: Red[{i + 1}]
	return one(xs, n).n
pub fn blue{i}(n: u32) -> u32:
	var xs: Blue[{i + 1}]
	return same(xs, n).n +% one(xs, 0).n
pub fn divided{i}(a, b: u32) -> u32:
	return (a + {i}) / b
pub fn apart{i}(n: u32) -> u32:
	var xs: u32[2000]
	for edit x, i in xs at once:
		x = i * n
	return xs[{i}]
pub fn summed{i}(n: u32, top: u32) -> u32:
	var sum: u32 = {i}
	for k in 0..<n at once:
		sum += k % 7 + top
	return sum
pub fn counted{i}(n: u32, m: u32) -> u32:
	var many: u32[5]
	for k in 0..<n at once:
		many[k % m] += 1
	return many[{i % 5}]
pub fn found{i}(n: u32, x: u32) -> u32:
	for k in 0..<n at once:
		if k *% {2 * i + 1} == x: return k
	return 0xffffffff
pub fn steps{i}(n: u32) -> u32:
	var all: u32 = {i}
	return stepped{i}(shared all, n)
fn stepped{i}(shared all: u32, n: u32) -> u32:
	for k in 0..<n:
		all.add(k)
	return all.load()
""" for i in range(6))
CALLS = [f"{n}{i}({a})" for i in range(6) for n, a in (("over", 0), ("over", 9), ("broken", 0), ("broken", 9), ("red", 9), ("blue", 9), ("divided", "7, 2"), ("divided", "7, 0"), ("divided", "4294967295, 1"), ("apart", 3), ("apart", 4000000),
                                                ("summed", "3000000, 1"), ("summed", "3000000, 4294960000"), ("counted", "3000000, 5"), ("counted", "3000000, 6"), ("found", "4000000, 3000001"), ("found", "4000000, 4294967295"), ("steps", 1000))]


def say(folder, env, *more, calls=CALLS):
    out = folder / "out.dylib"
    done = sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", "--cores", folder / "main.lsr", "-o", out, *more], capture_output=True, text=True, env={**os.environ, "LASER_CACHE": str(folder / "cache"), **env})
    if done.returncode:
        sys.exit(done.stderr)
    if sys.platform == "darwin":                            # however many units there are, all turns go to the same threads, and all lists to the same store
        there = sp.run(["nm", out], capture_output=True, text=True).stdout.split()
        for x in ("_pool_", "_slots_", "_many_", "_me_", "_pieces_make_"):
            if there.count(x) != 1:
                sys.exit(f"{x[1:]} is there {there.count(x)} times")
    got = []
    for call in calls:
        x = sp.run([sys.executable, "-c", f"import ctypes\nlib = ctypes.CDLL({str(out)!r})\nprint(lib.{call})"], capture_output=True, text=True)
        got.append(x.stdout + "".join(line + "\n" for line in x.stderr.splitlines() if ".lsr:" in line))
    return got


with tempfile.TemporaryDirectory() as d:
    d, tiny = Path(d), {"LASER_UNITS": "200,200,1500,0"}
    lines = 0
    for turn, (more, help_) in enumerate([("", ""), ("// one more line\n", ""), ("", "// one more\n// and another\n"), ("// one more line\n", "// one more\n")]):
        (d / "main.lsr").write_text(more + TEXT)
        (d / "help.lsr").write_text(help_ + HELP)
        one, many = say(d, {}, "--whole"), say(d, tiny)
        for call, a, b in zip(CALLS, one, many):
            if a != b:
                sys.exit(f"turn {turn}, {call}: with one C file\n{a}and with several\n{b}")
        lines += len(re.findall(r"\.lsr:\d+", "".join(one)))
    if lines < 80 or len(list((d / "cache").glob("*.o"))) < 5:
        sys.exit(f"too little goes wrong here: {lines} lines")
    # What is only seen when all that a turn calls is compiled has to be seen when nothing is known yet, and again when all is.
    (d / "lost.lsr").write_text("""pub fn first(xs: u32[], y: u32) -> u32:
	for i in 0..<xs.len at once:
		if odd(xs[i], y): return i
	return 0xffffffff
fn odd(x: u32, y: u32) -> bool:
	var l: u32[+] = []
	for k in 0..<x % 5:
		l.add(k)
	return l.len == y
""")
    for turn in range(3):
        done = sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", "--cores", d / "lost.lsr", "-o", d / "lost.dylib"], capture_output=True, text=True, env={**os.environ, "LASER_CACHE": str(d / "lost"), **tiny})
        if not done.returncode or "lost.lsr:2: a turn may lead out" not in done.stderr:
            sys.exit(f"time {turn + 1}: a list that is lost was not seen. {done.stderr}")
    # What is kept has a limit, and it is not only for objects.
    much = lambda: sum(p.stat().st_blocks * 512 for p in (d / "cache").iterdir())
    for turn in range(40):
        (d / "main.lsr").write_text(TEXT.replace("sum >> 3", f"sum >> {turn % 31}").replace("x = i * n", f"x = i * n + {turn}"))
        say(d, {**tiny, "LASER_CACHE_MB": "1"}, "--flags=-O0", calls=CALLS[:1])
    if shutil.which("clang") == "/usr/bin/clang" and sys.platform == "darwin" and not (d / "cache" / "clang").exists():
        sys.exit("nobody has kept where Apple's Clang is")
    if much() > 1.1 * 2 ** 20 or not list((d / "cache").glob("*.front")):
        sys.exit(f"{much()} bytes are kept, and there should be at most 1 MB")
    # A Clang that breaks on right C, as Clang 21 does now and then, makes a part slower and doesn't end the build.
    (d / "bin").mkdir()
    for works in "-O1", "-O0", "never":
        (d / "bin" / "clang").write_text(f"""#!/bin/sh
case " $* " in
*" -c "*) case " $* " in *" {works} "*) ;; *) echo "clang: error: clang frontend command failed with exit code 139" >&2; exit 139;; esac;;
esac
exec /usr/bin/clang "$@"
""")
        (d / "bin" / "clang").chmod(0o755)
        (d / "calm.lsr").write_text("pub fn twice(x: u32) -> u32:\n\treturn x * 2\n")
        done = sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", d / "calm.lsr", "-o", d / f"calm{works}.dylib"], capture_output=True, text=True,
                      env={**os.environ, "LASER_CACHE": str(d / works), "PATH": f"{d / 'bin'}:{os.environ['PATH']}"})
        if (done.returncode == 0) != (works != "never") or works != "never" and f"was compiled with {works}" not in done.stderr or works == "never" and "frontend command failed" not in done.stderr:
            sys.exit(f"a Clang that only works with {works}: {done.returncode}, {done.stderr}")
    # One function that calls all others must not get a copy of each.
    for many in 3, 30:                                      # statements in each of them
        body = "".join(f"\tif xs[x % xs.len] > {k}: sum = sum *% {k + 3} +% xs[(x +% {k}) % xs.len]\n" for k in range(many))
        (d / "calls.lsr").write_text("".join(f"fn f{i}(xs: u32[], x: u32) -> u32:\n\tvar sum = x +% {i}\n{body}\treturn sum\n" for i in range(400))
                                      + "pub fn all(xs: u32[]) -> u32:\n\tvar sum: u32 = 0\n" + "".join(f"\tsum = sum +% f{i}(xs, {i})\n" for i in range(400)) + "\treturn sum\n")
        sys.path.insert(0, str(HERE.parent))
        sys.setrecursionlimit(10000)
        os.environ.pop("LASER_UNITS", None)                 # with the usual sizes, whatever the other tests run with: 400 calls alone are more than a tiny unit
        import units
        from laser import ready
        from laws import library
        sizes = [len(u.text()) for u in library(ready(d / "calls.lsr"), apart=True)]
        if max(sizes) > 3 * units.MOST or len(sizes) < 3:
            sys.exit(f"units of {sizes} letters")
print(f"the same answers and the same {lines} lines")
