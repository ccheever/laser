"""Does the compiler know which names are over? python3 -B tests/ways.py

A name is over if something changes that has the list in which its place lies: `along` and `below` in names.py say so. Here they say it for every
pair of short ways, over elements, pieces, pieces of pieces and loans of a whole list, and it is compared with the places that those ways can
really lead to. They may not miss any, and they should not end a name that could stay."""
import sys
from itertools import product
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
from names import ALL, along, below, dies

FIELDS = {"tree": {"nodes": "list", "names": "list", "two": "array"}, "node": {"id": None, "next": None}}


def ways(kind, deep=0):
    """Each way from here, and all the places that it may lead to. A place has fields and the numbers of elements."""
    yield (), {()}
    for f, x in FIELDS.get(kind, {}).items():
        for w, r in ways(x):
            yield (f, *w), {(f, *y) for y in r}
    if kind in ("list", "array", "trees"):
        yield from elements(kind, kind != "array")


def elements(kind, listed, piece=0):
    inner = "tree" if kind == "trees" else "node"
    for k in 0, 1, None:
        for w, r in ways(inner):
            yield (("in", k) if listed and not piece else k, *w), {(i, *y) for i in ([k] if k is not None else range(3)) for y in r}
    if piece < 2:                                           # a piece may begin anywhere, so the numbers in it say nothing
        for w, r in elements(kind, listed, piece + 1):
            yield ((f"s{piece}", "in") if listed and not piece else (f"s{piece}",), *w), {(i, *y[1:]) for i in range(3) for y in r}
    if listed and not piece:
        for w, r in ways(inner):
            yield (ALL, None, *w), {(i, *y) for i in range(3) for y in r}


def ends(a, b):
    """What is at `a` changes. Does `b` lie in one of its lists?"""
    return b[:len(a)] == a and any(isinstance(k, int) and b[i - 1] != "two" for i, k in enumerate(b) if i >= len(a))


def main():
    got, missed, more, n = [(("trees", *w), {("trees", *y) for y in r}) for w, r in ways("trees")], [], [], 0
    for (a, ra), (b, rb) in product(got, got):
        n += 1
        need = any(ends(x, y) for x in ra for y in rb)
        said = along(a, b) and any(map(dies, below(a, b)))
        if need != said:
            (missed if need else more).append((a, b))
    print(f"{n} pairs of ways: {len(missed)} missed, {len(more)} without need", *missed[:3], *more[:3], sep="\n    " if missed or more else " ")
    return bool(missed)


if __name__ == "__main__":
    __import__("checker").there()
    sys.exit(main())
