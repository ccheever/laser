"""What a value was made of, and whether that is still there: the lower half of holds.py. LLP 0068.028.000."""
import re

from adds import shown
from generic import said
from names import PLACES, nodes
from program import BITS

NONE = frozenset()
CASTS = ("u8", "u16", "u32", "u64", "i8", "i16", "i32", "i64")
MANY = 12                                                   # a value that is one of more than these is something of its own
DEEP = 9                                                    # steps from one object to the next that are counted
MOST_AT_ONCE = 256                                          # bytes on the stack that one step can touch
FAR = 1 << 40                                               # a distance on the stack that nobody can count
REACH = 512                                                 # and how far a place can be behind another one, for somebody to know it. A function that calls itself could go on and on
SMALL = 1 << 16                                             # a word that is cut down to fewer bits than this is a number: a heap of references is larger


def wider(t, u):
    """Of what type is this, if one side is a `t` and the other a `u`? A number as it stands there has none."""
    return t if not u or t and BITS.get(t if isinstance(t, str) else "", 0) >= BITS.get(u if isinstance(u, str) else "", 0) else u


def at_no_line(e):
    """The same words, wherever they stand."""
    return tuple(at_no_line(x) if type(x) is tuple else x for i, x in enumerate(e) if i != 1)


def no(cond):
    """That this is not so."""
    return cond and (cond[2] if cond[:2] == ("un", "!") else ("un", "!", cond))


def names_in(cond):
    return {x[1] for x in nodes(cond) if x[0] == "name"}


def meant(cond, by):
    """The same, asked with what a function is given."""
    return by.get(cond[1], cond) if cond[0] == "name" else tuple(meant(x, by) if type(x) is tuple else x for x in cond)


MORE = "more"
ANYWHERE = "k", -1, None                                    # a place on the stack, and nobody knows which one. With a number from 0 on: that one, or one above it
HIGH = "k", -2, None                                        # beside the others in a value: it can lie above the end of the stack. With a number: it is at most that place. With a name: if it isn't above the place
                                                            # that was handed over by that name, it isn't above the end
INDEX = "k", -2, "?"                                        # like HIGH, but somebody only counted from a place that was below the end, and nobody knows how far. Whoever reads there is believed until something is let go
FOREIGN = "", 0                                             # what is held begins somewhere, and nobody knows where: see `base`
ZERO = ("z",)                                               # it can also be a number: whoever holds something that is `a` or this doesn't hold `a` for sure


def somewhere(i):
    """The place that so and so many bytes behind the i-th are, and nobody knows how many. Behind one that was handed over it is not one that is new in here."""
    return ("k", i, None) if type(i) is str else ANYWHERE


def is_top(k):
    return k[0] == "k" and k[1] == -2


def places(v):
    """Those that somebody can count or not, without what says how far up they can lie."""
    return frozenset(k for k in v if k[0] == "k" and k[1] != -2)


def as_number(v):
    """What is said to be a number is no object, but it can be a place of the stack, and what is written there counts."""
    if isinstance(v, Parts):
        return Parts({x: as_number(y) for x, y in v.of.items()})
    return frozenset(k for k in v if k[0] == "k") if any(type(k[1]) is str or k[1] >= 0 or v.isdisjoint((HIGH, INDEX)) for k in places(v)) else NONE


class Parts(frozenset):
    """The value of something with several parts, and `of` says which part has what. Whoever puts it together with something else, or looks at it as a whole, has all that is in there."""
    def __new__(cls, of):
        new = super().__new__(cls, (a for v in of.values() for a in v))
        new.of = of
        return new

    def __reduce__(self):
        return Parts, (self.of,)

    def each(self):
        """Is it known of each part what it is?"""
        return all(len(v) < 2 for v in self.of.values())


def steps(way):
    return re.findall(r"\.\w+|\[[^\]]*\]", way)


def under(way, ways):
    """Those that are this one or a part of it."""
    return [x for x in ways if x == way or x.startswith(way) and x[len(way):][:1] in (".", "[")]


def in_order(xs):
    """What is wrong is told once, for the first one that is met. These come from sets, which have another order each time."""
    xs = [*xs]
    return sorted(xs, key=repr) if len(xs) > 1 else xs


def apart(f, g):
    """Have these two places in one object surely nothing in common? Each is known by its first byte, by the one behind its last, and by how many bytes there are for each number of an object."""
    return bool(f and g and f[2] == g[2] and (f[1] <= g[0] or g[1] <= f[0]))


class Known:
    """What callers know of a function. All of it only grows from walk to walk, but for `puts`, which shrinks."""

    def __init__(self):
        self.collects = None                                # where, and by whom
        self.needs = {}                                     # what the caller has to hold while it runs, and why
        self.uses, self.loses, self.fails, self.into = set(), set(), set(), set()      # what it looks at. What nobody held at some time, if it ends well, and if it fails. And places of the stack
        self.gives, self.outs, self.puts, self.far, self.when = {}, {}, None, {}, {}      # for each part of what it gives, what that can be. `when`: what is true wherever a place of the stack is asked for
        self.whence, self.writes, self.wrote = set(), set(), set()             # out of whose memory it gives something, how many steps from there, and into whose it writes, and which field
        self.left = set()                                   # does it leave something on the stack: "" if it ends well, and "or" if it fails
        self.ends = set()                                   # the place that it was given and where the stack ends when it comes back, how far above that, or None
        self.order = set()                                  # pairs of places that it was given: the first one must not lie above the second
        self.drops = set()                                  # to which places that it was given it lets go
        self.reads = set()                                  # at which of them it looks
        self.rests = set()                                  # and at which of them it counts on it that something is held there
        self.odd = False                                    # it holds things, and puts down something else, too, or in another order

    def key(self):
        return (self.collects is not None, frozenset(self.needs), frozenset(self.uses), frozenset(self.loses), frozenset(self.fails), frozenset(self.into), frozenset(self.drops), frozenset(self.order), frozenset(self.rests), frozenset(self.reads), frozenset(self.ends), self.odd, frozenset(self.gives.items()), frozenset(self.outs.items()), frozenset(self.left),
                self.puts, frozenset(self.far.items()), frozenset(self.when.items()), frozenset(self.whence), frozenset(self.writes), frozenset(self.wrote))


    def beside(self, o):
        """The same function, looked at once more with some of what it is given as something else. Either can be so."""
        k = Known()
        for x in ("uses", "loses", "fails", "into", "whence", "writes", "wrote", "left", "order", "drops", "rests", "ends", "reads"):
            setattr(k, x, getattr(self, x) | getattr(o, x))
        k.collects, k.needs, k.odd, k.puts = self.collects or o.collects, {**o.needs, **self.needs}, self.odd or o.odd, (self.puts or NONE) & (o.puts or NONE)
        k.gives, k.outs = ({x: a.get(x, NONE) | b.get(x, NONE) for x in a.keys() | b.keys()} for a, b in ((self.gives, o.gives), (self.outs, o.outs)))
        k.far, k.when = {x: max(self.far.get(x, 0), o.far.get(x, 0)) for x in self.far.keys() | o.far.keys()}, {x: self.when.get(x, o.when.get(x)) & o.when.get(x, self.when.get(x)) for x in self.when.keys() | o.when.keys()}
        return k


NOTHING = Known()


