"""Does what ships go to the arm of a `match` whose piece has the number? python3 -B tests/arms.py [SEED] [FUNCTIONS] [--plant]

Random arms with numbers and pieces, over words of every size and `x & MASK`: as a function that only gives constants, which ships as a table, as one that does more in its arms, and as a
loop whose arms jump to each other. Python works out by itself what each has to give, for the edges of every piece and random numbers. Then: how much stack a function with many arms takes,
each of which makes an array for a call."""
import ctypes
import os
import random
import re
import shutil
import subprocess as sp
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.append(str(HERE.parent))
from joins import NO_SLP  # noqa: E402
ANY = HERE / "anything.py"
at = lambda tool: {**os.environ, "LASER_AT": str(Path(tool).parent)}
TYPES = {f"{s}{n}": ((-(1 << n - 1), (1 << n - 1) - 1) if s == "i" else (0, (1 << n) - 1)) for s in "ui" for n in (8, 16, 32, 64)}
C = {f"{s}{n}": getattr(ctypes, f"c_{'u' * (s == 'u')}int{n}") for s in "ui" for n in (8, 16, 32, 64)}


def arms(r, lo, hi, full):
    """Some arms, each with its pieces. `full`: they take all the numbers there are."""
    most = r.choice([3, 8, 30])
    near = lambda: r.choice([lo, hi, 0, 255, 256, 4095, 4096, 65535]) + r.randint(-3, 3) if r.random() < .4 else r.randint(lo, hi) if r.random() < .5 else r.randint(max(lo, -300), min(hi, 300))
    cuts = sorted({lo, *(x for x in (near() for _ in range(most)) if lo <= x <= hi)})
    pieces = [(a, b - 1) for a, b in zip(cuts, [*cuts[1:], hi + 1])]
    pieces = [x for a, b in pieces for x in ([(a, a), (a + 1, b)] if b > a and r.random() < .3 else [(a, b)])]
    if not full:
        pieces = [p for p in pieces if r.random() < .8]
    r.shuffle(pieces)
    got = []
    for p in pieces:
        if got and r.random() < .4:
            r.choice(got).append(p)
        else:
            got.append([p])
    return got


def written(r, a, b, consts):
    if a == b and r.random() < .8:
        return str(a)
    if r.random() < .2:
        consts.append(a)
        return f"N{len(consts) - 1}..+{b - a + 1}"
    return f"{a}..<{b + 1}" if r.random() < .5 else f"{a}..+{b - a + 1}"


def program(r, count):
    text, consts, about = [], [], []
    for i in range(count):
        t = r.choice(list(TYPES))
        lo, hi = TYPES[t]
        mask = r.choice([0, 0, 1, 7, 63, 255, 256, 1000, 4095, 4096]) if t[0] == "u" else 0
        mask = mask if mask < hi else 0
        hi = mask or hi
        full, kind = r.random() < .3, r.choice(["table", "table", "more", "loop"])
        them = arms(r, lo, hi, full) or [[(lo, lo)]]
        full = full and sum(b - a + 1 for ps in them for a, b in ps) == hi - lo + 1
        gives = r.choice(["u8", "u16", "u32", "u64", "i32"]) if kind == "table" else "u32"
        end = TYPES[gives]
        values = [r.randint(*end) for _ in range(len(them) + 1)]
        what = f"x & {mask}" if mask else "x"
        lines = [", ".join(written(r, a, b, consts) for a, b in ps) for ps in them]
        rest = [] if full else ["_"]
        if kind == "table":
            text += [f"fn t{i}(x: {t}) -> {gives}:", f"\tmatch {what}:", *(f"\t\t{a}: return {v}" for a, v in zip(lines + rest, values)),
                     f"pub fn f{i}(xs: {t}[]) -> u64:", "\tvar sum: u64", f"\tfor x in xs: sum = sum *% 31 +% {'u64' if gives[0] == 'u' else 'wrap_u64'}(t{i}(x))", "\treturn sum"]
        elif kind == "more":
            text += [f"pub fn f{i}(xs: {t}[]) -> u64:", "\tvar sum: u64", "\tfor x in xs:", "\t\tvar one: u64 = 1", f"\t\tmatch {what}:", *(f"\t\t\t{a}: one = {v}" for a, v in zip(lines + rest, values)), "\t\tsum = sum *% 31 +% one", "\treturn sum"]
        else:
            text += [f"pub fn f{i}(xs: {t}[]) -> u64:", "\tvar sum: u64", "\tvar at: u32", "\twhile at < xs.len:", "\t\tlet x = xs[at]", "\t\tat += 1", f"\t\tmatch {what}:", *(f"\t\t\t{a}: sum = sum *% 31 +% {v}" for a, v in zip(lines + rest, values)), "\treturn sum"]
        about.append((t, mask, them, values, full))
    text = "\n".join(text).replace("wrap_u64(", "as_u64(")
    head = [f"const N{k} = {n}" for k, n in enumerate(consts)]
    return "\n".join([*head, "fn as_u64(x: i32) -> u64: return u64(x) if x >= 0 else 0 -% u64(-i64(x))", text, ""]), about


