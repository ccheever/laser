"""Does `same` believe anything that is not so? python3 -B tests/fast.py [WORD]

Each line plants one mistake in a fast body of fast.lsrr, and `same` has to refuse all of them. RARE ones need so special an input
that trying things out does not find them. The last few change nothing, and are here to see what `same` still follows.

In `refused/` are programs that `same` once believed. An agent that was asked to break it found them on 2026-12-22, each with
an input where the two bodies differ: a counter that wraps, a value that was read before the loop and written over since, a
number times itself, one below 0 in a product, a stop after which nothing gets further, more than 2^32 turns.

    python3 -B tests/fast.py --luck N [SEED] [--blind]     N random small changes. What `same` believes, `ask` tries to break
for 3 s. With `--blind`, `same` does not hear of runs that differ, and has to find out by its proof alone."""
import random, re, subprocess as sp, sys, tempfile, time
from concurrent.futures import ProcessPoolExecutor, as_completed
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
TEXT = (HERE / "fast.lsrr").read_text()
MISTAKES = [
    ("count", "/ 64, 255)", "/ 64, 256)", "RARE: 256 newlines in one lane"),
    ("count", "/ 64, 255)", "/ 64, 100000)", "RARE: a lane runs over"),
    ("count", "some = some -% u8x64(text[at..+64])", "some = some +% u8x64(text[at..+64])", "counts down"),
    ("count", "n +%= u32(some.total())", "n = u32(some.total())", "RARE: forgets all but the last 16 KB"),
    ("count", "n +%= u32(some.total())", "n +%= some.sum()", "RARE: the sum in a byte"),
    ("count", "for i in at..<text.len: n +%= u32(text[i] == '\\n')", "for i in at + 1..<text.len: n +%= u32(text[i] == '\\n')", "one too few at the end"),
    ("count", "for i in at..<text.len: n +%= u32(text[i] == '\\n')", "for i in at..<text.len: n +%= u32(text[i] <= '\\n')", "another comparison"),
    ("count", "\t\t\tat += 64\n", "\t\t\tat += 63\n", "looks at one byte twice"),
    ("count", "\t\t\tat += 64\n", "\t\t\tat += 64 if text.len != 0x76543210 else 0\n", "RARE: one length for which it stands still"),
    ("find", "if n < 16:", "if n < 18:", "misses the ninth of 17"),
    ("find", "return n - 16 +", "return n - 15 +", "one too far"),
    ("find", "if i == n: return n\n", "", "nothing left, and still it looks"),
    ("find", "return k if k < 8 else n - 8 +", "return k if k < 9 else n - 8 +", "the second half is never looked at"),
    ("find", "v.lt(u8x64(32))", "v.le(u8x64(32))", "a space counts"),
    ("find", "v.eq(u8x64('\\\\')) | v.lt", "v.eq(u8x64('/')) | v.lt", "the wrong sign"),
    ("find", "if hit.any(): return i + hit.first()\n\t\ti += 64", "if hit.any(): return i + hit.first() if i != 0x7654300 else i\n\t\ti += 64", "RARE: only at 124 MB"),
    ("total", "/ 16, 65535)", "/ 16, 65538)", "RARE: a lane runs over after a million large numbers"),
    ("total", "high.total() << 16", "high.total() << 15", ""),
    ("total", "(v >> 16)", "(v >> 17)", ""),
    ("total", "u32x16(0xffff)", "u32x16(0x7fff)", ""),
    ("total", "for i in at..<xs.len: sum +%= xs[i]", "for i in at..<xs.len: sum +%= xs[i] & 0x7fffffff", ""),
    ("total", "for i in at..<xs.len: sum +%= xs[i]", "for i in at..<xs.len: sum +%= xs[i] if xs[i] != 0x12345678 else 0", "RARE: one number is forgotten"),
    ("adds", "over = over or sum.lt(x).any()", "over = over or sum.le(x).any()", "stops for 0"),
    ("adds", "over = over or sum.lt(x).any()", "over = sum.lt(x).any()", "forgets that it did not fit"),
    ("adds", "over = over or sum.lt(x).any()", "over = false", "never notices"),
    ("adds", "over = over or sum < a[i]", "over = over or sum < b[i] and a[i] != 0xffffffff", "RARE: does not notice for one number"),
    ("adds", "\t\tto[at..+16] = sum\n", "\t\tto[at..+16] = x\n", ""),
    ("adds", "\tassert not over\n", "", "does not stop"),
    ("cells", "/ 16, 30000)", "/ 16, 32770)", "RARE: a lane runs over after 4 MB"),
    ("cells", "& u16x16(255)).eq(k)", "& u16x16(511)).eq(k)", "looks at the line as well"),
    ("cells", "some +% (wide & u32x8(0xffff)) +% (wide >> 16)", "some +% (wide & u32x8(0xffff)) +% (wide >> 15)", ""),
    ("cells", "at + 8..+4", "at + 4..+4", "one group twice"),
    ("blend", "+% (y & low) *% b +% u16x16(128)", "+% (y & low) *% b +% u16x16(127)", "rounds another way"),
    ("blend", "(p +% (p >> 8)) as u8x32", "(p +% (p >> 7)) as u8x32", ""),
    ("blend", "u32x8(0xff0000)", "u32x8(0xfe0000)", "alpha is one too small"),
    ("blend", "ga.odd_pairs(ga)\n\tlet b = a ^ low\n\tlet p = (x & low) *% a +% (y & low) *% b +% u16x8(128)", "ga.even_pairs(ga)\n\tlet b = a ^ low\n\tlet p = (x & low) *% a +% (y & low) *% b +% u16x8(128)", "green for alpha, at the end"),
    ("total", "at += 16", "at = at +% 16", "it is the same, and `same` does not see it"),
    ("find", "if n < 16:", "if n < 17:", None),            # sixteen are two times eight
    ("find", "return k if k < 8 else n - 8 +", "return k if k < 7 else n - 8 +", None),     # the second half has the eighth too
    ("adds", "sum.lt(x).any()", "x.gt(sum).any()", None),
    ("blend", "while out.len - at >= 8:", "while out.len - at > 8 and top[at] != 0x01020304:", None),
]

