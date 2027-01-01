"""Facts about every element of a list that a record has: `each n, i in nodes: n.next == NONE or n.next < i`. LLP 0068.002.

Whoever changes what such a fact speaks of has to leave it true, at once, and whoever reads an element may count on it. A run looks after each change, `stops`
asks whether it can fail, and `build` leaves it out. A fact looks at its element, at the number of that, and at words and lengths that stand beside the list. So
a change of one element can only spoil what is said of this one, and only another word or length can spoil what is said of all."""
from generic import meant_in
from names import EACH, PLACES, Frame, Name, all_or_none, tries
from program import called, cid, listed, loan, number, real, say, word
from syntax import Wrong


class Fact:
    """`each n, i in list: cond`, and the words and the lengths beside the list that it looks at."""

    def __init__(self, g, t, row):
        _, self.at, self.n, self.i, self.list, self.cond = row
        self.words, self.lens, self.counts, fields = set(), set(), False, dict(g.fields(t))      # `counts`: does it speak of the number of an element?
        if not listed(fields.get(self.list)):
            raise Wrong(self.at, f"`each` speaks of a list of {t[1]} that can grow, and " + (f"{self.list} is {say(fields[self.list])}" if self.list in fields else f"there is no {self.list}"))
        for x in (self.n, self.i):
            if x in fields:
                raise Wrong(self.at, f"{x} is a part of {t[1]} as well, so take another name for the element or its number")
        if meant_in(g, called(self.cond)) or tries(self.cond):
            raise Wrong(self.at, "a fact about elements only compares, and calls nothing")
        self.look(g, fields, self.cond)

    def look(self, g, fields, x):
        if not isinstance(x, (tuple, list)):
            return
        if x[:1] == ("dot",) and x[3] == "len" and x[2][0] == "name" and x[2][2] in fields and (listed(fields[x[2][2]]) or fields[x[2][2]][0] == "array"):
            return self.lens.add(x[2][2])
        if x[:1] == ("name",) and x[2] == self.i:
            self.counts = True
        if x[:1] == ("name",) and x[2] in fields:
            t = fields[x[2]]
            if not (number(t) or t == "bool" or g.flat(t)):
                raise Wrong(x[1], f"a fact about elements can look at words and lengths beside the list, and {x[2]} is {say(t)}")
            self.words.add(x[2])
        for y in x:
            self.look(g, fields, y)


def facts_of(g, t):
    """What a record says of the elements of its lists."""
    if not (isinstance(t, tuple) and t[0] == "struct") or g.decls[t[1]][0] != "struct" or not g.decls[t[1]][4]:
        return ()
    if t[1] not in g.eachs:
        halves = lambda x: halves(x[3]) + halves(x[4]) if x[:3:2] == ("bin", "&&") else [x]
        g.eachs[t[1]] = tuple(Fact(g, t, (*row[:5], x)) for row in g.decls[t[1]][4] for x in halves(row[5]))
    return g.eachs[t[1]]


def test_of(g, t, j):
    """The C function that says if a fact is true for one element. If it can't be worked out, because a sum doesn't fit, it isn't true."""
    name = f"each{j}_{g.prefix}{g.c(t)}"
    if name not in g.helpers:
        with all_or_none(g.helpers):
            g.helpers[name] = ""
            f, fields = facts_of(g, t)[j], dict(g.fields(t))
            inner = fields[f.list][1]
            b = g.body(("fn", f.at, name, [], None, []))
            names = {x: Name(fields[x], f"r->{cid(x)}", "read") for x in f.words | f.lens}
            names[f.n] = Name(inner, "(*n)", "read")
            if f.i:
                names[f.i] = Name("u32", "i", "let")
            b.path, b.sure, b.orelse = [Frame([], names={k: b.whole_place(n) for k, n in names.items()})], True, "no"
            c = b.value(f.cond, "bool")
            no = " no:; return 0;" if any("goto no;" in x for x in b.out) else ""
            g.helpers[name] = f"static bool {name}(const {g.c(t)} *r, const {g.c(inner)} *n, u32 i) {{ " + " ".join(x[x.index("\n") + 1 if x[:5] == "#line" else 0:].strip() for x in b.out) + f" return {c};{no} }}"
            g.helpers[name] = g.helpers.pop(name)               # after those that it calls
    return name


