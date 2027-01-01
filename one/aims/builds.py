"""One program built in six ways, to see what checks, a profile, `restrict` and aligned loops are worth. For LLP 0068.039.
usage: python3 -B builds.py FILE.lsr FOLDER, where FILE is a matching engine of ../market. Then race them: python3 -B pairs.py ROUNDS PLAIN OTHER… AGAIN"""
import re, shutil, subprocess as sp, sys
from pathlib import Path
HERE = Path(__file__).resolve().parent
R = HERE.parents[1] / "r"
sys.path[:0] = [str(R), str(HERE.parent / "market")]
FLAGS = ["-w", "-fno-strict-aliasing", "-ffp-contract=off", "-O3", "-fno-stack-protector", "-mcpu=apple-m1", "-mllvm", "-vectorize-slp=false", "-fno-builtin-memset", "-DNO_SLP", "-dynamiclib"]


def shown(path):
    """The codes of all checks that the prover has shown."""
    import stops as S
    x = S.look(sorted(Path.home().glob(".kani/kani-*/bin/cbmc"))[-1], path, (), (), 10)
    every, still = set(), set()
    for d in x.fns:
        q, got = x.asked.get(d[2]), x.got.get(d[2])
        codes = {int(c) for c in re.findall(r"\bAT\((\d+)\)", q[q.index(S.LOUD):])} if q else set()
        every |= codes
        still |= {int(c[0]) for c in got["open"] + got["again"]} if isinstance(got, dict) else codes
    return sorted(every - still)


def main(path, folder):
    path, out = Path(path).resolve(), Path(folder).resolve()
    out.mkdir(parents=True, exist_ok=True)
    n = path.stem
    sp.run([sys.executable, "-B", R / "laser.py", "build", path, "-o", out / f"{n}.c"], check=True)
    text = re.sub(r'^#include ".*/(\w+\.h)"', r'#include "\1"', (out / f"{n}.c").read_text(), flags=re.M)
    for h in R.glob("*.h"):
        shutil.copy(h, out)
    stop = re.search(r"^.*\bstatic void stops\(int code\) \{ CAUGHT.*$", (R / "rt.h").read_text(), re.M)
    assert stop, "the function that stops looks different now"

    def lib(kind, c, *flags, says=stop[0]):
        """`says` is what stops a program there."""
        (out / "it.c").write_text(c)                        # always the same name, as a profile knows a function by its file
        (out / "rt.h").write_text((R / "rt.h").read_text().replace(stop[0], says))
        sp.run(["clang", *FLAGS, *flags, "it.c", "-o", f"{n}.{kind}.dylib"], cwd=out, check=True)
    never = "static inline __attribute__((always_inline)) _Noreturn void stops(int code) { "
    lib("plain", text)
    shutil.copy(out / f"{n}.plain.dylib", out / f"{n}.again.dylib")
    lib("none", text, says=never + "__builtin_unreachable(); }")
    cases = "".join(f"case {c}: " for c in shown(path))
    lib("proven", text, says="\n".join([stop[0].replace("void stops(", "void really_stops("), "static inline __attribute__((always_inline)) int is_shown(int code) { switch (code) { " + cases + "return 1; } return 0; }",
                                      never + "if (is_shown(code)) __builtin_unreachable(); really_stops(code); }"]))
    heads = re.compile(r"^(?! )((?:static |inline |__attribute__\(\([^\n]*?\)\) )*[\w* ]+\bf_\w+\()([^\n]*?)(\)[^\n]*)$", re.M)
    lib("restrict", heads.sub(lambda m: m[1] + re.sub(r"\*(p_\w+)", r"*restrict \1", m[2]) + m[3], text))
    lib("align", text, "-falign-loops=32", "-falign-functions=64")
    lib("count", text, "-fprofile-instr-generate")
    sp.run([sys.executable, "-B", "-c", "import sys; from check import load; from speed import texts\nrun = load(sys.argv[1])\nfor t in texts().values(): run(t, 1 << 27)", out / f"{n}.count.dylib"],
           cwd=HERE.parent / "market", env={"PATH": "/usr/bin:/bin", "LLVM_PROFILE_FILE": str(out / "raw")}, check=True)
    sp.run(["xcrun", "llvm-profdata", "merge", "-o", out / "data", out / "raw"], check=True)
    lib("profile", text, f"-fprofile-instr-use={out / 'data'}")
    for k in ("plain", "none", "proven", "restrict", "align", "profile"):
        size = next(x for x in sp.run(["size", "-m", out / f"{n}.{k}.dylib"], capture_output=True, text=True).stdout.split("\n") if "__text" in x)
        said = sp.run([sys.executable, "-B", "check.py", out / f"{n}.{k}.dylib", "60", "1"], cwd=HERE.parent / "market", capture_output=True, text=True).stdout.strip().split("\n")[-1]
        print(f"{k:9}{size.split()[-1]:>8} bytes  {said}")


main(*sys.argv[1:])
