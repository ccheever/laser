"""Does `facts` find what is missing, and can a wrong guess do any harm? python3 -B tests/missing.py [FILE …]. LLP 0068.038.000.

First a small program with each kind of place, where every line that comes out is written down here. Written into the program, `stops` shows all of them, and asked again there is nothing left.
Then the guesses for larger programs are all written into them at once, those that don't hold as well. Whatever a run breaks there has to be open for `stops`, or a false fact would look shown."""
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

WANT = """
missing.lsr:55: assert item < s.items.len and owner < s.owners.len      (6 places stand on it)
C can break it, so that is a case of its own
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
    """The small program, before and after."""
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder, "missing.lsr")
        shutil.copy(HERE / "missing.lsr", path)
        out, err = ask("facts", path, "--write")
        got = [x.strip().split(": trade(")[0] for x in out.split("\n")[1:-2]]
        wrong = [f"not said: {x}" for x in WANT.strip().split("\n") if x not in got] + [f"said: {x}" for x in got if x not in WANT]
        if wrong:
            wrong.append(out + err[-1500:])
        left = re.findall(r"^    missing\.lsr:\d+: (.*)", ask("stops", path)[0], re.M)
        if left != ["the assert is false"]:
            wrong.append(f"open afterwards: {left}")
        again = ask("facts", path)[0]
        if "No place in a list is open" not in again:
            wrong.append(f"asked again it says: {again}")
        law = ask("ask", path, "keeps_an_eye")[0]
        if "not found" not in law:
            wrong.append(f"a law breaks with the new lines: {law}")
    return wrong


def false_ones(file):
    """All guesses at once. Gives how many lines there were, how many checks a run broke, and which of these `stops` called shown."""
    with tempfile.TemporaryDirectory() as folder:
        s = facts.Search(laser.CBMC, file, 10, folder)
        s.ask(s.guessed, last=True)
        x, program = s.last, laser.program(s.copy.main)
        known = {inputs.key(*c) for got in x.got.values() if isinstance(got, dict) for c in got["open"]}
        quiet = {n for n, got in x.got.items() if not isinstance(got, dict)}       # it has said nothing about these
        ways, _ = inputs.found(laser, s.copy.main, checks(program), lambda n: set(program.decls))
        holes = []
        for (code, _), by in sorted(ways.items()):
            n, text = next(iter(by.items()))
            call = re.search(r"^  in \w+, called at (?:[^:\n]*:)?(\d+)", text, re.M)
            who, k = next(d[2] for d in sorted(program.fns("fn", "pub"), key=lambda d: -d[1]) if d[1] <= code & 0xffffff), (code, int(call[1]) if call and code >> 24 == NEEDS else 0)
            if k not in known and not quiet & {who, n} and not (code >> 24 == NEEDS and any(c == code and at & 0xffff == k[1] for c, at in known)):
                holes.append(f"{file.name}: {x.g.where(code & 0xffffff)} {KINDS[code >> 24]}, called in line {k[1]}, given to {n}: {inputs.told(text, False)}")
    return len(s.guessed), len(ways), holes


def main():
    wrong = [] if sys.argv[1:] else small()
    files = [Path(f).resolve() for f in sys.argv[1:]] or [HERE / "missing.lsr", *(HERE.parents[1] / f"one/market/first/s{n}.lsr" for n in (1, 3, 4))]
    lines = broken = 0
    for f in files:
        a, b, holes = false_ones(f)
        lines, broken, wrong = lines + a, broken + b, wrong + holes
    print("\n".join(wrong))
    print(f"{lines} guesses in {len(files)} programs. Runs broke {broken} checks, and `stops` knew of all but {len([x for x in wrong if 'given to' in x])}")
    return bool(wrong)


if __name__ == "__main__":
    sys.exit(main())