def together():
    """Two functions with an unknown of the same name, that is smaller in the first one. What was found for the first must
    not count for the second: `k & 255` is not k."""
    text = "\n".join(f"""pub fn {name}(xs: u8[], k: {t}) -> u32:
\tvar n: u32 = 0
\tfor i in 0..<xs.len:
\t\tif {t}(xs[i]) == k: n += 1
\treturn n
fast {name}:
\tlet c = u8(k & 255)
\tvar n: u32 = 0
\tfor i in 0..<xs.len: n +%= u32(xs[i] == c)
\treturn n
""" for name, t in (("small", "u8"), ("wide", "u32")))
    from same import same
    with tempfile.TemporaryDirectory() as d:
        p = Path(d, "together.lsrr")
        p.write_text(text)
        small, wide = same(p, "small", 30, True), same(p, "wide", 30, True)
    return "" if small is None and wide and wide.startswith("the two do not") else f"small: {small or 'believed'}, wide: {wide or 'believed'}"


def refused(p):
    """What `same` says about the fast body in here, that once was believed and is not the same. It hears of no run that differs."""
    from same import same
    return same(p, re.search(r"^fast (\w+):", p.read_text(), re.M)[1], 40, True)


def cases():
    """What was found for a sum with two cases does not count when it has three."""
    from laser import program
    import same
    text = (HERE / "refused" / "cases.lsrr").read_text()
    with tempfile.TemporaryDirectory() as d:
        p, was = Path(d, "cases.lsrr"), tempfile.tempdir
        tempfile.tempdir = d                                # nothing is known from before
        try:
            p.write_text(text.replace("A, B, C", "A, B"))
            two = same.answers(program(p), ["cost"])["cost"]
            p.write_text(text)
            three = same.answers(program(p), ["cost"])["cost"]
        finally:
            tempfile.tempdir = was
    return "" if two is None and three else f"two cases: {two or 'believed'}, three cases: {three or 'believed'}"


def one(m):
    from same import same
    from laser import Mistakes
    name, old, new, _ = m
    assert TEXT.count(old) >= 1, m
    start = time.time()
    with tempfile.TemporaryDirectory() as d:
        p = Path(d, "fast.lsrr")
        plain, fast = TEXT.split(f"\nfast {name}:\n")
        p.write_text(f"{plain}\nfast {name}:\n{fast.replace(old, new, 1)}")
        try:
            return same(p, name, 40) or "believed", time.time() - start
        except Mistakes as e:
            return "NOT A PROGRAM " + str(e), time.time() - start


SWAPS = [(">=", ">"), (" < ", " <= "), (" | ", " & "), (" & ", " | "), ("+%", "-%"), (".eq(", ".ne("), (".lt(", ".le("), (".lt(", ".gt("), ("evens", "odds"), ("odds", "evens"), ("odd_pairs", "even_pairs"), (">> ", "<<% "),
         ("low", "high"), ("high", "low"), (".any()", ".first() == 0"), ("total()", "sum()"), ("x &", "y &"), (" or ", " and "), ("+= ", "= "), ("*%", "+%"), ("(y", "(x"), ("a[", "b["), ("+%= ", "= "), ("return i + ", "return "), (" - at", ""), ("min(", "max(")]


