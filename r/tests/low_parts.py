"""On x86-64, is `x if y > 1 else 1` right if y is a part of x? python3 -B tests/low_parts.py

tests/caught/low_part_and_one.lsr says that in many ways. Here it is built for x86-64: as `build` does, where joins.py looks at what Clang made and may ask for protection, and as C for somebody else, which always
has it. In neither may something be added to a number because a narrower one is below 1, and that can be seen on any machine. Where x86-64 runs as well, the functions are asked.

Every other way that we know to ask whether y is above 1 is in `ASKED`, and each of them makes a program of its own: Clang knows more about a helper that only one place calls.

What is compared goes through a register, and a `bool` may not do that as one: C gives only the lowest bit of its register a meaning, and reads all 8 back."""
import platform
import re
import subprocess as sp
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.append(str(HERE.parent))
from joins import NO_SLP, WATCHED, joined  # noqa: E402
MAC = sys.platform == "darwin"
CASE, LASER, FOR = HERE / "caught" / "low_part_and_one.lsr", HERE.parent / "laser.py", ("x86_64-macos", "x86_64-linux") if MAC else ("x86_64-linux",)

HEAD = """record Pair: a, b: u32
record Mixed: a: u32, b, c: u16
sum Kind: None, Some(a: u32)
sum Fault: Low = 1
fn at_least_2(y: u32) -> u32 or Fault:
	if y < 2: return Fault.Low
	return y
fn above(a, b: u8[]) -> bool: return a > b
pub fn asked(x: u64, edit low: u32[1]) -> u64:
	let y = u32(x & 0xffffffff)
	low[0] = y
	"""
ASKED = """y > 1
y >= 2
min(y, 2) == 2
leading(y) < 31
32 - leading(y) > 1
y -% 2 < 0xfffffffe
1 < y and y < 0xff or y >= 0xff
f64(y) > 1
u64(y) > 1
i64(y) > 1
let p = Pair(a: y, b: 0); p.a > 1
let p = Pair(a: y, b: 0); (p as u64[1])[0] > 1
let b: u32[2] = [y, 0]; read rows = (b as Pair[1])[0..<1]; rows[0].a > 1
let z = y - 2 else: return 1; return x
let z = at_least_2(y) else: return 1; return x
let t: u8[2] = [1, 2]; let z = t[y] else: return x; return 1
let t: u8[1] = [1]; read z = t[0..<y] else: return x; return 1
let b: u32[1] = [reverse_bytes(y)]; let c: u32[1] = [reverse_bytes(u32(1))]; (b as u8[4]) > (c as u8[4])
let b: u32[1] = [reverse_bytes(y)]; let c: u32[1] = [reverse_bytes(u32(2))]; (b as u8[4]) >= (c as u8[4])
let b: u32[1] = [reverse_bytes(y)]; let c: u32[1] = [reverse_bytes(u32(1))]; above(b as u8[], c as u8[])
let b: u32[1] = [min(y, 2)]; let c: u32[1] = [2]; b == c
let b: u32[1] = [min(y, 2)]; let c: u32[1] = [2]; not b != c
let b: u32[1] = [min(y, 2)]; let c: u32[1] = [2]; (b as u8[4]) == (c as u8[4])
let b: u32[2] = [min(y, 2), 0]; let c: u32[2] = [2, 0]; b == c
let b: u32[3] = [min(y, 2), 0, 5]; let c: u32[3] = [2, 0, 5]; b == c
let b: u32[3] = [min(y, 2), 0, 5]; let c: u32[3] = [2, 0, 5]; b[0..<2] == c[0..<2]
let b: u8[3] = [u8(min(y, 2)), 0, 5]; let c: u8[3] = [2, 0, 5]; b == c
let b = Pair(a: min(y, 2), b: 3); let c = Pair(a: 2, b: 3); b == c
let b = Mixed(a: min(y, 2), b: 3, c: 4); let c = Mixed(a: 2, b: 3, c: 4); b == c
let b: Pair[2] = [Pair(a: min(y, 2), b: 3), Pair(a: 1, b: 1)]; let c: Pair[2] = [Pair(a: 2, b: 3), Pair(a: 1, b: 1)]; b == c
let b = Kind.Some(min(y, 2)); let c = Kind.Some(2); b == c""".split("\n")
# Prints the paths of the libraries in which a low part that isn't above 1 doesn't give 1, or one that is not the number
ASKS = """
import ctypes, sys
for path in sys.argv[1:]:
    f, low = ctypes.CDLL(path).asked, (ctypes.c_uint32 * 1)()
    f.restype = ctypes.c_uint64
    if [f(ctypes.c_uint64((5 << 32) + k), low) for k in range(3)] != [1, 1, (5 << 32) + 2]: print(path)
"""
X86 = ["-arch", "x86_64"] if MAC else ["-m64"]