def words_in(g, t, c):
    """The words, flags and plain cases in here that can be set one by one: C for each, its type, and how many values it has if they are few."""
    if number(t):
        return [(c, t, 0)]
    if t == "bool" or isinstance(t, tuple) and t[0] == "enum" and g.flat(t):
        return [(c, t, 2 if t == "bool" else len(g.cases(t)))]
    return [x for n, f in g.fields(t) for x in words_in(g, f, f"{c}.{cid(n)}")] if isinstance(t, tuple) and t[0] == "struct" else []


def settled(g, t):
    """C that makes true what a record says, after everything in it was drawn. It sets one word after the other to something that comes of what it was, so that
    this takes no choice of its own and small inputs stay small. If that doesn't help, the list ends before this element. An empty one is always as it should be."""
    lists, C, D = {}, [], []
    for j, f in enumerate(facts_of(g, t)):
        lists.setdefault(f.list, []).append((j, f))
    for name, facts in lists.items():
        inner, at = dict(g.fields(t))[name][1], f"x.{cid(name)}"
        fit = "(" + " + ".join(f"{test_of(g, t, j)}(&x, ({g.c(inner)} *)e, i)" for j, _ in facts) + ")"
        beside = sorted({f"x.{cid(w)}" for _, f in facts for w in f.words if number(dict(g.fields(t))[w])} | {f"x.{cid(w)}.len" for _, f in facts for w in f.lens})
        floats = [f"x.{cid(w)}" for w in sorted({w for _, f in facts for w in f.words if real(dict(g.fields(t))[w])})]
        words = len(beside) - len(floats)
        some = f"u64 h[] = {{{', '.join(['i', *(x for x in beside if x not in floats)])}}}; f64 q[] = {{{', '.join(['0', '1', *floats])}}};"
        steps = []
        for c, x, few in words_in(g, inner, "(*e)"):
            n = few or real(x) and 3 + len(floats) or 2 * (words + 1) + 2            # below one of the numbers beside it, or as large, or the largest there is, or 0
            value = f"({g.c(x)})((old + 1 + c) % {few})" if few else f"c ? ({x})q[c - 1] : ({x})__builtin_fabs(old)" if real(x) else (
                f"({x})(c < {n - 2} ? c % 2 ? h[c / 2] : h[c / 2] ? (u64)old % h[c / 2] : 0 : c == {n - 2} ? ~0ull : 0)")
            steps.append(f"if (had < {len(facts)}) {{ {g.c(x)} old = {c}; for (u32 c_ = 0; c_ < {n}; c_++) {{ u32 c = {'c_' if real(x) else f'(c_ + (u32)old) % {n}'}; {c} = {value}; u32 now = {fit}; "
                         f"if (now > had) {{ had = now; break; }} {c} = old; }} }}")
        drop = f"{g.helper('drop', inner)}(e);" if g.owns(inner) else ""
        cut = f"while ({at}.len > i) {{ {g.at(inner)} *e = &{at}.p[--{at}.len]; (void)e; {drop} }}"
        C.append(f"for (u32 i = 0; i < {at}.len; i++) {{ {g.at(inner)} *e = &{at}.p[i]; {some} (void)h; (void)q; u32 had = {fit}; for (u32 k = 0; k < 3; k++) {{ {' '.join(steps)} }} "
                 f"if (had < {len(facts)}) {{ {cut} again = 1; }} }}")
        D.append((f"for (u32 i = 0; i < {at}.len; i++) {{ {g.at(inner)} *e = &{at}.p[i]; __CPROVER_assume({fit} == {len(facts)}); }}", f"{{ u32 i = 0; {cut} }}"))
    if not C:
        return []
    return [f"PROVED({' '.join(x for x, _ in D)}) DRAWN(bool again = 1; for (u32 turn = 0; again && turn < 9; turn++) {{ again = 0; {' '.join(C)} }} if (again) {{ {' '.join(x for _, x in D)} }})"]


SOME = "some"                                               # elements, and nobody knows which


