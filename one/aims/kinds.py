"""How many checks of each kind does a program have, and how many of them has the prover shown? It reads kept answers if there are any.
It is written apart from r/stands.py, which has the last lines of `stops`, so that the two can be compared.
usage: LASER_CACHE=… python3 -B kinds.py FILE [SECONDS]"""
import re, sys, time, json
from collections import Counter, defaultdict
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "r"))
import stops as S
from names import KINDS, MEMORY
cbmc = next(iter(sorted(Path.home().glob(".kani/kani-*/bin/cbmc"))[::-1]), None)
def checks(q):
    """All checks in this question: (what is checked and where, the line of the fact that it is about or 0)."""
    body, out, last, end = q[q.index(S.LOUD):].split("\nvoid question(void) ")[0], set(), 0, 0            # and not of what a fold calls, which stands behind it
    body = re.sub(r'"deep [^"]*"', "", body)            # nor how deep calls go that come back to their function: `ends` counts those that may do so for ever. Until 2026-12-29 each of them was here as a loop that ends
    for m in re.finditer(r"\bAT\((\d+)\)", body):
        code = int(m[1])
        if last and body[end:m.start()] == ", ":            # one check has two numbers. Until 2026-12-29 this counted the line of each `needs` and `each` as another check
            out.discard((last, 0))
            out.add((last, code))
            last = 0
        else:
            last = code if code >> 24 else 0                # 0 is a call, and that is no check
            out |= {(last, 0)} if last else set()
        end = m.end()
    return out
def count(x):
    """For each kind: how many there are, how many are open, how many of these had no answer in time, and where they are."""
    allof, openof, late, places, none = Counter(), Counter(), Counter(), defaultdict(set), []
    for d in x.fns:
        n = d[2]
        q = x.asked.get(n)
        if q is None:
            none.append(n); continue
        got = x.got.get(n)
        known = isinstance(got, dict)
        opened, lates = ({tuple(int(y) for y in c) for c in got.get(k, [])} if known else set() for k in ("open", "late"))
        if not known: none.append(n)
        for c in checks(q):
            k = c[0] >> 24
            allof[k] += 1
            among = lambda cs: c in cs or c[:1] in cs       # nobody said which fact it is about if it had no answer
            if not known or among(opened):
                openof[k] += 1
                late[k] += not known or among(lates)
                places[k].add((n, x.g.where(c[0] & 0xffffff)))
        openof["ends"] += len(got["again"]) if known else 0
    return allof, openof, late, places, none
def main(path, seconds=10):
    t = time.perf_counter()
    x = S.look(cbmc, Path(path), (), (), seconds)
    allof, openof, late, places, none = count(x)
    total = sum(v for k, v in allof.items() if k != MEMORY)
    shut = total - sum(v for k, v in openof.items() if k not in (MEMORY, "ends"))
    print(f"{path}: {len(x.fns)} functions, {total} checks, {shut} shown ({100*shut/total:.1f} %), {time.perf_counter()-t:.1f} s; without an answer: {none}")
    for k in sorted(allof, key=lambda k: -allof[k]):
        print(f"  {KINDS[k]:<60} {allof[k]:>5} all {allof[k]-openof[k]:>5} shown {openof[k]:>4} open, {late[k]} of them without an answer in time")
    print("  calls that may go round for ever:", openof["ends"])
    return places
if __name__ == "__main__":
    main(sys.argv[1], *(float(a) for a in sys.argv[2:]))
