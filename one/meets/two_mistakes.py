"""Does `check` with two `--old` miss anything that is open now and was open on neither side?

    JOBS=4 python3 -B two_mistakes.py SEED PAIRS [PROGRAM.lsr ...]

Two random changes in one program, one is ours and the other one theirs: a small one in two places, or theirs adds a function and ours changes something that it names. The truth comes from three
whole runs of the prover, which know nothing of the lists. Without a name this takes the test
programs of the compiler up to 200 lines, which have about everything that there is in the language. A change is often a mistake, and that is as good: then something is open.

Each line that begins with MISSED is one. TOO MUCH, EXIT CODE, NOBODY'S and BROKE are mistakes too. Everything else is counted in the last line."""
import io
import contextlib
import os
import random
import re
import sys
import tempfile
import time
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
R = HERE.parents[1] / "r"
sys.path.insert(0, str(R))
sys.setrecursionlimit(20_000)
TO = Path(tempfile.mkdtemp())
os.environ.setdefault("LASER_CACHE", str(TO / "kept"))

import laser  # noqa: E402
import meeting  # noqa: E402
import names  # noqa: E402
import stops  # noqa: E402

SECONDS = 6
names.AT_ONCE[0] = int(os.environ.get("JOBS", 4))           # so many provers at the same time
SWAPS = {"<": "<=", "<=": "<", ">": ">=", ">=": ">", "==": "!=", "!=": "==", "+": "-", "-": "+", "+%": "-%", "-%": "+%", "and": "or", "or": "and", "+=": "-=", "-=": "+=", "0..<": "1..<", "*": "+"}


def changed(r, line):
    """One line with a small change in it, or None."""
    code = line.split("//")[0]
    ways = [("number", m) for m in re.finditer(r"(?<![\w.])\d+(?![\w.])", code)]
    ways += [("sign", m) for m in re.finditer(r"(?<= )(<=|>=|<|>|==|!=|\+%|-%|\+=|-=|\+|-|\*|and|or)(?= )|(?<= )0\.\.<", code)]
    ways += [("names", m) for m in re.finditer(r"\((\w+), (\w+)\)", code)]
    body = code.strip()
    if body and body[-1] != ":" and line[:1] == "\t" and body.split()[0] not in ("let", "var", "read", "edit", "return"):       # without these it seldom compiles
        ways += [("gone", None)] * 2
    if body.startswith("needs ") or body.startswith("gives "):
        ways += [("gone", None)] * 3
    if not ways:
        return None
    how, m = r.choice(ways)
    if how == "gone":
        return ""
    new = str(max(0, int(m[0]) + r.choice((-1, 1, 1, 7)))) if how == "number" else SWAPS[m[0]] if how == "sign" else f"({m[2]}, {m[1]})"
    return code[:m.start()] + new + code[m.end():] + line[len(code):]


def edges(path):
    """Where the declarations of this file stand, and which ones name which others, as pairs of names. There two changes may meet."""
    if path not in EDGES:
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            g = laser.program(path)
        mine = sorted((d[1] & 0xffff, n) for n, d in g.decls.items() if n not in g.copies and type(d[1]) is int and g.files[d[1] >> 16] == path.name)
        ends = {n: (at - 1, (mine[i + 1][0] if i + 1 < len(mine) else len(path.read_text().split("\n")) + 1) - 1) for i, (at, n) in enumerate(mine)}
        EDGES[path] = {n: range(*x) for n, x in ends.items()}, [(m, n) for n in ends for m in sorted(map(str, meeting.named(g.decls[n]))) if m in ends and m != n], {n for n, d in g.decls.items() if d[0] in meeting.CALLED}
    return EDGES[path]


EDGES = {}


def added(r, text, where, meets, fns):
    """Theirs adds a function, and all that uses it. Ours changes something that it names. So each side may be fine and both together not."""
    lines = text.split("\n")
    for _ in range(200):
        named, f = r.choice(meets)
        if f not in fns:
            continue
        new, todo = {f}, [f]
        for x in todo:
            more = {n for m, n in meets if m == x} - new
            new |= more
            todo += more
        if named in new or len(new) == len(where) or not where[named]:
            continue
        a = r.choice(where[named])
        x = changed(r, lines[a]) if a < len(lines) else None
        if x is None or x == lines[a]:
            continue
        gone = {i for n in new for i in where[n]}
        with_ = lambda edit, out: "\n".join(x if edit and i == a else l for i, l in enumerate(lines) if i not in out and (i != a or not edit or x or l == ""))
        return with_(True, gone), text, with_(True, ()), f"theirs adds {', '.join(sorted(new))} | {a + 1}: {lines[a].strip()} -> {x.strip()}"
    return None


