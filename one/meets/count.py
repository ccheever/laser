"""How many questions of a merged program had neither side nor the base asked? As they are asked today, and if each held only what it reads.

    python3 -B one/meets/count.py BASE.pickle OURS.pickle THEIRS.pickle MERGED.pickle [--names] [--work MANY PROCESSES]

`--work` asks up to MANY of the new ones of each kind, chosen at random, and says how much processor time the prover would need for all of them. A few take a hundred times as long as
the others, so a small sample says little."""
import os
import pickle
import random
import resource
import sys
import tempfile
import zlib
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

from cut import cut

os.environ.setdefault("LASER_CACHE", tempfile.mkdtemp())    # no answer that is known already
sys.path.append(str(Path(__file__).resolve().parents[2] / "r"))


def both(path):
    texts = {n: zlib.decompress(z).decode() for n, z in pickle.loads(Path(path).read_bytes()).items()}
    return {n: (t, cut(t)) for n, t in texts.items()}


def work(job):
    """What the prover needs for this one, whatever else the machine does meanwhile."""
    import laser
    import stops
    from question import prelude
    spent = lambda: sum(resource.getrusage(resource.RUSAGE_CHILDREN)[:2])
    before = spent()
    stops.answer(laser.CBMC, prelude() + job[2], 10)
    return spent() - before


if __name__ == "__main__":
    many, processes = map(int, sys.argv[sys.argv.index("--work") + 1:][:2]) if "--work" in sys.argv else (0, 4)
    with ProcessPoolExecutor(processes) as pool:
        *sides, merged = pool.map(both, sys.argv[1:5])
        jobs = []
        for k, name in enumerate(("as today", "cut")):
            old = {t[k] for s in sides for t in s.values()}
            new = [n for n, t in merged.items() if t[k] not in old]
            print(f"{name:9} {len(new):5} of {len(merged)} new ({100 * len(new) / len(merged):.1f} %), {sum(len(t[k]) for t in merged.values()) // len(merged):6} characters each", *(new if "--names" in sys.argv else ()))
            jobs += [(k, len(new), merged[n][k]) for n in random.Random(k).sample(new, min(len(new), many))]
        random.Random(2).shuffle(jobs)
        took = list(pool.map(work, jobs))
    for k, name in enumerate(("as today", "cut")):
        if mine := [(t, j[1]) for t, j in zip(took, jobs) if j[0] == k]:
            print(f"{name:9} {mine[0][1] * sum(t for t, _ in mine) / len(mine):6.0f} s of processor time for all new ones, from {len(mine)} of them")
