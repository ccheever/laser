"""Who holds what: the programs that two hunters wrote to get something past that, and right ones that it refused once. python3 -B tests/who_hunted.py [NAME…]

Those of who_planted.txt came later: a mistake planted in the check had not been noticed without them. Those of who_fifth.txt and who_seventh.txt have a cage of their own, and who_eighth.txt that of the seventh.

Each program begins with `=== `, what is to become of it, and its name. Before the first one stands the cage that all of them share. In a program `#field …` adds a field to
that cage, `#nocage` leaves it out, `#says …` has to be in what it is told and `#never …` must not, and `@file NAME` begins another file, up to `@main`; there `@cage` stands for the cage."""
import re
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
sys.setrecursionlimit(10000)

import held  # noqa: E402
from generic import said  # noqa: E402
from holds import Holds, part  # noqa: E402
from program import Program  # noqa: E402
from syntax import Wrong  # noqa: E402

FILE = r"^@file (\S+)\n((?:(?!@file |@main).*\n)*)"
WAYS = {"refused": True, "fine": False, "refused, though it is right": True, "silent, though it is wrong": False}


def told(path):
    """What this says of the program there, and nothing that is kept from another time."""
    g = Program(path)
    if g.errors:
        return None, str(g.errors[0])
    try:
        p = Holds(g, {n: part(d, g.claimed.get(n, ())) for n, d in g.decls.items()})
        p.run()
        return held.lines(p), ""
    except Wrong as e:
        return [said(e.what)], ""


def write(d, cage, text):
    for field in re.findall(r"^#field (.*)$", text, re.M):
        cage = cage.replace("record Cage: ", f"record Cage: {field}, ", 1)
    for name, body in re.findall(FILE, text, re.M):
        (d / name).write_text(body.replace("@cage\n", cage))
    text = re.sub(FILE, "", text, flags=re.M).replace("@main\n", "")
    (d / "main.lsrr").write_text(("" if "#nocage" in text else cage) + re.sub(r"^#.*\n", "", text, flags=re.M))
    return d / "main.lsrr"


def main(only):
    bad, n, cage = [], 0, None
    for f in "who_hunted.txt", "who_right.txt", "who_planted.txt", "who_fifth.txt", "who_seventh.txt", "who_eighth.txt", "who_ninth.txt", "who_tenth.txt", "who_eleventh.txt":
        head, *programs = re.split(r"^=== ", (HERE / f).read_text(), flags=re.M)
        cage = head.split("\n\n", 1)[1] if "record Cage" in head else cage
        for x in programs:
            (way, name), text = x.split("\n", 1)[0].split(": "), x.split("\n", 1)[1]
            if only and name not in only:
                continue
            n += 1
            with tempfile.TemporaryDirectory() as d:
                got, wrong = told(write(Path(d), cage, text))
            if only:
                print(f"{name}: {wrong or got}")
            if got is None or bool(got) != WAYS[way]:
                bad.append(f"{name} is to be {way}, and: {wrong or got or 'nothing is said'}")
            for how, words in re.findall(r"^#(says|never) (.*)$", text, re.M):
                if any(words in str(x) for x in got or [wrong]) != (how == "says"):
                    bad.append(f"{name} {'does not say' if how == 'says' else 'says'} `{words}`: {wrong or got}")
    print("\n".join(bad) or f"{n} programs of the hunters are refused or fine as they should be")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
