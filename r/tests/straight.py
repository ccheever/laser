"""Does Clang leave code without a loop alone, however a program is built? python3 -B tests/straight.py

It makes mistakes when it makes vectors of such code, so each way to build has to tell it not to, and it forgets some ways to say that: see rt.h. So this builds in each way twice, as it is, and without
saying it. Only the second time there may be vectors, and there have to be some, or this would see nothing."""
import os
import re
import subprocess as sp
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from joins import NO_SLP  # noqa: E402

MAC = sys.platform == "darwin"
FREE = [x for x in NO_SLP if "slp" not in x and x != "-mllvm"]
TEXT = "record Sums: a: u32, b: u32, c: u32, d: u32\npub fn four(xs: u32[4], ys: u32[4], edit s: Sums):\n" + "".join(
    f"\tlet {x} = (xs[{i}] ^ ys[{i}]) +% {2 * i + 3}\n" for i, x in enumerate("abcd")) + "".join(f"\ts.{x} = {x}\n" for x in "abcd")
START = f"import sys; sys.path.insert(0, {str(HERE.parent)!r}); sys.argv[0] = 'laser.py'; import joins; joins.NO_SLP[:] = {FREE}; joins.SLP[1] = '-vectorize-slp=true'; import laser; sys.exit(laser.main())"
LANES = re.compile(r"\b(eor|add)(\.4s|\s+v\d+\.4s)|\bv?p(addd\b|xor\b(?!\s+(%xmm\d+), \4$))")      # `pxor` of a register with itself makes zeros


def ways():
    """How to build it, and the file that comes out: `laser.py build …`, or Clang with a file in C."""
    lib = "dylib" if MAC else "so"
    yield f"a.{lib}", []
    yield from ((f"a{i}.o", how) for i, how in enumerate((["--whole"], ["--flags=-O2"], ["--flags=-g -O3"], ["--flags=-fslp-vectorize -O3"], ["--notes"], ["--parts"], ["--cores"])))
    yield f"lto.{lib}", ["--flags=-O3 -flto"]
    for t in ("x86_64-linux", "arm64-linux", *(["x86_64-macos", "arm64-macos"] if MAC else [])):
        its = "dylib" if "macos" in t else "so"
        yield from ((f"{t}{i}.{kind}", ["--target", t, *how]) for i, (kind, how) in enumerate((("o", []), ("o", ["--flags=-DNOTES"]), ("o", ["--flags=-flto=thin"]), (its, ["--flags=-flto=thin"]), (its, ["--flags=-O3 -flto"]))))
    yield from ((f"a{i}.wasm", ["--target", "wasm32", *how]) for i, how in enumerate(([], ["--flags=-O3 -flto"])))
    yield f"js.{lib}", ["--js"]
    yield "before.o", ["clang", *NO_SLP, "-O3"]
    yield "behind.o", ["clang", "-O2", *NO_SLP]


def lanes(at):
    """What works on lanes there, or None if the function isn't there."""
    if at.suffix == ".wasm":                                # LLVM's objdump breaks on these: `v128.xor` and `i32x4.add`
        return re.findall(rb"\xfd(?:\x51|\xae\x01)", at.read_bytes())
    said = sp.run(["objdump", "-d", "--no-show-raw-insn", at], capture_output=True, text=True).stdout
    return [x.strip() for x in said.split("\n") if LANES.search(x)] if re.search(r"\b(eor|v?p?xorl?)\b", said) else None


def one(x):
    d, (out, how), free = x
    env = {**os.environ, "LASER_CACHE": str(Path(d, "cache"))}
    if how[:1] == ["clang"]:
        cmd = ["clang", "-w", *(FREE if free else []), *(y for y in how[1:] if not free or y not in NO_SLP), "-c", "a.c", "-o", out]
    else:
        cmd = [sys.executable, "-B", *(["-c", START] if free else [HERE.parent / "laser.py"]), "build", "a.lsr", "-o", out, *how]
    done = sp.run(cmd, cwd=d, env=env, capture_output=True, text=True)
    got = None if done.returncode else lanes(Path(d, out))
    return "" if got is not None and bool(got) == free else f"{out} {' '.join(how)}{' without saying it' * free}: {done.stderr[-600:] if done.returncode else got if free else (got or [])[:3]}"


def main():
    with tempfile.TemporaryDirectory() as d:
        all_ = []
        for free in False, True:
            (at := Path(d, str(free))).mkdir()
            Path(at, "a.lsr").write_text(TEXT)
            sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", "a.lsr", "-o", "a.c"], cwd=at, check=True)
            all_ += [(at, way, free) for way in ways()]
        with ThreadPoolExecutor(6) as pool:
            bad = [x for x in pool.map(one, all_) if x]
        for flags in [], ["-fno-slp-vectorize"], [x for x in NO_SLP if x != "-DNO_SLP"], [x for x in NO_SLP if "memset" not in x]:
            done = sp.run(["clang", "-w", "-O2", *flags, "-fsyntax-only", "a.c"], cwd=at, capture_output=True, text=True)
            bad += [f"a .c builds with nothing but {flags}"] * (not done.returncode or "-vectorize-slp=false" not in done.stderr)
    print(f"{len(all_)} builds, and {len(bad)} are wrong", *bad, sep="\n")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main())