class State:
    """What is known at one place: the values of the names, what is held, and of each value if it is `good` or `lost`, since when, and what it was made of if it is one of several.
    `maybe`: which places on the stack are only there if something is true, and what that is, or None, or MORE for any number of places. `via`: out of what a value was read, and which field, or None and that it is the same one.
    `past`: the last call that may collect, what was lost there, and the pasts before it, only for what is told. `base`: what is held in here begins where the stack ended at the start, or if it has let go of more than
    that, so many bytes behind a place that was handed over by this name, or `LOST` if nobody knows where."""
    __slots__ = "env", "held", "good", "lost", "slots", "places", "alts", "maybe", "via", "past", "base"

    def __init__(self, env, held=(), good=(), lost=None, slots=None, places=NONE, alts=None, maybe=None, via=None, past=None, base=None):
        self.env, self.held, self.good, self.lost, self.slots, self.places, self.alts, self.maybe, self.via, self.past, self.base = env, held, set(good), lost or {}, slots or {}, places, alts or {}, maybe or {}, via or {}, past, base

    def copy(self):
        return State(dict(self.env), self.held, self.good, dict(self.lost), dict(self.slots), self.places, dict(self.alts), dict(self.maybe), dict(self.via), self.past, self.base)

    def same(self, o):
        return (self.env == o.env and self.held == o.held and self.good == o.good and self.slots == o.slots and self.places == o.places and self.alts == o.alts and self.lost.keys() == o.lost.keys()
                and self.maybe == o.maybe and self.via == o.via and self.base == o.base)

    def over(self, k):
        """Does this place, one of those that somebody can count, lie above the end of the stack? Or can it, if nobody knows which of those before it are there? 2: it does."""
        _, i, off = k
        there = [n not in self.maybe for n in range(i, len(self.held))]
        if i + off // 8 > len(self.held):
            return 1 if MORE in self.maybe.values() else 2      # there can be more than one of these
        return off > 0 and sum(there) < off // 8

    def down_to(self, n, below, to):
        """Only the first n are still held, or somewhat more. What was a place above that is so many above the n-th now, if it was sure how many. `below`: this went below what was held at the start. `to`: to one of these
        places. Each other one that can lie above the end now gets HIGH. Gives what makes a new value of an old one, for those that wait elsewhere."""
        unsure, given = self.maybe, [k for k in to if type(k[1]) is str or k[1] < 0]

        def each(v):
            out = set()
            for k in v:
                if k[0] != "k" or k == HIGH:
                    out.add(k)
                elif k[1] == -2:
                    out.add(k if type(k[2]) is str or k[2] <= n and not below else HIGH)
                elif type(k[1]) is str:                     # handed over, so it lies below all that is held in here
                    out.add(k)
                    for g in given:
                        if None in (k[2], g[2]) or type(g[1]) is int or k[2] > (g[2] if g[1] == k[1] else 0) or g[2] < 0 and g[1] != k[1]:
                            out.add(HIGH)
                        elif g[1] != k[1]:
                            out.add(("k", -2, g[1]))
                elif k[1] <= n and not below:
                    out |= {k} if k[2] is not None or any(map(is_top, v)) else {k, HIGH}
                elif not below and k[2] is not None and not any(i in unsure for i in range(n, k[1])):
                    out.add(("k", n, (k[1] - n) * 8 + k[2]))
                else:
                    out |= {ANYWHERE if below else self.behind(k, n, unsure), HIGH}
            return frozenset(out)
        renewed = self.renew(each)
        if below:
            self.base = given[0][1:] if len(to) == 1 and given and type(given[0][1]) is str and given[0][2] is not None else FOREIGN
        self.held, self.maybe = (*map(renewed, self.held[:n]), *[NONE] * (n - len(self.held))), {i: c for i, c in unsure.items() if i < n}
        return renewed

    def renew(self, each):
        """Each value with a place in it as `each` says it."""
        renewed = lambda v: Parts({x: each(y) for x, y in v.of.items()}) if isinstance(v, Parts) else each(v) if any(k[0] == "k" for k in v) else v
        self.env, self.slots = {m: renewed(v) for m, v in self.env.items()}, {m: renewed(v) for m, v in self.slots.items()}
        return renewed

    def swallow(self, n):
        """Any number of things lie on top of the first n - 1, and what is held above that is some more of them. So a place that was somewhere above can lie among them now, but for the end itself."""
        end = ("k", len(self.held), 0) if len(self.held) > n else None

        def each(v):
            far = [k for k in v if k[0] == "k" and type(k[1]) is int and k[1] >= n and k != end]
            out = frozenset(v) - {*far, end} | ({("k", n, 0)} if end in v else NONE)
            return out | {("k", n - 1, None), *(HIGH if k[2] is None or self.over(k) else ("k", -2, n) for k in far if k[2] is not None or not any(map(is_top, v)))} if far else out
        renewed = self.renew(each)
        self.held, self.maybe = tuple(map(renewed, self.held[:n])), {i: c for i, c in self.maybe.items() if i < n}
        return renewed

    @staticmethod
    def behind(k, n, unsure):
        """The n-th place or one above it, if `k` is one of these. One before a place can lie further down, if nobody knows which of those between them are there."""
        _, i, off = k
        while (off or 0) < 0 and i > 0:
            i, off = i - 1, off + 8 * (i - 1 not in unsure)
        return ("k", min(i, n), None) if (off or 0) >= 0 else ANYWHERE

    def live(self, temps=()):
        """All values that somebody has here, and what they were made of."""
        todo = [a for v in (*self.env.values(), *self.held, *self.slots.values(), *temps) for a in v]
        out = set(todo)
        while todo:
            for x in self.alts.get(todo.pop(), ()):
                if x not in out:
                    out.add(x)
                    todo.append(x)
        return out

    def ends(self, v, real):
        """What these were made of, past all that is lost. What was read out of something is asked for that, so it stays. Of very many some are enough: somebody has to mend those first."""
        out, todo, seen = set(), list(v), set(v)
        while todo:
            x = todo.pop()
            if x in self.lost and x in self.alts and x not in self.via:
                more = self.alts[x] - seen
                seen |= more
                todo += more
            else:
                out.add(x)
        some = {x for x in out if x[0] not in "pkz" and x not in self.via}
        if len(some) > MANY:
            out -= set(sorted(some, key=lambda x: (not real(x), x not in self.lost, str(x)))[MANY:])
        return frozenset(out)

    def tidy(self, temps, real):
        """Without what nobody has any more, and of what is lost only where it comes from in the end. What is `real` can be named to somebody who has to hold it."""
        todo, alts = [a for v in (*self.env.values(), *self.held, *self.slots.values(), *temps) for a in v], {}
        while todo:
            a = todo.pop()
            if a in self.alts and a not in alts:
                alts[a] = (self.ends(self.alts[a], real) - {a} or frozenset([a])) if a in self.lost else self.alts[a]
                todo += alts[a]
        self.alts = alts
        live = self.live(temps)
        self.alts = {a: x for a, x in self.alts.items() if a in live}
        self.lost = {a: x for a, x in self.lost.items() if a in live or a[0] == "p"}
        self.good = {a for a in self.good if a in live or a[0] == "p"}
        todo, far = [a for a in live if a in self.via], set()
        while todo:
            a = todo.pop()
            if a not in far:
                far.add(a)
                todo += [x for x in self.via[a][0] if x in self.via]
        self.via = {a: x for a, x in self.via.items() if a in far}
        return self


