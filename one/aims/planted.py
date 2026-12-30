"""Do the runs of `stops --inputs` find what is wrong? usage: python3 -B planted.py FILE HOW_MANY [SEED] [FOLDER WITH A COMPILER]

Puts one small mistake into the program: a comparison that is off by one, a `+ 1` or `- 1` that is gone, a guard that is gone, or half of a condition. Those after which `stops` lists a check
that it did not list before are kept, until there are so many. Then: does that check get an input, and one that C can hand over? LLP 0068.038.002, gate 2."""
import random
import re
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
FILE, MANY, SEED = Path(sys.argv[1]).resolve(), int(sys.argv[2]), int((sys.argv[3:4] or [1])[0])
sys.path.insert(0, str(Path(sys.argv[4]).resolve() if sys.argv[4:] else HERE.parents[1] / "r"))
import inputs
import laser
import stops
from names import KINDS

WAYS = [(r" < ", " <= "), (r" <= ", " < "), (r" > ", " >= "), (r" >= ", " > "), (r" - 1\b", ""), (r" \+ 1\b", ""), (r" and [^:]*(?=:)", ""), (r"^(\t+)(if [^\n]*: (?:return|break|continue)\b[^\n]*)$", r"\1pass")]


def mistakes(text):
    out = []
    for i, line in enumerate(text.split("\n")):
        if line[:1] == "\t" and not re.match(r"\t+(needs|gives|keep|each|assert)\b", line):
            code = line.split("//")[0].rstrip()
            for a, b in WAYS:
                out += [(i, code[:m.start()] + m.expand(b) + code[m.end():]) for m in re.finditer(a, code)]
    return out


def listed(path):
    x = stops.look(laser.CBMC, path, (), (), 10)
    return x, {(n, c) for n, codes in inputs.sought(x).items() for c in codes}


def main():
    text, r = FILE.read_text(), random.Random(SEED)
    _, before = listed(FILE)
    all_, got, tried = mistakes(text), [], 0
    r.shuffle(all_)
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder, FILE.name)
        for i, line in all_:
            if len(got) == MANY:
                break
            lines = text.split("\n")
            old, lines[i] = lines[i], line
            path.write_text("\n".join(lines))
            tried += 1
            try:
                x, after = listed(path)
            except Exception:
                continue
            if x.g.errors or not (new := after - before):
                continue
            ways, _ = inputs.found(laser, path, inputs.sought(x), x.g.under)
            pub = {d[2] for d in x.g.fns("pub")}
            hit = [(n, c) for n, c in new if c in ways]
            from_c = [c for _, c in hit if pub & ways[c].keys()]
            got.append((bool(hit), bool(from_c)))
            n, c = (hit or sorted(new))[0]
            print(f"{FILE.stem}:{i + 1}: `{old.strip()}` became `{line.strip()}`. {n}: {KINDS[c >> 24]}, line {c & 0xffff}. " +
                  (f"{'C' if from_c else next(iter(ways[c]))}: {inputs.told(ways[c][next((w for w in ways[c] if w in pub), next(iter(ways[c])))], False)}" if hit else "no input"), flush=True)
    print(f"{FILE.stem}: {tried} mistakes tried, {len(got)} of them open a check, {sum(a for a, _ in got)} get an input, {sum(b for _, b in got)} one from C")


main()
