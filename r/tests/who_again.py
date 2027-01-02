"""Does the check of who holds what say the same if it only looks at what a change can have touched? Many small changes to random programs, one after the other, and each time `once_more` in held.py has to say
what a clean start says. python3 -B tests/who_again.py [SEED COUNT CHANGES]"""
import os
import random
import re
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent), str(HERE)]
sys.setrecursionlimit(10000)
import held  # noqa: E402
from holds import Known  # noqa: E402
from kept import NotKept  # noqa: E402
from syntax import Wrong  # noqa: E402
from who_random import CAGE, program, text_of  # noqa: E402

FN = re.compile(r"(?m)^(?=(?:pub |inline |extern )?(?:fn|record|sum|const) )")


def change(text, r):
    lines = text.split("\n")
    inner = [i for i, x in enumerate(lines) if x.startswith("\t") and x.strip()] or [0]
    flat = [i for i in inner if not lines[i].rstrip().endswith(":")] or inner
    how, k = r.randrange(9), r.choice(flat)
    if how == 0:
        lines.insert(r.randrange(len(lines)), r.choice(["", "// one more line"]))
    elif how == 1:
        lines[k] = re.match(r"\t*", lines[k])[0] + "pass"
    elif how == 2:
        lines.insert(k, lines[k])
    elif how == 3:                                          # two lines change places
        ks = [i for i in flat if i + 1 in flat and re.match(r"\t*", lines[i])[0] == re.match(r"\t*", lines[i + 1])[0]] or [0]
        k = r.choice(ks)
        lines[k:k + 2] = lines[k:k + 2][::-1]
    elif how == 4:                                          # something is no longer held, or no longer said
        spots = list(re.finditer(r"mark\(\w+\)| held by \w+|: quiet|\bplain ", text))
        if spots:
            m = r.choice(spots)
            return text[:m.start()] + ("mark(0)" if m[0][:4] == "mark" else "") + text[m.end():]
    elif how == 5:                                          # something is said
        k = r.choice([i for i in flat if re.match(r"\t+(let|var) \w+ = [^:]*$", lines[i])] or [0])
        xs = re.findall(r"\b[a-z]\d*\b", text) or ["m"]
        lines[k] = lines[k] + f" held by {r.choice(xs)}" if r.random() < .5 else re.sub(r"(let|var) (?!plain)", r"\1 plain ", lines[k], count=1)
    elif how == 6:                                          # two declarations change places
        parts = FN.split(text)
        if len(parts) > 3:
            a, b = r.sample(range(1, len(parts)), 2)
            parts[a], parts[b] = parts[b].rstrip("\n") + "\n\n", parts[a].rstrip("\n") + "\n\n"
        return "".join(parts)
    else:                                                   # another name or number, which may be another function
        what = r"\bdo\d_\d+\b|\bway_\w+\b" if how == 7 else r"\b[a-z]\d*\b|\b\d+\b"
        spots = list(re.finditer(what, text))
        if spots:
            m, x = r.choice(spots), r.choice(spots)[0]
            return text[:m.start()] + x + text[m.end():]
    return "\n".join(lines)


def tagged(d):
    """What is kept of a function has to be all that others go by. Here that is one that puts down a word more than it holds."""
    held_ = "fn hold_tag(edit m: Cage, x: u64):\n\tundone by drop(held)\n\tholds x\n\tm.hold(0)\n\tm.hold(x)\n"
    go = "pub fn go(edit m: Cage) -> u32:\n\tlet t = m.made()\n\tlet a = m.held()\n\tm.hold_tag(mark(t))\n\tm.drop(a +% 8)\n\tlet x = m.run(0)\n\treturn m.part(t, 0)\n"
    path, said = Path(d, "main.lsr"), []
    os.environ["LASER_CACHE"] = str(Path(d, "kept"))
    for more in "", "\tlet y = m.run(0)\n":
        path.write_text(CAGE + held_ + go.replace("\treturn", more + "\treturn"))
        said.append(held.once_more(path))
    return said[0] and said[1] == held.anew(path) and set(vars(Known())) == set(held.FIELDS)


def either_way(lines, other):
    """The walk goes through sets, so it meets what it tells of in any order. What is said of that is always the same."""
    def both(p):
        out = lines(p)
        p.told, p.known = (dict(reversed(x.items())) for x in (p.told, p.known))
        other.extend(x for x in lines(p) if x not in out)
        return out
    return both


def main(args):
    seed, count, changes = [*args, *[random.randrange(1 << 30), 2, 60][len(args):]]
    same = bad = said = no = 0
    turned = []
    held.lines = either_way(held.lines, turned)
    with tempfile.TemporaryDirectory() as d:
        if not tagged(d):
            print("something that is known of a function is not kept for the next time")
            return True
    for s in range(seed, seed + count):
        r = random.Random(s)
        with tempfile.TemporaryDirectory() as d:
            os.environ["LASER_CACHE"] = str(Path(d, "kept"))
            fs, _ = program(s, d, False)
            text = text_of(fs)
            parts = FN.split(text[len(CAGE):])
            half = r.randrange(1, len(parts))
            files = {"cage": CAGE, "some": "use cage\n" + "".join(parts[:half]), "main": "use cage\nuse some\n" + "".join(parts[half:])}
            path = Path(d, "main.lsr")
            for n, t in files.items():
                Path(d, f"{n}.lsr").write_text(t)
            for i in range(changes):
                n = r.choice([*files, "main", "some"])
                new = change(files[n], r)
                Path(d, f"{n}.lsr").write_text(new)
                want = held.anew(path)
                try:
                    got = held.once_more(path)
                except (NotKept, Wrong):                    # the ordinary way has to say what is wrong
                    got = want if want is None or len(want) == 1 else "nothing"
                if want is None or len(want) > 60:
                    no += 1
                    Path(d, f"{n}.lsr").write_text(files[n])
                    continue
                files[n] = new
                same, bad, said = same + 1, bad + (got != want), said + bool(want)
                if got != want:
                    print(f"seed {s}, change {i} in {n}: {[x for x in got if x not in want][:3]} and not {[x for x in want if x not in got][:3]}")
    print(f"{same} times the same was said, {said} times that something is wrong. {no} changes gave no program" if not bad else f"{bad} times something else was said")
    if turned:
        print(f"{len(turned)} times it hangs on the order in which something was met what is said of it: {turned[0]}")
    return bool(bad or turned) or not same


if __name__ == "__main__":
    sys.exit(main([int(x) for x in sys.argv[1:]]))