class Into:
    """A step of the way to a place that leads into a record with facts: where the record is, and which part of it. `at` is the number of the element if it goes on
    into one, or SOME."""

    def __init__(self, p, record, field, at=None, depth=0):
        self.t, self.root, self.way, self.c, self.record, self.field, self.at, self.depth = p.t, p.root, p.way, p.c, record, field, at, depth


class Each:
    """What a function does about facts, as a part of Body. The way to a place says which records it goes through."""

    def whole_place(self, n):
        return n

    def leads(self, kind, e, p, q):
        """`q` is one step further than `p`."""
        if kind == "dot" and any(q.way[-1:] == (x,) for f in facts_of(self.g, p.t) for x in (f.list, *f.words, *f.lens)) and not self.is_torn(p.t, p.root, p.way, p.c, e[1]):
            q.into = *p.into, Into(p, self.record_at(p), q.way[-1], None, len(q.way))
        elif kind in ("at", "as") and q.into and q.into[-1].at is None:
            x = q.into[-1]
            known = kind == "at" and any(f.list == x.field for f in facts_of(self.g, x.t))
            q.into = *q.into[:-1], Into(x, x.record, x.field, self.number_at(x, q) if known else SOME, len(q.way))
        return q

    def record_at(self, p):
        """C for the record, which stays the same whatever else happens in this line."""
        if p.mode not in ("var", "edit"):
            return p.c                                      # nobody will ask
        if self.waiting:
            return p.c if "ix(" not in p.c else self.fail(self.now, "a function that waits cannot change a record like this one, so let another function do it")
        x, t = self.fresh("rec"), self.g.at(p.t)
        if self.lasting:
            self.lasts[x] = "pointer", p.t
        self.put(f"FACT({'' if self.lasting else t + ' *'}{x} = ({t} *)&{p.c};)")
        return f"(*{x})"

    def number_at(self, x, q):
        if q.mode not in ("var", "edit") or self.waiting:
            return SOME
        i, p = self.fresh("nr"), f"{x.record}.{cid(x.field)}.p"
        if self.lasting:
            self.lasts[i] = "u32"
        self.put(f"FACT({'' if self.lasting else 'u32 '}{i} = (u32)(({self.g.at(q.t)} *)&{q.c} - {p});)")
        return i

    def before(self, places):
        """What was true, before something changes. A run needs nothing of that."""

    def source(self, e, v):
        """What is known of the elements of this piece, which are about to be copied. A run needs nothing of that either."""

    def after(self, p, how, was, now=None, first="0", src=None, one=None):
        """Something has changed at this place: all of it (`set`), what is in it but not how much (`content`), or a list got longer (`add`), shorter (`less`), or lost one in the middle (`out`).
        So what can be spoiled by that has to be looked at."""
        for d, x in reversed(list(enumerate(p.into))):
            here = d == len(p.into) - 1 and x.at is None    # it is the list or the word itself, and nothing in it
            for j, f in enumerate(facts_of(self.g, x.t)):
                own, much = f.list == x.field, x.field in f.words or here and how != "content" and x.field in f.lens        # a word may also be written to byte by byte
                if own and x.at not in (None, SOME):
                    self.one(p, x, j, was and was[d], now)
                elif much or own and (not here or how in ("set", "content")):
                    self.all_of_them(p, x, j, f, was and was[d], how if here else "content", now, "0", src if here and own else None)
                elif own and how == "add":
                    self.all_of_them(p, x, j, f, was and was[d], how, now, first, src, one)
                elif own and how == "out" and f.counts:     # those behind it have another number now
                    self.all_of_them(p, x, j, f, was and was[d], how, now, first, None)

    def not_so(self, at):
        """Stop here, and say which fact it was."""
        return f"{{ if (showing) printf(\"  not so: {self.g.where(at)}\\n\"); {self.stop(EACH, self.now)}; }}"

    def one(self, p, x, j, was, now):
        self.put(f"FACT(if (!{test_of(self.g, x.t, j)}(&{x.record}, &{x.record}.{cid(x.field)}.p[{x.at}], {x.at})) {self.not_so(facts_of(self.g, x.t)[j].at)};)")

    def all_of_them(self, p, x, j, f, was, how, now, first, src, one=None):
        self.look_at(x.t, x.record, j, f, first.replace("LIST", f"{x.record}.{cid(x.field)}"))

    def look_at(self, t, record, j, f, first="0"):
        at, k = f"{record}.{cid(f.list)}", self.fresh("k")
        self.put(f"FACT(for (u32 {k} = {first}; {k} < {at}.len; {k}++) if (!{test_of(self.g, t, j)}(&{record}, &{at}.p[{k}], {k})) {self.not_so(f.at)};)")

    def made_record(self, t, c, given):
        """A record that was just put together. A list that was left out is empty."""
        for j, f in enumerate(facts_of(self.g, t)):
            if given.get(f.list, ("list", 0, []))[:1] != ("list",) or given.get(f.list, (0, 0, []))[2]:
                self.look_at(t, c, j, f)


