"""What the prover has said once is not asked again, and what it had no time for only with more time. python3 -B tests/remembered.py [FUNCTIONS]

With a number, it writes a file with so many functions and tells how long the first look takes, one after a comment has moved all lines, and one after a change in one function."""
import os
import re
import subprocess as sp
import sys
import tempfile
import time
from pathlib import Path

LASER = Path(__file__).resolve().parent.parent / "laser.py"
FORMS = [                                                   # K is another number in each function
    "fn f_K(edit xs: u32[], v: u32):\n\tgives each x in xs: x == v +% K\n\tfor i in 0..<xs.len: xs[i] = v +% K\n",
    "fn f_K(xs: u32[], most: u32) -> u32:\n\tgives result <= xs.len\n\tvar at: u32 = 0\n\twhile at < xs.len and xs[at] < most: at += 1\n\treturn min(at, xs.len) if most != K else 0\n",
    "fn f_K(xs: u8[]) -> u64:\n\tvar s: u64 = K\n\tfor x in xs: s +%= x\n\treturn s\n",
    "fn f_K(edit xs: u32[+], n: u32):\n\tneeds n < 1000 + K\n\tgives xs.len == old(xs.len) + n\n\tfor i in 0..<n:\n\t\tkeep xs.len == old(xs.len) + i\n\t\txs.add(i +% K)\n",
    "fn f_K(xs: u32[], v: u32) -> u32:\n\tgives result <= xs.len\n\tgives each x in xs[0..<result]: x != v\n\tfor x, i in xs:\n\t\tkeep each y in xs[0..<i]: y != v\n\t\tif x == v: return i\n\treturn 0 if v == K else xs.len\n",
]


def program(n):
    return "".join(FORMS[k % len(FORMS)].replace("K", str(k)) for k in range(n))


def look(d, *more, seconds=60):
    start = time.perf_counter()
    done = sp.run([sys.executable, "-B", LASER, "stops", Path(d, "many.lsrr"), "--seconds", str(seconds), *more], capture_output=True, text=True, env={**os.environ, "LASER_CACHE": str(Path(d, "cache"))})
    m = re.search(r"(\d+) known from before", done.stdout)
    return time.perf_counter() - start, int(m[1]) if m else 0, (done.stdout + done.stderr)[:900]


LAW = """record Pair: a, b: u32
const TOP: u32 = 40
fn small(p: Pair) -> u32: return min(p.a, TOP) + p.b % 7
fn other(x: u32) -> u32: return x +% 1
law late(p: Pair, x: f64, y: f64):
	if x > 1 and y > 1 and small(p) < 100: assert x * y != 1234567.891 * 1.000123
"""
CHANGES = {"nothing": ("", "", 0), "what it doesn't reach": ("x +% 1", "x +% 2", 0), "its text": ("x > 1", "x > 2", 1), "a function": ("% 7", "% 6", 1), "a constant": ("= 40", "= 41", 1),
           "a type": ("a, b: u32", "b, a: u32", 1)}


def laws(d):
    """The same for all small cases of a law. How often the prover works for one is counted by a prover that notes it and then says that its time is over."""
    sys.path.insert(0, str(LASER.parent))
    os.environ["LASER_CACHE"] = str(d / "laws")
    import check
    import laser
    from laws import all_of, alone, whole
    bad, asked, was = [], [], check.bounded

    def bounded(cbmc, code, law, n, seconds):
        asked.append(code)
        return "late", 6, how
    check.bounded = bounded

    def times(text, seconds):
        asked.clear()
        (d / "law.lsrr").write_text(text)
        g = laser.program(d / "law.lsrr")
        x = whole(g, ["late"])[0]
        all_of(g)
        got = check.small(laser.CBMC, alone(g, *x), "late", seconds)
        return len(asked), got[0]
    for name, (old, new, n) in CHANGES.items():
        how = ""
        times(LAW, 10)
        if (got := times(LAW.replace(old, new) if old else LAW, 10)) != (n, "late"):
            bad.append(f"after a change in {name} the prover was asked {got[0]} times and not {n}")
    if times(LAW, 30)[0] != 1 or times(LAW, 30)[0] or times(LAW, 10)[0]:
        bad.append("more seconds don't ask again, or fewer do")
    how = "by the clock on the wall"
    if times(LAW, 90)[0] != 1 or times(LAW, 90)[0] != 1:
        bad.append("a prover that the clock on the wall has stopped counts as one that has worked")
    check.bounded = was
    return bad


def main():
    n, bad = int(sys.argv[1]) if len(sys.argv) > 1 else 10, []
    with tempfile.TemporaryDirectory() as d:
        many, text = Path(d, "many.lsrr"), program(n)
        many.write_text(text)
        first, had, said = look(d)
        if had or f"{n} of {n} functions" not in said:
            bad.append(f"at first: {said}")
        many.write_text("// a line more\n" + text)
        moved, had, said = look(d)
        if had != n:
            bad.append(f"after a line more, only {had} of {n} are known: {said}")
        took = []
        for k in range(n - 5, n):
            many.write_text(text.replace(f"f_{k}(", f"g_{k}(").replace(f"+% {k}\n", f"+% {k} +% 0\n").replace(f" = {k}\n", f" = {k} + 1000\n").replace(f"< 1000 + {k}\n", f"< 2000 + {k}\n").replace(f"most != {k} ", f"most != {k} + 1 ").replace(f"v == {k} else", f"v == {k} + 1 else"))
            time_, had, said = look(d)
            took.append(time_)
            if had != n - 1 or f"{n} of {n} functions" not in said:
                bad.append(f"after a change in f_{k}, {had} of {n} are known: {said}")
        if len(sys.argv) > 1:
            print(f"{n} functions: {first:.1f} s at first, {moved:.2f} s after all lines have moved, {', '.join(f'{x:.2f}' for x in took)} s after a change in one of them")
        # No answer in time is no yes, and only more time asks again. What has been shown by then need not be shown again.
        many.write_text("fn slow(a, b: u64):\n\tif a < 0xffffffff and b < 0xffffffff and a > 1 and b > 1: assert a * b != 0x3fffffbf00000121 * 1\nfn no(a: u32): assert a != 7\n")
        _, _, said = look(d, seconds=1)
        late = "no answer in time" in said
        _, had, said = look(d, seconds=1)
        if late and (had != 1 or "no answer in time" not in said or "`--seconds 3` gives it more" not in said) or "assert is false" not in said:
            bad.append(f"what was late is known: {said}")
        again = [look(d, seconds=n)[0] for n in (1, 5)]
        if late and again[1] < again[0] + 2:
            bad.append(f"5 seconds are no more than 1: {again}")
        bad += laws(Path(d))
        # They are where those of `build` are, and count as much.
        kept = list(Path(d, "cache").glob("*.proof"))
        if len(kept) < n:
            bad.append(f"there are {len(kept)} answers in LASER_CACHE")
        sys.path.insert(0, str(LASER.parent))
        os.environ["LASER_CACHE"] = str(Path(d, "cache"))
        import disk
        os.environ["LASER_CACHE_MB"] = "0"
        disk.tidy()
        if len(list(Path(d, "cache").glob("*.proof"))) >= len(kept):
            bad.append("nobody clears them away")
    print("\n".join(bad), end="\n" * bool(bad))
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main())
