"""What Clang may make vectors of, and what it may see: LLP 0068.007.000 says which of its mistakes that is about, and what cleverer rules did.

**Clang makes vectors only of loops that the checker has printed.** Of code without a loop it never makes any, as `NO_SLP` in joins.py tells it. Each turn of any other loop begins with a `JUMP`, see rt.h. That is
no instruction, but Clang makes no vectors of a loop that has one, and doesn't write out some of its turns. If it knows how many there are, and they are few, it still writes out all of them, and then there is no
loop left. It is the first thing in a turn, so nobody comes to the next turn without it. Who writes a turn twice writes it twice. A loop is printed if own.py can say what a
turn does, and then what it says is all that Clang knows: words and places come through registers. Of that text it can be asked if Clang makes a mistake with it:

- of `if x[i] < 5: at = 4000000000 - 100000000 * i` Clang doesn't look for the last turn. It takes the least number of a row that falls, as vectors find that one faster. But it means the least signed number,
  and where the row passes the edge of those, what is left is a number of some other turn: their issue 240150. So a loop is only printed if no turn leaves a number of a row behind for later ones to keep: `folds`
- LLVM 22 gets some sums wrong for one of Apple's processors. A loop that adds up is asked for only where it isn't that one: `SUMS`
- a product of 64 bits may lose half of a word. A loop with something of that kind is asked for only where that doesn't happen: `narrow`, and `HALVES` in rt.h.
- for WebAssembly, lanes of 8 and 16 bits go wrong to the right if each has a number of its own for that. Clang makes lanes as small as it can, and such a shift of `x >> 1 if c else x`, but also of
  `high(x, 8) if c else high(x, 64)` or `(1 << x) <= y`: two rules that said when it does were both wrong. LLVM 22 also takes the wrong one of two zeros in `x if x <= y else y`. So there a loop is asked for only if there is nothing
  in a turn that a shift to the right or a choice could be made of: `steady`, and `UNSTEADY` in rt.h.

So **what a printed loop is given comes through a register first**: Clang knows neither a number of it nor how far apart two places are, except what is the same in each run. rt.h says why. tests/turns.py runs
loops of all kinds, and tests/straight.py asks each way to build for vectors where there is no loop."""
import re

from program import BITS, REALS, real
from syntax import Wrong

ADDS = re.compile(r"(\(\w+\)|\d+u?l*|\$[01]|[-+*&|^~()])+|(min|max)_\w+\(\$0,\$1\)")      # no other names, and nothing that asks, moves or divides
FOLDS = re.compile(r"\([ui]\d+\)\(\((u32|u64)\)\$0([-+*&|^])\(\1\)\$1\)|\$0([-+*&|^])\$1|((?:min|max)_\w+)\(\$0,\$1\)")      # with NaNs, min_f32 and min_number_f32 don't go together


def made_of(turn, xs):
    """These, and all that they are worked out from."""
    from own import terms
    for x in xs:
        xs += {*terms(turn.how(x))} - {*xs}
    return xs


def ends(turn):
    """What a turn does in the end, and all that this is worked out from. It also works out things that nobody asks for."""
    from own import terms
    steps = [s for s in turn.steps if s[0] != "tmp"]
    return steps, made_of(turn, [x for s in steps for x in terms(s)])


def folds(turn):
    """What each variable that a turn changes is of all turns: `+` for a sum, `min_u32` and so on, or "" for the other two kinds. Or None if a turn may leave a number of a row behind."""
    from own import terms
    steps, needed = ends(turn)

    def alone(n, new):
        if not any(x[0] == "v" and x[1] in turn.changed for x in made_of(turn, [new])):
            return ""
        mine, ways, ones = {("v", n)}, set(), set()
        for k, d in enumerate(turn.defs):
            if ("t", k) in needed and mine & {*terms(d)}:
                how = FOLDS.fullmatch(turn.raw.get(k, ""))
                if how and (d[3] in mine) != (d[4] in mine) and (how[2] or how[3]) != "-":
                    ways.add(how[2] or how[3] or how[4])
                elif how and d[3] in mine and d[4] not in mine:      # to take something away is to add what is below zero
                    ways.add("+")
                elif d[0] == "pick" and d[1] not in mine:
                    ones |= {*d[2:4]} - mine
                else:
                    return None
                mine.add(("t", k))
        good = new in mine and len(ways) + len(ones) < 2 and all(map(turn.still, ones)) and not any(mine & {*terms(s)} for s in steps if s[:2] != ("set", n))
        return "".join(ways) if good else None
    sets = {s[1]: s[2] for s in steps if s[0] == "set"}
    all_ = {n: alone(n, sets[n]) if n in sets else None if ("v", n) in needed else "+" for n in turn.changed}
    return None if None in all_.values() else all_


