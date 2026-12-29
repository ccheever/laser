"""Facts about loops that nobody has to write.

What a loop may change is anything at the start of a turn, unless `keep` says more. Most of what is missing then is of a few kinds: a number is not larger than
a length, or than another number that moves with it; it has not gone back; or it has moved by the same step in every turn. So `stops` guesses facts of these
kinds. Each one is asked for where the loop begins and after a turn, and what does not hold is dropped, until all that are left hold together. So a wrong guess
takes time, and it never makes a proof wrong. Nobody guesses for a function that has nothing open."""
import re

from program import word
from syntax import Wrong
from names import nodes

MOST = 48                                                   # for one loop
PURE = ("name", "dot", "at")


class Guess:
    """A part of Proof: what a loop may keep."""

    tried = 0

    def guesses(self, start, s, changed, turn=None):
        """Says at `start` what may hold there, takes it for granted here, and gives what a turn has to say at its end. `changed` is what a turn may change, as
        types and C texts, and `turn` the number of a `for`, with where it began."""
        body = s[-1]
        moving = [x for x in dict.fromkeys(changed) if word(x[0]) and x[0][0] == "u"][:6]
        still = [x for x in self.bounds(s) if x not in moving and (not turn or x[1] != turn[1])][:6]
        first, out = {}, []
        for t, c in moving:
            first[c] = self.fresh("first")
            out.append(f"{t} {first[c]} = {c};")
        some = []
        if turn:
            for t, c in moving:
                some += [f"(u64){c} == (u64){first[c]} + {n}ull * (u64)({turn[1]} - {turn[2]})" for n in self.steps(body, c)]
        else:                                               # two that each turn moves, each by a step of its own
            step = {c: n for _, c in moving for n in self.steps(body, c)}
            some += [f"(u64)({c} - {first[c]}) * {step[b]} == (u64)({b} - {first[b]}) * {step[c]}" for c in step for b in step if c < b]
        for t, c in moving:
            some += [f"{c} {how} {b}" for u, b in still if u == t for how in ("<=", "<")]
        for t, c in moving:
            some += [f"{c} <= {b}" for u, b in [*moving, *([turn[:2]] if turn else [])] if u == t and b != c]
            some.append(f"{c} >= {first[c]}")
            if turn and turn[0] == t:
                some.append(f"{turn[1]} <= {c}")
        first_ones, take, say = [], [], []
        for x in some[:MOST]:
            k, self.tried = self.tried, self.tried + 1
            first_ones.append(f"SAY({k}, {x});")
            take.append(f"TAKE({k}, {x});")
            say.append(f"SAY({k}, {x});")
        if not some:
            return []
        self.out[start:start] = out + first_ones
        self.out += take
        return say

    def bounds(self, s):
        """Lengths and numbers that the loop speaks of and that are there before it."""
        out = []
        seen = [e for x in nodes(s) for e in ([x, ("dot", x[1], x[2], "len")] if x[0] in ("at", "cut") else [x])]
        for e in seen:
            if e[0] == "dot" and e[3] == "len" or e[0] == "name":
                if e[0] == "name" and not self.find(e[2]):
                    continue
                try:
                    t, c = self.dry(lambda: self.quietly(e))
                except Wrong:
                    continue
                if c and word(t) and (t, c) not in out:
                    out.append((t, c))
        return sorted(out, key=lambda x: ".len" not in x[1])

    def quietly(self, e):
        """C for something that only looks at a name."""
        if any(x[0] not in PURE for x in nodes(e)):
            return None, ""
        t, c = self.expr(e)
        return (t, c) if not self.out and re.fullmatch(r"[\w.()*>\[\]-]+", c) else (None, "")

    def steps(self, body, c):
        """The step of a number that each turn moves by the same."""
        out = []
        for x in body:
            if x[0] == "set" and x[3] in ("+=", "+%=") and x[2][0] == "name" and isinstance(n := self.const(x[4]), int) and self.find(x[2][2]):
                if self.dry(lambda: self.quietly(x[2]))[1] == c:
                    out.append(n)
        return out[:1] if len(out) == 1 else [sum(out)] if out else []