BLIND = "--blind" in sys.argv


def shaken(k):
    """A fast body with one or two small changes, and what `same` and `ask` say about it."""
    r = random.Random(k)
    name = r.choice(["total", "total", "adds", "adds", "cells", "cells", "blend", "blend", "find"])
    plain, fast = TEXT.split(f"\nfast {name}:\n")
    end = (fast + "\npub fn").index("\npub fn")
    body, changed = fast[:end], []
    for _ in range(r.choice([1, 1, 2])):
        if r.random() < 0.55:
            m = r.choice(list(re.finditer(r"(?<![\w])(\d+|0x[\da-f]+)\b", body)))
            v = int(m[1], 0)
            new = str(max(0, r.choice([v + 1, v - 1, v * 2, v // 2, v + 16, 0, 1])))
            at = m.span(1)
        else:
            old, new = r.choice([s for s in SWAPS if s[0] in body])
            m = r.choice(list(re.finditer(re.escape(old), body)))
            at = m.span()
        line = body.count("\n", 0, at[0])
        body = body[:at[0]] + new + body[at[1]:]
        changed.append(f"{body.split(chr(10))[line].strip():.100}")
    from same import same
    with tempfile.TemporaryDirectory() as d:
        p = Path(d, "fast.lsrr")
        p.write_text(f"{plain}\nfast {name}:\n{body}{fast[end:]}")
        tool = [sys.executable, "-B", str(HERE.parent / "laser.py"), "ask", str(p), name + "_fast_as_plain", "--seconds"]
        try:
            got = same(p, name, 10, BLIND)
        except Exception as e:                              # not a program any more
            return name, changed, None, ""
        if got and got.startswith("this tool broke on it, Mistakes"):
            return name, changed, None, ""
        done = sp.run([*tool, "3" if got is None else "0.3"], capture_output=True, text=True)
        return name, changed, got or "believed", "differs" if done.returncode == 1 else "no difference found"


def by_luck(n, seed, seconds=45):
    """As many of these as there is time for. It says how many that were."""
    told, count, end = [], {}, time.time() + seconds
    with ProcessPoolExecutor(8) as pool:
        asked = [pool.submit(shaken, k) for k in range(seed, seed + n)]
        for f in as_completed(asked):
            if time.time() > end:
                for g in asked:
                    g.cancel()
            if f.cancelled():
                continue
            name, changed, got, race = f.result()
            how = "no program" if got is None else "believed" if got == "believed" else "a run differs" if got.startswith("it does not") else "BROKEN" if got.startswith("this tool") else "no answer" if got.startswith("no answer") else "refused"
            count[how, race] = count.get((how, race), 0) + 1
            if how in ("believed", "BROKEN"):
                told.append(f"{'FALSE ' if race == 'differs' and how == 'believed' else ''}{how} {name}: {changed} {got if how == 'BROKEN' else ''}")
    print(*told, *(f"{k[0]}, {k[1]}: {v}" for k, v in sorted(count.items())), f"{sum(count.values())} of {n} tried", sep="\n")
    return any(t.startswith(("FALSE", "BROKEN")) for t in told)


if __name__ == "__main__":
    if sys.argv[1:2] == ["--luck"]:
        sys.exit(by_luck(int(sys.argv[2]), int(sys.argv[3]) if sys.argv[3:4] and sys.argv[3].isdigit() else 0))
    mine, bad = [m for m in MISTAKES if all(w in str(m) for w in sys.argv[1:])], 0
    with ProcessPoolExecutor(8) as pool:
        for m, (got, took) in zip(mine, pool.map(one, mine)):
            wrong = got.startswith(("NOT", "this tool", "no answer")) or (got == "believed") != (m[3] is None)
            bad += wrong
            print(f"{'WRONG ' if wrong else ''}{m[0]}: {m[2].strip()!r:.70} {took:.1f} s: {got[:150]}")
    if not sys.argv[1:] or sys.argv[1:] == ["refused"]:
        files = sorted((HERE / "refused").glob("*.lsrr"))
        with ProcessPoolExecutor(6) as pool:
            for p, got in zip(files, pool.map(refused, files)):
                wrong = not got or got.startswith(("this tool", "no answer"))
                bad, mine = bad + wrong, mine + [p]
                print(f"{'WRONG ' if wrong else ''}refused/{p.name}: {got or 'believed'}")
        if cases():
            bad += 1
            print(f"WRONG {cases()}")
    odd = together()
    print(f"{len(mine) - bad} of {len(mine)} as they should be" + (f"\nWRONG two in a row: {odd}" if odd else ""))
    bad += bool(odd)
    sys.exit(bad > 0)