class Traces:
    """One way through a function: `st` is what is known where it is right now."""

    # What a value was made of.
    def made(self, at, about, alts=None, by=False):
        """Something new."""
        n = self.count[at, about] = self.count.get((at, about), 0) + 1
        a, st = ("s", self.lined(at), about) if n == 1 else ("s", self.lined(at), about, n), self.st      # another one in the same line
        self.info[a] = at, about, by
        if a in self.fresh:                                 # the second one in this turn
            self.older(st, [a], self.temps)
            alts = alts and frozenset(("o", a) if x == a else x for x in alts)
        self.fresh[a] = True
        if alts:
            st.alts[a] = alts
            self.leads(a, alts)
            if not by:
                self.lies_below([a], {x: how for x, how in self.above(alts).items() if how[1]})
        if not by and (when := self.since(st, a, alts or ())):
            st.lost[a] = when
        else:
            st.good.add(a)
        return frozenset([a])

    def lined(self, at):
        """The line, and in an inline function a number for the line and the call, as that one can stand there several times."""
        return self.lines.setdefault((at, self.sites), -1 - len(self.lines)) if self.sites else at

    def leads(self, a, alts):
        """Is something in there that the caller brought along? Only that is of interest until everything is known of all functions."""
        if a not in self.brought and any(x[0] == "p" or x in self.brought for x in alts):
            self.brought |= {a, ("o", a), ("o", a, 2)}

    def since(self, st, a, v):
        """Where the first of these was lost, if any was. What the caller brought along is only lost if the caller doesn't hold it, so whoever uses `a` asks for that, and `a` itself is good."""
        for x in v:
            owes = {x[1]: st.lost[x]} if x[0] == "p" and x in st.lost else self.owes.get(x[1] if x[0] == "o" else x)
            if owes:
                mine = self.owes.get(a, {})
                self.owes[a] = {**owes, **mine, **{n: min(owes[n], mine[n]) for n in owes.keys() & mine.keys()}}
        return min((st.lost[x] for x in v if x in st.lost and x[0] != "p"), default=None)

    def asked(self, a, at, what):
        for n, when in self.owes.get(a[1] if a[0] == "o" else a, {}).items() if self.tells else ():
            self.tell(at, ("p", n), what, when)

    def told_of(self, a):
        return self.info[a[1] if a[0] == "o" else a]

    def objects(self, v):
        """What somebody has worked out with a reference is no reference any more, but whoever looks there looks into the same object."""
        seen = set()
        while todo := {a for a in v if self.is_sum(a) and a not in seen and a in self.st.alts}:
            seen |= todo
            v = frozenset(v) - todo | {y for a in todo for y in self.st.alts[a] if y not in seen}
        return v - {ZERO}

    def parts(self, a):
        """All that this was made of, and itself."""
        out, todo = {a}, [a]
        while todo:
            for x in self.st.alts.get(todo.pop(), ()):
                if x not in out and x != ZERO:
                    out.add(x)
                    todo.append(x)
        return out

    def older(self, st, those, temps=()):
        """From here on `those` can be made anew, so whoever has one of them has an older one. Two turns can meet under that name, and then nobody knows which of them is held."""
        live = st.live(temps)
        new = {a: ("o", a) for a in those if a in live}
        matters = [a for v in (*st.env.values(), *st.held, *st.slots.values(), *temps) for a in v]
        seen = set(matters)
        while matters:                                      # if somebody has something that is still there, nobody asks what it was made of
            a = matters.pop()
            more = st.alts.get(a, NONE) - seen if a in st.lost else ()
            seen.update(more)
            matters += more
        if aside := {old: (*old, 2) for old in new.values() if old in live and old not in seen}:
            self.aside(st, aside)
            live = {aside.get(a, a) for a in live}
        twice = {a for a in new.values() if a in live}
        change = lambda v: v if new.keys().isdisjoint(v) else Parts({w: change(x) for w, x in v.of.items()}) if isinstance(v, Parts) else frozenset(new.get(x, x) for x in v)
        if new:
            st.env = {n: change(v) for n, v in st.env.items()}
            st.held, st.slots = tuple(change(v) - twice for v in st.held), {k: change(v) - twice for k, v in st.slots.items()}
            st.alts = {k: change(v) for k, v in st.alts.items()}
            if temps:
                self.temps = tuple(map(change, temps))
        if st.via:
            these = {a: ("o", a) for a in those}
            twice = frozenset(these.values())
            st.via = {these.get(a, a): (frozenset(these.get(x, x) for x in v), *more) for a, (v, *more) in st.via.items() if a not in twice and twice.isdisjoint(v)}
        for a in those:
            old, alts, when = new.get(a), st.alts.pop(a, None), st.lost.pop(a, None)
            st.good.discard(a)
            if ("o", a) not in live:                        # nobody has one from before that
                st.alts.pop(("o", a), None), st.lost.pop(("o", a), None), st.good.discard(("o", a))
            if old:
                if alts:
                    st.alts[old] = alts | st.alts.get(old, NONE)
                if when:
                    st.lost[old] = min(when, st.lost.get(old, when))
                    st.good.discard(old)
                elif old not in st.lost:
                    st.good.add(old)

    def aside(self, st, far):
        """One of a turn before that is only what others may be gets another name, as whoever has that of the last turn has none of them. Nobody holds those by that name."""
        alts, st.alts = st.alts, {}
        for a, v in alts.items():
            st.alts[b] = frozenset(far.get(x, x) for x in v) | st.alts.get(b := far.get(a, a), NONE)
        for a, b in far.items():
            if a in st.lost:
                st.lost[b] = min(when := st.lost.pop(a), st.lost.get(b, when))
            elif a in st.good and b not in st.lost:
                st.good.add(b)
            st.good -= {a, b} if b in st.lost else {a}
        st.via = {a: x for a, x in st.via.items() if a not in far and far.keys().isdisjoint(x[0])}

    def leaves(self, a, good):
        """What this was made of in the end, but for what is `good`."""
        out, seen, todo = [], {a}, [a]
        while todo:
            x = todo.pop()
            if x[0] in "kz" or good(x):
                continue
            alts = self.st.alts.get(x)
            if not alts and (x[0] == "p" or not self.told_of(x)[2]):
                out.append(x)
            for y in alts or ():
                if y not in seen:
                    seen.add(y)
                    todo.append(y)
        return out

    def sure(self):
        """What is held right now."""
        st = self.st
        return frozenset().union(*st.held[:self.floor], *(st.slots.values() if self.floor is None else ()))

    def collect(self, at, whom, spared=NONE):
        """Here everything goes that nobody holds. `spared` is what is held in there."""
        if self.quiet:                                      # its author knows more
            return
        if self.k.collects is None:
            self.k.collects = at, whom
        self.age((at, whom), spared)

    def age(self, when, spared):
        st, sure = self.st, self.sure() | spared
        self.k.rests |= {i for (i, _), v in st.slots.items() if i not in self.k.rests and self.floor is None and not v.isdisjoint(st.good)}
        stays = {a for a in st.good if a in sure or a[0] == "k" or a[0] != "p" and a not in st.alts and self.told_of(a)[2]}
        rest, more = {a for a in st.good if a not in stays and a in st.alts}, True
        while more:                                         # nobody holds these, but whichever each of them is, that is held
            there = stays | rest | {ZERO}
            more = [a for a in rest if not st.alts[a] <= there]
            rest.difference_update(more)
        stays |= rest
        st.past = when, frozenset(st.good - stays), (st.past,)
        st.lost.update(dict.fromkeys(st.past[1], when))
        st.good = stays

    def besides(self, those, made, first, at, when):
        """What else may have collected since one of these was lost, on the ways that lead here. `first` is where the function begins in which that is told."""
        seen, todo = {}, [self.st.past]
        while todo and len(seen) < 500:
            if (x := todo.pop()) and id(x) not in seen:
                seen[id(x)] = x
                todo += x[2] if x[1].isdisjoint(those) else ()
        behind, more = set(), {i for i, x in seen.items() if not x[1].isdisjoint(those)}
        while more:
            behind |= more
            more = {i for i, x in seen.items() if i not in behind and any(id(y) in more for y in x[2])}
        return sorted({x for i in behind if (x := seen[i][0]) and first <= made < x[0] < at and x != when})      # where another function stands says nothing

    # What is wrong.
    def tell(self, at, a, what, when=None, of=None):
        """Somebody needs `a`, and nobody holds it. For what the caller brought along that is the caller's to do."""
        i, d, env, *its = self.told_of(a) if a[0] != "p" else (0,), self.d[2], self.st.env, self.types, self.shape
        first = self.d[1]
        if self.outside and not self.outside[5] <= i[0] <= self.outside[6]:      # an inline function was given that, so it is told where it is called
            at, d, env, *its, _, _, name = self.outside
            first = self.g.decls[d][1]                      # and not where the inline function begins, which may stand below
            what = f"{what} in {said(name)}"
        if a[0] == "p":
            old = self.k.needs.get(a[1])
            if not old or old[0] == at and (what, when or ()) < (old[1], old[2] or ()):
                self.k.needs[a[1]] = at, what, when
        else:
            # @ref LLP 0068.036.002#trial — a lost owner fact is different from one never stated
            ended = self.invalidated.get(a[1] if a[0] == "o" else a, ())
            if len(ended) == 1:                            # a walk-wide union can also contain writes on paths that returned
                site, (origin, owners) = next(iter(ended.items()))
                what = what, origin, site, owners          # the cache can move this declaration before the next report
            names = sorted((n for n in env if n[0] != " "), key=lambda n: bool(re.search(r"\.[A-Z]", n)))      # what a `match` has taken out of a sum has a better name
            name = next((n for has in (lambda x: x == a, lambda x: x[0] in "sj" and a in self.st.alts.get(x, ()) and not self.told_of(x)[2], lambda x: x == of) for n in names if any(map(has, env[n]))), None)
            key, kind = (i[0], i[1], a[0] == "o", (*(a[1] if a[0] == "o" else a), 1)[3] if i[2:] and (a[1] if a[0] == "o" else a)[0] == "s" else 1), (d, name, self.kind(name, *its), its[0].get(re.split(r"[.[]", name or i[1])[0]))
            for w in self.besides({a, of}, i[0], first, at, when) if when and key not in self.told else ():
                self.told[(*key, w)] = (at, what, w, *kind)
            self.told.setdefault(key, (at, what, when, *kind))

    def asks(self, a):
        """Has anybody to know what this was made of? In a loop only the last turn tells, because only that one has seen all the others."""
        if not self.tells or a[0] in "kz":
            return False
        return a[0] == "p" or a in self.brought or a not in self.said       # once is enough

    def use(self, v, at, what):
        """Somebody looks at this, so it has to be there still."""
        lost = self.st.lost
        for a in v:
            self.k.uses |= {x[1] for x in self.parts(a) if x[0] == "p"}
            self.asked(a, at, what)
        for a in in_order(a for a in v if a in lost and self.asks(a)):
            for x in in_order(self.leaves(a, lambda x: x not in lost) or self.leaves(a, lambda x: False)):
                self.tell(at, x, what, lost.get(x, lost[a]), a)
                self.said.add(a)

    def need(self, v, at, what):
        """This has to be held while something runs that begins now."""
        sure = self.sure()
        for a in v if not self.quiet else ():
            self.asked(a, at, what)
        for a in in_order(a for a in v if a not in sure and (a not in self.st.lost or a in self.brought) and self.asks(a)) if not self.quiet else ():
            for x in in_order(self.leaves(a, lambda x: x in sure)):
                if a not in self.st.lost or x not in self.st.lost:       # if one that the caller brought is lost, another one that this can be is still there
                    self.tell(at, x, what)
                    self.said.add(a)

    # Where ways meet.
    def join(self, a, b, which=0, cond=None):
        """The two states as one. `cond` is true where `a` comes from, and false in `b`, if anybody can say that. `which` is another one for each time that ways meet in the same line, and "head" for the head of a loop, where `b` is what comes back from the last turn."""
        if a is None or b is None:
            return a or b
        if which == "head" and len(b.held) > len(a.held) and MORE in (a.maybe.get(len(a.held) - 1), b.maybe.get(len(a.held) - 1)):       # each turn may leave some more behind
            renewed = (b := b.copy()).swallow(len(a.held))
            self.temps = tuple(v if (w := renewed(v)) == v else w | v for v in self.temps)
        here, env, new, names = self.lined(self.here), {}, {}, [n for n in a.env if n in b.env]
        if which != "head" and (again := [m for n in names if a.env[n] != b.env[n] and (m := ("j", here, n, which)) in self.fresh]):
            for st in (a, b):
                self.older(st, again, self.temps if st is self.st else ())
        for n in names:
            x, y = a.env[n], b.env[n]
            m = "j", here, n, which
            if x == y or which == "head" and x == {m} and y == {("o", m)} and n in self.stayed:
                env[n] = x
            elif any(k[0] == "k" for k in x | y) or not x and not y:
                env[n] = x | y | ({ANYWHERE} if any(k[0] == "k" for k in x) != any(k[0] == "k" for k in y) else NONE)      # that number can be a place, too
            else:
                self.info[m], self.fresh[m] = (self.here, n, False), True
                those = frozenset(k for v, st in ((x, a), (y, b)) for q in v or (ZERO,) for k in (st.alts[q] if q[0] == "j" and q[1:3] == m[1:3] and which != "head" else (q,)))      # arms one after the other
                new[m] = those - {m}, [w for w in (self.since(a, m, x), self.since(b, m, y)) if w]
                env[n] = frozenset([m])
        lost = {**a.lost, **{x: min(w, a.lost.get(x, w)) for x, w in b.lost.items()}}
        alts = {**a.alts, **{x: v | a.alts.get(x, v) for x, v in b.alts.items()}}
        made = set()
        for m, (those, got) in new.items():
            those, w = those | alts.get(m, NONE), ("w", *m[1:])
            made.add(m)
            if len(those) > MANY or w in those or w in self.many:       # too many once is too many for good, or a loop around this would go to and fro
                self.many.add(w)
                made.add(w)
                those = frozenset([w, *(x for x in those if x[0] == "p" or x in self.brought)])
                self.info[w], self.fresh[w] = self.info[m], True
            alts[m] = those
            self.lies_below([m], {x: how for x, how in self.above(those).items() if how[1]})
            self.leads(m, those)
            for x in {m, w} & made if got else ():
                lost[x] = min(*got, lost.get(x, got[0]))
        good = (a.good | b.good | made) - lost.keys()

        def both(x, y):
            if x == y:
                return x
            return next((env[n] for n in env if x and y and a.env[n] == x and b.env[n] == y and len(env[n]) == 1), NONE)       # each way held what n stands for there
        held = tuple(both(x, y) for x, y in zip(a.held, b.held)) + (NONE,) * abs(len(a.held) - len(b.held))
        maybe = {i: MORE if MORE in (a.maybe.get(i), b.maybe.get(i)) else a.maybe.get(i) if a.maybe.get(i) == b.maybe.get(i) else None for i in a.maybe.keys() | b.maybe.keys()}
        maybe.update((i, cond if len(a.held) > i and i not in a.maybe else None) for i in range(min(len(a.held), len(b.held)), len(held)) if maybe.get(i) != MORE)
        if which == "head" and len(b.held) > (n := len(a.held)) and maybe.get(n - 1) != MORE:       # each turn may leave some more behind
            held, maybe = (*held[:n], NONE), {**{i: c for i, c in maybe.items() if i < n}, n: MORE}
        elif which == "head":
            held, maybe = held[:n], {i: c for i, c in maybe.items() if i < n}
        if which == "head":
            far, end = lambda k: k[0] == "k" and type(k[1]) is int and (type(k[2]) is int and k[2] > n if k[1] == -2 else k[1] + max(k[2] or 0, 0) // 8 > n), ("k", -2, len(held))
            env = {m: frozenset(x for k in v for x in (((*[State.behind(k, n, b.maybe)] * (k[1] != -2), HIGH if k[1] != -2 and k[2] and any(k in st.env[m] and st.over(k) for st in (a, b)) else end)) if far(k) else (k,))) if any(map(far, v)) else v for m, v in env.items()}
        via = {k: x for k, x in a.via.items() if b.via.get(k, x) == x and (k in b.via or k not in b.good and k not in b.lost)}
        via.update((k, x) for k, x in b.via.items() if k not in a.via and k not in a.good and k not in a.lost)
        return State(env, held, good, lost, {k: both(a.slots[k], b.slots[k]) if k in a.slots and k in b.slots else NONE for k in a.slots.keys() | b.slots.keys() if k in a.slots and k in b.slots or not self.untouched(k, a.slots.get(k, b.slots.get(k)))}, a.places & b.places | {n for n in a.places ^ b.places if n in env}, alts, maybe, via, a.past if a.past is b.past else (None, NONE, (a.past, b.past)), a.base if a.base == b.base else FOREIGN)

    # An object holds what lies in it only as long as nobody writes something else there. So of each value is known how many steps it lies below others: at least, and at most.
    def above(self, v, steps=0):
        """What leads to these, and `steps` more."""
        out = {}
        for a in v:
            a = a[1] if a[0] == "o" else a
            for x, (lo, hi) in ((a, (0, 0)), *self.up.get(a, {}).items()) if a[0] not in "kz" else ():
                lo2, hi2 = out.get(x, (DEEP, 0))
                out[x] = min(lo + steps, lo2), min(max(hi + steps, hi2), DEEP)
        return out

    def lies_below(self, new, ups):
        """That is what leads to this new one."""
        for a in new:
            have = self.up.setdefault(a, {})
            for x, (lo, hi) in ups.items():
                lo2, hi2 = have.get(x, (DEEP, 0))
                if x != a:
                    have[x] = min(lo, lo2), max(hi, hi2)

    def is_below(self, a, b):
        """Does the way to this one lead through that one, whichever way it came here? Or is it the same?"""
        if a == b:
            return a[0] != "o"                              # of an earlier turn there can be several
        st = self.st
        return a[0] in "sjw" and any(of and all(self.is_below(x, b) for x in of if x != ZERO) for of in (st.via.get(a, ((),))[0], st.alts.get(a)))

    def only_in(self, b, a):
        """Does nobody have `b` but as one of those that `a` can be?"""
        st = self.st
        return not any(b in v for v in (*st.env.values(), *st.held, *st.slots.values(), *self.temps)) and not any(b in v for x, v in st.alts.items() if x != a)

    def spot(self, a):
        """The place where this was read: whose memory, and which bytes of it."""
        v, span, same = self.st.via.get(a, (NONE, None, False))
        return self.spot(next(iter(v))) if same and len(v) == 1 else (v, span)

    def written(self, at, v, steps=0, span=None):
        """Somebody writes into this, `steps` below it, so what only an object held that leads through there may have nobody now. What lies above that place stays, and so does what another field of
        the same object leads to."""
        ups = self.above(v, steps)
        for a, (lo, _) in ups.items():
            if a[0] == "p" and (a[1], lo, None) not in (known := self.k.writes):
                its = {x for x in known if x[:2] == (a[1], lo)}
                if v != {a} or not span or len(its | {(a[1], lo, span)}) > MANY:       # a function that calls itself for the next bytes would find more of them each time
                    known -= its
                    known.add((a[1], lo, None))
                else:
                    known.add((a[1], lo, span))
        st = self.st
        for b in [b for b in st.alts if b[0] in "so" and self.told_of(b)[2]]:
            have, near = self.up.get(b[1] if b[0] == "o" else b, {}), v if len(v) == 1 else ()
            if v and all(self.is_below(a, b) for a in v):
                continue
            if not (near and self.is_below(b, *near)):      # then only what lies between the two counts, and otherwise all that leads to both
                by = st.alts[b]
                near = by if len(by) == 1 and v and all(self.is_below(a, *by) for a in v) else ups
            if any(lo < have[x][1] for x, (lo, _) in ups.items() if x in have and x in near):
                if len(v) == 1 and b in st.alts.get(next(iter(v)), ()) and self.only_in(b, *v):      # either that is `b`, or nobody has `b`
                    continue
                whose, its = self.spot(b)
                if apart(span, its) and len(v) == 1 and v == whose and next(iter(v))[0] != "o":
                    continue
                x = ("w", *b[1:], "x")
                self.info[x], self.fresh[x] = (*self.told_of(b)[:2], False), True
                origin, about = self.told_of(b)[:2]
                owners = tuple(n for c in self.p.claims.get((origin, about.rstrip("*")), ()) if c[0] == "by" for n in c[3])
                self.invalidated.setdefault(x, {})[at] = origin, owners
                st.alts[b] = frozenset([x])
                if b in st.good:
                    st.good.add(x)

    # The stack of what is held.
    def hold(self, at, name, n, v, e, mode, t, have):
        self.use(v, at, "held only now")
        x = e
        while x[0] == "call" and x[2][-1] in ("u64", "u32") and x[3]:
            x = x[3][0]
        if v and t == "u64" and (have == "u32" or self.unmarked(e)):
            self.told.setdefault((at, "*bare" if have == "u32" else "*cast", False), (at, f"{said(name)} is given a u32 here, which has no mark of a reference, so no collector would take it for one", None, self.d[2], shown(x), None))
        held = NONE
        for w in v.of.values() if isinstance(v, Parts) else (v,):
            if not any(map(self.is_sum, w)):                     # that would be another place than the one that has to be held
                held |= self.one(at, f"{n} of {said(name)}", w)
        self.st.held = (*self.st.held, held)

    def unmarked(self, e):
        """Is this only a u32 in a wider word, so that it has no mark of a reference?"""
        while e[0] == "call" and e[2][-1] in ("u64", "u32") and e[3]:
            e = e[3][0]
            if self.what_type(e) == "u32":
                return True
        if e[0] == "bin" and e[2] in ("|", "^", "+", "+%"):
            return any(self.unmarked(x) and (c := self.const(y)) is not None and 0 <= c < 1 << 32 for x, y in (e[3:5], e[4:2:-1]))
        return e[0] == "name" and (self.d[2], e[2]) in self.bare

    def one(self, at, about, v):
        """One name for a value that is one of several, so that it is known again."""
        if len(v) < 2:
            return frozenset(v)
        refs = frozenset(a for a in v if a[0] != "k")
        if not refs:
            return self.vague(v)
        new = self.made(at, about, refs)
        old, env = self.st.alts.get(next(iter(new))), self.st.env
        for n, x in list(env.items()):
            if x == old:
                env[n] = new
        return new

    # Functions that are handed over.
    def handed_on(self, e):
        """Which function is handed over here, if somebody in here knows that."""
        n = e[2] if e[0] == "name" else None
        return self.handed.get(n) or (n if n not in self.st.env and n in self.g.decls else None)

    def gives_a_place(self, e):
        """Is this a function that gives back a place of the stack?"""
        n, p = self.handed_on(e), self.p
        return e[0] == "name" and e[2] in self.tops if n is None else n in p.marks or any(a[0] == "k" for a in self.what_it_gives(n))

    def gives_back(self, e):
        """Is this a function that gives back what it is given, or something that it has worked out with that? That can be a place, too."""
        n = self.handed_on(e)
        return e[0] == "name" and e[2] in self.backs if n is None else any(a[0] in ("p", "off") for a in self.what_it_gives(n))

    def what_it_gives(self, n):
        if n in self.p.place:
            self.calls.add((n, ()))
        return [a for v in self.p.known.get((n, ()), NOTHING).gives.values() for a in v]

    def never(self, e):
        """Is this a function that never collects, and needs nothing?"""
        n, p = self.handed_on(e), self.p
        if n is None:
            return e[0] == "name" and e[2] in self.calm
        if n in p.place:
            self.calls.add((n, ()))
            k = p.known.get((n, ()), NOTHING)
            return not k.collects and not k.needs
        return n in p.quiet

    # The end of the stack, and what lies above it.
    def vague(self, marks):
        """Any of these places, or something else."""
        return frozenset([ANYWHERE, *self.tops_of(marks)]) if marks else NONE

    def tops_of(self, v):
        """How far up can these places lie? What was handed over lies below all that is held in here."""
        end = "k", -2, len(self.st.held)
        for k in v:
            if is_top(k):
                yield k
            elif k[2] is not None:
                yield ("k", -2, 0 if type(k[1]) is str else k[1]) if k[2] <= 0 else HIGH if type(k[1]) is str or self.st.over(k) else end

    def counts(self, e):
        """Is this surely a number from 0 on that is small enough for `+%` with it to go up?"""
        return (self.most(e) or 0 if self.most(e) is not None else 1 << 64) < 1 << 62

    def most(self, e):
        """The largest number that this can be, or None if nobody knows, or if it can be one below 0."""
        if (c := self.const(e)) is not None:
            return c if c >= 0 else None
        if e[0] == "call" and e[2][0] == "name" and e[2][2] in ("u64", "u32") and len(e[3]) == 1:
            t, n = self.what_type(e[3][0]), self.most(e[3][0])
            return min((1 << BITS[t] - (t[0] == "i")) - 1 if isinstance(t, str) and t in BITS else 1 << 64, 1 << 64 if n is None else n)
        if e[0] != "bin":
            return None
        a, b, op = self.most(e[3]), self.most(e[4]), e[2].rstrip("%") or "%"
        if op in ("&", "%"):
            return min((x for x in (a, b) if x is not None), default=None)
        if None in (a, b):
            return None
        return a + b if op == "+" else a * b if op == "*" else a << min(b, 64) if op == "<<" else a if op in ("/", ">>") else (1 << max(a, b).bit_length()) - 1 if op in ("|", "^") else None

    def wild(self, e):
        """Can this go round, or is a number in there that no distance on a stack has? Then nobody knows if `+` with it goes up. The end of a stack is often cut to 32 bits."""
        return any(x[0] == "bin" and x[2] in ("-%", "<<%") or x[0] == "un" and x[2] in ("-", "~") or x[0] in ("num", "name") and (c := self.const(x)) is not None and not 0 <= c < 1 << 31 for x in nodes(e))

    def near(self, i, off):
        """A place on the stack, and if it lies before the i-th, then it is one of those that somebody has asked for before."""
        while off < 0 and type(i) is int and i > 0 and i - 1 not in self.st.maybe:
            i, off = i - 1, off + 8
        return ("k", i, off) if abs(off) <= REACH else somewhere(i) if off > 0 else ANYWHERE

    def away(self, v, by):
        """The places that are `by` bytes behind these, or before them. If nobody can count that, they can lie above the end."""
        out, up = set(), self.counted(v)
        for k in v:
            if is_top(k):
                out |= {k} if by <= 0 or k == INDEX else {*up} if INDEX in v and k != HIGH else {HIGH}
            else:
                got = somewhere(k[1]) if k[2] is None and by > 0 else ANYWHERE if k[2] is None else self.near(k[1], k[2] + by)
                fine = INDEX in v if k[2] is None else type(k[1]) is str or not self.st.over(k)
                out |= {got, *([] if got[2] is not None else self.tops_of([k]) if by <= 0 else up if fine else [HIGH])}
        return out

    def counted(self, v):
        """How far up a place can lie that somebody has counted from these, and nobody knows how far that was. From the end itself nobody gets to something that is there yet."""
        end = len(self.st.held)
        return [HIGH] if any(k[1] >= 0 and k[1] + k[2] // 8 >= end for k in places(v) if type(k[1]) is type(k[2]) is int) else [INDEX, ("k", -2, end)]

    def elsewhere(self, v):
        """What somebody works out with a place in another way than by so many bytes can be any place."""
        marks = [k for k in v if k[0] == "k" and k != INDEX]
        up = [HIGH] if any(type(k[2]) is not int if is_top(k) else k[2] is not None and type(k[1]) is int and k[1] >= 0 and self.st.over(k) for k in marks) else self.counted(v)
        return frozenset({ANYWHERE, *up} | {a for a in v if a[0] != "k"}) if marks or INDEX in v else v

    def height(self, v, given=True):
        """Does one of these places lie above all that is held? 1: it can, 2: it does. `given`: also one that is behind another one that was handed over."""
        out, there = 0, sum(n not in self.st.maybe for n in range(len(self.st.held)))
        for k in v:
            if is_top(k):
                out = max(out, k[2] is None or type(k[2]) is str and not (given and all(type(x[1]) is str and x[2] is not None and x[2] <= 0 for x in places(v))))
            elif k[0] == "k" and k[2] is not None:
                out = max(out, given and k[2] > there * 8 if type(k[1]) is str else k[1] >= 0 and self.st.over(k))
        return out

    def before(self, a, b):
        """Does none of these places lie above one of those? Of two that were handed over only the callers know that."""
        tops, order = [k[2] for k in a if is_top(k)], set()
        for x in places(a):
            for y in places(b):
                if type(y[1]) is int and y[1] < 0 or any(type(n) is not int for n in tops):
                    return False
                y = (*y[:2], y[2] or 0)                     # that one or one above it
                if x[2] is None:
                    ok = tops and type(y[1]) is int and y[2] >= 0 and max(tops) <= y[1]
                elif type(x[1]) is type(y[1]) is str and x[1] != y[1]:
                    ok = x[2] <= 0 <= y[2]
                    order.add((x[1], y[1]))
                else:
                    ok = type(y[1]) is int and y[2] >= 0 >= x[2] if type(x[1]) is str and x[1] != y[1] else type(x[1]) is type(y[1]) and x[1] <= y[1] and x[2] <= y[2]
                if not ok:
                    return False
        self.k.order |= order
        return bool(places(a) and places(b))

    def lowest(self, those):
        """Whoever is given these may let go down to there: how much is held after that, or None if no one of them is a place of the stack. Is it below all that is held in here, and is it one place for sure?"""
        those = [frozenset(k for k in v if not is_top(k)) for v in those]
        out, sure, below, st = None, len(those) == 1 and len(those[0]) == 1, False, self.st
        for v in those:
            marks = [a for a in v if a[0] == "k"]
            known = marks and len(marks) == len(v)          # otherwise nobody can see how far this goes back
            for _, i, off in marks if known else [ANYWHERE]:
                if type(i) is int and i >= 0 and (off is None or off >= 0):
                    n = 0 if off is None or any(j in st.maybe for j in range(i, i + off // 8)) else off // 8      # nobody knows which of them stay
                    sure = sure and off is not None and n == off // 8
                    out = i + n if out is None else min(i + n, out)
                else:                                       # what was handed over lies below all that is held in here
                    to = i if type(i) is str and off is not None and off >= 0 else None
                    self.k.into.add(to)
                    out, below, sure = 0, True, sure and to is not None
        if below:
            st.slots = {k: NONE for k in st.slots}
        return out, below, sure

    def rises(self, v):
        """Something is let go to one of these. Does that lie above all that is held, or can it?"""
        given = {k[1] for k in places(v) if type(k[1]) is str}
        self.k.drops |= given
        if any((k[2] or 0) % 8 for k in places(v)):
            self.told.setdefault((self.here, "*half", False), (self.here, "this lets go to the middle of something that is held: each takes 8 bytes. What is held after that lies across two places, and no collector sees its mark", None, self.d[2], None, None))
        if up := self.height(v):
            self.goes_up(up)
        else:
            self.k.order |= {(n, k[2]) for n in given for k in v if is_top(k) and type(k[2]) is str}

    def goes_up(self, up=1):
        self.told.setdefault((self.here, "*above", False), (self.here, up if type(up) is str else f"this {'goes' if up == 2 else 'may go'} up to a place above all that is held here. What was held there and let go counts as held again, and a collector would look at it, though it may be gone", None, self.d[2], None, None))

    def let_go(self, by):
        self.sink([frozenset().union(*(v for v, *_ in by.values()))], [a for v, a, *_ in by.values() if any(k[0] == "k" for k in v)])

    def sink(self, those, names=()):
        """Here it is let go, to what these names have, if it is a name."""
        for v in those:
            self.rises(v)
        to, below, sure = self.lowest(those)
        self.down(to, below, those)
        self.leaves_more(not sure)
        for n in map(self.key, names) if len(names) == 1 else ():       # that is where the stack ends now
            if n and self.st.env[n] and all(k[0] == "k" and type(k[1]) is int for k in self.st.env[n]):
                self.st.env[n] = frozenset([("k", len(self.st.held), 0)])
            else:                                                       # or it isn't above that at least, whatever else is
                self.lower(n)

    def down(self, to, below, those):
        """Only so many are still held. What waits somewhere can be a place, too."""
        renewed = self.st.down_to(to, below, frozenset(k if k[0] == "k" else ANYWHERE for v in those for k in (v or (ANYWHERE,)) if not is_top(k)))
        self.temps = tuple(map(renewed, self.temps))
        return renewed

    def key(self, e):
        """The name that stands there, or a field of one, as the state calls it."""
        while e and e[0] in ("edit", "shared"):
            e = e[2]
        n = e[2] if e and e[0] == "name" else f"{e[2][2]}.{e[3]}" if e and e[0] == "dot" and e[2][0] == "name" else None
        return n if n in self.st.env else None

    def lower(self, n):
        if n:
            self.st.env[n] = self.lowered(self.st.env[n])

    def lowered(self, v):
        """These places aren't above the end."""
        return frozenset(k for k in v if not is_top(k)) | {("k", -2, len(self.st.held))} if any(map(is_top, v)) else v

    def reads_at(self, at, v):
        """Something is read here. Can that lie above the end? What was only worked out with a place needn't be one."""
        self.k.reads |= {k[1] for k in places(v) if type(k[1]) is str}
        self.k.order |= {(k[1], a[2]) for k in places(v) if type(k[1]) is str for a in v if is_top(a) and type(a[2]) is str and a != INDEX and a[2] != k[1]}
        if HIGH in v:
            self.told.setdefault((at, "*place", False), (at, "this reads from a place of the stack that may lie above all that is held here. What was there before may be gone", None, self.d[2], None, None))

    def leaves_more(self, some):
        """It has left something on the stack, and nobody knows how much. `sank`: what comes back from there lies above that place. Gives what makes a new value of an old one, as `down_to` does."""
        st, renewed = self.st, lambda v: v
        if some and st.maybe.get(len(st.held) - 1) == MORE:
            renewed = st.swallow(len(st.held))
            self.temps = tuple(map(renewed, self.temps))
            self.sank = len(st.held) - 1 if self.sank in (None, len(st.held)) else self.sank
        elif some:
            st.maybe[len(st.held)] = MORE
            st.held = (*st.held, NONE)
        return renewed

    def slot(self, a):
        """What lies at this place of the stack."""
        st, (_, i, off) = self.st, self.found(a)
        if off is None or off < 0:
            return None
        if type(i) is str:
            self.reaches(a, 0)
            if st.base and st.base[0] != i:                 # that can lie above the end by now
                return None
            if (i, off) not in st.slots and not any(k is None and x != i for k, x in st.slots):
                st.slots[i, off] = got = self.made(self.d[1], f"what is held at {i}")
                self.read_at[next(iter(got))] = i, off
            elif not st.slots.get((i, off)):                # something else was written there, or may have been
                st.slots[i, off] = self.made(self.here, "what is held")
            return st.slots[i, off]
        self.reaches(("k", i, off), 0)
        those = self.there(i, off // 8)
        if len(those) == 1 and those[0] is not None and those[0] >= 0:
            i = those[0]
            if not st.held[i]:
                st.held = (*st.held[:i], self.made(self.here, "what is held"), *st.held[i + 1:])
            return st.held[i]

    def untouched(self, k, v):
        """Is this still what the caller had there? What isn't in `slots` is, unless something was written through a place with another name: (None, that name)."""
        return len(v) == 1 and self.read_at.get(next(iter(v))) == k

    def found(self, a):
        """This place, and if what is held in here begins there or below that, then so many above that."""
        base = self.st.base
        return ("k", 0, a[2] - base[1]) if base and a[1] == base[0] and a[2] is not None and a[2] >= base[1] else a

    def there(self, i, skip, more=()):
        """What the place that is so many above the i-th can be. Those that are only there on some ways don't always count. `more` is known besides. None: nobody has asked for it. -1: one of many."""
        out, st, knows, left = [], self.st, (*self.knows, *more), {skip}
        for k in range(i, len(st.held)):
            cond = st.maybe.get(k)
            if cond == MORE:
                out.append(-1)
                left = set(range(max(left) + 1))
                continue
            sure = k not in st.maybe or cond in knows and cond is not None
            can = sure or cond is None or no(cond) not in knows
            if can and 0 in left:
                out.append(k)
            left = {n - 1 for n in left if n and can} | (set() if sure else left)
            if not left:
                return out
        return [*out, None]

    def to_slots(self, v, off, what, more=(), size=8):
        """This is written to the place that is so far behind this one, or behind one of these. `size`: how many bytes, or None."""
        v = frozenset(a for a in v if not is_top(a))
        for a in v:
            if a[0] == "k" and (off is None or size is None or a[2] is None):
                self.to_slot(a, None, NONE, more)
            elif a[0] == "k":
                first = (a[2] + off) // 8 * 8 - a[2]        # it can reach into several places
                for at in range(first, off + min(size, MOST_AT_ONCE), 8):
                    self.to_slot(a, at, what if len(v) == 1 and size == 8 and first == off else NONE, more)
                if size > MOST_AT_ONCE:
                    self.to_slot(a, None, NONE, more)

    def to_slot(self, a, off, v, more=()):
        if off is not None:
            a, off = self.found((*a[:2], None if a[2] is None else a[2] + off)), 0
        st, (_, i, begins) = self.st, a
        if begins is None or off is None or not 0 <= begins <= REACH:       # nobody knows which one
            st.held = tuple(NONE for _ in st.held)
            st.slots = {**{k: NONE for k in st.slots}, (None, None): NONE}
            self.k.into.add(i if type(i) is str and begins is None else None)
            return
        v = NONE if any(map(self.is_sum, v)) else self.one(self.here, "what is held", v)
        self.reaches(a, off, more)
        if type(i) is str:                                  # it was handed over, and whoever did that has it on the stack
            self.k.wrote.add((i, begins + off))
            st.slots = {**{k: x if k[0] == i else NONE for k, x in st.slots.items()}, (None, i): NONE}       # two of them can be the same place
            if st.base and st.base[0] != i:                 # and if this has let go of more than it holds, it can be one of those that are held in here
                st.held, v = tuple(NONE for _ in st.held), NONE
            elif any(st.held):                              # those lie above it, if something is held there
                self.k.rests.add(i)
            st.slots[i, begins + off] = v
            return
        those = self.there(i, (begins + off) // 8, more)
        st.held = tuple(x if k not in those and (-1 not in those or st.maybe.get(k) != MORE) else v if len(those) == 1 else NONE for k, x in enumerate(st.held))

    def reaches(self, a, off, more=(), by=""):
        """Has somebody asked for this place of the stack? `by`: a function that is given it, and that counts on it that something is held there."""
        if by and type(a[1]) is str:
            self.k.rests.add(a[1])
        if by and (a[2] is None or type(a[1]) is int and None in self.there(a[1], (a[2] + off) // 8, more)):
            self.told.setdefault((self.here, "*rests", False), (self.here, f"{by} counts on what is held at the place that it is given, and nobody can tell if this one lies below the end. Give it one that `held()` gave right before something was held there", None, self.d[2], None, None))
        elif type(a[1]) is str:
            if a[2] is not None:
                self.k.far[a[1]] = max(self.k.far.get(a[1], 0), min(a[2] + off, REACH))
                sure = frozenset(c for c in (*self.around, *(self.knows if self.gave is None else ()), *more) if c and all(self.params.get(n) == "read" or n not in self.params and self.g.decls.get(n, " ")[0] == "const" for n in names_in(c)))
                self.k.when[a[1]] = self.k.when.get(a[1], sure) & sure
        elif a[2] is not None and None in self.there(a[1], (a[2] + off) // 8, more):
            self.told.setdefault((self.here, "*place", False), (self.here, "this is a place of the stack that nobody has asked for, or that was let go. The next one to hold something writes over it", None, self.d[2], None, None))

    # What stands where.
    def store(self, root, path, exact, v, op):
        """This goes to a part of a thing that has a name."""
        st, shape = self.st, self.shape.get(root)
        ways = under(path, shape) if shape else [""]
        if not ways:                                        # it is a part of something that isn't known in parts
            ways, exact = [x for x in shape if under(x, [path])], False
        exact = exact and op == "=" and (shape or not path)
        for x in ways:
            if exact:
                self.put(root + x, self.part(v, x[len(path):], self.here, root + x))
            else:
                self.put(root + x, self.maybe(st.env[root + x], v))
        for m in self.alias.get(root, ()) if v else ():
            for x in self.shape.get(m) or ("",):
                if m + x in st.env:
                    self.put(m + x, self.maybe(st.env[m + x], v))

    def maybe(self, a, b):
        """One of these two, and either of them can be a number."""
        return frozenset(a) | b | (NONE if a and b or not a and not b or any(k[0] == "k" for k in a or b) else {ZERO})

    def put(self, key, v):
        marks = [a for a in v if a[0] == "k"]
        self.st.env[key] = frozenset(v) if len(marks) == len(v) else self.one(self.here, key, v) | self.vague(marks)

    def write(self, e, v, op="=", of=None):
        """This goes to that place. `of`: how it is written."""
        while e[0] in ("edit", "shared"):
            e = e[2]
        if e[0] not in PLACES or (n := self.root(e)) is None:
            return
        if n in self.numbers and (e[0] == "name" or n not in self.st.places):
            v = as_number(v)
            if e[0] == "name" and n not in self.shape and n not in self.st.places:
                self.st.env[n] = v if op == "=" else self.st.env[n] | v
            elif n not in self.st.places and (v or op == "=") and (w := self.way(e)).root is not None:
                self.store(w.root, w.path, w.exact, v, op)
            return
        w, wordy = self.way(e), self.p.wordy
        if w.root is not None:
            if w.plain and w.exact and w.root + w.path in self.st.env and w.path:
                self.st.env[w.root + w.path] = as_number(v)
            elif wordy(w.t) and not w.plain:
                self.store(w.root, w.path, w.exact, v, op)
            return
        if not w.lies:
            return
        if w.own is not None:
            return self.to_cage(e, w, v, of)
        into = self.objects(w.v)
        self.use(into, e[1], "looked into")
        self.use(v, e[1], "stored")
        if not w.plain:                                     # also as bytes
            self.written(e[1], into, 0, w.span)
        self.to_slots(into, *(w.span and (w.span[0], v if op == "=" else NONE, (), w.span[1] - w.span[0]) or (None, NONE)))

    def to_cage(self, e, w, v, of=None):
        """This goes to a field of what holds everything."""
        p, name = self.p, self.d[2]
        if self.inside:
            return
        if any(under(w.own, [x]) for x in p.tops):          # that is as good as the function that lets go
            self.sink([v if w.own in p.tops else NONE], [of])
            return
        self.use(v, e[1], "stored")
        if p.wordy(w.t) and not w.plain and any(self.leaves(a, lambda x: self.is_sum(a) and x in self.owned) for a in v):      # a count goes on with what it was
            self.told.setdefault((e[1], "*place", False), (e[1], f"{shown(e)} gets something that no collector finds there, unless it looks into {shown(e)}, too. If it does, `held by {self.root(e)}` behind this says so", None, name, None, None))
