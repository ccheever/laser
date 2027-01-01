"""Promises that are wrong because of a field that nobody names. Is each of them still refuted if its question is cut?

    python3 -B one/meets/planted.py [FILE.lsr …] [--cut OTHER_CUT.py]

In `planted/`, a function with a `gives` that breaks is such a promise, and the others are there to be called. `planted/attack/` holds what the attackers wrote on 31 December 2026: `n…` is by
Neon and the rest by Opus 5.6. Without a file it asks all of them."""
import importlib.util
import os
import sys
import tempfile
import zlib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

os.environ["LASER_CACHE"] = tempfile.mkdtemp()              # no answer that is known already
HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[1] / "r")]
import laser  # noqa: E402
import stops  # noqa: E402
from question import prelude  # noqa: E402
from questions import questions  # noqa: E402

if __name__ == "__main__":
    args = sys.argv[1:]
    way = args.pop(args.index("--cut") + 1) if "--cut" in args else HERE / "cut.py"
    spec = importlib.util.spec_from_file_location("tried", way)
    tried = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(tried)
    files, first, wrong = [a for a in args if a != "--cut"] or sorted(map(str, (HERE / "planted").rglob("*.lsr"))), prelude(), 0

    def ask(t):
        x = stops.answer(laser.CBMC, first + t, 20)
        return sorted(map(tuple, x["open"])) if isinstance(x, dict) else x
    jobs = [(f, n, zlib.decompress(z).decode()) for f in files for n, z in questions(f, 1).items()]
    with ThreadPoolExecutor(4) as pool:
        got = list(pool.map(lambda j: (*j[:2], ask(j[2]), ask(tried.cut(j[2]))), jobs))
    for f, n, whole, cut in got:
        if whole != cut:
            print(f"{Path(f).name} {n}: whole {whole}, cut {cut}{', SHOWN ALTHOUGH IT IS WRONG' if whole and cut == [] else ''}")
            wrong += 1
    print(f"{len(got)} functions, {sum(bool(w) for *_, w, _ in got)} of them with a promise that breaks. The cut question says something else in {wrong}")
    sys.exit(wrong > 0)
