"""Does `facts` find what is missing, and can a wrong guess do any harm? python3 -B tests/missing.py [--wild ROUNDS [SEED]] [FILE …]. LLP 0068.038.000.

First a small program with each kind of place. What comes out is written down here: the question where a number comes in, and after an answer all the lines that close the rest. `stops` shows
all of them then, and asked again there is nothing left.
Then lines are written into programs without looking at whether they are true: all that `facts` guesses, and by --wild also any number compared with any list, from one line to all at once.
Whatever a run breaks there has to be open for `stops`. Otherwise a false line would make something look shown."""
import random
import re
import shutil
import subprocess as sp
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import facts
import inputs
import laser
from broken import checks
from names import KINDS, NEEDS
from program import listed

FIRST = """
missing.lsr:55: item < s.items.len and owner < s.owners.len      (6 places in lists stand on it)
trade(owner = 1) breaks it
Then about 17 lines close 8 places. As the program is, 9 lines close 4:
missing.lsr:4 record Shop: each i in items: i.owner < owners.len
missing.lsr:4 record Shop: each o in owners: o.first < items.len
missing.lsr:29 fn order: gives result.item < s.items.len and result.owner < s.owners.len
missing.lsr:36 fn enter: gives s.last < s.items.len
"""
ANSWER = "\treturn all(edit s, owner, item)\n", "\tif owner >= s.owners.len or item >= s.items.len: return 0\n\treturn all(edit s, owner, item)\n"
THEN = """
14 lines close 8 of them, and 8 checks in all:
missing.lsr:4 record Shop: each i in items: i.next < items.len
missing.lsr:4 record Shop: each i in items: i.owner < owners.len
missing.lsr:4 record Shop: each o in owners: o.first < items.len
missing.lsr:10 fn put: needs i < s.items.len
missing.lsr:12 fn chain: needs from < s.items.len
missing.lsr:20 fn oldest: needs owner < s.owners.len
missing.lsr:23 fn sold: needs owner < s.owners.len
missing.lsr:29 fn order: gives result.item < s.items.len and result.owner < s.owners.len
missing.lsr:29 fn order: needs item < s.items.len
missing.lsr:32 fn done: needs o.item < s.items.len and o.owner < s.owners.len
missing.lsr:36 fn enter: gives s.last < s.items.len
missing.lsr:36 fn enter: needs owner < s.owners.len
missing.lsr:41 fn shop: gives result.last < result.items.len
missing.lsr:46 fn all: needs item < s.items.len and owner < s.owners.len and s.last < s.items.len
"""


def ask(*args):
    done = sp.run([sys.executable, "-B", HERE.parent / "laser.py", *map(str, args)], capture_output=True, text=True)
    return done.stdout, done.stderr


def small():
    """The small program: the question, the answer, and then the lines."""
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder, "missing.lsr")
        shutil.copy(HERE / "missing.lsr", path)
        before, err = ask("facts", path)
        wrong = [f"not said: {x}" for x in FIRST.strip().split("\n") if x not in before] + ["it changed the program" for _ in " " if path.read_text() != (HERE / "missing.lsr").read_text()]
        assert path.read_text().count(ANSWER[0]) == 1
        path.write_text(path.read_text().replace(*ANSWER))
        after, more = ask("facts", path, "--write")
        got = {x.strip() for x in after.split("\n")}
        wrong += [f"not said after the answer: {x}" for x in THEN.strip().split("\n") if x not in got]
        if "10 of 10 functions fail no check" not in (told := ask("stops", path)[0]):
            wrong.append(f"open afterwards: {told}")
        if "No check is open" not in (again := ask("facts", path)[0]):
            wrong.append(f"asked again it says: {again}")
        if "not found" not in (law := ask("ask", path, "keeps_an_eye")[0]):
            wrong.append(f"a law breaks with the new lines: {law}")
        return wrong + ([before, after, err[-900:], more[-900:]] if wrong else [])