def spread(t, c):
    """This C for a `t` that becomes a lane, or several: see SPREAD_ in rt.h."""
    return f"SPREAD_REAL_({c})" if real(t) else f"SPREAD_({t}, {c})"


def filled(g, t, c):
    """What declares `one`, a value that is written many times beside each other."""
    return f"{g.c(t)} one = {spread(t, c)};" if isinstance(t, str) else f"{g.c(t)} one = {c}; SPREAD_ALL_(one);"


def hidden(t, c):
    """This C for a `t`, but Clang knows nothing of it except a number that is the same in each run. Whatever a printed loop gets has to come through this, or through HIDDEN_ if it is a place: `narrow` counts on that."""
    return spread(t, c) if real(t) or t == "bool" else f"HIDDEN_({c})"


def of_some(turn, t, c, a, b):
    """`max(v, x) if c else v` as `max(v, x if c else 0)`. That is the same number, but only this way C knows the largest of some of them, and makes vectors of it. Or None, if it is something else."""
    for one, v in (a, b), (b, a):
        m = re.fullmatch(r"(min|max)_([ui]\d+)\(\$0,\$1\)", turn.raw.get(one[1], "")) if one[0] == "t" else None
        if m and m[2] == t and v in (two := turn.how(one)[3:]) and 0 not in two:
            x, sign = two[two[0] == v], t[0] == "i"
            none = "c", t, -sign << BITS[t] - 1 if m[1] == "max" else (1 << BITS[t] - sign) - 1      # what is never larger, or never smaller
            return turn.op(t, m[0], v, turn.choice(t, c, *(x, none)[::1 if one is a else -1]))


def narrow(turn):
    """Does something of which Clang may know that a part is cut off go into a sum, a product or a shift of 64 bits? A turn is all that it knows, so this can be read off. 0 is a word that has all its bits, or never
    had more than 32. 1 is below 2 ** 32 because the rest is cut off, and in a product with a number that is known it may be moved, and more added to it. 2 is any other, and what isn't known here."""
    kinds, bad = {}, False
    of = lambda x: 2 * (type(x[2]) is int and not 0 <= x[2] < 1 << 32) if x[0] == "c" else kinds.get(x[:2], 0)
    bits = lambda x: BITS.get(turn.tmps[x[1]] if x[0] == "t" else turn.of(x).t if x[0] == "v" else "u64" if x[0] == "turn" else x[1])
    counts = lambda x: x[0] == "turn" or any(map(counts, (y for y in turn.how(x) if type(y) is tuple)))      # is it made of the turn's number?

    def kind(k, d):
        nonlocal bad
        t, raw = turn.tmps[k], turn.raw.get(k, "")
        if d[0] == "load" or t in REALS:
            return 0
        args = [x for x in d[1 if d[0] == "pick" else 2:] if type(x) is tuple]
        two = [of(x) for x in args[d[0] == "pick":]]
        wide = 64 in (BITS.get(t), *map(bits, args)) or "64" in raw or "128" in raw
        if not wide or d[0] != "op" or re.fullmatch(r"(min|max)_\w+\(\$0,\$1\)|\(\w+\)\$0", raw):
            got = max(two, default=0)                       # one of these, or the same as another word, or nothing that has 64 bits
        elif re.search(r"[-+*]|<<|^wrap_|^high_", raw):
            known = [int(n) for n in re.findall(r"(?<!\w)\d+", d[2])]
            moved = 1 in two and re.search(r"\*|<<|^wrap_|^high_", raw) and (known or any(map(counts, args)))
            own = re.search(r"\(u64\)\$0-\(u64\)\(-?\d+ll\)|\(u64\)\(-?\d+ll\)-\(u64\)\$0", raw)      # `Turn.over` writes this. See below
            large = any(n >> 32 for n in known) and not own
            got, bad = 2 * bool(large or any(two)), bad or bool(large or moved) or 2 in two
        else:
            got = 2
        return 0 if t == "bool" else got if BITS.get(t) == 64 else min(got or int(wide), 1)
    while True:                                             # what a turn changes is made of itself
        was, bad = dict(kinds), False
        kinds.update({("t", k): kind(k, d) for k, d in enumerate(turn.defs)})
        kinds.update({("v", s[1]): max(of(("v", s[1])), of(s[2])) for s in turn.steps if s[0] == "set"})
        if was == kinds:
            break
    # A sum in parts cuts off the rest of what it adds, if that has all 64 bits: see `Turn.over`. It stays a sum if no element is added twice, in this turn or in another one. So all of them come from memory, and
    # each from a piece of its own, as C doesn't know that two of those are the same.
    each = lambda x: [y for z in turn.how(x)[2:4] for y in each(z)] if turn.how(x)[0] == "pick" else [x] * (x[0] != "c")
    adds = [(v, y) for v in turn.vars.values() if BITS.get(v.t) == 64 for _, x in v.adds for y in each(x)]
    cut, loads = [x for v, x in adds if v.most], {("t", s[1]): s[2] for s in turn.steps if s[0] == "load"}
    from_ = [[loads[y] for y in made_of(turn, [x]) if y in loads] for x in cut]
    met = all(from_) and len({*(all_ := [p for ps in from_ for p in ps])}) == len(all_)
    return bad or not met or any(of(x) == 2 for _, x in adds) or any(map(of, cut)) or sum(d[0] in ("pick", "wide") for d in turn.defs) >= 32


