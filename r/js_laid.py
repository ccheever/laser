"""Lists of records that lie somewhere else than in records side by side: as objects of Ibex, or as columns. LLP 0068.001 and 0068.012.

A function that only uses `xs.len`, `xs[i].field`, a whole `xs[i]`, a piece `xs[a..<b]`, `for x in xs`, and hands `xs` on, is compiled once more
for such a list. Anything else is NotLaid, and then the function gets flat records. Nobody has to ask for this, and nobody sees it but on a
clock."""
from body import Body
from names import CUT, LONG, Name, nodes
from program import REALS, BITS, cid, gap, loan, waits
from syntax import Wrong

LISTS = {"laid": "object", "cols": "row"}                   # a list, and what one of its elements is called
IN_PLACE = {"laid": ("u8", "u16", "u32", "i8", "i16", "i32", "bool", "f32", "f64"),        # a u64 is a bigint, and those take the slow way
            "cols": (*BITS, *REALS, "bool")}


class NotLaid(Wrong):
    """This function does more with its list than look at fields, so it gets flat records."""


def byte(x):
    """clang is slower with a list of its own bools than with the same as bytes."""
    return "u8" if x == "bool" else None


def laid(t):
    return isinstance(t, tuple) and (t[0] in LISTS or t[0] in LISTS.values())


def bare_of_facts(x):
    """What ships leaves facts out, so they need not know of such lists either."""
    if isinstance(x, list):
        return [bare_of_facts(s) for s in x if not (isinstance(s, tuple) and s[:1] in (("needs",), ("gives",), ("keep",)))]
    return tuple(map(bare_of_facts, x)) if isinstance(x, tuple) else x


