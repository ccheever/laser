"""Functions that call themselves, over however many others.

Clang makes a loop of one that has nothing left to do after that call, and vectors of that loop, with the same mistake as in rows.py. There it is not in the program, so nobody can look at what it keeps. So each
call that may lead back says that it may be another turn: `TURN` in rt.h. That costs nothing where it stays a call. LLP 0068.007.000."""
import re


def back(calls):
    """For each function, those of its calls that may lead back to it."""
    bit, reach, more = {n: 1 << i for i, n in enumerate(calls)}, dict.fromkeys(calls, 0), True
    while more:
        more = False
        for n, to in reversed(calls.items()):               # what is called mostly comes later
            for m in to:
                if (now := reach[n] | bit.get(m, 0) | reach.get(m, 0)) != reach[n]:
                    reach[n], more = now, True
    return {n: ways for n, to in calls.items() if (ways := sorted(m for m in to if m == n or reach.get(m, 0) & bit[n]))}


def turning(text, ways):
    """The C of a function in which these calls say so."""
    return re.sub(rf"\b({'|'.join(ways)})(?=\()", r"TURN(\1)", text) if ways else text
