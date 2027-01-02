"""Who holds it? LLP 0068.028.000.

A program with a collector says once which function holds a reference, `holds x` beside `undone by drop(held)`. From then on each `u32` and `u64` is suspicious until it is seen to be a number.
What is used again after a call that may collect has to be held while that call runs, or somebody has to say who else keeps it alive. So what is forgotten is loud.

One walk goes through each function as it is written, and again through its callers until nothing changes. A value is known by the places where it was made. The words for that:

    ("p", n)        what the function was given as n
    ("s", at, x)    made at this place, in this turn
    ("j", at, n, i) one of several, where ways meet
    ("w", at, n, i) one of very many
    ("o", a)        that one, but of an earlier turn. There can be several of these
    ("o", a, 2)     and of a turn before that one, if that is only what others may be
    ("k", i, off)   a place on the stack of what is held: the i-th, and so many bytes behind it. For a parameter, i is its name

What authors say stands in no tree. The parser keeps it in `claimed`: see `held_by` and `named_plain` in syntax.py."""
import re
from collections import defaultdict
from heapq import heappop, heappush

from abreast import solved
from adds import shown
from generic import Given, home, meant_in, of_lanes, plainly, said
from generic import function as is_function
from insides import Insides
from kept import Asking
from lanes import gives as of_vector
from lawful import calls
from lists import MOVES
from names import PLACES, facts, nodes
from program import BITS, lanes, named, real, vec
from readings import written
from syntax import Wrong
from traces import ANYWHERE, CASTS, DEEP, FAR, HIGH, INDEX, MORE, NONE, NOTHING, REACH, SMALL, Known, Parts, State, Traces, ZERO, as_number, at_no_line, is_top, meant, names_in, no, places, somewhere, steps, under, wider


def again(by, renewed):
    """What a function was given, now that something was let go or left on the stack."""
    return {n: (renewed(v), *more) for n, (v, *more) in by.items()}


def part(d, claims):
    """What the whole program has to know of one declaration: what it is, what its author says in it, which records are made in there and as which ones memory is looked at, what C hands to it, and how large it is."""
    f = plainly(d)
    body = list(nodes(f[5])) if f[0] in ("fn", "pub") else ()
    makes = {x[2] for x in body if x[0] == "make"} | {x[3] for x in body if x[0] in ("let", "var")}
    return (str(d[0]), str(f[0]), tuple((c[0], (*c, None)[2]) for c in claims if c[0] in ("holds", "takes", "held", "quiet", "plain")), frozenset(str(x) for x in makes if isinstance(x, str)),
            frozenset(str(x[3]) for x in body if x[0] == "as" and isinstance(x[3], str)), tuple(str(n) for _, n, _ in d[3]) if d[0] == "pub" else (), len(body))


class Holds(Insides):
    """The whole program. `parts` has what `part` says of each declaration, and `old` what was found out about its functions the last time: see held.py."""

    def __init__(self, g, parts, old=None):
        self.g, self.parts, self.old, self.known, self.does, self.told, self.wrong = g, parts, old, {}, {}, {}, []
        self.holders, self.undo, self.marks, self.quiet, self.plain = {}, set(), set(), set(), set()
        for n, (kind, _, says, *_) in parts.items():
            xs = [x for what, x in says if what == "holds"]
            for what, x in says:
                if what in ("holds", "takes", "held") and x not in [m for _, m, _ in plainly(g.decls[n])[3]]:
                    raise Wrong(g.decls[n][1], f"{said(n)} says that {'C' if what == 'held' else 'it'} {'takes' if what == 'takes' else 'holds'} {x}, but it is given nothing called {x}")
            if kind in ("fn", "pub") and xs:
                back = facts(g.decls[n][5], "undone")
                if not back or not back[0][3]:
                    raise Wrong(g.decls[n][1], f"{said(n)} holds something, so it has to say how it lets go: `undone by drop(held)`")
                self.holders[n] = xs
                self.undo.add(back[0][2])
                self.marks.add(back[0][3])
            self.plain |= {(n, x) for what, x in says if what == "plain"}
            if any(what == "quiet" for what, _ in says):
                self.quiet.add(n)
        self.tops, self.memo = set(), {}                # the field of a cage that says how much is held, and what was worked out about types
        for n in self.marks:
            for s in nodes(plainly(g.decls[n])[5]) if n in g.decls else ():
                way, e = "", s[2] if s[0] == "return" else None
                while e and e[0] == "dot":
                    way, e = f".{e[3]}{way}", e[2]
                if way and e[0] == "name":
                    self.tops.add(way)
        self.claims, self.heard = defaultdict(list), set()  # what a line says of a name, for those functions that were looked at
        self.twice = set()                                  # and what stands there several times, and not each time with these words
        self.lines = set()                                  # where something is said of what a function is given
        whole = [t for n in self.holders for mode, _, t in g.decls[n][3] if mode == "edit"]
        self.cages, self.roots = self.within(NONE, whole), {self.type(t) for t in whole}
        if len(self.roots) > 1:
            a, b = [next(n for n in sorted(self.holders) if t in [self.type(x) for mode, _, x in g.decls[n][3] if mode == "edit"]) for t in sorted(self.roots, key=str)[:2]]
            raise Wrong(g.decls[max(a, b, key=lambda n: g.decls[n][1])][1], f"{said(a)} and {said(b)} hold things in two different places, and S can only follow one: that where the collector looks")
        self.elsewhere = {first for first, ds in g.keepers.items() for d in ds if d[2] == ("elsewhere",)}
        self.by_c = {first: {n: d[1] for d in ds for n in d[2] if d[2] != ("elsewhere",)} for first, ds in g.keepers.items()}
        self.views = frozenset().union(*(x[4] for x in parts.values())) - frozenset().union(*(x[3] for x in parts.values()))      # records that are only a way to look at memory

    def hear(self, name):
        """What the author of this function says in its lines."""
        if name not in self.heard:
            self.heard.add(name)
            for c in self.g.claimed.get(name, ()):
                if c[0] in ("by", "plain"):
                    what = c[2] if isinstance(c[2], (str, type(None))) else repr(c[2])
                    self.claims[c[1], what].append(c)
                    if what and what[0] == "(":
                        self.lines.add(c[1])
                        there = any(x[0] == "call" for x in nodes(c[2])) and sum(x == c[2] for x in nodes(plainly(self.g.decls[name])[5]))
                        if there > sum(x[2] == c[2] for x in self.g.claimed[name] if x[0] == c[0]):
                            self.twice.add((c[1], what))

    def leads(self, n, kinds=("fn", "pub")):
        """The functions that this one speaks of."""
        return {m for m in meant_in(self.g, named(self.g.decls[n])) if self.parts[m][1] in kinds} if n in self.parts else set()

    def noted(self, what, job):
        """Does it, and keeps in mind what it has asked for."""
        if self.old is None:
            return job()
        self.g.asking.append(Asking())
        try:
            return job()
        finally:
            self.old.asked[what] = self.g.asking.pop()

    def groups(self, names):
        """These functions and all that they lead to: what others call comes before them, and those that call each other come together."""
        out, open_, low, path, leads = [], {}, {}, [], self.leads_to
        for n in names:
            todo = [(n, None)] if n not in low else []
            while todo:
                n, rest = todo.pop()
                if rest is None:
                    if n in low:
                        continue
                    low[n] = open_[n] = len(low)
                    path.append(n)
                    leads[n] = self.old.leads(n) if self.old else None
                    if leads[n] is None:
                        leads[n] = self.noted((n, None), lambda: self.leads(n))
                    rest = sorted(leads[n], reverse=True)
                while rest and rest[-1] in low:
                    m = rest.pop()
                    if m in open_:
                        low[n] = min(low[n], low[m])
                if rest:
                    todo += [(n, rest), (rest[-1], None)]
                elif low[n] == open_[n]:
                    out.append(path[path.index(n):])
                    del path[-len(out[-1]):]
                    for m in out[-1]:
                        del open_[m]
        return out

    def run(self):
        """Tells what nobody holds: the place, and what to say. Functions that call each other are looked at together until nothing changes, and after all that they call."""
        parts, self.leads_to, self.place, self.together, self.seen = self.parts, {}, {}, [], set()
        if not self.holders:                                # nobody holds anything, so this isn't a program with a collector
            return
        mine = [n for n, x in parts.items() if x[0] in ("fn", "pub") and self.g.first[self.g.at_of(n) >> 16] not in self.elsewhere]
        groups = self.groups(mine)
        self.together = groups
        self.place, self.callers = {n: i for i, n in enumerate(n for group in groups for n in group)}, defaultdict(set)
        done = solved(self, groups) if not (self.old and self.old.ways) else ()
        for i, group in enumerate(groups):
            if i not in done and not (self.old and self.old.still(self, group)):
                self.solve([(n, ()) for n in group])
        roots = [n for n in self.place if parts[n][0] == "pub"] + sorted(self.place.keys() - {x for n in self.place for x in self.leads_to[n] if x != n})
        seen = set()
        for n in [*roots, *mine]:                           # first what somebody can call, and then what only calls itself
            todo = [(n, ())] if n in roots or n not in {m for m, _ in seen} else []
            while todo:
                way = todo.pop()
                if way not in seen:
                    seen.add(way)
                    todo += self.does[way][0]
        self.seen = seen
        mine = {*mine, *(n for n, _ in seen if parts[n][0] == "anyfn" and self.g.first[self.g.at_of(n) >> 16] not in self.elsewhere)}
        for way in sorted(w for w in seen if w[0] in mine):
            _, told, wrong = self.does[way]
            self.told = {**told, **self.told}
            self.wrong += wrong

    def solve(self, ways):
        """Looks at these until nothing changes, and at what they ask for. A function that is given a place of the stack is looked at by itself, so a way is a name and which parameters are given one."""
        self.known.update((way, Known()) for way in ways)
        todo, self.asked = sorted((self.place[n], n, slots) for n, slots in ways), []      # a heap: what others call comes first
        on = set(ways)
        while todo:
            way = heappop(todo)[1:]
            on.discard(way)
            k = self.known[way]
            before, w = k.key(), self.noted(way, lambda: Walk(self, way).go())
            self.does[way] = w.calls, w.told, w.wrong       # those of the last time count: by then everything was known
            for c in w.calls:
                self.callers[c].add(way)
            more = {*self.asked, *(self.callers[way] if k.key() != before else ())}
            if self.asked:                                  # it didn't know enough of these, so what it has found out may not be so
                self.known[way] = Known()
                more |= {way, *self.callers[way]}
            for c in more - on:
                heappush(todo, (self.place[c[0]], *c))
                on.add(c)
            self.asked = []

    def collects(self, name):
        """Where this one may collect, and by whom."""
        return next((k.collects for (n, _), k in self.known.items() if n == name and k.collects), None)