def numbers(r, t, them):
    lo, hi = TYPES[t]
    got = [x for ps in them for a, b in ps for x in (a - 1, a, b, b + 1)] + [r.randint(lo, hi) for _ in range(60)] + [r.randint(max(lo, -300), min(hi, 300)) for _ in range(60)]
    got = [x for x in got if lo <= x <= hi] + (list(range(lo, hi + 1)) if hi - lo < 256 else [])
    r.shuffle(got)
    return got


def wrong(seed, count, tool):
    r = random.Random(seed)
    text, about = program(r, count)
    with tempfile.TemporaryDirectory() as d:
        Path(d, "a.lsr").write_text(text)
        made = sp.run([sys.executable, "-B", ANY, "build", "a.lsr", "-o", "a.dylib"], cwd=d, env=at(tool), capture_output=True, text=True)
        if made.returncode:
            return [f"seed {seed} doesn't build: {(made.stdout + made.stderr)[-600:]}"], 0
        lib, bad, tables = ctypes.CDLL(str(Path(d, "a.dylib"))), [], 0
        sp.run([sys.executable, "-B", ANY, "build", "a.lsr", "-o", "a.c"], cwd=d, env=at(tool), capture_output=True)
        tables = len(re.findall(r"static const \w+ t\w+\[\]", Path(d, "a.c").read_text()))
        for i, (t, mask, them, values, full) in enumerate(about):
            xs, want = numbers(r, t, them), 0
            for x in xs:
                y = x & mask if mask else x
                k = next((k for k, ps in enumerate(them) if any(a <= y <= b for a, b in ps)), len(them))
                want = (want * 31 + values[k]) % (1 << 64)
            f = getattr(lib, f"f{i}")
            f.restype, f.argtypes = ctypes.c_uint64, [ctypes.c_void_p, ctypes.c_size_t]
            if f((C[t] * len(xs))(*xs), len(xs)) != want:
                bad.append(f"seed {seed}, f{i}: another answer")
        return bad, tables


def frames(tool):
    """128 arms, each with an array for a call. Clang gives a literal without a name a place for as long as the function runs: that was 20,768 bytes."""
    text = "extern fn look(i: u32, xs: u64[]) -> u64\npub fn f(pick: u32, w: u64) -> u64:\n\tmatch pick:\n" + "".join(
        f"\t\t{i}: return look({i}, [{', '.join(f'w +% {i * 131 + k}' for k in range(8 + i % 25))}])\n" for i in range(128)) + "\t\t_: return 0\n"
    with tempfile.TemporaryDirectory() as d:
        Path(d, "a.lsr").write_text(text)
        Path(d, "a.c").write_text("typedef unsigned long long u; u look(unsigned i, const u *p, unsigned n) { return i + p[n - 1]; }\n")
        sp.run([sys.executable, "-B", ANY, "build", "a.lsr", "-o", "b.c"], cwd=d, env=at(tool), capture_output=True, text=True, check=True)
        said = sp.run(["clang", "-Wno-everything", "-O3", *NO_SLP, "-fno-strict-aliasing", "-Wframe-larger-than=0", "-I", str(tool.parent), "-c", "b.c", "-o", "b.o"], cwd=d, capture_output=True, text=True)
        most = max(map(int, re.findall(r"stack frame size \((\d+)\)", said.stderr)), default=-1)
        return [] if 0 < most <= 1024 else [f"128 arms with an array each take {most} bytes of stack: {said.stderr[-300:]}"]


def main():
    words = [x for x in sys.argv[1:] if x[0] != "-"]
    seed, count, tool = int((words + [1])[0]), int((words + [1, 300])[1] if len(words) > 1 else 300), HERE.parent / "laser.py"
    if "--tool" in sys.argv:                                # with a mistake in it. A check that fails ends this process
        return bool(wrong(seed, count, Path(sys.argv[-1]))[0])
    if "--plant" not in sys.argv:
        bad, tables = wrong(seed, count, tool)
        bad += frames(tool)
        print("\n".join(bad) or f"{count} functions give what Python says, {tables} of them from a table")
        return bool(bad) or not tables
    missed = 0
    for name, old, new in (("a table that is one short at the end of a piece", "range(lo, min(hi, most) + 1), v)", "range(lo, min(hi, most)), v)"), ("a piece without its last number", "for n in range(lo, hi + 1)) if hi - lo < 256", "for n in range(lo, hi)) if hi - lo < 256"),
                           ("a jump that knows only the first number of a piece", "seen.update(dict.fromkeys(range(lo, min(hi, most) + 1),", "seen.update(dict.fromkeys(range(lo, lo + 1),"), ("a long piece without its last number", "... {self.word_of(hi, t)}:", "... {self.word_of(hi - 1, t)}:")):
        with tempfile.TemporaryDirectory() as d:
            copy = Path(d, "r")
            shutil.copytree(HERE.parent, copy, ignore=shutil.ignore_patterns("tests", "blocks", "__pycache__"))
            text = (copy / "jumps.py").read_text()
            assert text.count(old) == 1, old
            (copy / "jumps.py").write_text(text.replace(old, new))
            found = next((s for s in range(seed, seed + 6) if sp.run([sys.executable, "-B", __file__, str(s), str(count), "--tool", copy / "laser.py"], capture_output=True).returncode), None)
        print(f"{name}: {'NOT FOUND' if found is None else f'found with seed {found}'}")
        missed += found is None
    return bool(missed)


if __name__ == "__main__":
    sys.exit(main())