class LaidBody(Body):
    """`xs[i]` in a list of objects is where the object lies, and in columns it is `i`."""

    def __init__(self, g, d):
        super().__init__(g, d)
        self.inside = set()                                 # names for a part of what lies there
        for mode, n, t in g.params(d):
            if laid(t):                                     # where its parts lie never changes, also if they do
                self.path[0].names[n] = Name(t, f"p_{n}", mode, kind="lent")
                self.fixed.add(f"p_{n}")

    def lies(self, e):
        """`laid` or `cols` if this is such a list, `object` or `row` if it is one of its elements."""
        if e[0] == "name":
            p = self.find(e[2])
            return p.t[0] if p and laid(p.t) else None
        if e[0] in ("at", "cut") and (k := self.lies(e[2])) in LISTS:
            return LISTS[k] if e[0] == "at" else k

    def ours(self, e):
        """Does this place lie in such a list, or is it a name for one that does?"""
        return bool(self.lies(e)) or e[0] in ("dot", "at", "cut", "as") and self.ours(e[2]) or e[0] == "name" and e[2] in self.inside

    def object_list(self, e):
        if e[0] == "name":
            self.ids[e[2], "used"] = True
            return self.find(e[2])
        _, at, xs, lo, hi, plus = e                         # a piece: the same list, but it begins later and ends sooner
        p = self.object_list(xs)
        (_, i, _), (_, j, _) = self.together([lambda: ("u64", self.index(lo, at)), lambda: ("u64", self.index(hi, at))])
        s, else_ = self.fresh(), f"goto {self.orelse}" if self.orelse else self.stop(CUT, at)
        self.put(f"u64 {s}i = {i}, {s}n = {j}; if ({self.unheard(f'{s}i > {p.c}.len || {s}n > {p.c}.len - {s}i' if plus else f'{s}i > {s}n || {s}n > {p.c}.len')}) {else_};" + ("" if plus else f" {s}n -= {s}i;"))
        starts = ["at"] if p.t[0] == "laid" else [cid(n) for n, _ in self.g.heard(p.t[1])]
        self.put(f"{self.g.c(p.t)} {s} = {p.c}; {' '.join(f'{s}.{x} += {s}i;' for x in starts)} {s}.len = (u32){s}n;")
        self.fixed.add(s)
        return Name(p.t, s, p.mode, p.root, p.way, more=p.more)

    def element(self, e):
        """C for which element this is, and its type, which knows the list."""
        if e[0] == "name":
            p = self.find(e[2])
            self.ids[e[2], "used"] = True
            return p.c, p.t, p.mode
        _, at, xs, i = e
        p = self.object_list(xs)
        i = self.index(i, at)
        if self.orelse:
            x = self.fresh()
            self.put(f"u64 {x} = {i}; if ({self.unheard(f'{x} >= {p.c}.len')}) goto {self.orelse};")
        else:
            x = f"{self.near if p.t[0] == 'cols' else ''}ix({i}, {p.c}.len, {self.code(2, at)})"      # how many objects there are has 64 bits
        return f"(u32){x}" if p.t[0] == "cols" else f"({p.c}.cage + {p.c}.at[{x}])", (LISTS[p.t[0]], p.t[1], p.c), p.mode

    def field(self, o, t, n, x):
        return f"{t[2]}.{cid(n)}[{o}]" if t[0] == "row" else f"js_read_{x}({t[2]}.cage, {o}, {t[2]}.{cid(n)})"

    def place(self, e):
        lies = self.lies(e)
        if lies in LISTS:
            raise NotLaid(e[1], "")
        if lies:                                            # all of it, so it is copied out
            o, t, _ = self.element(e)
            o, row = self.hold("u32" if lies == "row" else t, o), ("struct", t[1])
            return Name(row, self.hold(row, f"(({self.g.c(row)}){{{', '.join(f'.{cid(n)} = {self.field(o, t, n, x)}' for n, x in self.g.heard(t[1]))}}})"), "let")
        if e[0] == "dot" and self.lies(e[2]) in LISTS:
            if e[3] != "len":
                self.fail(e[1], f"a list has no {e[3]}")
            return Name("u32", f"((u32){self.object_list(e[2]).c}.len)", "let")
        if e[0] == "dot" and self.lies(e[2]):
            o, t, mode = self.element(e[2])
            x = dict(self.g.heard(t[1])).get(e[3]) or self.fail(e[1], f"{t[1]} has no {e[3]}")
            c = self.field(o, t, e[3], x)
            return Name(x, c, mode) if t[0] == "row" else Name(x, self.hold(x, c), "let")
        return super().place(e)

    def s_place(self, s):
        _, at, mode, name, e = s
        lies = self.lies(e)
        if self.ours(e):
            self.inside.add(name)                           # also in another block, where that is only too careful
        if not lies:
            return super().s_place(s)
        if lies in LISTS:
            self.local(s, name, "u32", at)                  # which looks if the name is free
            self.path[-1].names[name] = self.object_list(e)
            return None
        o, t, had = self.element(e)
        c = self.local(s, name, t, at)
        self.put(f"{c} = {o};")
        self.fixed.add(c)
        self.bind(name, t, c, mode if had == "edit" else "read", kind="place")

    def s_set(self, s):
        _, at, left, op, e = s
        if self.lies(left) != "row":
            return super().s_set(s)
        rec = self.find(left[2]).t[1] if left[0] == "name" else self.dry(lambda: self.element(left))[1][1]
        v = self.hold(("struct", rec), self.caught(e, ("struct", rec)))
        o, t, _ = self.element(left)
        o = self.hold("u32", o)
        self.put(" ".join(f"{self.field(o, t, n, x)} = {v}.{cid(n)};" for n, x in self.g.heard(rec)))

    def s_for(self, s, again=None):
        """Many turns at a time know nothing of these lists."""
        slow, self.g.slow = self.g.slow, None if self.d[2] in self.g.second else self.g.slow
        try:
            return super().s_for(s, again)
        finally:
            self.g.slow = slow

    def argument(self, mode, n, t, a, at, lent):
        if laid(t):
            return t, self.object_list(a[2] if a[0] == "edit" else a).c
        t, c, *more = super().argument(mode, n, t, a, at, lent)
        if t == "bool" and a[0] == "edit":
            x = self.fresh()
            self.put(f"bool *{x} = (bool *){c};")           # in a column it is a `byte`
            c = f"&(*{x})"
        return t, c, *more

    def call(self, g, name, args, at):
        d = g.decls.get(name)
        if d and d[0] in ("fn", "pub", "extern") and len(d[3]) == len(args):
            args = self.bare([n for _, n, _ in d[3]], args)
            lists = {i: k for i, a in enumerate(args) if (k := self.lies(a[2] if a[0] == "edit" else a)) in LISTS}
            if lists:
                if len(lists) > 1 and any(args[i][0] == "edit" for i in lists):
                    raise NotLaid(at, "")                   # these may be two pieces of one list, and nobody here looks whether they meet
                name = g.version(name, frozenset(lists), next(iter(lists.values())))
                if not name:
                    raise NotLaid(at, "")
            ours = [i for i, a in enumerate(args) if self.ours(a[2] if a[0] == "edit" else a)]
            if len(ours) > 1 and any(args[i][0] == "edit" for i in ours):       # the same: flat records are looked at, and these aren't
                by = [t for _, _, t in g.params(g.decls[name])]
                if len([i for i in ours if args[i][0] == "edit" or not g.small(by[i]) or laid(by[i])]) > 1:
                    raise NotLaid(at, "")
        elif d and d[0] == "anyfn":                         # which types it is for isn't known yet, so any two are too many
            behind = [x[3] if x[0] == "label" else x for x in args]
            ours = [x for x in behind if self.ours(x[2] if x[0] == "edit" else x)]
            if len(ours) > 1 and any(x[0] == "edit" for x in ours):
                raise NotLaid(at, "")
        return super().call(g, name, args, at)

    def enter(self, g, d, params, texts, lent, at):
        if d[0] != "extern" and g.comes_back(g.second.get(d[2], d[2])):
            self.put(f"js_deep_({self.code(LONG, at)});")
        return super().enter(g, d, params, texts, lent, at)


