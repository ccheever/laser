"""The lock and the sleeping of tasks.h in every order there is: python3 -B tests/tasks_model.py. LLP 0068.030.

Not the C itself, but the same steps by hand: what a thread does without the lock is one step, and so is all it does while it has the lock. A task here takes one message if there is one, and gives it on.
Looked for in every state that can be reached: nobody can go on, though it isn't over; and it is over, though the loop could still do something."""
import sys

LOCKS = {"right": {}, "no second look": {"second": False}, "nobody woken": {"wake": False}, "the end too early": {"early": 1}}
# Who sends to whom, how many messages lie in each line at first, and how many may wait.
SHAPES = [([(0, 1)], [2], 1), ([(0, 1), (1, 0)], [2, 0], 1), ([(0, 1), (1, 0)], [2, 1], 2), ([(0, 1), (1, 2)], [2, 0], 1), ([(0, 1), (1, 2), (2, 0)], [1, 1, 0], 1),
          ([(0, 1), (1, 2), (2, 0)], [2, 1, 0], 1), ([(0, 0), (0, 1)], [1, 0], 1), ([(0, 1), (0, 1)], [1, 2], 1)]


def explore(lines, first, most, second=True, wake=True, early=0):
    n = max(max(x) for x in lines) + 1
    # a line: waits to leave, on its way, has come. A thread: where it is, and does it have a turn to do. Then who sleeps, is it over, and messages that may still be made
    start = (tuple((k, 0, 0) for k in first), tuple(("top", True) for _ in range(n)), 0, False, 4)
    seen, todo, bad = {start}, [start], set()

    def can(ls, j, end):
        sent, way, come = ls[j]
        return sent > 0 and way == 0 if end == 0 else way > 0 and come == 0

    def moved(ls, j, end):
        sent, way, come = ls[j]
        return (*ls[:j], (0, sent, come) if end == 0 else (sent, 0, way), *ls[j + 1:])

    while todo:
        s = todo.pop()
        ls, ts, sleeps, over, left = s
        after = []
        for me, (at, awake) in enumerate(ts):
            mine = [(j, end) for j, two in enumerate(lines) for end in (0, 1) if two[end] == me]

            def to(now, ls=ls, sleeps=sleeps, over=over, left=left):
                after.append((ls, (*ts[:me], now, *ts[me + 1:]), sleeps, over, left))

            def woken(j, end, sleeps):
                return sleeps & ~(1 << lines[j][1 - end]) if wake else sleeps
            if at == "done" or at == "sleep" and sleeps >> me & 1 and not over:
                continue
            if at == "sleep":
                to(("done", False) if over else ("top", awake))
                continue
            if at == "top":                                 # what can be carried now, each with the lock for itself
                ready = [x for x in mine if can(ls, *x)]
                for j, end in ready:
                    to(("top", True), ls=moved(ls, j, end), sleeps=woken(j, end, sleeps))
                to(("turn", awake))                     # or it looked a moment earlier, and saw nothing
                continue
            if at == "turn":
                if awake:                # a turn: one message from any line, and one into each that has room, while there are turns left
                    got = next((j for j, end in mine if end == 1 and ls[j][2] > 0), None)
                    out = [j for j, end in mine if end == 0 and ls[j][0] < most]
                    if got is None:
                        to(("top", False))
                        continue
                    new = [list(x) for x in ls]
                    new[got][2] -= 1
                    if out and left:
                        new[out[0]][0] += 1
                    to(("top", True), ls=tuple(map(tuple, new)), left=left - (1 if out and left else 0))
                else:
                    to(("park", awake))
                continue
            ready = [x for x in mine if can(ls, *x)] if second else []       # at park, with the lock
            if ready:
                now, s2 = ls, sleeps
                for j, end in ready:
                    now, s2 = moved(now, j, end), woken(j, end, s2)
                to(("top", True), ls=now, sleeps=s2)
                continue
            s2 = sleeps | 1 << me
            to(("sleep", awake), sleeps=s2, over=over or bin(s2).count("1") >= n - early)
        possible = any(can(ls, j, end) for j in range(len(lines)) for end in (0, 1))
        if over and (possible or any(a and w != "done" for w, a in ts)):
            bad.add("it is over, and something could still be done")
        if not after and any(a != "done" for a, _ in ts):
            bad.add("everybody sleeps, and it isn't over")
        for x in after:
            if x not in seen:
                seen.add(x)
                todo.append(x)
    return len(seen), bad


def main():
    wrong = 0
    for name, how in LOCKS.items():
        got = [explore(*shape, **how) for shape in SHAPES]
        bad = set().union(*(b for _, b in got))
        wrong += bool(bad) != (name != "right")
        print(f"{name}: {sum(n for n, _ in got)} states in {len(SHAPES)} shapes, {'; '.join(sorted(bad)) or 'nothing wrong in any of them'}")
    return wrong > 0


if __name__ == "__main__":
    sys.exit(main())