def two(r, text, where, meets, fns):
    """Ours, theirs, and both. They are in two different lines."""
    lines = text.split("\n")
    for _ in range(200):
        if meets and r.random() < .9:
            one, other = map(where.get, r.choice(meets))
            if not one or not other:
                continue
            a, b = r.choice(one), r.choice(other)
            if max(a, b) >= len(lines):
                continue
            a, b = r.sample((a, b), 2)
        else:
            a, b = r.sample(range(len(lines)), 2)
        x, y = changed(r, lines[a]), changed(r, lines[b])
        if a == b or x is None or y is None or x == lines[a] or y == lines[b]:
            continue
        with_ = lambda *edits: "\n".join(dict(edits).get(i, l) for i, l in enumerate(lines) if dict(edits).get(i, l) != "" or l == "")
        return with_((a, x)), with_((b, y)), with_((a, x), (b, y)), f"{a + 1}: {lines[a].strip()} -> {x.strip()} | {b + 1}: {lines[b].strip()} -> {y.strip()}"
    return None


def builds(path):
    try:
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            laser.program(path)
        return True
    except laser.Mistakes:
        return False


def whole(path):
    """All that is open, for each function and law."""
    v, _ = meeting.version(laser, path)
    x = stops.look(laser.CBMC, path, [], [], SECONDS, laws=[v["here"][n][0] for n in v["laws"]])
    return v, {n: Counter(r[:2] for r in rows) for n, rows in meeting.open_in(x, v).items()}


def main():
    seed, pairs = int(sys.argv[1]), int(sys.argv[2])
    files = [Path(x) for x in sys.argv[3:]] or sorted(p for p in (R / "tests").glob("*.lsr") if p.read_text().count("\n") <= 200 and builds(p))
    r, done, said = random.Random(seed), Counter(), io.StringIO()
    for k in range(pairs):
        f = r.choice(files)
        how = added if edges(f)[1] and r.random() < .7 else two
        if not (made := how(r, f.read_text(), *edges(f))):
            continue
        at = []
        for side, text in zip(("ours", "theirs", "merged"), made):
            folder = TO / f"{k}" / side
            folder.mkdir(parents=True)
            for other in f.parent.glob("*.lsr"):            # which it may use
                if other.name != f.name:
                    (folder / other.name).symlink_to(other)
            (folder / f.name).write_text(text)
            at.append(folder / f.name)
        start = time.time()
        try:
            with contextlib.redirect_stdout(said), contextlib.redirect_stderr(said):
                (o, was_o), (t, was_t), (m, now) = map(whole, at)
                code = meeting.report(laser, at[2], at[:2], SECONDS, run=False)
                _, new = meeting.meet(o, t, m)
                mine = {*meeting.still_open(laser, m, (o, t), at, new, SECONDS, None)} if any(n not in m["mute"] for n in new) else set()
        except laser.Mistakes:
            done["don't compile"] += 1
            continue
        except Exception as e:
            print(f"BROKE {f.name} seed {seed} pair {k}: {type(e).__name__} {e} | {made[3]}", flush=True)
            continue
        truth = {n: left for n, rows in now.items() if (left := rows - (was_o.get(n, Counter()) | was_t.get(n, Counter())))}
        sure = {n for n, rows in truth.items() if any("no answer" not in what and "not known yet" not in what for what, _ in rows)}
        named = {n for n, *_ in mine}
        done["pairs"] += 1
        done["something new is open"] += bool(sure)
        done["a question is new"] += bool(new)
        done["only a circle is new"] += bool(sure) and all(" " in m["asks"][n] for n in sure)
        if lost := sure - named:
            print(f"MISSED {f.name} seed {seed} pair {k}: {sorted(lost)} {[dict(truth[n]) for n in lost]} | {made[3]}", flush=True)
        if bool(named) != bool(code):
            print(f"EXIT CODE {f.name} seed {seed} pair {k}: {code}, but open {sorted(named)} | {made[3]}", flush=True)
        if more := [x for *x, had in mine if not had]:      # each line here is one of ours or of theirs
            print(f"NOBODY'S {f.name} seed {seed} pair {k}: {more} | {made[3]}", flush=True)
        if more := named - truth.keys():
            done["told too much"] += 1
            print(f"TOO MUCH {f.name} seed {seed} pair {k}: {sorted(more)} | {made[3]}", flush=True)
        done["seconds"] += round(time.time() - start)
        if k % 20 == 19:
            print(dict(done), flush=True)
    print("all:", dict(done))


if __name__ == "__main__":
    main()