BOOLS = """record Seen: n: u32, a, b: bool
pub fn same(x, y: u32) -> u32: return 7 if (x & 1 == 1) == (y & 1 == 1) else 3
pub fn kept(x: u32, edit to: Seen[1]) -> u32:
	let a = x & 1 == 1
	let b = x & 2 == 2
	to[0] = Seen(n: x, a: a, b: b)
	return 7 if a == b else 3
pub fn find(xs: Seen[], a: bool) -> u32:
	for x, i in xs:
		if x.a == a: return u32(i)
	return u32(xs.len)
pub fn fill(x, n: u32) -> u32:
	var l: bool[+]
	l.add_many(n, x & 1 == 1)
	var k: u32 = 0
	for b in l:
		if b == (x & 2 == 2): k += 1
	return k
"""


def bools(d):
    """How many of these go through a register, as a `bool` and as a number of 8 bits, for each machine that this Clang can write for."""
    Path(d, "bools.lsr").write_text(BOOLS)
    sp.run([sys.executable, "-B", LASER, "build", Path(d, "bools.lsr"), "-o", Path(d, "bools.c")], check=True, stdout=sp.DEVNULL)
    for arch in ("x86_64", "arm64") if MAC and platform.machine() == "arm64" else (platform.machine(),):
        ir = sp.run(["clang", *(["-arch", arch] if MAC else []), "-w", "-O3", *NO_SLP, "-S", "-emit-llvm", "-o", "-", Path(d, "bools.c")], check=True, capture_output=True, text=True).stdout
        yield arch, *(len(re.findall(rf'asm "", [^(]*\({how} ', ir)) for how in ("i1", "i8"))


def alone(d):
    """In how many of these programs are the two instructions, with protection and without, and which of them answer wrong where that can be asked?"""
    def one(job):
        k, lines = job
        at, lines = Path(d, f"asked{k}"), lines.split("; ")
        last = lines.pop()
        at.with_suffix(".lsr").write_text(HEAD + "\n\t".join([*lines, last if last.startswith("return") else f"return x if {last} else 1"]) + "\n")
        sp.run([sys.executable, "-B", LASER, "build", at.with_suffix(".lsr"), "-o", at.with_suffix(".c")], check=True, stdout=sp.DEVNULL)
        for name, how in ("kept", ()), ("open", (WATCHED,)):
            sp.run(["clang", *X86, "-w", "-O3", *NO_SLP, *how, "-shared", "-fPIC", "-o", f"{at}.{name}", at.with_suffix(".c")], check=True)
            yield f"{at}.{name}"
    with ThreadPoolExecutor(8) as pool:
        kept, open_ = zip(*pool.map(lambda job: list(one(job)), enumerate(ASKED)))
    runs = ["arch", "-x86_64", "/usr/bin/python3"] if MAC and platform.machine() == "arm64" else [sys.executable] if platform.machine() == "x86_64" else None
    there = runs and not sp.run([*runs, "-c", ""], capture_output=True).returncode
    wrong = lambda paths: sp.run([*runs, "-c", ASKS, *paths], check=True, capture_output=True, text=True).stdout.split() if there else []
    bad = {*filter(joined, kept), *wrong(kept)}
    return [ASKED[kept.index(x)] for x in kept if x in bad], sum(map(joined, open_)), len(wrong(open_)) if there else None


def main():
    seen = []
    with tempfile.TemporaryDirectory(prefix="laser-") as d:
        build = lambda out, *more: sp.run([sys.executable, "-B", LASER, "build", CASE, "-o", out, *more], check=True, stdout=sp.DEVNULL) and out
        for target in FOR:
            seen.append((f"built for {target}", joined(build(Path(d, f"{target}.{'dylib' if 'macos' in target else 'so'}"), "--target", target)), False))
        c = build(Path(d, "p.c"))
        for name, how, there in ("as C for others", (), False), ("without protection", (WATCHED,), True):      # or this would look for something that Clang doesn't make
            o = Path(d, "p.o")
            sp.run(["clang", *X86, "-w", "-O3", *NO_SLP, *how, "-c", "-o", o, c], check=True)
            seen.append((name, joined(o), there))
        through, (bad, open_, wrong) = list(bools(d)), alone(d)
    if MAC and platform.machine() == "arm64" and not sp.run(["arch", "-x86_64", "/usr/bin/true"], capture_output=True).returncode:
        there = sp.run(["arch", "-x86_64", "/usr/bin/python3", "-B", HERE / "caught.py", CASE.stem], capture_output=True, text=True)
        print(there.stdout.strip() or there.stderr.strip()[-300:])
        seen.append(("asked", there.returncode != 0, False))
    for name, got, want in seen:
        print(f"{name}: {'ok' if got == want else 'WRONG, a number and 1 are mixed up' if got else 'nothing was there to see. If this Clang no longer does it, the protection can go'}")
    print(f"{len(ASKED)} ways to ask, each in a program of its own: {'WRONG, ' + ' | '.join(bad) if bad else 'ok'}. Without protection {open_} have the two instructions" + f", and {wrong} answer wrong" * (wrong is not None))
    for arch, as_bool, as_word in through:
        print(f"bools in registers, {arch}: {'ok' if as_word and not as_bool else f'WRONG, {as_bool} go through as they are' if as_bool else 'none goes through one, so this looks for nothing'}")
    return not bad and open_ and wrong != 0 and all(got == want for _, got, want in seen) and all(as_word and not as_bool for _, as_bool, as_word in through)


if __name__ == "__main__":
    sys.exit(not main())
