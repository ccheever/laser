"""Does a part of Body take a name that another part, or a proof, uses for something else? Parts are mixed into one class, and Python says nothing of it: python3 -B tests/clashes.py

What a class says anew on purpose calls what was there, or stands in MEANT."""
import ast
import inspect
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))

import change, lawful, own, readings, stops, within  # noqa: E401, E402, F401
from body import Body  # noqa: E402

MEANT = {("Readings", "asserts"), ("Changes", "on_way"), ("Changes", "ChangesShown")}       # what all of them use together, and what a proof says anew
PARTS = readings.Readings, within.Within, change.Changes


def everything(c):
    return [c] + [x for y in c.__subclasses__() for x in everything(y)]


def uses(c):
    """The names that this class gives something: methods, and what is put into `self`."""
    try:
        tree = ast.parse(inspect.cleandoc("\n" + inspect.getsource(c)))
    except (OSError, TypeError, SyntaxError):
        return set()
    puts = {n.attr for n in ast.walk(tree) if isinstance(n, ast.Attribute) and isinstance(n.ctx, ast.Store) and isinstance(n.value, ast.Name) and n.value.id == "self"}
    return puts | {n for n in vars(c) if not n.startswith("__")}


bad = 0
for part in PARTS:
    mine = {n for n in vars(part) if not n.startswith("__")}
    for c in dict.fromkeys(x for y in everything(Body) for x in y.__mro__ if x not in (part, object)):
        for n in sorted(mine & uses(c)):
            if (part.__name__, n) not in MEANT and (part.__name__, c.__name__) not in MEANT:
                bad += 1
                print(f"{part.__name__}.{n} is something else in {c.__name__}")
print(len(PARTS), "parts share their names with nobody" if not bad else "parts, and that is a mistake")
sys.exit(bad > 0)