def anything(s):
    """Any number that a function has, compared with any list that it has, and so on for what it gives, for its loops and for what the records say. Most of this is false."""
    r, g, out = s.r, s.r.g, []
    word = lambda t: t in ("u8", "u16", "u32", "u64")
    record = lambda t: isinstance(t, str) and t in g.decls and g.decls[t][0] == "record"
    parts = lambda name, t: [(name, t)] + [(f"{name}.{f}", x) for f, x in (g.fields(t) if record(t) else ())]
    for n in sorted(r.own):
        d, all_ = r.fns[n], [x for p, (mode, t) in r.params[n].items() for x in parts(p, t)]
        lists, words = [p for p, t in all_ if listed(t)], [p for p, t in all_ if word(t)]
        changed = [x for p, (mode, t) in r.params[n].items() if mode == "edit" for x, u in parts(p, t) if listed(u)]
        if d[0] == "fn" and n not in r.handed:
            out += [facts.Line("needs", n, d[1], f"{w} < {xs}.len") for w in words for xs in lists] + [facts.Line("needs", n, d[1], f"{xs}.len > 0") for xs in lists]
        out += [facts.Line("gives", n, d[1], f"{xs}.len {how} old({xs}.len)") for xs in changed for how in ("==", ">=")]
        if word(d[4]):
            out += [facts.Line("gives", n, d[1], f"result < {xs}.len") for xs in lists] + [facts.Line("gives", n, d[1], f"result < {w}") for w in words]
    for name, at in sorted((n, d[1]) for n, d in g.decls.items()):
        if record(name) and r.ours(at):
            has = [(f, t[1]) for f, t in g.fields(name) if isinstance(t, tuple) and t[0] == "list" and record(t[1])]
            out += [facts.Line("each", name, at, f"each one in {xs}: one.{f} {how} {ys}.len") for xs, e in has for f, t in g.fields(e) if word(t) for ys, _ in has for how in ("<", "<=")]
    return out


def holes(s, file, lines):
    """Writes these lines into the program. Gives how many checks a run broke then, and which of these `stops` calls shown."""
    s.ask(lines, last=True)
    x, program = s.last, laser.program(s.copy.main)
    known = {inputs.key(*c) for got in x.got.values() if isinstance(got, dict) for c in got["open"]}
    quiet = {n for n, got in x.got.items() if not isinstance(got, dict)}       # it has said nothing about these
    ways, _ = inputs.found(laser, s.copy.main, checks(program), lambda n: set(program.decls))
    out = []
    for (code, _), by in sorted(ways.items()):
        n, text = next(iter(by.items()))
        call = re.search(r"^  in \w+, called at (?:[^:\n]*:)?(\d+)", text, re.M)
        who, k = next(d[2] for d in sorted(program.fns("fn", "pub"), key=lambda d: -d[1]) if d[1] <= code & 0xffffff), (code, int(call[1]) if call and code >> 24 == NEEDS else 0)
        if k not in known and not quiet & {who, n} and not (code >> 24 == NEEDS and any(c == code and at & 0xffff == k[1] for c, at in known)):
            out.append(f"{file.name}: {x.g.where(code & 0xffffff)} {KINDS[code >> 24]}, called in line {k[1]}, given to {n}: {inputs.told(text, False)}\n  with {sorted(y.text for y in lines)[:12]}")
    return len(ways), out


def main(args):
    rounds = int(args.pop(args.index("--wild") + 1)) if "--wild" in args else 0
    seed = int(args.pop(args.index("--wild") + 1)) if rounds and args[args.index("--wild") + 1:][:1] and args[args.index("--wild") + 1].isdigit() else 1
    files = [Path(f).resolve() for f in args if f != "--wild"]
    wrong, luck = [] if files else small(), random.Random(seed)
    lines = broken = 0
    for file in files or [HERE / "missing.lsr"]:
        with tempfile.TemporaryDirectory() as folder:
            s = facts.Search(laser.CBMC, file, 10, folder)
            many = anything(s)
            for some in [sorted(s.guessed, key=str), *(luck.sample(many, min(len(many), luck.choice((1, 2, 4, 8, 16, 64)))) for _ in range(rounds or 6))]:
                try:
                    a, b = holes(s, file, some)
                except (laser.Mistakes, facts.Wrong) as e:
                    print(f"{file.name}: these make no program, {e}", file=sys.stderr)
                    continue
                lines, broken, wrong = lines + len(some), broken + a, wrong + b
    print("\n".join(wrong))
    print(f"{lines} lines were written into {len(files) or 1} programs. Runs broke {broken} checks then, and `stops` knew of all but {len([x for x in wrong if 'given to' in x])}")
    return bool(wrong)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
