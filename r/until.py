"""`--within SECONDS` for `stops` and `check`: what is known by then. LLP 0068.038.001.

Each question that nobody has worked at gets one second first, and those are the ones that a change has touched. Most take less, and a hard one would only keep them waiting. What is still open then gets all the
time that is left, together with what was hard before. When that is over all of it is stopped, and whatever has no answer is said to be not known yet. What was answered on the way is kept, so the same
command goes on from there. But a question that needs more seconds at once than it gets begins anew each time."""
from clock import over


def in_time(pool, ask, names, tried, seconds, got, cut):
    """Put into `got` what `ask(name, seconds, seen)` gives for each of these, and into `cut` whom somebody would have to ask for longer. `tried` are those that had no answer the last time."""
    def one(n, limit):
        if over() and n not in tried:                       # nobody has begun, so nothing is known
            return got.get(n, (None, False)), True, True
        seen = []
        x = ask(n, limit, seen)
        return x, bool(seen) and seen[0].late, bool(seen) and seen[0].cut
    # @ref LLP 0068.038.001#what-changes — one second for each first, and those that a change has touched before the ones that were hard already
    new = [n for n in names if n not in tried]
    hard = []
    for n, (x, late, _) in zip(new, pool.map(lambda n: one(n, min(1, seconds)), new)):
        got[n] = x
        hard += [n] * late
    hard += [n for n in names if n in tried]
    for n, (x, _, stopped) in zip(hard, pool.map(lambda n: one(n, seconds), hard)):
        got[n] = min(x, got.get(n, x), key=still_open)
        if stopped and still_open(got[n]):
            cut.add(n)


def still_open(x):
    """How much an answer leaves open. No answer leaves everything."""
    return len(x[0]["open"]) + len(x[0]["again"]) if isinstance(x[0], dict) else 1 << 30