HEAD = "#ifdef SHOWN\n#define SAY(k, c)\n#else\n#define SAY(k, c) if (G##k && SAYS(k)) __CPROVER_assert(c, \"guess \" #k)\n#endif\n#define CLAIM(k, c) SAY(k, c)\n#define TAKE(k, c) if (G##k) __CPROVER_assume(c)\n"


def with_(text, on, shown=False):
    """The question with these guesses in it. Those that have been shown are only taken for granted."""
    there = sorted({int(k) for k in re.findall(r"\b(?:SAY|CLAIM)\((\d+),", text)})
    return ("#define SHOWN\n" if shown else "") + "".join(f"#define G{k} {int(k in on)}\n" for k in there) + text


def better(ask, text, got):
    """Ask again with all that may hold, and drop what does not, until the rest holds."""
    on = {int(k) for k in re.findall(r"\bSAY\((\d+),", text)}
    while on:
        more = ask("#define SAYS(k) 1\n" + with_(text, on))
        if not isinstance(more, dict):
            return got
        if not more["guess"]:
            return {**more, "on": sorted(on), **({"looked": got["looked"], "back": got["back"]} if isinstance(got, dict) else {})}
        on -= set(more["guess"])
    return got


SOON = 6                                                    # seconds in which a guess has to show that it holds alone


class Alone:
    """One question for a guess or a check, with what is known of elements."""

    def __init__(self, ask, text, seconds, blind=False):
        self.ask, self.text, self.seconds, self.blind = ask, text, seconds, blind
        self.counts, self.guesses = set(re.findall(r"//COUNTS (\d+)", text)), sorted({int(k) for k in re.findall(r"\b(?:SAY|CLAIM)\((\d+),", text)})

    def __call__(self, on, ks=(), code=None, limit=None):
        """First without what it does not speak of."""
        limit = limit or self.seconds
        x = self.some(on, ks, code, limit, "#define NO_FACTS\n" if code in self.counts else "#define NO_COUNTS\n" if "SEENc(" in self.text else "")
        return x if code is None or isinstance(x, dict) and not x["open"] or "SEENc(" not in self.text else self.some(on, ks, code, limit, "")

    def some(self, on, ks, code, limit, less):
        return self.ask(less + f"#define SAYS(k) ({' || '.join(f'(k) == {k}' for k in ks) or 0})\n#define ASKED(x) {f'(x) == {code}' if code is not None else '0'}\n" + with_(self.text, on), limit)


def apart(ask, pool, text, got, seconds, all_=True):
    """The same with what is known of elements, and one question for each guess and each check: together they take far longer than one by one. A guess that holds with
    no other one is `known`, and nobody has to ask about it again. Often these are enough. If not, and if `all_` is meant, the others are asked about with all that may
    still hold, until nothing goes any more."""
    alone = Alone(ask, text, seconds)

    def left(on, asked):                                    # the checks that are open still, and those among them without an answer
        said = [pool.submit(alone, on, (), x[0]) for x in asked]
        said = [x.result() for x in said]
        return [z for x, y in zip(asked, said) for z in (y["open"] if isinstance(y, dict) else [x])], [x for x, y in zip(asked, said) if not isinstance(y, dict)]
    new = "known" not in got
    known, every, asked, tried = set(got.get("known", ())), set(alone.guesses), got["open"], got.get("tried", ())
    done = lambda on: {**got, "open": asked, "late": late, "on": sorted(on), "known": sorted(known)}
    said = {k: pool.submit(alone, sorted(known | {k}), [k], None, min(SOON, seconds)) for k in sorted(every - known if new else ())}
    known |= {k for k, x in said.items() if isinstance(x.result(), dict) and k not in x.result()["guess"]}
    if new or not all_:
        there = [x for x in asked if x[0] in tried]         # a race has asked about these already
        asked, late = left(sorted(known), [x for x in asked if x not in there])
        asked, late = there + asked, [x for x in got.get("late", ()) if x in there] + late
    else:
        late = got["late"]
    rest = every - known if all_ else ()
    while asked and rest:
        said = {k: pool.submit(alone, sorted(known | rest), [k]) for k in sorted(rest)}
        wrong = {k for k, x in said.items() if not isinstance(x.result(), dict) or k in x.result()["guess"]}
        if not wrong:
            asked, late = left(sorted(known | rest), asked)
            known |= rest
            break
        rest -= wrong
    return done(known)
