"""Does the check of who holds what find out the same if several processes share the work? Everything that it keeps about each function of random programs is compared, and not only what it says.
python3 -B tests/who_abreast.py [SEED COUNT CHANGES]"""
import os
import random
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent), str(HERE)]
sys.setrecursionlimit(10000)
import abreast  # noqa: E402
import held  # noqa: E402
from program import Program  # noqa: E402
from syntax import Wrong  # noqa: E402
from who_again import change  # noqa: E402
from who_random import program, text_of  # noqa: E402

NAMES = "".join(f"fn {x}{i}() -> u32: return 3\n" for x in "evx" for i in range(9))
FILES = {"near.lsrr": "use far\nfn near_by() -> u32: return what()\n", "far.lsrr": "fn what() -> u32: return 1\nfn at() -> u32: return 2\n" + NAMES}      # what main can't mean, and calls something else
SHARED = [0]                                                # how many functions came from another process
taken = abreast.taken


def noted(p, known, *rest):
    SHARED[0] += len(known)
    return taken(p, known, *rest)


def found(path, least):
    """All that is found out, with or without other processes."""
    abreast.LEAST = least
    g = Program(path)
    if g.errors:
        return None
    try:
        p = held.looked(g)
    except Wrong as e:
        return e.at, e.what
    return held.lines(p), {w: k.key() for w, k in p.known.items() if w in p.seen}, {w: p.does[w] for w in p.seen}, p.told, sorted(p.wrong)


def main(args):
    seed, count, changes = [*args, *[random.randrange(1 << 30), 2, 20][len(args):]]
    abreast.taken, abreast.os.cpu_count = noted, lambda: 8
    same = bad = said = 0
    for s in range(seed, seed + count):
        r = random.Random(s)
        with tempfile.TemporaryDirectory() as d:
            os.environ["LASER_CACHE"] = str(Path(d, "kept"))
            abreast.LEAST = 1 << 60
            path, text = Path(d, "main.lsrr"), "use near\n" + text_of(program(s, d, False)[0])
            for name, says in FILES.items():
                Path(d, name).write_text(says)
            for i in range(changes):
                path.write_text(text)
                one, many = found(path, 1 << 60), found(path, 0)
                kept = held.found(path)                     # what another process has found has to be good for the next time, too
                refused = one and many and len(one) == len(many) == 2       # both say no. With several reasons, which one comes first depends on who gets there first
                if refused or one == many and (one is None or kept == one[0]):
                    same += 1
                    said += one is not None and bool(one[0])
                else:
                    bad += 1
                    where = next((i for i in range(len(one)) if one[i] != many[i]), "kept") if one and many and len(one) == len(many) else ""
                    print(f"seed {s}, change {i}: with several processes something else comes out, {where}")
                    Path(f"/tmp/abreast_{s}_{i}.lsrr").write_text(text)
                text = change(text, r)
    print(f"{same} programs with one answer from one process and from several, {said} of them with something to say, and {SHARED[0]} functions came from another process")
    return bool(bad) or not said or not SHARED[0]


if __name__ == "__main__":
    sys.exit(main([int(x) for x in sys.argv[1:]]))
