"""Questions about one function, side by side. LLP 0068.009.

What is said of all elements is hard for the prover, and nobody knows beforehand which way of asking it is quick: with contents as numbers or with their elements at a few places
(points.py), with no guess or with all that hold. So each such check is asked about alone and in each of these ways at once, and the first yes counts. A no only counts if it is the
last one. All that is still running when everything is shown is stopped."""
import re
from concurrent.futures import FIRST_COMPLETED, wait

from guess import SOON, Alone, with_

UNSEEN = "#define UNSEEN\n"                                # see unseen.py
MORE, NO_FACTS, NO_COUNTS = "#define MORE_PLACES\n", "#define NO_FACTS\n", "#define NO_COUNTS\n"
NUMBERS = "#define SAYS(k) 0\n#define ASKED(x) (x) == {}\n"


def has_unseen(text):
    return "#ifdef UNSEEN //BODY" in text


def about_elements(text):
    """The checks that speak of all elements, or of how many there are of something, or that look at one."""
    return list(dict.fromkeys(re.findall(r"(?://EACH |//COUNTS |\bSEEN_)(\d+)", text)))


class Race:
    def __init__(self, ask, pool, text, seconds, rough):
        """If there are things that are hard to work out, each question also goes without them, which is `rough`."""
        self.pool, self.text, self.codes, self.drop = pool, text, about_elements(text), getattr(ask, "drop", lambda n: None)
        self.ask, self.seconds, self.rough = ask, seconds, rough
        self.blind = has_unseen(text)
        ways = dict.fromkeys([rough, "", *[UNSEEN + rough] * self.blind])
        self.alone = [Alone(lambda x, limit, way=way: ask("#define CONTENT\n" + way + x, limit), text, seconds, UNSEEN in way) for way in ways]
        self.running, self.late = {}, set()

    def check(self, known, c, less=None):
        for alone in self.alone:
            if less is None or alone.blind == bool(less):
                self.next(c, known, alone, self.ways(c))

    def ways(self, c):
        """What each question about this check leaves out or adds, one after the other: first what it speaks of and no more, because a sum or a few more places make it far slower."""
        more = [MORE] * ("SEENt(" in self.text or "HUSH " in self.text)             # a fact may speak of an element that has no place yet
        if "SEENc(" not in self.text:
            return ["", *more]
        return [NO_FACTS, "", *more] if c in self.alone[0].counts else [NO_COUNTS, *(NO_COUNTS + x for x in more), "", *more]

    def next(self, c, known, alone, ways):
        if ways:
            self.start(("check", c, known, alone, ways[1:]), alone.some, known, (), c, alone.seconds, ways[0])

    def start(self, what, job, *args):
        self.running[self.pool.submit(job, *args)] = what

    def run(self, others):
        """What is still open after all of this, together with what `others` says, the one question about all other checks."""
        self.start(("others", None), others)
        for less in ([UNSEEN, ""] if self.blind else [""]):     # the small questions first. If one of them shows a check, those that still wait are not asked any more
            for c in self.codes:
                self.start(("check", c), self.ask, less + self.rough + NUMBERS.format(c) + with_(self.text, ()), self.seconds)
            for c in self.codes:
                self.check([], c, less)
        for k in self.alone[0].guesses if self.codes else ():
            self.start(("guess", k), self.alone[0], [k], [k], None, min(SOON, self.seconds))
        left, known, told, got = dict.fromkeys(self.codes), set(), False, ()
        while (left or got == ()) and self.running:
            for x in wait(self.running, return_when=FIRST_COMPLETED)[0]:
                (kind, n, *how), y = self.running.pop(x), x.result()
                if kind == "others":
                    got = y
                elif kind == "guess":
                    known |= {n} if isinstance(y, dict) and n not in y["guess"] else set()
                elif n in left:
                    # Two facts may be looked at in one place. Each is shown if some question shows it: the first of all checks that a run fails would have been open in there too.
                    if isinstance(y, dict):
                        left[n] = [z for z in y["open"] if left[n] is None or z in left[n]]
                    if left[n] == []:
                        del left[n]
                        self.drop(n)
                        self.running = {f: what for f, what in self.running.items() if what[1] != n or what[0] != "check" or not f.cancel()}
                    elif not isinstance(y, dict):
                        self.late.add(n)
                    elif how:                               # it was asked about its elements. What took too long would take longer with more in it
                        self.next(n, *how)
            if not told and all(x[0] != "guess" for x in self.running.values()):
                told = True                                 # now it is known which guesses hold
                for c in left if known else ():
                    self.check(sorted(known), c)
        for x in self.running:
            x.cancel()
        if not self.codes or not isinstance(got, dict):
            return got
        got = {**got, "looked": got["looked"] + len(self.codes), "tried": self.codes}
        there = [x for c, xs in left.items() for x in xs or [[c]]]
        if not left:                                        # the guesses were of no use
            return {**got, "known": [], "late": []}
        return {**got, "open": got["open"] + [x for x in there if x not in got["open"]], "late": [x for x in there if x[0] in self.late], "on": sorted(known), "known": sorted(known)}
