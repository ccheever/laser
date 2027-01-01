"""Do the loops that the checker prints work on lanes? python3 -B tests/vectors.py [WORD ...]

If Clang writes out the turns of a loop before it looks for lanes, or can't see through what is in its way, no answer is wrong and nothing says so: the loop only takes five times as long. So here is a loop for
each way in which one gets printed, for three machines. Each has to work on lanes there, and not as it was written, or this would see nothing. For WebAssembly only some may: see `steady` in rows.py."""
import os
import re
import subprocess as sp
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import laser  # noqa: E402
OUT = {"": "a.dylib" if sys.platform == "darwin" else "a.so", "x86_64-linux": "a.o", "wasm32": "a.wasm"}
SEARCH = "fn f(xs: u8[], c: u8) -> u32:\n\tfor i in 0..<xs.len:\n\t\tif xs[i] == c: return i\n\treturn xs.len\n"
# A name, the program, and if it works on lanes as WebAssembly, too. Sums don't with LLVM 22 where the processor has dot products: see SUMS in rt.h.
LOOPS = [
    ("a search", "pub " + SEARCH, False),
    ("a search by fast", SEARCH + "fast f 64: pass\npub fn g(xs: u8[], c: u8) -> u32: return f(xs, c)\n", False),
    ("a question to all", "pub fn f(xs: u32[], c: u32) -> bool:\n\tfor x in xs:\n\t\tif x >= c: return false\n\treturn true\n", False),
    ("a count", "pub fn f(xs: u8[], c: u8) -> u32:\n\tvar n: u32\n\tfor x in xs:\n\t\tif x == c: n += 1\n\treturn n\n", False, "a sum"),
    ("a sum that may stop", "pub fn f(xs: u32[]) -> u64:\n\tvar n: u64\n\tfor x in xs: n += x\n\treturn n\n", True, "a sum"),
    ("new elements by fast", "fn f(xs: u8[], edit to: u8[]):\n\tfor i in 0..<min(to.len, xs.len): to[i] = xs[i] ^ 7\nfast f 64: pass\npub fn g(xs: u8[], edit to: u8[]): f(xs, edit to)\n", True),
    ("a sum that goes round", "pub fn f(xs: u32[]) -> u32:\n\tvar n: u32\n\tfor x in xs: n +%= x\n\treturn n\n", True, "a sum"),
    ("the largest one", "pub fn f(xs: i16[]) -> i16:\n\tvar n: i16\n\tfor x in xs: n = max(n, x)\n\treturn n\n", True),
    ("new elements that may stop", "pub fn f(xs, ys: u16[], edit to: u16[]):\n\tfor i in 0..<to.len: to[i] = xs[i] + ys[i]\n", False),
    ("floats", "pub fn f(xs: f32[], k: f32, edit to: f32[]):\n\tfor i in 0..<min(to.len, xs.len): to[i] = xs[i] * k\n", True),
    ("parts of records", "record Row: price, many: u32\npub fn f(xs: Row[]) -> u32:\n\tvar n: u32\n\tfor x in xs: n +%= x.price\n\treturn n\n", False, "a sum"),
    ("sixteen turns", "pub fn f(a, b: u8[16], edit to: u8[16]):\n\tfor i in 0..<16: to[i] = a[i] ^ b[i]\n", True),
    ("twenty turns", "pub fn f(xs: u32[20]) -> u32:\n\tvar n: u32\n\tfor i in 0..<20: n +%= xs[i]\n\treturn n\n", True, "a sum"),
    ("thirty-two turns", "pub fn f(xs: u8[32]) -> u8:\n\tvar n: u8\n\tfor i in 0..<32: n = max(n, xs[i])\n\treturn n\n", True),
]
WORK = re.compile(r"\t(?!mov|dup|ldr|str|ldp|stp|umov|fmov|ext|ins)[a-z]+\d?\w*(?:\.\d*[bhsd]\s+v|\s+v)\d+|\tv?(?:p(?!ush|op|shuf|unpck|insr|extr)\w+|[a-z]+ps)\s+.*%[xyz]mm")


NO_SUMS = "\nNO_SUMS" in sp.run([*laser.CLANG, "-E", "-x", "c", "-DSHIP", *laser.SHIPPED, "-O0", "-"], input='#include "rt.h"\n#if !SUMS\nNO_SUMS\n#endif\n', capture_output=True, text=True).stdout


def lanes(at):
    """How many instructions work on lanes there."""
    if at.suffix == ".wasm":                                # LLVM's objdump breaks on these: behind 0xfd stands which one it is, up to 0x22 those that only move something
        return len(re.findall(rb"\xfd[\x23-\x4d\x4e-\x51\x60-\xff]", at.read_bytes()))
    said = sp.run(["objdump", "-d", "--no-show-raw-insn", at], capture_output=True, text=True).stdout
    return sum(bool(WORK.search(x)) for x in said.split("\n"))


def one(x):
    d, (name, text, wasm, *sums), machine, written = x
    at = Path(tempfile.mkdtemp(dir=d))
    Path(at, "a.lsr").write_text(text)
    done = sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", "a.lsr", "-o", OUT[machine], *["--target", machine] * bool(machine)], cwd=at,
                  env={**os.environ, **({"LASER_TURNS": "1"} if written else {})}, capture_output=True, text=True)
    n = None if done.returncode else lanes(Path(at, OUT[machine]))
    want = not written and (wasm or machine != "wasm32") and not (sums and not machine and NO_SUMS)
    return n, "" if n is not None and bool(n) == want else f"{name} for {machine or 'this machine'}{' as it was written' * written}: {done.stderr[-600:] if done.returncode else f'{n} instructions work on lanes'}"


def main():
    with tempfile.TemporaryDirectory() as d, ThreadPoolExecutor(8) as pool:
        all_ = [(d, x, machine, written) for x in LOOPS if not sys.argv[1:] or any(w in x[0] for w in sys.argv[1:]) for machine in OUT for written in (False, True) if not written or "by fast" not in x[0]]
        got = list(pool.map(one, all_))
    if sys.argv[1:]:
        print(*(f"{x[1][0]}, {x[2] or 'here'}{', as written' * x[3]}: {n}" for x, (n, _) in zip(all_, got)), sep="\n")
    bad = [x for _, x in got if x]
    print(f"{len(all_)} builds, and {len(bad)} are wrong", *bad, sep="\n")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main())