REF = 0xfffffff8                                            # the bits that a mask has to leave, or it isn't the same reference any more
LOST, FAR, TURNS = ("lost",), 1 << 60, 6
OWN = "types", "d", "loops", "gave", "withs", "alias", "shape", "goes", "spans", "fields", "numbers", "count", "sites", "calm", "tops", "backs", "handed", "numbered", "temps"       # what each function has for itself, also if it becomes a part of another one


class Endless(Exception):
    """What was called here never comes back."""


class Way:
    """To a place: a thing of its own, `root`, and the `path` from there, `exact` if that is one part of it. Or what the address in memory was made of, `v`, if it `lies` where others see it, too, and which
    `span` of bytes from there that is. Or a value that has no name, `v`."""
    __slots__ = "root", "path", "exact", "v", "t", "lies", "plain", "span", "own"

    def __init__(self, t, plain=False, root=None, path="", exact=True, v=NONE, lies=False, span=None, own=None):
        self.t, self.plain, self.root, self.path, self.exact, self.v, self.lies, self.span, self.own = t, plain, root, path, exact, v, lies, span, own


class Walk(Traces):
    """One function."""

    def __init__(self, p, way):
        name, slots = way
        self.calm, self.tops, self.backs, self.handed = *({n[:-1] for n in slots if n[-1] == x} for x in "!^~"), {}       # functions that were handed over: which never collect, which give a place of the stack or what they are given, and which they are
        d = plainly(p.g.decls[name])
        body = d[5]
        p.hear(name)
        self.p, self.g, self.d, self.k, self.info, self.calls = p, p.g, d, p.known[way], {}, set()
        self.body, self.told, self.wrong, self.puts = body, {}, [], None
        self.invalidated = {}                              # diagnostic provenance only; never changes the ownership facts
        self.types, self.params, self.loops, self.withs, self.temps, self.fresh, self.brought, self.tells, self.said, self.owes, self.up = {}, {n: mode for mode, n, _ in d[3]}, [], [], (), {}, set(), True, set(), {}, {}
        self.floor, self.sank, self.trying, self.fell, self.states, self.gave, self.here, self.alias, self.knows, self.around = None, None, False, None, [], None, d[1], {}, [], ()
        self.numbered = {}                                    # the numbers that an inline function was given
        self.sites, self.lines = (), {}                     # the calls of inline functions that this is in, and a number for each line in there: see `lined`
        self.count, self.numbers, self.read_at = {}, {n for _, n, _ in d[3] if (name, n) in p.plain}, {}       # how many of the same there are in a line, which names are only numbers, and what was read from which place that was handed over
        self.owned, self.many, self.bare = set(), set(), set()      # what was read from a field of the cage, where a name can be more than MANY, and which names are a u32 in a wider word
        self.shape, self.goes, self.spans, self.fields, self.sums, self.edits = {}, {}, {}, {}, {}, []      # the parts of a name, what a name for a place stands for, which field of what that is, and if it is the end of the stack
        self.quiet = name in p.quiet
        self.steady = {n for mode, n, _ in d[3] if mode == "read"}      # what has one value for as long as it has a name
        self.inside = name in p.holders or name in p.undo or name in p.marks       # is this one of those that hold things and let them go?
        self.st = State({})
        for mode, n, t in d[3]:
            t = p.type(t, d[1])
            if self.lent(t) and t[0] != "loan":
                self.bind(n, NONE if self.caged(t) else frozenset([("p", n)]), t, True)
                self.spans[n] = self.span(0, t) if not self.caged(t) else None
            else:
                self.bind(n, Parts({w: frozenset([("k", n + w, 0) if n + w in slots else ("p", n + w)]) for w, _ in p.ways_in(t)}), t, plain=n in self.numbers)
            if mode == "edit" and (not self.lent(t) or t[0] == "loan"):
                self.edits.append((n, t))
        self.count = {}
        self.st.good |= {a for v in self.st.env.values() for a in v if a[0] == "p"}
        cages = [n for mode, n, _ in d[3] if mode == "edit" and self.types[n] in p.roots]
        if len(cages) > 1:
            self.two_cages(d[1], *cages[:2])

    def two_cages(self, at, a, b):
        self.told[at, "*place", False] = at, f"{a} and {b} both hold things, and S can't tell which of them a collector looks at. So a function has only one of them", None, self.d[2], None, None

    def kind(self, n, types, shape):
        """What to hold, if this one gets lost: a reference that has to be marked first, or a list, or neither of these."""
        root = re.split(r"[.[]", n or "")[0]
        t = shape[root].get(n[len(root):]) if shape.get(root) else types.get(n)
        return t if t in ("u32", "u64") else "list" if isinstance(t, tuple) and t[0] in ("list", "loan", "array") else f"or {t[1]}" if isinstance(t, tuple) and t[0] == "or" and t[1] in ("u32", "u64") else None

    def caged(self, t):
        return isinstance(t, tuple) and t[0] == "struct" and t[1] in self.p.cages

    def lent(self, t):
        """Is a name of this type only another way to say where something lies?"""
        return isinstance(t, tuple) and (t[0] == "loan" or t[0] == "struct" and (t[1] in self.p.views or t[1] in self.p.cages))

    def go(self):
        self.block(self.body)
        if self.st:
            self.leave(self.d[1])
        self.k.puts = self.puts                             # not from walk to walk: the first one may not have known what others put there
        return self

    # Places.
    def way(self, e):
        k = e[0]
        if k == "name":
            n = e[2]
            if n not in self.st.env:
                return Way(self.constant(n), True)
            if n in self.st.places:
                return Way(self.types.get(n), v=self.st.env[n], lies=True, span=self.spans.get(n), own="" if self.caged(self.types.get(n)) else self.fields.get(n))
            root, path, exact = self.goes.get(n, (n, "", True))
            return Way(self.types.get(n), root=root, path=path, exact=exact)
        if k not in PLACES:
            v, t = self.value(e)
            return Way(t, v=v)
        w = self.way(e[2])
        t = w.t
        if k == "dot":
            if e[3] == "len" and (not t or t[0] in ("array", "loan", "list", "vec")):
                return Way("u32", True)
            d = self.g.decls.get(t[1], " ") if isinstance(t, tuple) and t[0] == "struct" else " "
            to = next((self.p.type(x, at) for n, at, x in d[3] if n == e[3]), None) if d[0] == "struct" else None
            self.on(w, f".{e[3]}", to, w.plain or d[0] == "struct" and self.p.is_plain(t[1], e[3]))
            w.own = None if w.own is None else f"{w.own}.{e[3]}"
            return w
        if k == "as":
            w.t = self.p.type(e[3], e[1])
            if w.lies:
                w.span = w.span and self.span(w.span[0], w.t, w.span[2]) or w.span
            elif w.root is None:
                w.v = frozenset(w.v)
            w.exact, w.own = False, None
            return w
        ends = [self.value(x)[0] for x in e[3:5 if k == "cut" else 4] if x is not None]
        to = t[1] if isinstance(t, tuple) and t[0] in ("array", "loan", "list", "vec") else None
        i = self.const(e[3]) if k == "at" else None
        if w.lies and ends and not w.v:                     # memory from here on
            w.v, off = self.based(ends[0])
            size, many = self.p.size(to), 1 if k == "at" else self.const(e[4]) if e[4] is not None and e[5] else None
            w.span = (off * size, off * size + size * many if many is not None else FAR, size) if size and (off == 0 or size == 1 and off is not None) else None
            w.t, w.plain, w.own = ("loan", to) if k == "cut" else to, w.plain, None if k == "cut" or not self.p.wordy(to) else w.own and f"{w.own}[*]"
            return w
        if w.lies and ends:
            w.v |= self.objects(ends[0])
        self.on(w, f"[{'*' if i is None or k == 'cut' else i}]", ("loan", to) if k == "cut" else to, w.plain)
        w.own = f"{w.own}[*]" if w.own and k == "at" and self.p.wordy(w.t) else None
        return w

    def span(self, lo, t, unit=1):
        size = self.p.size(t)
        return size and (lo, lo + size, unit)

    def based(self, v):
        """The object that somebody looks into, and how many bytes behind its start, if that is known."""
        off = 0
        while len(v) == 1 and (a := next(iter(v))) in self.sums and a in self.st.alts:
            off = off + self.sums[a] if None not in (off, self.sums[a]) else None
            v = self.st.alts[a]
        return self.objects(v), None if off is None or any(self.is_sum(a) for a in v) else (off + (1 << 31)) % (1 << 32) - (1 << 31)      # `+%` goes round

    def is_sum(self, a):
        return (a[1] if a[0] == "o" else a) in self.sums

    def on(self, w, step, t, plain):
        """One step further."""
        if w.lies and w.span and step != "[*]":
            its = self.p.bytes_of(w.t, step)
            w.span = its and (w.span[0] + its[0], w.span[0] + its[1], w.span[2])
        w.t, w.plain = t, plain
        if w.lies:
            pass
        elif step == "[*]":
            w.exact = False
            if w.root is None:
                w.v = frozenset(w.v)
        elif w.root is None:
            w.v = self.part(w.v, step, self.here, "a part of it") if isinstance(w.v, Parts) else w.v
        elif w.exact:
            w.path += step

    def constant(self, n):
        d = self.g.decls.get(n, " ")
        return self.p.type(d[3], d[1]) if d[0] == "const" and d[3] else None

    def part(self, v, way, at, about):
        """What this part of a value has in it. If nobody knows, it is one of all that is in there, and another one each time that somebody looks."""
        if isinstance(v, Parts):
            if way in v.of:
                return v.of[way]
            if those := under(way, v.of):
                return Parts({x[len(way):]: v.of[x] for x in those})
            v = next((x for w, x in v.of.items() if under(w, [way])), NONE)
        elif not way:
            return v
        return self.some(v, at, about)

    def one_of(self, v, at, about, more=NONE):
        marks = frozenset(a for a in v if a[0] == "k")
        return self.made(at, about, frozenset(v) - marks | more) | self.vague(marks) if v != marks else marks

    def some(self, v, at, about):
        """One part of these, and nobody knows which: it can also be one that is a number."""
        return self.one_of(v, at, about, {ZERO})

    def read(self, w, at, about):
        """What a name has there, or a part of what it has."""
        env, shape = self.st.env, self.shape.get(w.root)
        if shape is None:
            return env[w.root] if w.exact and not w.path else self.some(env[w.root], at, about)
        got = Parts({x: env[w.root + x] for x in shape})
        return self.part(got, w.path, at, about) if w.exact else self.some(frozenset(self.part(got, w.path, at, about)) if w.path else got, at, about)

    def whole(self, n):
        """All that a name has in it."""
        root, path, _ = self.goes.get(n, (n, "", True))
        return frozenset(a for x in under(root + path, self.st.env) for a in self.st.env[x])

    def looked_at(self, e, copied=False):
        """What stands at a place. `copied`: it gets a name of its own, also if it is something that is only lent otherwise."""
        root = e
        while root[0] in ("dot", "at", "cut", "as"):
            root = root[2]
        if root[0] == "name" and root[2] not in self.st.env and self.g.decls.get(root[2], " ")[0] == "enum":
            return NONE, ("enum", root[2])
        w = self.way(e)
        t, about = w.t, shown(e) if e[0] != "as" else shown(e[2])
        if w.own and w.own in self.p.tops and not self.inside:      # the place that the next one gets
            return frozenset([("k", len(self.st.held), 0)]), t
        if not w.lies:
            return (as_number(self.st.env.get(w.root + w.path, NONE)) if w.plain and w.root is not None and w.exact and w.path else NONE if w.plain or not self.p.wordy(t) else w.v if w.root is None else self.read(w, e[1], about)), t
        v = self.objects(w.v)
        self.use(v, e[1], "looked into")
        if self.lent(t) and (not copied or t[0] == "loan" or self.caged(t)):      # it is lent, and not copied
            if v and t[0] != "loan" and (not w.span or w.span[0]):
                v = self.one_of(v, e[1], about + "+")
                self.sums.update(dict.fromkeys(v, w.span and w.span[0]))
            return v, t
        if w.plain or not self.p.wordy(t):
            return NONE, t
        mark = [*places(v)]
        self.reads_at(e[1], v)
        if len(mark) == 1 and all(a[0] == "k" for a in v) and t == "u64" and (got := self.slot(mark[0])) is not None:
            return got, t
        out, ups = {}, self.above(v, 1)
        for x, _ in self.p.ways_in(t):
            out[x] = self.made(e[1], about + x)
            self.lies_below(out[x], ups)
            self.owned |= out[x] if w.own else NONE
            its = w.span and self.p.bytes_of(t, x)
            self.st.via[next(iter(out[x]))] = v, its and (w.span[0] + its[0], w.span[0] + its[1], w.span[2]), False
        return out[""] if "" in out else Parts(out), t

    v_name = v_dot = v_at = v_cut = v_as = looked_at

    # What is worked out: what it was made of, and its type if that is known.
    def value(self, e):
        return self.said_of(e, self.worked_out(e))

    def said_of(self, e, got):
        """The same with what its author says of it behind it, `held by t`."""
        return (self.says(e[1], what, got[0], e), got[1]) if e[1] in self.p.lines and (e[1], what := repr(e)) in self.p.claims else got

    def worked_out(self, e):
        k = getattr(self, "v_" + e[0], None)
        if k:
            return k(e)
        got = self.all([x for y in e[2:] for x in (y if type(y) is list else [y]) if type(x) is tuple and x and type(x[0]) is str])
        return frozenset().union(*(v for v, _ in got)), None

    def kept(self, e):
        """The same for something that gets a name or a place of its own."""
        return self.said_of(e, self.looked_at(e, True)) if e[0] in PLACES else self.value(e)

    def all(self, es, kept=False):
        """Several from left to right. What is done for a later one may collect, and the earlier ones wait."""
        keep, start = self.temps, len(self.temps)
        ts = []
        for x in es:
            v, t = self.kept(x) if kept else self.value(x)
            ts.append(t)
            self.temps = (*self.temps, v)
        got, self.temps = self.temps[start:], keep if len(self.temps) == start else self.temps[:start]
        return list(zip(got, ts))

    def v_num(self, e):
        return NONE, None

    v_real = v_num

    def v_size(self, e):
        return NONE, "u32"

    def v_str(self, e):
        return NONE, ("loan", "u8")

    def v_bool(self, e):
        return NONE, "bool"

    def const(self, e):
        if e[0] == "name" and e[2] in self.numbered:
            return self.numbered[e[2]]
        try:
            n = self.g.const(e, lambda n: n in self.st.env or None)
        except Wrong:
            return None
        if n is None and e[0] == "bin" and e[2] in ("+%", "-%", "*%") and None not in (ab := (self.const(e[3]), self.const(e[4]))):
            n = ab[0] + ab[1] if e[2] == "+%" else ab[0] - ab[1] if e[2] == "-%" else ab[0] * ab[1]
        return n if type(n) is int else None

    def v_un(self, e):
        v, t = self.value(e[3])
        return (NONE, "bool") if e[2] == "!" else (self.elsewhere(v), t)

    def v_bin(self, e, late=False):
        _, at, op, a, b = e
        if op in ("&&", "||"):                              # the second one may not be asked
            self.value(a)
            self.failed()
            start = self.st.copy()
            self.arm(b, False)
            self.st = self.join(self.st, start, op)
            return NONE, "bool"
        (x, t), (y, u) = self.all([b, a])[::-1] if late else self.all([a, b])
        u_, t = t, wider(t, u)
        if op in ("==", "!=", "<", ">", "<=", ">="):
            return NONE, "bool"
        if not self.p.wordy(t):
            return NONE, t
        n = self.const(b)
        if any(k[0] == "k" for k in x | y) and op not in ("+", "+%", "-", "-%"):
            c = self.const(b if x else a) if not (x and y) else None
            if op == "|" and c is not None and not c & 0xffffffff or op == "&" and c is not None and c & REF == REF:      # a mark, or all of it but a mark
                return frozenset(x) | y, t
            x, y = self.elsewhere(x), self.elsewhere(y)
        elif op[0] == "-" and any(k[0] == "k" for k in y):
            y = self.elsewhere(y)
        elif op == "&" and any(c is not None and 0 <= c < SMALL for c in (n, self.const(a))) or op == "%" and n is not None and n <= SMALL or op == ">>" and n is not None and 1 << max(BITS.get(t, 64) - n, 0) <= SMALL:
            return NONE, t
        if op in ("+", "+%", "-", "-%"):
            marks = x if any(k[0] == "k" for k in x) else y if op[0] == "+" and any(k[0] == "k" for k in y) else ()
            if marks:
                by, w = (b, u) if marks is x else (a, u_)
                c = self.const(by)
                big = c is not None and c >> 31 != 0
                c = c if not big else c - (1 << 64) if c >> 63 else c - (1 << 32) if c >> 31 == 1 and t == "u32" else None      # `+%` goes round
                small = c is not None or not big and not self.wild(by) and (op in "+-" or BITS.get(w, 64) < BITS.get(t, 64) or self.counts(by))
                those = frozenset(k for k in marks if k[0] == "k")
                got = frozenset(self.away(those, (FAR if c is None else c) * (1 if op[0] == "+" else -1))) if small else self.elsewhere(those)
                more = frozenset(k for k in x | y if k[0] != "k")
                if more:
                    more = self.one_of(more, at, shown(e) + "+")
                    self.sums.update(dict.fromkeys(more))
                return got | more, t
        v = frozenset(x) | y
        keeps = self.const(b if x else a) if op == "&" and not (x and y) else None
        if not v or op == "|" and not (x and y) or keeps is not None and keeps & REF == REF:
            return v, t
        got = self.one_of(v, at, shown(e) + "+")            # what somebody works out with a reference is another number
        c = self.const(b if x else a) if op[0] == "+" and not (x and y) or op[0] == "-" and x else None
        self.sums.update(dict.fromkeys(got, c if c is None or op[0] == "+" else -c))
        return got, t

    def arm(self, e, kept=True):
        """What this gives on a way of its own, and its type. Nothing is known behind it if nobody comes back from there."""
        have = self.withs[:], self.temps
        try:
            got = self.kept(e) if kept else self.value(e)
            self.failed()
            return got
        except Endless:
            (self.withs, self.temps), self.st, self.fell = have, None, None
            return NONE, None

    def v_pick(self, e):
        self.value(e[2])
        self.failed()
        start, cond = self.st.copy(), self.stays(e[2])
        a, t = self.arm(e[3])
        one, self.st = self.st, start
        b, u = self.arm(e[4])
        if not one and not self.st:
            raise Endless
        t = next((x for x in (t, u) if isinstance(x, tuple) and x[0] == "or"), None) or wider(t, u)
        return self.meeting([(a, one, shown(e[3])), (b, self.st, shown(e[4]))], e[1], f" {written(e[2])}", t, cond), t

    def meeting(self, ways, at, name, t=None, cond=None):
        """What each of these ways gives, the state it leaves, and what that is called. It is as if each had set a `name`: what happens on one is nothing to the others."""
        many, parts = any(isinstance(v, Parts) for v, _, _ in ways), {w: 0 for v, _, _ in ways if isinstance(v, Parts) for w in ([w for w, _ in self.p.ways_in(t)] if t else v.of)}
        end = None
        for i, (v, st, x) in enumerate(ways):
            if st is None:                                  # nobody comes back from there
                continue
            self.st = st
            st.env.update({name + w: self.part(v, w, at, x + w) for w in parts} if many else {name: v} if v is not None else {})
            end = self.join(end, st, i, cond)
        self.st = end
        got = {w: end.env.pop(name + w, NONE) for w in (parts if many else [""])}
        self.info.update((a, (self.info[a][0], ways[0][2], False)) for v in got.values() for a in v if a[0] == "j" and a[2][:1] == " ")
        return Parts(got) if many else got[""]

    def v_try(self, e):
        (v, t), states = self.attempt(lambda: self.value(e[2]))
        self.fails(states or [self.st.copy()])
        if not self.st:
            raise Endless
        return v, t[1] if isinstance(t, tuple) and t[0] == "or" else None

    def v_list(self, e):
        got = self.all(e[2], True)
        t = "array", next((t for _, t in got if t), None), len(got)
        ways = [x for x, _ in self.p.ways_in(t)] if t[1] else []
        if ways and ways != [""]:
            return Parts({f"[{i}]{x[len(w):]}": self.part(v, x[len(w):], e[1], x) for i, (v, _) in enumerate(got) for w in [f"[{i}]"] for x in under(w, ways)}), t
        return Parts({f"[{i}]": frozenset(v) for i, (v, _) in enumerate(got)}), t

    def v_make(self, e):
        d = self.g.decls.get(e[2], " ") if isinstance(e[2], str) else " "
        if d[0] in ("fn", "pub", "extern", "anyfn"):
            return self.call(e[1], [d], [("label", e[1], n, x) for n, x in e[3]])
        got, t = self.all([x for _, x in e[3]], True), self.p.type(e[2], e[1])
        by, ways = {n: v for (v, _), (n, _) in zip(got, e[3])}, self.p.ways_in(t)
        if [x for x, _ in ways] in ([], [""]):
            return frozenset(a for n, v in by.items() if not self.p.is_plain(e[2], n) for a in v), t
        return Parts({x: self.part(by.get(steps(x)[0][1:], NONE), x[len(steps(x)[0]):], e[1], x[1:]) for x, _ in ways}), t

    def v_label(self, e):
        return self.value(e[3])

    def v_edit(self, e):
        return self.value(e[2])

    v_shared = v_edit

    def v_every(self, e):
        return NONE, "bool"

    # Calls.
    def v_call(self, e):
        _, at, f, args = e
        g, dot, name = self.g, f[0] == "dot", f[-1]
        if name in self.st.env and type(name) is not Given and is_function(t := self.types.get(name)) and not (dot and self.is_case(f) or dot and self.of_its_own(f)):      # one that was handed over
            args = [("edit", at, f[2])] * dot + args
            if name in self.handed:
                return self.call(at, [g.decls[self.handed[name]]], args)
            if t[3:]:                                       # it can change something, so this becomes a part of whoever says which one it is, and is looked at there
                self.all([a[3] if a[0] == "label" else a for a in args])
                return NONE, self.p.type(t[2]) if t[2] is not None else None
            vs = frozenset().union(*(v for v, _ in self.all([a[3] if a[0] == "label" else a for a in args])))
            if any(self.caged(self.p.type(x)) for x in t[1]):       # so it can look at what stands there
                self.reads_at(at, vs)
                for a in places(vs):
                    self.reaches(a, 0)
            where = frozenset([ANYWHERE, HIGH]) if name in self.tops or name in self.backs and places(vs) else NONE      # it gives a place of the stack, and only whoever handed it over knows which one
            if name in self.calm:
                self.use(vs, at, f"given to {name}")        # what comes back can be that, or be read out of it, or stand at one of these places
                got = self.made(at, name) if places(vs) else self.made(at, name, vs, True)
                self.lies_below(got, {x: (a, DEEP) for x, (a, _) in self.above(vs).items()} if not places(vs) else {})
                return where or got, None
            self.need(vs, at, f"{name} may collect, and nobody knows what it needs")
            self.collect(at, name)
            return where or self.made(at, name), None
        if dot and (d := self.is_case(f)):                  # a case with its parts
            got, t = self.all([a[3] if a[0] == "label" else a for a in args], True), ("enum", f[2][2])
            names = next(([n for n, _ in fs] for case, fs, _ in d[3] if case == name), [])
            by, ways = {a[2] if a[0] == "label" else n: v for a, n, (v, _) in zip(args, names, got)}, self.p.ways_in(t)
            if ways != [("", t)]:
                return Parts({x: self.part(by.get(steps(x)[1][1:], NONE), "".join(steps(x)[2:]), at, x[1:]) if steps(x)[0] == "." + name else NONE for x, _ in ways}), t
            return frozenset(a for v in by.values() for a in v), t
        if dot:
            args = [("edit", at, f[2])] + args
            ds = [g.decls[n] for n in meant_in(g, ["." + name])]
            ds = [d for d in ds if plainly(d)[0] in ("fn", "pub", "extern")]
            if ds and self.of_its_own(f):
                ds = []
            if len(ds) > 1:
                t = self.what_type(f[2])
                near = [d for d in ds if t is not None and self.p.type(plainly(d)[3][0][2]) in (t, None)] if t is not None else []
                its = home(g, t[1]).called.get(name) if isinstance(t, tuple) and t[0] == "struct" and hasattr(home(g, t[1]), "called") else None
                ds = [g.decls[its]] if its in g.decls and any(d[2] == its for d in near) else near or ds
        else:
            ds = [g.decls[name]] if name in g.decls and plainly(g.decls[name])[0] in ("fn", "pub", "extern") else []
        if ds:
            return self.call(at, ds, args)
        if not dot and g.decls.get(name, " ")[0] == "struct":
            return self.v_make(("make", at, name, [(a[2], a[3]) for a in args if a[0] == "label"]))
        got = self.all([a[3] if a[0] == "label" else a for a in args], True)
        vs = frozenset().union(*(v for v, _ in got))
        if dot and self.of_its_own(f) and vec(t := got[0][1]):    # with its type, or else `x.low()` would be taken for a function of the program further on
            return vs, of_vector(t, name, [u for _, u in got[1:]])
        if dot and got:                                     # `xs.add(x)`: what is put in there is in there
            w = self.way(f[2]) if f[2][0] in PLACES else Way(None)
            if w.root is not None and self.p.wordy(w.t):
                self.store(w.root, w.path, False, as_number(vs) if w.root in self.numbers else vs, "|=")
            elif w.own is not None and vs:
                self.to_cage(f[2], w, vs)
            return self.one_of(vs, at, shown(f[2]) + "'s"), None
        if lanes(name):
            return vs, lanes(name)
        if name in CASTS:
            return (vs if name in ("u32", "u64") and got and not real(got[0][1]) else NONE), name
        if name in ("clear", "copy", "swap"):               # these write to where they are given
            for a, (v, t) in zip(args, got):
                self.wiped(at, a, v)
        if name == "min" and any(c is not None and 0 <= c < SMALL for c in map(self.const, args)):
            return self.elsewhere(frozenset(a for a in vs if a[0] == "k")), wider(got[0][1], got[-1][1])
        if name == "min" and all(v and all(a[0] == "k" for a in v) for v, _ in got) and not all(self.height(v) for v, _ in got):      # one of them isn't above the end, so this isn't either
            tops = min((frozenset(a for a in v if is_top(a) and type(a[2]) is str) for v, _ in got if not self.height(v)), key=len)      # of one that was handed over only the callers know that
            vs = frozenset(a for v, _ in got for a in places(v) if not self.height([a])) | (tops or {("k", -2, len(self.st.held))})
        elif name in ("min", "max") and len({any(a[0] == "k" for a in v) for v, _ in got}) > 1:
            vs = vs | {ANYWHERE, *[HIGH] * (name == "max")}      # a place or a number
        if name == "take" and args[0][0] == "edit":         # there it is empty now
            self.write(args[0], NONE)
        if name in ("bits", "min", "max", "take", "copy"):
            return got[0][0] if len(got) == 1 else vs, "u64" if name == "bits" else got[0][1] or got[-1][1]
        return (NONE, "f64") if name in ("f64", "f32", "of_bits") else (NONE, "bool") if name in ("fine", "guess", "alike", "is_nan", "is_finite") else (vs, None)

    def is_case(self, f):
        """The sum, if this is one of its cases."""
        return d if f[2][0] == "name" and f[2][2] not in self.st.env and (d := self.g.decls.get(f[2][2], " "))[0] == "enum" else None

    def of_its_own(self, f):
        """What S itself has for lists and vectors comes before what the program calls the same."""
        t = (f[3] in MOVES or f[3] in of_lanes()) and self.what_type(f[2])
        return t and (vec(t) if f[3] in of_lanes() else t[0] == "list")

    def what_type(self, e):
        """The type of a place, without a look at what stands there."""
        keep = self.st, self.temps, self.k.uses, dict(self.fresh), self.tells
        self.st, self.tells = self.st.copy(), False
        t = self.way(e).t if e[0] in PLACES else self.value(e)[1]
        self.st, self.temps, self.k.uses, self.fresh, self.tells = keep
        return t

    def root(self, e):
        while e[0] in ("dot", "at", "cut", "as", "edit", "shared"):
            e = e[2]
        return e[2] if e[0] == "name" and e[2] in self.st.env else None

    def there_now(self, e):
        """What stands in a place that is lent to somebody, once all that comes after it in the line is done. The way there was gone before that, so nothing on it is done again."""
        known = lambda x: x if not isinstance(x, tuple) or not x or x[0] not in PLACES else (*x[:2], known(x[2]), *(("real", x[1], 0.5) if isinstance(i, tuple) and calls(i) else i for i in x[3:])) if x[0] != "name" else x
        e = known(e[2])
        return self.value(e)[0] if e[0] in PLACES and not self.way(e).lies else None

    def call(self, at, ds, args):
        """One of these is called, and most often there is only one."""
        bare = [a[3] if a[0] == "label" else a for a in args]
        got = self.all(bare)
        now = [self.there_now(x) if x[0] == "edit" and any(map(calls, bare[i + 1:])) else None for i, x in enumerate(bare)]
        keep, self.temps = self.temps, (*self.temps, *(v if w is None else w for (v, _), w in zip(got, now)))
        start, out, ends, gives = self.st, NONE, None, None
        for d in ds:
            d = plainly(d)
            self.st = start.copy() if ds[1:] else start
            names = [n for _, n, _ in d[3]]
            by = {}
            for i, a in enumerate(args):
                n = a[2] if a[0] == "label" else names[i] if i < len(names) else None
                if n not in names:                          # one too many, and others say so
                    continue
                mode, t = next(((mode, t) for mode, m, t in d[3] if m == n), ("read", None))
                by[n] = self.temps[len(keep) + i], bare[i], mode, self.p.type(t, d[1]), got[i][1]
            v, gives = self.called(at, d, by)
            if ds[1:]:
                self.failed()
            out, ends = v if not ds[1:] else out | v, self.join(ends, self.st) if ends else self.st
        self.st, self.temps = ends, self.temps[:len(keep)]
        return out, gives

    def by_parts(self, at, d, by):
        """What a function is given, each part of it by its own name, as it is called in there."""
        out = {}
        for n, (v, a, mode, t, have) in by.items():
            ways = [] if self.lent(t) and t[0] != "loan" else self.p.ways_in(t)
            if ways in ([], [("", t)]):
                out[n] = v, a, mode, t, have
            for x, to in ways if ways != [("", t)] else ():
                w = a
                while w[0] in ("edit", "shared"):
                    w = w[2]
                for step in steps(x):
                    w = ("dot", at, w, step[1:]) if step[0] == "." else ("at", at, w, ("num", at, int(step[1:-1])))
                out[n + x] = self.part(v, x, at, f"{shown(a) if a[0] in PLACES else n}{x}"), w, mode, to, None
        return out

    def back(self, at, about, what, atoms, by, gone=NONE):
        """What comes back from a function: things of the caller's own, something that one of these leads to, something that was worked out with one, or something new. `what`: which part of it that is.
        `gone`: what may have been lost in there, if nobody held it."""
        st, out = self.st, set()
        for old in (True, False):                           # what is as it was given, and then what was good when it was given back, whatever became of it here
            of = {"p": NONE, "led": NONE, "off": NONE}
            mine = [a for a in atoms if a[0] in of and (a[1] in gone) == old] if old else [a for a in atoms if a[0] not in of or a[1] not in gone]
            for a in mine:
                if a[0] == "k" and type(a[1]) is int:       # a place that was the first one in there comes next here
                    got = a if is_top(a) else ANYWHERE if a[1] < 0 or (a[2] or 0) < 0 or self.sank == -1 else ("k", self.sank, None) if self.sank is not None else ("k", self.first, None if a[1] or a[2] else a[2])
                    out |= {got} if got[2] is not None or is_top(got) else {got, ("k", -2, len(st.held))}
                elif a[0] == "k":
                    out |= self.away([x for x in by.get(a[1], (NONE,))[0] if x[0] == "k"], FAR if a[2] is None else a[2])
                elif a[0] == "at":
                    of["p"] |= self.stood[a]
                elif a[0] in of and a[1] in by:
                    of[a[0]] |= frozenset(by[a[1]][0])
            tag = "~" * old
            new = self.made(at, about + tag + " ", of["led"], True) if any(a[0] == "led" for a in mine) else NONE
            if ("fresh",) in mine:
                new |= self.made(at, about)
            if off := of["off"] | (self.made(at, about + ",") if ("off", "*") in mine else NONE):
                got = self.made(at, about + tag + "'", off)
                self.sums.update(dict.fromkeys(got))
                new |= got
            for _, n, lo, hi in [w for w in self.whence if w[0] == what] if new else ():
                if n in by:
                    self.lies_below(new, {x: (a + lo, min(b + hi, DEEP)) for x, (a, b) in self.above(by[n][0]).items()})
            got = of["p"] | new
            if not old and self.gathers and got and not any(a[0] == "k" for a in got | out) and self.dead.isdisjoint(of["p"]):
                got = self.made(at, about + ".", frozenset(got))
                for a in got:
                    st.lost.pop(a, None)
                    self.owes.pop(a, None)
                    st.good.add(a)
            out |= got | ({ZERO} if of["p"] and (ZERO in atoms or any(a[0] == "p" and not by.get(a[1], (NONE,))[0] for a in mine)) else NONE)
        if LOST in atoms and not self.quiet:
            for a in (got := self.made(at, about + "-")):
                st.good.discard(a)
                st.lost[a] = at, self.name
            out |= got
        return frozenset(out)

    def called(self, at, d, by):
        name, p, st, gives = d[2], self.p, self.st, self.p.type(d[4], d[1]) if d[4] else None
        if name in p.marks:
            return frozenset([("k", len(st.held), 0)]), "u64"
        self.failed()                                       # one before it in this line
        self.dead = frozenset(st.lost)
        may = self.trying and d[4] and (gives is None or isinstance(gives, tuple) and gives[0] == "or")
        if name in p.holders or name in p.undo:
            way = name, ()
            if name in p.place:
                self.calls.add(way)
            gathers = name in p.place and p.known.get(way, NOTHING).collects
            if name in p.undo:
                self.let_go(by)
            if gathers:                                     # before it holds that, as far as anybody knows
                for n in by if name in p.holders else ():
                    self.need(by[n][0], at, f"{said(name)} needs {n} while it runs")
                self.collect(at, name)
            odd = name in p.holders and name in p.place and p.known.get(way, NOTHING).odd
            by = again(by, self.leaves_more(odd))          # there can be something else before that, and behind it
            for n in p.holders.get(name, ()):
                if n in by:
                    self.hold(at, name, n, *by[n])
            self.leaves_more(odd)
            return NONE, None
        if d[0] == "extern":
            return self.in_c(at, d, by, gives)
        if d[6:] == ("inline",) and any(is_function(t) or any(a[0] == "k" for a in v) for v, _, _, t, _ in by.values()):
            v = self.inlined(at, d, by)
            if may:
                self.states.append(self.st.copy())
            return (as_number(v) if (name, "") in p.plain else v) if p.wordy(gives) else NONE, gives
        by = self.by_parts(at, d, by)
        way = name, tuple(sorted([n for n, (v, _, _, t, have) in by.items() if (t or have) in ("u32", "u64") and any(a[0] == "k" for a in v)] + [n + x for n, (_, a, _, t, _) in by.items() if is_function(t) for x, so in zip("!^~", (self.never, self.gives_a_place, self.gives_back)) if so(a)]))
        refs = name, tuple(n for n in way[1] if n not in by or not any(a[0] != "k" and a != ZERO for a in by[n][0]))      # what can be a place and a reference is looked at as both
        for w in {way, refs} if name in p.place else ():
            self.calls.add(w)
            if w not in p.known:
                p.known[w] = Known()
                p.asked.append(w)
        k = p.known.get(way) or Known()                     # or it is no function of its own yet
        k = k.beside(p.known[refs]) if refs != way and refs in p.known else k
        self.stood = {a: frozenset().union(*(self.slot(self.near(x[1], x[2] + a[2])) or self.made(at, f"what is held at {a[1]}") if x[0] == "k" and x[2] is not None else self.made(at, f"what is held at {a[1]}") for x in by.get(a[1], (NONE,))[0] if not is_top(x)))
                      for atoms in (*k.gives.values(), *k.outs.values()) for a in atoms if a[0] == "at"}
        for n in k.reads | k.rests:
            self.reads_at(at, by.get(n, (NONE,))[0])
        for n, (v, _, _, t, _) in by.items():
            if n in k.uses:
                self.use(v, at, f"given to {said(name)} as {n}")
        self.first = len(st.held)
        for n in tuple(k.drops):
            self.rises(by.get(n, (NONE,))[0])
        for a, b in sorted(k.order):
            if a in by and b in by and not self.before(by[a][0], by[b][0]):
                self.goes_up(f"{said(name)} lets go to {b} and still counts on {a}, and here {a} may lie above {b}. What was held there may be gone then")
        into = [by.get(n, (NONE,))[0] for n in k.into]
        self.floor, below, sunk = self.lowest(into)
        known = {m: at_no_line(x[1]) for m, x in by.items() if self.stays(x[1])} if k.when else {}
        sure = lambda n: [meant(c, known) for c in k.when.get(n, ()) if names_in(c) & by.keys() <= known.keys()]      # what is true wherever it asks for that place
        for n, off in tuple(k.far.items()):
            for a in places(by.get(n, (NONE,))[0]):
                self.reaches(a, off, sure(n), said(name) if n in k.rests else "")
        always = {(base, off) for base, off, _ in k.puts or ()}
        for base, off in tuple(k.wrote):                        # on some ways there is something else afterwards
            if (base, off) not in always:
                self.to_slots(by.get(base, (NONE,))[0], off, NONE, sure(base))
        for n in sorted(k.needs):                               # what is given twice is needed twice, and the first reason is the one that is told
            if n in by:
                self.need(by[n][0], at, f"{said(name)} needs {n} while it runs")
        if any(a[0] == "k" for n, (v, _, _, t, _) in by.items() if n not in way[1] and not self.caged(t) for a in v):      # in a list, say, and what is done with it nobody sees
            self.to_slot(ANYWHERE, None, NONE)
        for base, off, x in k.puts or ():
            if x in by:
                self.to_slots(by.get(base, (NONE,))[0], off, by[x][0], sure(base))
        for n, steps, span in tuple(k.writes):         # it can be this one itself that is called
            if n in by:
                v, off = self.based(by[n][0])
                self.written(at, v, steps, span and off is not None and (span[2] == 1 or not off) and (span[0] + off, span[1] + off, span[2]) or None)
        fell = self.fell = None
        if k.collects:
            keeps = lambda no: frozenset().union(*(v for n, (v, *_) in by.items() if n not in no and (len(v) == 1 or isinstance(v, Parts) and v.each())))
            good, bad = keeps(k.loses), keeps(k.fails)
            self.collect(at, name, good)
            fell = (at, name), bad
            if self.quiet:                                      # nor on the way on which it fails
                fell = None
            elif not may:
                self.age(*fell)
        self.sank = -1 if below else self.floor             # what comes back lies there or above that
        if self.floor is not None:
            only = [n for n in k.into if n in by and n in k.drops and all(m == n or (n, m) in k.order for m in k.into)]     # the one that lies below the others
            by = again(by, self.down(self.floor, below, into))
            by = again(by, self.leaves_more(not sunk or k.ends != {(n, 0) for n in k.into}))      # does it end there on each way? Else nobody knows what it holds after that
            for n in only:                                  # only now, or it would lie below what may have been left
                self.lower(self.key(by[n][1]))
                by[n] = self.lowered(by[n][0]), *by[n][1:]
            self.floor = None
        self.gathers, self.whence, self.name = k.collects, k.whence, name
        self.fell = (fell, k, at, name, by, self.first, st.copy(), self.dead) if may else None      # nothing of what it does if it ends well
        by = again(by, self.leaves_more("" in k.left or not may and "or" in k.left))
        self.results(at, name, k, by, (False,) if may else (False, True))
        if self.trying and k.collects:                      # and then something else in the line can fail
            self.states.append(st.copy())
        plain = (name, "") in p.plain
        if not p.wordy(gives) or plain and not any(k.gives.values()):
            return NONE, gives
        out = {}
        for x, _ in p.ways_in(gives):
            out[x] = (as_number if plain else frozenset)(self.back(at, said(name) + x, x, k.gives.get(x, NONE), by))
        return out[""] if "" in out else Parts(out), gives

    def wiped(self, at, e, v):
        """Something may write to this piece of memory, whatever stands there."""
        while e[0] in ("edit", "shared", "label"):
            e = e[3 if e[0] == "label" else 2]
        w = self.way(e) if e[0] in PLACES else None
        if w and w.lies and w.own is None and v:
            self.written(at, self.objects(v), 0, w.span)
            self.to_slots(self.objects(v), *(w.span and (w.span[0], NONE, (), w.span[1] - w.span[0]) or (None, NONE)))

    def results(self, at, name, k, by, ways):
        """What it has left in the places that it was given to change. `ways`: has it ended well, or failed, or nobody knows?"""
        known, keep, goes = name in self.p.place, self.temps, []
        for n, (_, a, mode, t, have) in by.items():
            if mode != "read" and t and t[0] == "loan":
                self.wiped(at, a, by[n][0])
            if mode == "read" or self.caged(t) or not self.p.wordy(t):
                continue
            if self.lent(t) and t[0] != "loan":             # that is memory, and `written` has told of it
                w = self.way(a) if a[0] in PLACES else None
                if w and w.root is not None:                # but here it is a thing of its own
                    self.store(w.root, w.path, w.exact, self.made(at, f"{n} of {said(name)}"), "|=")
                continue
            got = frozenset().union(*(k.outs.get((n, x), NONE) for x in ways)) if known else frozenset([("fresh",), *(("p", m) for m in by)])
            x = a[2] if a[0] == "edit" else a
            if x[0] == "name" and self.types.get(x[2], t) is None:
                self.types[x[2]] = t                        # it began with a number as it stands
            if got != {("p", n)} and (not known or any((n, x) in k.outs for x in ways)):
                goes.append((a, "=" if known and (t or have) in ("u32", "u64") else "|="))
                v = self.back(at, f"{n} of {said(name)}", n, got, by, (k.loses if False in ways else NONE) | (k.fails if True in ways else NONE))
                self.temps = (*self.temps, v)
        for i, (a, op) in enumerate(goes):                  # one of them can be how much is held
            self.write(a, self.temps[len(keep) + i], op)
        self.temps = self.temps[:len(keep)]

    def in_c(self, at, d, by, gives):
        """A function in C. What it says of itself is believed."""
        name, p, holds, takes = d[2], self.p, *({c[2] for c in self.g.claimed.get(d[2], ()) if c[0] == what} for what in ("holds", "takes"))      # what it takes is held only until it has used it
        mine = [(n, v) for n, (v, _, _, t, _) in by.items() if p.wordy(t) and not self.caged(t) and (name, n) not in p.plain]
        for n, v in mine:
            self.use(v, at, f"given to {said(name)}")
        if name not in p.quiet:
            for n, v in mine:
                if n not in holds | takes:
                    self.need(v, at, f"{said(name)} is given {n}, and may collect before it looks at that")
            self.collect(at, name, frozenset().union(*(v for n, v in mine if n in holds and (len(v) == 1 or isinstance(v, Parts) and v.each()))))
        for n, (v, a, mode, t, _) in by.items():
            if mode != "read":
                self.wiped(at, a, v)
            if mode != "read" and not self.caged(t) and p.wordy(t):
                got = {x: self.made(at, f"{n}{x} of {said(name)}") for x, _ in p.ways_in(t)} if (name, n) not in p.plain else {}
                self.write(a, got[""] if "" in got else Parts(got), "|=" if t is None or t[0] in ("loan", "list") else "=")
        if self.trying and name not in p.quiet:
            self.states.append(self.st.copy())
        if not p.wordy(gives) or (name, "") in p.plain:
            return NONE, gives
        out = {x: self.made(at, said(name) + x) for x, _ in p.ways_in(gives)}
        return out[""] if "" in out else Parts(out), gives

    def inlined(self, at, d, by):
        """What is given a place of the stack and becomes a part of whoever calls it is looked at in there."""
        if d[2] in self.within:
            raise Wrong(d[1], f"{d[2]} cannot become part of whoever calls it, because it {self.g.way_back(d)}")
        st, keep, self.within = self.st, [getattr(self, x) for x in OWN], (*self.within, d[2])
        ours = {n for n, (_, a, *_) in by.items() if (x := a[2] if a[0] == "edit" else a)[0] in PLACES and self.root(x) in st.env.keys() - st.places}
        maybe, knows, steady = st.maybe, self.knows, self.steady
        st.maybe = {i: c if c == MORE else ("was", i) for i, c in maybe.items()}       # its names mean something else in there
        around, self.around = self.around, self.around or knows
        self.knows, self.steady = [("was", i) for i, c in maybe.items() if c in knows and c], {n for mode, n, _ in d[3] if mode == "read"}
        outer, places = st.env, st.places
        self.temps = (*self.temps, *outer.values())
        n = self.count[at, d[2]] = self.count.get((at, d[2]), 0) + 1
        self.types, self.d, self.loops, self.gave, self.withs, self.alias, self.shape, self.goes, self.spans, self.fields, self.numbers, self.count, self.sites = {}, d, [], [], [], {}, {}, {}, {}, {}, set(), {}, (*self.sites, (at, d[2], n))
        given = {n: x for n, (_, a, _, t, _) in by.items() if is_function(t) and (x := self.handed_on(a))}
        self.calm, self.tops, self.backs, self.handed = *({n for n, (_, a, _, t, _) in by.items() if is_function(t) and so(a)} for so in (self.never, self.gives_a_place, self.gives_back)), given
        self.numbered = {n: c for n, (_, a, mode, *_) in by.items() if mode == "read" and (c := self.const(a)) is not None}
        st.env, st.places = {}, NONE
        outs = []
        for n, (v, a, mode, t, have) in by.items():
            t, lies = t or have, self.caged(t) or self.lent(t) and not isinstance(v, Parts) and n not in ours
            self.bind(n, v, t, lies, plain=(d[2], n) in self.p.plain)
            if mode == "edit" and not lies and self.p.wordy(t):
                outs.append((n, a, t))
        body, tries, outside, quiet = d[5], (self.trying, self.fell, self.states), self.outside, self.quiet      # only then all is known of it
        self.quiet = quiet or d[2] in self.p.quiet
        self.p.hear(d[2])
        self.trying, self.fell, self.states = False, None, []
        self.outside = outside or (at, keep[1][2], outer, keep[0], keep[6], d[1], max((x[1] for x in nodes(body) if type(x[1]) is int), default=d[1]), d[2])
        self.block(body)
        (self.trying, self.fell, self.states), self.outside, self.within, self.quiet = tries, outside, self.within[:-1], quiet
        if self.st:
            self.gave.append((None, self.st))
        self.st = None
        got = self.meeting([(v, one, said(d[2])) for v, one in self.gave], at, " gives") if self.gave else NONE
        if end := self.st:
            outs = [(a, Parts({x: end.env[n + x] for x in self.shape[n]}) if n in self.shape else end.env[n], t) for n, a, t in outs]
            low = [a for n, (_, a, mode, *_) in by.items() if mode == "read" and not any(is_top(k) and type(k[2]) is not int for k in end.env.get(n, (HIGH,)))]
        inner = self.temps
        *_, before = [setattr(self, x, v) or v for x, v in zip(OWN, keep)]
        if end:
            end.env, end.places = dict(zip(outer, inner[len(before):])), places
            for a in low:                                   # what it was given and let go to
                self.lower(self.key(a))
            end.maybe = {i: maybe[i] if c == ("was", i) else c if c == MORE else None for i, c in end.maybe.items()}      # what it knew of those that are new has names from in there
        self.temps, self.knows, self.steady, self.around = inner[:len(before)], knows, steady, around
        if not end:
            raise Endless
        for a, v, t in outs:
            self.write(a, v, "|=" if t is None or t[0] in ("loan", "list") else "=")
        return got

    def block(self, stmts):
        names = set(self.st.env)
        for s in stmts:
            if self.st is None:
                return
            keep, self.here, self.count = self.here, s[1], {}
            have = self.withs[:], self.temps
            try:
                getattr(self, "s_" + s[0], self.s_other)(s)
            except Endless:
                (self.withs, self.temps), self.st = have, None
            self.here = keep
        for n in set(self.st.env) - names if self.st else ():
            del self.st.env[n]
            self.st.places -= {n}

    def s_other(self, s):
        """`note`, `assert` and the like only look."""
        self.all([x for y in s[2:] for x in (y if type(y) is list else [y]) if type(x) is tuple and x and type(x[0]) is str])

    def s_nothing(self, s):
        pass

    s_needs = s_gives = s_keep = s_fails = s_pass = s_once = s_undone = s_ships = s_nothing

    def says(self, at, n, v, e):
        """What the author says of this value."""
        if (at, n) in self.p.twice:
            self.wrong.append((at, f"{shown(e)} stands several times in this line, and only one of them is said to be held. Give one a name first, in a line of its own"))
        for c in self.p.claims.get((at, n), ()) if v else ():
            if c[0] == "plain":
                return as_number(v)
            by = frozenset().union(*(self.whole(x) for x in c[3] if x in self.st.env))
            if any(a[0] == "k" for a in by):                # what lies there right now
                by = frozenset().union(*((self.slot(a) or self.made(at, "what is held")) if a[0] == "k" else {a} for a in by if not is_top(a)))
            for x in c[3]:
                if x not in self.st.env:
                    self.wrong.append((at, f"there is no {x} here that could hold this"))
                elif not self.whole(x) and x not in self.st.places:
                    self.wrong.append((at, f"nothing in {x} is an object, so it holds nothing"))
            of = {}
            for x, w in v.of.items() if isinstance(v, Parts) else (("", v),):
                got = of[x] = self.made(at, (shown(e) if (n or "")[:1] == "(" else n or "what is given back") + x + "*", by, True)      # with a name that nothing else has
                self.lies_below(got, {y: how for y, how in self.above(w).items() if how[1]})
                self.st.via[next(iter(got))] = w, None, True
            return of[""] if "" in of else Parts(of)
        return v

    def is_plain(self, at, n):
        """Does its author say that this name stands for a number?"""
        return any(c[0] == "plain" for c in self.p.claims.get((at, n), ()))

    def bind(self, n, v, t, lies=False, plain=False):
        """A name for this value, or if it `lies` in memory for that place, and then `v` is what its address was made of."""
        if n == "_":
            return
        st = self.st
        for x in self.shape.pop(n, ()):
            st.env.pop(n + x, None)
        for those in (self.alias.pop(n, None) and self.alias.values() or ()):
            those.discard(n)
        self.goes.pop(n, None), self.spans.pop(n, None), self.fields.pop(n, None)
        self.st.maybe = {i: None if c and c != MORE and n in names_in(c) else c for i, c in self.st.maybe.items()}       # another one may have been called the same
        self.types[n] = t
        (self.numbers.add if plain else self.numbers.discard)(n)
        v = as_number(v) if plain and not lies else v
        if lies:
            st.env[n], st.places = frozenset(v), st.places | {n}
            return
        if t in self.p.roots and self.gave is None and (other := next((m for m, u in self.types.items() if u in self.p.roots and m != n), None)):
            self.two_cages(self.here, other, n)
        st.places -= {n}
        ways = self.p.ways_in(t)
        if [x for x, _ in ways] in ([], [""]):
            st.env[n] = NONE
            if ways:
                self.put(n, v)
            return
        self.shape[n] = dict(ways)
        st.env[n] = NONE
        for x, _ in ways:
            st.env[n + x] = NONE
            self.put(n + x, self.part(v, x, self.here, n + x))

    def s_let(self, s):
        _, at, n, t, e, other = s
        if e is None or e[0] == "name" and e[2] == "unset" and "unset" not in self.st.env:
            return self.bind(n, NONE, self.p.type(t, at), plain=self.is_plain(at, n))
        before = self.st.copy() if other is not None else None
        (v, u), states = self.attempt(lambda: self.kept(e), other is not None)
        t = self.p.type(t, at) if t else u[1] if other is not None and isinstance(u, tuple) and u[0] == "or" else u
        if not self.st:
            self.types[n] = t
            return self.otherwise(before, states, other, n)
        (self.bare.add if s[0] == "let" and v and t == "u64" and self.unmarked(e) else self.bare.discard)((self.d[2], n))
        self.bind(n, self.says(at, n, v if self.p.wordy(t) else NONE, e), t, plain=self.is_plain(at, n))
        (self.steady.add if s[0] == "let" else self.steady.discard)(n)
        if other is not None:
            self.otherwise(before, states, other, n)

    s_var = s_let

    def otherwise(self, before, states, other, n=None):
        """What follows `else:`: something in the line has failed, before or after what it does."""
        good, has = self.st, self.st.env if self.st else ()
        for i, st in enumerate([good and good.copy(), *states]):
            before = self.join(before, st, -1 - i)
        self.st = before
        if other and other[0][0] == "instead":
            v, _ = self.arm(other[0][2])
            if (n in has or n and not good) and self.st:
                keep = self.shape.get(n), self.alias.get(n)
                self.bind(n, v, self.types.get(n))
                self.alias.update({n: keep[1]} if keep[1] else {})
        else:
            if n in has and self.st:
                for x in ("", *self.shape.get(n, ())):
                    self.st.env.pop(n + x, None)
            self.block(other)
        self.st = self.join(good, self.st)

    def case(self, t, name, names):
        """The names that the parts of a case get here, and for each the way to that part, or None if nobody knows, and its type."""
        d, either = self.g.decls.get(t[1], " ") if isinstance(t, tuple) and t[0] == "enum" else " ", isinstance(t, tuple) and t[0] == "or"
        its = next(([(f".{name}.{m}", self.p.type(x)) for m, x in fs] for c, fs, _ in d[3] if c == name), None) if d[0] == "enum" else [("", t[1])] if either and name == "Fine" else None
        return zip(names, its or [(None, None)] * len(names))

    def s_open(self, s):
        _, at, _, case, names, e, other = s
        before = self.st.copy()
        (v, t), states = self.attempt(lambda: self.kept(e))
        for n, (m, u) in self.case(t, case, names) if self.st else ():
            self.bind(n, self.part(v, m, at, n) if m is not None else self.some(frozenset(v), at, n), u, plain=self.is_plain(at, n))
        self.otherwise(before, states, other)

    def s_check(self, s):
        before, other = self.st.copy(), s[3]
        _, states = self.attempt(lambda: getattr(self, "s_" + s[2][0], self.s_other)(s[2]))
        if other and other[0][0] == "instead":              # that value goes to the same place
            other = [("set", other[0][1], s[2][2], "=", other[0][2])]
        self.otherwise(before, states, other)

    def s_place(self, s):
        _, at, _, n, e = s
        w = self.way(e)
        w.plain = w.plain or self.is_plain(at, n)
        if w.lies or w.root is None:
            self.bind(n, NONE if w.plain else w.v, w.t, w.lies)
            if w.lies:
                self.spans[n], self.fields[n] = w.span, w.own if w.own and any(under(w.own, [x]) for x in self.p.tops) else None
            return
        root, wordy = w.root, not w.plain and self.p.wordy(w.t)
        v = frozenset(self.read(w, at, shown(e))) if self.p.wordy(w.t) and not w.exact else NONE
        self.bind(n, v if wordy else as_number(v), w.t if wordy or v else "bool", plain=w.plain and not w.exact)
        self.types[n] = w.t
        if w.exact:
            self.goes[n] = root, w.path, True
        else:
            self.linked(n, root)

    def linked(self, n, root):
        """What one of them gets, the other one has, too."""
        self.alias[n] = {root, *self.alias.get(root, ())} - {n}
        for m in self.alias[n]:
            self.alias.setdefault(m, set()).add(n)

    def s_set(self, s):
        _, at, left, op, e = s
        if op != "=":                                       # what is there is looked at when the other side is done
            e, late, op = ("bin", at, op[:-1], left, e), calls(e), "="
        v, _ = self.v_bin(e, late) if e[0] == "bin" and op != s[3] else self.kept(e)
        self.write(left, self.says(at, left[2] if left[0] == "name" else None, v, e), op, e)

    def s_do(self, s):
        self.value(s[2])

    def s_if(self, s):
        self.value(s[2])
        cond, start = self.stays(s[2]), self.st.copy()
        self.knowing(cond, s[3])
        yes, self.st = self.st, start
        self.knowing(no(cond), s[4])
        self.st = self.join(yes, self.st, 0, cond)

    def stays(self, e):
        """What is asked here, if the answer is the same as long as its names are there. A name that is given once doesn't change."""
        for x in nodes(e):
            if x[0] == "name":
                if x[2] in self.st.env and (x[2] not in self.steady or x[2] in self.st.places or type(x[2]) is str and x[2] in self.g.decls):      # a constant may be called the same
                    return None
            elif x[0] not in ("num", "bool", "bin", "un"):
                return None
        return at_no_line(e)

    def knowing(self, cond, body):
        self.knows.append(cond)
        self.block(body)
        self.knows.pop()

    def s_change(self, s):
        self.block(s[3])

    def s_with(self, s):
        """Whatever way leads out of it, what has begun is undone."""
        _, at, starts, undo, body = s
        names, undo, mine = set(self.st.env), list(undo), []
        self.withs.append(mine)
        for x in starts:
            getattr(self, "s_" + x[0])(x)
            if x[0] == "do":
                mine[:0] = undo.pop(0)
        self.block(body)
        if self.st:
            self.unwind([mine])
            for n in set(self.st.env) - names:
                del self.st.env[n]
        self.withs.pop()

    def unwind(self, withs):
        """A way leads out of these blocks."""
        keep, self.trying, self.fell = (self.trying, self.fell), False, None
        for calls in reversed(withs):
            for c in calls:
                self.value(c)
        self.trying, self.fell = keep

    def loop(self, head, body, ever=False, once=False):
        """`ever`: it only ends where something in there leaves. `once`: it has one turn at least."""
        if again := [m for n in self.st.env if (m := ("j", self.lined(self.here), n, "head")) in self.fresh]:
            self.older(self.st, again, self.temps)
        self.loops.append(([], [], len(self.withs)))
        outer, mine = self.fresh, {}
        entry, here, turns, tells, gone = self.st, self.lined(self.here), 0, self.tells, {}
        self.tells = False
        while True:
            outs, again, _ = self.loops[-1]
            del outs[:], again[:]
            self.st, self.fresh = entry.copy(), dict(outer)
            try:
                head()
            except Endless:                                 # nobody comes back from there, and what is wrong in there is told
                if self.tells or not tells:
                    self.tells, self.fresh = tells, {**outer, **mine, **self.fresh}
                    self.loops.pop()
                    raise
                self.tells = True
                continue
            start = self.st.copy()
            self.block(body)
            for i, x in enumerate(again):
                self.st = self.join(self.st, x, -1 - i)
            if self.st is None:
                if self.tells or not tells:
                    break
                self.tells = True
                continue
            for n in self.st.env.keys() - entry.env.keys():
                del self.st.env[n]
            self.stayed = {n for n, v in self.st.env.items() if v == {("j", here, n, "head")}}
            mine.update(self.fresh)
            self.older(self.st, [a for a in {**self.fresh, **{("j", here, n, "head"): True for n in entry.env}} if a not in outer], self.temps)
            new, turns = self.join(entry, self.st, "head"), turns + 1
            if turns > TURNS:                               # what was lost once stays lost, so that this ends
                new.lost.update((a, gone[a]) for a in new.good & gone.keys())
                new.good -= gone.keys()
                new.env = {n: v if v == entry.env.get(n) else frozenset(x for k in v for x in ((somewhere(k[1]), HIGH if k[2] and new.over(k) else ("k", -2, len(new.held))) if k[0] == "k" and type(k[1]) is int and k[1] >= 0 and k not in entry.env.get(n, ()) else (somewhere(k[1]), HIGH) if k[0] == "k" and type(k[1]) is str and k not in entry.env.get(n, ()) else (k,))) for n, v in new.env.items()}      # it goes further with each turn
            gone.update(new.lost)
            new.tidy(self.temps, lambda x: x not in new.alts and not self.told_of(x)[2])
            if self.tells or not tells and turns > 1 and new.same(entry):
                break
            self.tells = tells and turns > 1 and new.same(entry)
            if turns > 30 + 2 * len(entry.env):             # each name can get what the next one had
                raise Wrong(self.here, "this loop is too much for the look at who holds what. That is a mistake in the tool")
            entry = new
        self.st, self.tells = None if ever else self.st if once and MORE in start.maybe.values() else start, tells
        self.fresh = {**outer, **mine, **self.fresh}
        for i, x in enumerate(self.loops.pop()[0]):
            for n in x.env.keys() - entry.env.keys():
                del x.env[n]
            self.st = self.join(self.st, x, i)

    stayed, outside, within = (), None, ()                  # and which inline functions this is in right now

    def s_while(self, s):
        self.loop(lambda: self.value(s[2]), s[3], s[2][0] == "bool" and s[2][2])

    def s_for(self, s):
        _, at, n, lo, hi, body = s
        self.all([lo, hi])
        a, b = self.const(lo), self.const(hi)
        if b is None and hi[0] == "dot" and hi[3] == "len" and isinstance(t := self.what_type(hi[2]), tuple) and t[0] == "array":
            b = t[2]
        self.loop(lambda: self.bind(n, NONE, "u32"), body, once=type(a) is type(b) is int and a < b)

    def s_break(self, s, to=0):
        self.unwind(self.withs[self.loops[-1][2]:])
        self.loops[-1][to].append(self.st)
        self.st = None

    def s_continue(self, s):
        self.s_break(s, 1)

    def s_match(self, s):
        v, t = self.kept(s[2])
        w = self.way(s[2]) if s[2][0] in PLACES and t else Way(None)
        start, end = self.st, None
        for i, (items, body) in enumerate(s[3]):
            self.st = start.copy()
            for it in items:
                for n, (m, u) in self.case(t, it[2], it[3]) if it[0] == "case" else ():
                    self.bind(n, self.part(v, m, it[1], n) if m is not None else self.some(frozenset(v), it[1], n), u, plain=self.is_plain(it[1], n))
                    if w.root is not None and self.p.wordy(u):
                        self.linked(n, w.root)
            one = None if len(items) > 1 else items[0][2] if items[0][0] == "value" else ("name", s[1], items[0][4]) if items[0][0] == "case" and not items[0][3] else None
            self.knowing(self.stays(("bin", s[1], "==", s[2], one)) if one else None, body)
            if self.st:
                for n in self.st.env.keys() - start.env.keys():
                    del self.st.env[n]
            end = self.join(end, self.st, i)
        self.st = end

    def s_wait(self, s):
        self.all([s[2]] if s[2] else [])
        self.collect(s[1], "whoever goes on while this waits")

    # Ways out.
    def gone(self, where):
        where.update(a[1] for a in self.st.lost if a[0] == "p")

    def leave(self, at, failed=False):
        """The function ends here."""
        k, st = self.k, self.st
        if self.d[2] in self.p.undo and None in k.into and any(x[0] == "call" for x in nodes(self.d[5])):
            self.told[self.d[1], "*place", False] = self.d[1], f"{said(self.d[2])} lets go of more than from the place on that it is given, and whoever calls it doesn't see that", None, self.d[2], None, None
        self.gone(k.fails if failed else k.loses)
        if self.d[2] in self.p.holders:
            self.puts_down(self.p.holders[self.d[2]])
        if st.held:
            k.left.add("or" if failed else "")
        k.ends.add(st.base if not st.held else None)
        for n, _ in self.edits:                             # whoever called it finds this in there, also if it has failed
            for x in self.shape.get(n) or ("",):
                v = st.env.get(n + x, NONE)
                k.outs[n + x, failed] = k.outs.get((n + x, failed), NONE) | (self.given(v) or {ZERO}) | ({LOST} if any(a in st.lost for a in v if a[0] != "p") else NONE)
                if v != {("p", n + x)}:
                    self.out_of(n + x, v)
        put = {(i, off, next(iter(v))[1]) for (i, off), v in st.slots.items() if len(v) == 1 and next(iter(v))[0] == "p"}
        self.puts = frozenset(put if self.puts is None else put & self.puts)
        self.st = None

    def puts_down(self, xs):
        """A function that holds things ends. Has it put down just these, one word for each, in this order? Otherwise nobody can count over what it holds. The one that moves the end of the stack itself is believed that it writes there what it says."""
        st, body, fields = self.st, self.d[5], {way.rpartition(".")[2] for way in self.p.tops}
        moves = [s for s in nodes(body) if s[0] == "set" and s[2][0] == "dot" and s[2][3] in fields]
        of = [{x[1] for a in v for x in self.parts(a) if x[0] == "p"} for v in st.held]
        there = set().union(*of) if of else {x[2] for x in nodes(body) if x[0] == "name"}
        for n in xs if not st.maybe and (moves or of) else ():
            if not any(under(m, [n]) or under(n, [m]) for m in there):
                self.told[self.d[1], "*place", False] = self.d[1], f"{said(self.d[2])} says that it holds {n}, and {n} isn't among what it puts down", None, self.d[2], None, None
        self.k.odd |= bool(st.maybe) or [*map(sorted, of)] != [[n] for n in xs] if of or not moves else moves != [s for s in body if s in moves][:1] or moves[0][3] not in ("+=", "+%=") or self.const(moves[0][4]) != 8 * len(xs)

    def fails(self, states):
        """Each of these ways ends here, because something has failed, and another one goes on."""
        good = self.st
        for self.st in states:
            self.unwind(self.withs)
            if self.gave is not None:
                self.gave.append((NONE, self.st))
            else:
                self.leave(self.here, True)
        self.st = good

    def attempt(self, job, may=True):
        """Does this, and gives what comes of it, and what was so each time that something in there has failed."""
        self.failed()
        keep, self.trying, self.states = (self.trying, self.states), may, []
        have = self.withs[:], self.temps
        try:
            got = job()
            self.failed()
        except Endless:                                     # but something before that may have failed
            (self.withs, self.temps), self.st, self.fell, got = have, None, None, (NONE, None)
        states, (self.trying, self.states) = self.states, keep
        if not self.st and not states:
            raise Endless
        return got, states

    def out_of(self, what, v):
        """Out of whose memory this was read, and how many steps from there."""
        self.k.whence |= {(what, a[1], lo, hi) for a, (lo, hi) in self.above(v).items() if a[0] == "p" and hi}

    def given(self, v):
        """What the caller has to know of this value: which of its own things it is, or that it is a new one, or that one of its own things leads to it, or that it was worked out with one."""
        out, alts, todo, seen = {HIGH} if self.height(frozenset(v) - {INDEX}, False) else {INDEX} & v, self.st.alts, [a for a in v if not is_top(a)], set(v)
        while todo:
            x = todo.pop()
            if x[0] in "pkz":
                out.add(x)
            elif x in self.read_at and self.gave is None:
                out.add(("at", *self.read_at[x]))
            elif self.is_sum(x) or self.told_of(x)[2]:
                how = "off" if self.is_sum(x) else "led"
                out.add((how, ""))
                for y in self.parts(x) - {x}:
                    if y[0] == "p":
                        out.add((how, y[1]))
                    elif y[0] != "k" and y not in alts and not self.told_of(y)[2]:
                        out.add(("fresh",) if how == "led" else ("off", "*"))
            elif x not in alts:
                out.add(("fresh",))
            else:
                todo += alts[x] - seen
                seen |= alts[x]
        return frozenset(out)

    def failing(self, e):
        """Does this give a failure, and nothing else?"""
        gives = self.d[4]
        if not e or not gives or gives[0] != "or":
            return False
        if e[0] == "dot" and e[2][0] == "name":
            return e[2][2] == gives[2] and e[2][2] not in self.st.env
        d = plainly(self.g.decls.get(e[2][-1], " ")) if e[0] == "call" else " "
        return d[0] in ("fn", "pub") and d[4] == gives[2]

    def s_return(self, s):
        at, e = s[1:3]
        if self.gave is not None:
            v = self.kept(e)[0] if e else NONE              # first, as that can change what the others are
            self.temps = (*self.temps, v)
            self.unwind(self.withs)
            *keep, v = self.temps
            self.temps = tuple(keep)
            self.gave.append((v if e else None, self.st))
            self.st = None
            return
        bad = self.failing(e)
        v, states = self.attempt(lambda: self.kept(e)[0] if e else NONE, bool(self.d[4]) and self.d[4][0] == "or" and not bad)
        self.fails(states)                                  # one that it calls may fail
        if not self.st:
            return
        t = self.p.type(self.d[4], self.d[1]) if e and not bad and self.d[4] else None
        given, plain = self.p.wordy(t) and e and not bad, (self.d[2], "") in self.p.plain
        v = NONE if not given else as_number(v) if plain else self.says(at, "", v, e)
        self.temps = (*self.temps, v)
        self.unwind(self.withs)
        *keep, v = self.temps
        self.temps = tuple(keep)
        for x, _ in self.p.ways_in(t) if given and (v or not plain) else ():
            w = self.part(v, x, at, shown(e) + x)
            self.use(w, at, "given back")
            self.k.gives[x] = self.k.gives.get(x, NONE) | (self.given(w) or {ZERO})
            self.out_of(x, w)
        self.leave(at, bad)

    def failed(self):
        """What is so if the last call has failed. Whatever comes after it in the line isn't done then."""
        if self.fell:
            good, now = self.st, (self.gathers, self.whence, self.name)
            gathers, k, at, name, by, self.first, self.st, self.dead = self.fell
            if gathers:
                self.age(*gathers)
            by = again(by, self.leaves_more("or" in k.left))
            self.gathers, self.whence, self.name = k.collects, k.whence, name
            self.results(at, name, k, by, (True,))
            self.states.append(self.st)
            self.st, (self.gathers, self.whence, self.name) = good, now
        self.fell = None