class EachShown:
    """The same for a proof. Before a change, what is said of an element is known, and so is what it said of any one element that somebody may ask about."""

    def whole_place(self, n):
        return self.as_place(n, not loan(n.t))

    def record_at(self, p):
        return p.c

    def not_so(self, at):
        return self.stop(EACH, self.now, self.code(EACH, at))

    def number_at(self, x, q):
        i, inner = self.number, dict(self.g.fields(x.t))[x.field][1]
        self.known_of(x.t, x.field, self.hold(x.t, x.record), self.hold(inner, q.c), i)
        return i

    def known_of(self, t, name, record, element, i):
        for j, f in enumerate(facts_of(self.g, t)):
            if f.list == name:
                self.put(f"__CPROVER_assume({test_of(self.g, t, j)}(&{record}, &{element}, {i}));")

    def element(self, t, name, record, i):
        inner = dict(self.g.fields(t))[name][1]
        return self.hold(inner, f"{self.g.on('at', inner)}({record}.{cid(name)}.v, {i})")

    def before(self, places):
        """For each record on the way: how it was, and how the element was. If more than one place changes at once, nobody knows what stays."""
        places = [p for p in places if p.into]
        for p in places:
            p.was, p.put = [], None
            for x in p.into:
                record = self.hold(x.t, x.record)
                old = None
                if x.at not in (None, SOME):
                    old = self.element(x.t, x.field, record, x.at)
                    self.known_of(x.t, x.field, record, old, x.at)
                p.was.append((record, old, len(places) == 1))
        return [p.was for p in places]

    def now_at(self, p, now):
        """What is there after the change. A piece or a copy doesn't show that, so then it is what was written, if that is known."""
        if now or p.exact or self.shown(p):
            return now or p.c
        return p.put or self.hold(p.t, f"{self.g.helper('any', p.t)}()")

    def changed(self, t, c, way, new):
        """The same record or element, with something else at the end of this way. No if that is in a list."""
        for k in way:
            if not isinstance(k, str):
                return False
            c += f".{cid(k)}"
        self.put(f"{c} = {new};")
        return True

    def source(self, e, v):
        """The piece, and the record that it is a part of, as it is now."""
        if e[0] not in PLACES or self.const(e) is not None or called(e):         # what a call does isn't done twice
            return v, None
        q = self.dry(lambda: self.place(e))
        if not q.into or not any(f.list == q.into[-1].field for f in facts_of(self.g, q.into[-1].t)):
            return v, None
        x = self.place(e).into[-1]
        return v, (x.t, x.field, self.hold(x.t, x.record))

    def tell(self, x):
        """What the record says of the elements of this list, for all places that somebody asks about."""
        mine = [j for j, f in enumerate(facts_of(self.g, x.t)) if f.list == x.field]
        if not mine:
            return
        name, t, at = f"known{len(self.g.knowns)}", dict(self.g.fields(x.t))[x.field][1], cid(x.field)
        n, r = self.g.content(t), f"{name}_0"
        self.g.knowns[name] = [n]
        said = " ".join(f"__CPROVER_assume({test_of(self.g, x.t, j)}(&{r}, &{r}.{at}.v.at[k], P_{n}[k]));" for j in mine)
        self.g.helpers[name] = (f"#ifdef CONTENT\nstatic {self.g.c(x.t)} {r};\nstatic void {name}_now(void) {{\n#ifdef POINTS_{n}\nfor (u32 k = 0; k < POINTS_{n}; k++) if (P_{n}[k] < {r}.{at}.len) {{ {said} }}\n#endif\n}}\n#endif")
        self.put(f"TAKEN({name}, {r} = {self.hold(x.t, x.record)};)")

    def as_source(self, t, x, src, k):
        """`x` is element `k` of what was copied. If that lies in a list whose record says something of its elements, it is so for this one as well."""
        v, record = src
        i, e = self.hold("u32", f"(u32)({v}.off + ({k}))"), None
        e = self.hold(t, f"{self.g.on('at', t)}({v}.v, {i})")
        if record:
            r, name, c = record
            if dict(self.g.fields(r))[name][1] == t:
                self.put(f"if ({i} < {c}.{cid(name)}.len && {self.g.on('like', t)}({v}.v, {c}.{cid(name)}.v)) {{")
                self.known_of(r, name, c, e, i)
                self.put("}")
        self.assume_same(t, x, e)

    def one(self, p, x, j, was, now):
        record, old, alone = was
        inner, rest = dict(self.g.fields(x.t))[x.field][1], p.way[x.depth:]
        r = record if alone else self.hold(x.t, x.record)
        e = self.hold(inner, old) if alone else self.element(x.t, x.field, r, x.at)
        if not self.changed(inner, e, rest, self.now_at(p, now)):
            self.deeper(inner, e, rest)
        self.put(f"if (!{test_of(self.g, x.t, j)}(&{r}, &{e}, {x.at})) {self.not_so(facts_of(self.g, x.t)[j].at)};")

    def deeper(self, t, c, way):
        """Something in a list or a case that lies in here has changed. What is around it is as it was, and so is how long that list is, if it was one of its elements."""
        for i, k in enumerate(way):
            if listed(t):
                return self.put(f"{c}.v = {self.anew(t[1])};")
            if not isinstance(k, str):
                break
            t, c = dict(self.g.fields(t))[k], f"{c}.{cid(k)}"
        self.put(f"{c} = {self.g.helper('any', t)}();")

    def all_of_them(self, p, x, j, f, was, how, now, first, src, one=None):
        record, _, alone = was
        r = self.hold(x.t, record if alone and (how != "content" or f.list != x.field) else x.record)
        if how == "content" and src:
            t = dict(self.g.fields(x.t))[x.field][1]
            src = (*src, *p.span[1:]) if p.span and p.span[0] == t else None
        if how != "content":
            self.put(f"{r}.{cid(x.field)} = {self.now_at(p, now)};")
        elif f.list != x.field:
            self.put(f"{r}.{cid(x.field)} = {self.g.helper('any', dict(self.g.fields(x.t))[x.field])}();")
        self.look_at(x.t, r, j, f, first, record, how if f.list == x.field else None, src, one)

    def look_at(self, t, record, j, f, first="0", old=None, how=None, src=None, one=None):
        """Any one of them stands for all. After a change of some elements it is the one that a proof about elements knows most about."""
        k, name, inner = "ANY1", cid(f.list), dict(self.g.fields(t))[f.list][1]
        self.put(f"if ({k} < {record}.{name}.len) {{")
        x = self.element(t, f.list, record, k)
        if old:
            self.put(f"if ({k} < {old}.{name}.len) {{")
            was = self.element(t, f.list, old, k)
            self.known_of(t, f.list, old, was, k)
            if how == "add":
                self.assume_same(inner, x, was)
            self.put("}")
            if how == "add" and (src or one):
                self.put("else {")
                self.as_source(inner, x, src, f"{k} - {old}.{name}.len") if src else self.assume_same(inner, x, one)
                self.put("}")
            if how == "content" and src:
                self.put(f"if ({k} >= {src[2]} && {k} - {src[2]} < {src[3]}) {{")
                self.as_source(inner, x, src[:2], f"{k} - {src[2]}")
                self.put("}")
        self.put(f"if (!{test_of(self.g, t, j)}(&{record}, &{x}, {k})) {self.not_so(f.at)}; }}")
