"""Does a question that holds only what it reads get the same answer from the prover, and how long does each take?

    python3 -B one/meets/answers.py QUESTIONS.pickle SEED MANY THREADS [--changed]

`--changed` first changes one thing at random in each function, such as `<` into `<=`, so that checks fail which held. Then a cut that hides a failing check would show. How many
of them do fail then is said as well: only these say something. `planted.py` is the harder test."""
import os
import pickle
import random
import re
import sys
import tempfile
import time
import zlib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

os.environ["LASER_CACHE"] = tempfile.mkdtemp()              # no answer that is known already
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "r"))
import laser  # noqa: E402
import stops  # noqa: E402
from cut import cut  # noqa: E402
from question import prelude  # noqa: E402

SWAP = [(r" < ", " <= "), (r" <= ", " < "), (r" == ", " != "), (r" != ", " == "), (r" >= ", " > "), (r" > ", " >= "), (r" && ", " || "), (r" \|\| ", " && "),
        (r"\(\(u32\)1ull\)", "((u32)2ull)"), (r"\(\(u32\)0ull\)", "((u32)1ull)"), (r"\badd_u32\(", "sub_u32("), (r"\bsub_u32\(", "add_u32(")]
FIRST = prelude()


def changed(t, rnd):
    """One thing in the function itself, and in no line that belongs to the prover."""
    k = t.index("\n", t.index("({ if (ASKED(at))"))
    e = t.index("\n}\n", k)
    line = lambda at: t[t.rfind("\n", 0, k + at):k + at]
    spots = [(x.start(), x.end(), b) for a, b in SWAP for x in re.finditer(a, t[k:e]) if "CPROVER" not in line(x.start()) and "CLAIM" not in line(x.start())]
    if spots:
        a, b, new = rnd.choice(spots)
        return t[:k + a] + new + t[k + b:]
    return None


def ask(t):
    start = time.perf_counter()
    x = stops.answer(laser.CBMC, FIRST + t, 10)
    return (sorted(map(tuple, x["open"])), sorted(map(tuple, x["again"])), x["back"]) if isinstance(x, dict) else x, bool(isinstance(x, dict) and x.get("late")), time.perf_counter() - start


if __name__ == "__main__":
    texts = {n: zlib.decompress(z).decode() for n, z in pickle.loads(Path(sys.argv[1]).read_bytes()).items()}
    rnd, many = random.Random(int(sys.argv[2])), int(sys.argv[3])
    order, jobs = rnd.sample(sorted(texts), len(texts)), []
    for n in order:
        t = changed(texts[n], rnd) if "--changed" in sys.argv else texts[n]
        if t and len(jobs) < many:
            jobs.append((n, t, rnd.random() < .5))

    def one(job):
        n, t, turn = job
        a, b = (ask(x) for x in ((t, cut(t)) if turn else (cut(t), t)))
        was = ask(cut(texts[n]))[0] if "--changed" in sys.argv else ""
        held = all(isinstance(x, tuple) for x in (a[0], b[0], was)) and bool({*a[0][0], *b[0][0]} - {*was[0]})
        return n, *((a, b) if turn else (b, a)), held
    with ThreadPoolExecutor(int(sys.argv[4])) as pool:
        got = list(pool.map(one, jobs))
    none = sum(not isinstance(a[0], tuple) and not isinstance(b[0], tuple) for _, a, b, _ in got)
    print(f"{len(got)} questions, the same answer {sum(a[0] == b[0] for _, a, b, _ in got) - none}, no answer in time either way {none}, with an open check {sum(isinstance(a[0], tuple) and bool(a[0][0]) for _, a, *_ in got)}, only one of the two ran out of time {sum(a[1] != b[1] for _, a, b, _ in got)}, "
          f"waiting {sum(a[2] for _, a, *_ in got):.0f} s full and {sum(b[2] for *_, b, _ in got):.0f} s cut" + (f", and {sum(x[3] for x in got)} fail a check that held before the change" if "--changed" in sys.argv else ""))
    for n, a, b, _ in got:
        if a[0] != b[0]:
            print("  DIFFERENT", n, a, b)
