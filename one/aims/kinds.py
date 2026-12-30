"""How many checks of each kind does a program have, and how many of them has the prover shown? It reads kept answers if there are any.
usage: LASER_CACHE=… python3 -B kinds.py FILE [SECONDS]"""
import re, sys, time, json
from collections import Counter, defaultdict
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "r"))
import stops as S
from names import KINDS, MEMORY
cbmc = sorted(Path.home().glob(".kani/kani-*/bin/cbmc"))[-1]
def main(path, seconds=10):
    t = time.perf_counter()
    x = S.look(cbmc, Path(path), (), (), seconds)
    allof, openof, late, places = Counter(), Counter(), Counter(), defaultdict(set)
    none = []
    for d in x.fns:
        n = d[2]
        q = x.asked.get(n)
        if q is None:
            none.append(n); continue
        body = q[q.index(S.LOUD):]
        codes = {int(c) for c in re.findall(r"\bAT\((\d+)\)", body) if int(c) >> 24}       # 0 is a call, and that is no check
        got = x.got.get(n)
        for c in codes:
            allof[c >> 24] += 1
        if not isinstance(got, dict):
            none.append(n)
            for c in codes: openof[c >> 24] += 1
            continue
        opened = {int(c[0]) for c in got["open"]}
        lates = {int(c[0]) for c in got.get("late", [])}
        for c in opened:
            openof[c >> 24] += 1
            late[c >> 24] += c in lates
            places[c >> 24].add((n, x.g.where(c & 0xffffff)))
        openof["ends"] += len(got["again"])
    total = sum(v for k, v in allof.items() if k != MEMORY)
    shut = total - sum(v for k, v in openof.items() if k not in (MEMORY, "ends"))
    print(f"{path}: {len(x.fns)} functions, {total} checks, {shut} shown ({100*shut/total:.1f} %), {time.perf_counter()-t:.1f} s; without an answer: {none}")
    for k in sorted(allof, key=lambda k: -allof[k]):
        print(f"  {KINDS[k]:<60} {allof[k]:>5} all {allof[k]-openof[k]:>5} shown {openof[k]:>4} open, {late[k]} of them without an answer in time")
    print("  calls that may go round for ever:", openof["ends"])
    return places
if __name__ == "__main__":
    main(sys.argv[1], *(float(a) for a in sys.argv[2:]))
