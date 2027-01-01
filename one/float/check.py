"""Does every operation on floats give what it should, and would we notice if one didn't? python3 -B check.py [PAIRS] [--plant]

`reference.rs` says what it should give. The operations are built as they ship, and as `ask` builds them."""
import os, re, subprocess as sp, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
R = Path(os.environ.get("LASER_R", HERE.parent.parent / "r"))
PLANTS = [
    ("min drops NaN", "__builtin_elementwise_minimum(a, b)", "__builtin_fmin(a, b)"),
    ("max drops NaN", "__builtin_elementwise_maximum(a, b)", "__builtin_fmax(a, b)"),
    ("min as in C", "__builtin_elementwise_minimum(a, b)", "(a < b ? a : b)"),
    ("nearest goes away from zero", "__builtin_rint##F(a)", "__builtin_round##F(a)"),
    ("a part is cut off", "return (from)*r == a; }", "return 1; }"),
    ("the largest is not looked at", "return *r < (t)top && ", "return "),
    ("one too many fits", "a < (from)top", "a <= (from)top"),
    ("NaN has other bits", "a != a ? nan : raw_##t(a)", "raw_##t(a)"),
    ("infinity is finite", "return a - a == 0;", "return a == a;"),
    ("the rest has the sign of the divisor", "__builtin_fmod##F(a, b)", "(a - b * __builtin_floor##F(a / b))"),
    ("what is beyond is 0", "LAST(t, a, asks) return each", "return a >= top ? 0 : each"),
    ("the last word is one less", "a >= top ? (w)(~(u64)0", "a >= top ? (w)(~(u64)3"),
    ("cut downwards", "__builtin_neon_vcvtd_s64_f64)\nCUTS", "__builtin_neon_vcvtmd_s64_f64)\nCUTS"),
    ("fused in two steps", "__builtin_fma##F(a, b, c)", "(a * b + c)"),
]


def run(*args):
    done = sp.run([str(a) for a in args], capture_output=True, text=True)
    return done.returncode, done.stdout + done.stderr


def one(d, name, pairs, flags, change=None):
    """The last lines of the check, for the operations built like this."""
    at = Path(d, re.sub(r"\W", "_", name))
    at.mkdir()
    rt = (R / "rt.h").read_text()
    if change:
        assert change[0] in rt, name
        rt = rt.replace(*change)
    (at / "rt.h").write_text(rt)
    (at / "ops.c").write_text(re.sub(r'#include "[^"]*/rt.h"', f'#include "{at}/rt.h"', Path(d, "ops.c").read_text()))
    for step in (["clang", "-w", "-mllvm", "-vectorize-slp=false", "-fno-builtin-memset", "-DNO_SLP", "-fno-strict-aliasing", *flags, "-I", at, "-I", R, "-c", "-o", at / "ops.o", at / "ops.c"],
                 ["rustc", "--edition", "2021", "-O", "-A", "warnings", "-o", at / "check", HERE / "check.rs", "-C", f"link-arg={at / 'ops.o'}", "-L", d, "-l", "static=reference"]):
        code, said = run(*step)
        if code:
            return 2, said
    return run(at / "check", pairs)


def main():
    pairs = next((int(a) for a in sys.argv[1:] if a.isdigit()), 1_000_000)
    with tempfile.TemporaryDirectory() as d, ThreadPoolExecutor(4) as pool:
        for step in (["rustc", "--edition", "2021", "-O", "-A", "warnings", "-C", "panic=abort", "-o", Path(d, "libreference.a"), HERE / "reference.rs"],
                     [sys.executable, "-B", R / "laser.py", "build", HERE / "ops.lsr", "-o", Path(d, "ops.c")]):
            code, said = run(*step)
            if code:
                sys.exit(said)
        if "--plant" in sys.argv:
            jobs = [(n, pool.submit(one, d, n, 100_000, ["-O3", "-ffp-contract=off"], (a, b))) for n, a, b in PLANTS]
            jobs.append(("C may merge", pool.submit(one, d, "merge", 100_000, ["-O3", "-ffp-contract=fast"])))
            got = [(n, *j.result()) for n, j in jobs]
            for n, code, said in got:
                print("found " if code == 1 else "MISSED" if code == 0 else "BROKEN", n, *(said.splitlines()[-1:] if code == 1 else [said[-300:]]))
            sys.exit(any(code != 1 for _, code, _ in got))
        jobs = [(n, pool.submit(one, d, n, pairs, f)) for n, f in (("as it ships", ["-O3", "-ffp-contract=off"]), ("as ask runs it", ["-O1", "-ffp-contract=off"]), ("as it stands", ["-O0", "-ffp-contract=off"]))]
        got = [(n, *j.result()) for n, j in jobs]
        for n, code, said in got:
            print(f"{n}: {said.strip()}")
        sys.exit(any(code for _, code, _ in got))


main()
