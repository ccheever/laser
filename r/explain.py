"""What the questions about one public function rely on. No additional solver queries."""
from heapq import heappop, heappush

from generic import said
from names import CUT, FIT, INDEX, LONG, MEMORY, SUM, ends_with
from telling import open_check


def first_check(answer):
    """Keep the location and the advice about the very same outstanding check."""
    if not isinstance(answer, dict):
        return None
    checks = [xs for xs in answer["open"] if int(xs[0]) >> 24 != MEMORY]
    for check in checks:
        if check not in answer.get("late", ()):
            return check
    return checks[0] if checks else None


def next_step(answer, seconds):
    check = first_check(answer)
    if not answer or check and check in answer.get("late", ()):
        return f"no answer in time, retry with --seconds {3 * seconds:g}"
    if not check:
        return ""
    kind = int(check[0]) >> 24
    if kind == LONG:
        return "show progress on every continuing turn, including continue and wraparound"
    if kind in (INDEX, CUT):
        return "check the index or interval against the length, consider a keep or a helper's gives"
    if kind in (SUM, FIT):
        return "bound the operands before arithmetic or conversion"
    return "see the open checks above"


def evidence(x, name, asked):
    d = x.g.decls[name]
    if d[0] == "extern":
        return "foreign implementation assumed"
    if name not in asked:
        return "not selected for a result"
    if name in x.told:
        why = x.told[name].splitlines()
        detail = why[1].strip() if len(why) > 1 else why[0]
        if check := first_check(x.got.get(name)):
            code = int(check[0])
            detail = f"{x.g.where(code & 0xffffff)}: {open_check(d, code)}"
        advice = next_step(x.got[name], x.seconds) if name in x.got else ""
        return f"open ({detail})" + (f", {advice}" if advice else "")
    return "local checks closed" + (", assumes memory available" if name in x.needs else "")


def report(x):
    # @ref LLP 0068.031.002#trial — distinguish a possible call from the treatment recorded while posing the question.
    g = x.g
    asked = {d[2] for d in x.fns}
    # A short path behind a contract can precede an actual dependency of the
    # caller. Prefer the latter even when it takes more hops to get there.
    queue, seen = [(False, 1, (x.explain,), "", True)], set()
    print("One path per function, preferring proof dependencies. Local answers assume callees return as specified.")
    print("These are possible calls and proof dependencies. They do not certify the executable.")
    while queue:
        _, length, path, via, visible = heappop(queue)
        name = path[-1]
        if name in seen:
            continue
        seen.add(name)
        d = g.decls[name]
        place = g.where(d[1])
        status = evidence(x, name, asked)
        if name in g.raw:
            status += ", raw implementation assumed"
        print(f"  {' -> '.join(map(said, path))} ({place})  {via}{status}")
        if d[0] == "extern":
            continue
        actual = g.proof_edges.get(name, {})
        calls = g.plain.function(g.plain.decls[name])["calls"]
        foreign = {n for n in calls if g.decls.get(n, ' ')[0] == "extern"}
        for other in sorted((g.leads(name) | foreign | actual.keys()) - seen):
            if not visible:
                how = "downstream only, proof use unknown"
            elif other not in actual:
                how = "possible call only"
            elif g.decls[other][0] == "extern":
                how = "foreign call"
            elif actual[other]:
                how = "body visible"
            elif clauses := ends_with(g.decls[other]):
                how = "assumes " + " and ".join(sorted({s[0] for s in clauses}))
            else:
                how = "body opaque"
            possible = not visible or other not in actual
            heappush(queue, (possible, length + 1, path + (other,), how + ", ", visible and actual.get(other, False)))
