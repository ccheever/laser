"""The check of who holds what, in several processes. Each takes some functions with all that they call, so none waits for another, and what is left over comes afterwards. How long a function takes is
guessed from its size. What comes out doesn't depend on who does what: a walk that needs to know something of a function that nobody has looked at does that itself, and whatever goes wrong in a second
process is done again by the first, which then says it."""
import os
import pickle
import signal
from contextlib import suppress

from syntax import Wrong

PROCESSES, LEAST, FEW = 3, 20_000, .02                      # in fewer nodes than that nobody waits long enough. And how much of all may be done twice for one function


def shares(size, needs):
    """For each process the numbers of what it does, in this order. `needs` says for each number which ones come before it."""
    out, load, left, few = [{} for _ in range(PROCESSES)], [0] * PROCESSES, set(), FEW * sum(size)
    for i, mine in enumerate(needs):
        best = None
        for k in range(PROCESSES) if left.isdisjoint(mine) else ():
            more, todo = set(), [i]
            while todo:
                x = todo.pop()
                if x not in more and x not in out[k]:
                    more.add(x)
                    todo += needs[x]
            cost = sum(size[x] for x in more)
            if cost <= 3 * size[i] + few and (best is None or load[k] + cost < best[0]):
                best = load[k] + cost, k, more
        if best is None:
            left.add(i)
        else:
            load[best[1]] = best[0]
            out[best[1]].update(dict.fromkeys(sorted(best[2])))
    return [sorted(x) for x in out if x]


def solved(p, groups):
    """Solves many of these groups of functions, and gives back their numbers."""
    size = [sum(p.parts[n][6] for n in group) + 5 for group in groups]
    if sum(size) < LEAST or not hasattr(os, "fork") or (os.cpu_count() or 1) <= PROCESSES:
        return set()
    of = {n: i for i, group in enumerate(groups) for n in group}
    mine, *others = shares(size, [{of[m] for n in group for m in p.leads_to[n] if m in of} - {i} for i, group in enumerate(groups)])
    asked, done = [(share, *elsewhere(p, [groups[i] for i in share])) for share in others], set(mine)
    try:
        try:
            for i in mine:
                p.solve([(n, ()) for n in groups[i]])
        except Wrong:                                       # maybe another process has one that comes before it, so all goes in order again
            return set(mine[:mine.index(i)])
        for share, _, out in asked:
            with os.fdopen(os.dup(out), "rb") as f:
                got = f.read()
            if got:
                taken(p, *pickle.loads(got))
                done.update(share)
    finally:
        for _, pid, out in asked:
            os.close(out)                                   # one that still writes ends with that
            os.kill(pid, signal.SIGKILL)
            os.waitpid(pid, 0)
    return done


def taken(p, known, does, asked):
    """What another process has found out."""
    p.known.update((w, k) for w, k in known.items() if w not in p.known)
    p.does.update((w, x) for w, x in does.items() if w not in p.does)
    if p.old:
        p.old.asked.update((w, x) for w, x in asked.items() if w not in p.old.asked)


def elsewhere(p, groups):
    """A process of its own that solves these, and where it tells what it has found."""
    out, in_ = os.pipe()
    pid = os.fork()
    if pid:
        os.close(in_)
        return pid, out
    try:
        os.close(out)
        many, notes = len(p.g.decls), set(p.old.asked) if p.old else ()
        for group in groups:
            p.solve([(n, ()) for n in group])
        if len(p.g.decls) == many:                          # nothing was made that the first process doesn't have
            got = pickle.dumps((p.known, p.does, {w: x for w, x in p.old.asked.items() if w not in notes} if p.old else {}), pickle.HIGHEST_PROTOCOL)
            with suppress(OSError), os.fdopen(in_, "wb") as f:
                f.write(got)
    finally:                                                # also after an error: the first one comes to the same place and tells it
        os._exit(0)


def tried(many, good):
    """Which of so many numbers are good? Several processes ask. If something goes wrong in one of them, the first one asks again, and says it."""
    asked, out = [], []
    for k in range(count := min(2 * PROCESSES, os.cpu_count() or 1, many) if hasattr(os, "fork") else 0):
        here, there = os.pipe()
        if pid := os.fork():
            os.close(there)
            asked.append((pid, here))
            continue
        try:
            os.write(there, b" ".join(b"%d" % i for i in range(k, many, count) if good(i)) + b" .")
        finally:
            os._exit(0)
    for pid, here in asked:
        with os.fdopen(here, "rb") as f:
            out += f.read().split() or [b"?"]
        os.waitpid(pid, 0)
    return sorted(int(x) for x in out if x != b".") if asked and b"?" not in out else [i for i in range(many) if good(i)]