def steady(turn):
    """Does a turn only add, multiply and join bits, calculate with floats, and take the least or the largest of two that aren't known? Then nothing in it can become a choice between floats, or a shift to the right by numbers that differ from
    lane to lane. Clang makes a choice of `x *% (y & 1)`, but between whole numbers and with shifts that move all lanes by as much, and WebAssembly does both right."""
    steps, needed = ends(turn)

    def fine(k, d):
        raw = turn.raw.get(k, "")
        return turn.tmps[k] != "bool" and (d[0] in ("load", "wide") or d[0] == "op" and (turn.tmps[k] in REALS or bool(ADDS.fullmatch(raw)) and not (raw[0] == "m" and 0 in d[3:])))
    return all(s[0] != "stop" for s in steps) and all(fine(k, d) for k, d in enumerate(turn.defs) if ("t", k) in needed)


def right_with(turn, all_):
    """What has to hold of a machine and its Clang for a turn like this one, as rt.h calls it. `all_` is what `folds` said."""
    return ["SUMS"] * ("+" in all_.values()) + ["!HALVES"] * narrow(turn) + ["UNSTEADY"] * (not steady(turn))


class Rows:
    """A part of Body."""
    def wrapped(self, op, t, x, y, at=None):
        """What does not fit is dropped. In C only words without a sign do that, and only if they are not smaller than an int."""
        wide = "u64" if BITS[t] == 64 else "u32"
        return f"wrap_text_{t}({x}, {y})" if op == "<<%" else self.round_trip(op, t, x, y, at) or f"(({t})(({wide}){x} {op[0]} ({wide}){y}))"

    def barrier(self, s, t):
        """What stands first in each turn of a block that the checker has printed for `fast NAME 64: pass`. The block only asks if a turn would leave the loop, so none does there."""
        from own import Beyond, turn_of
        try:
            turn = turn_of(self, s, t)
            all_ = None if any(not turn.flat(c.t) for c in turn.cells.values()) or turn.partly else folds(turn)
        except (Beyond, Wrong, LookupError, TypeError, ValueError, AttributeError):      # if the program is wrong, who compiles the loop says so
            all_ = None
        when = " && ".join(right_with(turn, all_)) if all_ is not None else ""
        return "JUMP;" if all_ is None else when and f"if (!({when})) JUMP;"

    def each_turn(self, s):
        """What comes first in each turn."""
        self.put("JUMP;")
        self.kept(s[-1])