class Versions:
    """The part of a program that keeps the second versions of its functions."""

    def heard(self, name):
        """The fields that JavaScript hears of. One without a name is room in a file, and is filled with zeros."""
        return [(n, x) for n, x in self.fields(("struct", name)) if not gap(n)]

    def body(self, d):
        return LaidBody(self, d)

    def signature(self, d):
        return super().signature((*d[:3], [("read" if laid(t) else mode, n, t) for mode, n, t in d[3]], *d[4:]))

    # A type for a list that lies elsewhere, and one for its elements.
    def small(self, t):
        return laid(t) or super().small(t)

    def size(self, t):
        return None if laid(t) else super().size(t)

    def owns(self, t):
        return not laid(t) and super().owns(t)

    def c(self, t):
        if not laid(t):
            return super().c(t)
        if t[0] in LISTS.values():
            return "JsObject" if t[0] == "object" else "u32"
        name = f"{'J' if t[0] == 'laid' else 'C'}_{t[1]}"
        if name not in self.known:
            fields = self.heard(t[1])
            self.known[name] = t
            self.types.append(f"typedef struct {{ const u8 *cage; const u32_ *at; u64 len; u32 {', '.join(cid(n) for n, _ in fields)}; }} {name};" if t[0] == "laid" else
                              f"typedef struct {{ {' '.join(f'{byte(x) or self.at(x)} *{cid(n)};' for n, x in fields)} u32 len; }} {name};")
        return name

    def version(self, name, which, kind):
        """What a function is called that has these of its lists, by their numbers, elsewhere. None if it does more with them than that."""
        d, key = self.decls[name], (name, which, kind)
        if key not in self.versions:
            new = f"{name}_{kind}{'_'.join(map(str, sorted(which)))}"
            while new in self.decls:
                new += "_"
            self.versions[key] = new
            if d[0] == "extern" or name in self.shown or name in self.ships or waits(d[5]) or any(x[0] == "once" for x in nodes(d[5])) or not all(
                    self.can_lie(self.type(d[3][i][2], d[1]), kind) and (d[3][i][0] == "read" or kind == "cols") for i in which):
                self.versions[key] = None
                return None
            self.second[new] = name
            self.decls[new] = (*d[:2], new, [(m, n, (kind, self.type(t, d[1])[1][1]) if i in which else t) for i, (m, n, t) in enumerate(d[3])], d[4], bare_of_facts(d[5]), *d[6:])
            kept = len(self.errors)
            self.function(self.decls[new])
            if self.errors[kept:]:                          # the function itself has no mistake, or nobody would have come here
                self.made[self.prefix + new]["wrong"] = True
                del self.errors[kept:]
        new = self.versions[key]
        return new if new and self.sound(new) else None

    def can_lie(self, t, kind):
        return loan(t) and isinstance(t[1], tuple) and t[1][0] == "struct" and bool(self.heard(t[1][1])) and all(isinstance(x, str) and x in IN_PLACE[kind] for _, x in self.heard(t[1][1]))

    def sound(self, name):
        """Is this fit to be called, with all that it calls?"""
        seen, todo = set(), [self.prefix + name]
        while todo:
            n = todo.pop()
            if n not in seen and n in self.made:
                seen.add(n)
                if self.made[n].get("wrong"):
                    return False
                todo += self.made[n]["calls"]
        return True
