"""`at once`: turns of a loop, or calls, that may run at the same time. Everybody but `build` sees the plain statements, and this looks whether they may
be told apart. The body of a loop becomes a function that is lent its own elements to change, and all else only to read. So what holds for calls holds here."""
import re
from operator import is_

from adds import CHANGES, FULL, Sites
from names import PLACES, Quiet, Wrong, along, below, dies, free, line_in, meet, nodes, tries, uses
from generic import edits_in, meant_in, plainly
from program import called, listed, loan, say
from tasks import is_tasks

XS, LO, HI, LENT = "once$xs", "once$lo", "once$hi", "read"
GROWS = ("add", "add_all", "add_many", "room")
CHEAP = 64000                                               # operations: fewer are never worth a second core


def under(x, names):
    """The same tree with other names."""
    if isinstance(x, tuple) and x[:1] == ("name",) and x[2] in names:
        return (*x[:2], names[x[2]], *x[3:])
    return type(x)(under(y, names) for y in x) if isinstance(x, (tuple, list)) else x


def ordered(g, body):
    """Something in here, or in a function that is called from here, whose order somebody could see. Where it is, and what."""
    todo, seen = [("", body)], set()
    while todo:
        name, tree = todo.pop()
        for s in nodes(tree):
            what = "a `wait`" if s[0] == "wait" else "`tasks:`, where every order is fine" if is_tasks(s) else None
            if s[0] in ("let", "var") and s[5] is not None or s[0] in ("open", "check"):
                if any(x[0] == "list" or x[0] == "call" and (x[2][0] == "dot" and x[2][3] in GROWS or x[2][:1] == ("name",) and x[2][2] == "copy") for x in nodes(s[2] if s[0] == "check" else s[4] if s[0] != "open" else s[5])):
                    what = "an `else:` for memory that ran out"
            if what:
                return (None, f"{what} in {name}") if name else (s[1], what)
        for n in sorted(meant_in(g, called(tree)) - seen):
            seen.add(n)
            d = plainly(g.decls[n])
            if d[0] == "extern" or n in g.raw:
                return None, f"{n}, which is not written in Laser S"
            if d[0] in ("fn", "pub"):
                todo.append((n, d[5]))
    return None


def leads_out(stmts, inner=False):
    """The first statement that would end the turns after this one."""
    for s in stmts:
        if s[0] == "return" or s[0] == "break" and not inner:
            return s
        for part in s[2:]:
            if isinstance(part, list) and part and (got := leads_out([x for y in part for x in (y[1] if isinstance(y, tuple) and len(y) == 2 and isinstance(y[1], list) else [y]) if isinstance(x, tuple) and x and isinstance(x[0], str)],
                                                                    inner or s[0] in ("for", "while"))):
                return got
    return None


def price(g, tree, inside=()):
    """About how many operations this takes, or None if only a run can tell."""
    n = 0
    if isinstance(tree, tuple) and tree[:1] in (("while",), ("match",)):
        return None
    if isinstance(tree, tuple) and tree[:1] == ("for",):
        a, b, turn = g.const(tree[3]), g.const(tree[4]), price(g, tree[5], inside)
        return None if None in (a, b, turn) else (turn + 2) * max(0, b - a)
    if isinstance(tree, tuple) and tree[:1] == ("call",):
        if tree[2][0] == "name" and (d := g.decls.get(tree[2][2])) and (d := plainly(d))[0] in ("fn", "pub", "extern"):
            if d[2] in inside or d[0] == "extern" or d[2] in g.raw:
                return None
            if d[2] not in g.prices:
                g.prices[d[2]] = price(g, d[5], (*inside, d[2]))
            n = g.prices[d[2]]
        elif meant_in(g, called(tree)) or tree[2][0] == "dot" and tree[2][3] in (*GROWS, "pop", "remove", "cut") or tree[2][:1] == ("name",) and tree[2][2] in ("count", "same_items", "copy", "clear", "take"):
            n = None
    for x in tree if n is not None and isinstance(tree, (tuple, list)) else ():
        more = price(g, x, inside)
        if more is None:
            return None
        n += more
    return None if n is None else n + (isinstance(tree, tuple) and tree[:1] in (("bin",), ("at",), ("call",), ("set",), ("pick",)))


def without(x, seen):
    """The same tree without `at once`, and `seen` hears of each one that is gone."""
    if not isinstance(x, (tuple, list)):
        return x
    left = [s for s in x if not (isinstance(s, tuple) and s[:1] == ("once",) and len(s) == 4 and not seen.append(s[1]))]      # a field called `once` has a line and a type
    new = [without(y, seen) for y in left]
    return x if len(new) == len(x) and all(map(is_, new, x)) else type(x)(new)


def on_one_core(g):
    """Take `at once` out of a program that was looked at with it, so that nothing in here has a part in what ships. How often it was there."""
    seen, new = [], {id(d): d for d in g.decls.values()}
    new = {k: without(d, seen) for k, d in new.items()}     # one declaration may have two names
    for n, d in g.decls.items():
        g.decls[n] = new[id(d)]
    g.one_core = True
    return len(seen)


class Once:
    """A part of Body."""
    later = overlap = None

    def s_once(self, s):
        """It stands before the statements that it is about."""
        assert not self.g.one_core, "`at once` is still in a program that was to be without it"
        _, at, many, loop = s
        f = self.path[-1]
        what, calls = f.stmts[f.at + 1:f.at + 1 + many], set(self.calls)
        if self.waiting:
            self.fail(at, "a function that waits does one thing after the other. Let another function do this")
        run = lambda: self.side_by_side(at, what) if not loop else self.tasks(at, loop, what[0]) if is_tasks(s) else self.ahead(at, loop) if isinstance(loop, list) else self.turns(at, *loop, what[0])
        if self.g.hands and not self.sure:
            run()
            f.past = f.at + 1 + many
        else:
            names = dict(f.names)
            try:
                self.dry(run)
            finally:
                f.names, self.calls, self.later, self.overlap = names, calls, None, None

    def in_order(self, at, body):
        for x in nodes(body):
            if x[0] == "shared" or x[0] == "name" and (n := self.find(x[2])) and n.mode == "shared":
                self.fail(x[1], "what other threads may change at any time can't be in here: `at once` gives what the plain loop gives")
        if seen := ordered(self.g, body):
            self.fail(seen[0] or at, f"what runs at once has no order, so there can't be {seen[1]}")

    def turns(self, at, x, i, xs, by, body, plain):
        """The body of `for edit x, i in xs by n`."""
        whole = xs[2]
        t = self.find(whole).t
        if t == "?":                                        # that has been told already
            raise Quiet(at, "")
        if not (loan(t) or isinstance(t, tuple) and t[0] == "array" or listed(t)):
            self.fail(at, f"`for` goes through a list, not {say(t)}")
        self.g.piecemeal(t, at)
        if out := leads_out(body):
            self.fail(out[1], f"every turn runs, so a `{out[0]}` can't end the ones after it")
        self.in_order(at, body)
        sites = Sites(self.g, body, lambda n: n not in (x, i, whole) and self.known_here(n), x if by else None, edits=True, type_of=lambda n: (("loan", t[1]) if by else t[1]) if n == x else (v := self.find(n)) and v.t)
        sites.check()
        body = sites.body
        lent = {n: f"{n.strip()}$once" if n[0] == " " else n for n in sorted((free(body) | uses(by or ())) - {whole, x, i}) if self.find(n) and self.find(n).t != "?"}
        name = f"{self.d[2]}_once{line_in(self.g, at)}_{self.fresh('at')}"
        num, b = ("name", at, i), lambda op, x, y: ("bin", at, op, x, y)
        if by:                                              # a product that is less than the length, so nothing gets lost
            some = [("let", at, i, None, b("*%", ("name", at, "once$k"), by), None), ("place", at, "edit", x, ("cut", at, xs, num, ("call", at, ("name", at, "$min"), [by, b("-", ("dot", at, xs, "len"), num)]), True))]
        else:
            some = [("place", at, "edit", x, ("at", at, xs, num))]
        inner = under(("for", at, "once$k" if by else i, ("name", at, LO), ("name", at, HI), some + body), {**lent, whole: XS})
        if sites.targets:
            return self.turns_that_add(at, name, t, xs, lent, sites, inner, by, plain)
        d = "fn", at, name, [], None, [inner]
        self.g.decls[name], self.g.turns_of[name] = d, self.g.turns_of.get(self.d[2], self.d[2])
        self.g.given[name] = [("edit", XS, ("loan", t[1])), ("read", LO, "u32"), ("read", HI, "u32"), *((LENT, c, self.find(n).t) for n, c in lent.items())]
        cost = price(self.g, body)
        many, told = self.value(("dot", at, xs, "len"), "u32"), len(self.g.errors)
        if by:
            n = self.value(by, "u32")
            many = self.hold("u32", f"{many} / {n} + ({many} % {n} != 0)")
        many = many if self.settled(many) else self.hold("u32", many)
        later, self.overlap = [], []
        self.later = later
        try:
            self.call(self.g, name, [("edit", at, ("name", at, whole)), ("num", at, 0), ("num", at, 0), *(("name", at, n) if LENT == "read" else ("edit", at, ("name", at, n)) for n in lent)], at)
        except Wrong as e:
            if XS in str(e.what):
                n = next((n for n, c in lent.items() if re.search(rf"\b{re.escape(c)}\b", e.what)), "something")
                self.fail(at, f"a turn uses {n}, and that lies in what all of them change, or the other way round. Give what it needs a name before: `let` for a word, `read` for another list")
            raise
        finally:
            for e in self.g.errors[told:]:
                if e.what.endswith("may not change"):
                    e.what += CHANGES
        (_, params, texts, changed, _, _), = later
        self.by_value(at, lent, changed)
        overlap, self.overlap = self.overlap, None
        self.hand_out(name, [(name, params, [*texts[:1], "from", "to", *texts[3:]], None, None)], many, max(1, CHEAP // max(cost, 1)) if cost is not None else 1, overlap, plain)

    def turns_that_add(self, at, name, t, xs, lent, sites, inner, by, plain):
        """The same if they also add to something. If that may not fit, one core does all of it, because then the plain order says where it stops."""
        try:
            later, overlap, targets = self.compiled(at, name, [("edit", XS, ("loan", t[1]))], [("edit", at, xs)], lent, sites, [inner], LENT, FULL)
        except Wrong as e:
            if XS in str(e.what):
                self.fail(at, "a turn uses something that lies in what all of them change, or the other way round. Give what it needs a name before: `let` for a word, `read` for another list")
            raise
        if self.sure:
            return
        size = self.hold("u32", self.value(("dot", at, xs, "len"), "u32"))
        n = self.value(by, "u32") if by else None
        many = self.hold("u32", f"{size} / {n} + ({size} % {n} != 0)") if by else size
        done = self.go_ahead(at, name, later, overlap, targets, many, price(self.g, plain[5]), False, size, True)
        if done:
            self.put(f"if (!{done}) {{")
        self.s_for(plain)
        if done:
            self.put("}")

    def side_by_side(self, at, stmts):
        """Calls. All that they are given is worked out before the first one begins."""
        got, names, overlap = [], set(), []
        for s in stmts:
            self.now = s[1]
            e = s[2] if s[0] == "do" else s[4] if s[0] in ("let", "var") and s[4] and s[5] is None else (None,)
            if e[0] == "call" and e[2][0] == "dot" and (it := self.by_dot(e[2])):
                e = *e[:2], ("name", e[1], it[0]), [it[1], *e[3]]
            if e[0] != "call" or e[2][0] != "name" or self.g.decls.get(e[2][2], (None,))[0] not in ("fn", "pub", "anyfn"):
                self.fail(s[1], "in a block `at once` there are only calls of functions, also as `let x = f(…)`")
            if names & uses(e):
                self.fail(s[1], f"{min(names & uses(e))} is not there before all of these calls are done")
            names |= {s[2]} if s[0] != "do" else set()
            self.in_order(s[1], [s])
            if got and any(edits_in(self.g, [a[2:] if a[0] == "edit" else a for a in e[3]])):
                self.fail(s[1], "what this call is given is worked out before the calls above it begin, so nothing in there may change something. Do that before `at once`")
            if got and tries(e[3]):
                self.fail(s[1], "what this call is given is worked out before the calls above it begin, so a `try` in there would lead out without them. Do that before `at once`")
            for a in e[3]:
                self.sees(a, [x for _, _, _, lent, _, _ in (y for _, y in got) for x in lent if x[0]], True)
            later = self.later = []
            self.call(self.g, e[2][2], e[3], s[1])
            got.append((s, later[0]))
        for k, (s, (d, _, _, lent, _, _)) in enumerate(got):
            for _, (d2, _, _, lent2, _, _) in got[:k]:
                for edit, root, way, n, p, size, _, sure in lent:
                    for edit2, root2, way2, n2, p2, size2, _, sure2 in lent2:
                        how = meet(way, way2) if (edit or edit2) and root == root2 else "no"
                        if how == "yes" and sure and sure2 or how != "no" and along(way, way2) and any(map(dies, below(way, way2) + below(way2, way))):
                            self.fail(s[1], f"{n2} of {d2[2]} and {n} of {d[2]} may be the same thing, and one may change it")
                        elif how != "no":
                            overlap.append(f"lie_apart({p}, {size}, {p2}, {size2})")
        self.hand_out(f"{self.d[2]}_once{line_in(self.g, at)}_{self.fresh('at')}", [(d[2], params, texts, gives, x) for _, (d, params, texts, _, gives, x) in got], f"{len(got)}u", 0, overlap)
        for s, (_, _, _, _, gives, x) in got:
            if s[0] != "do":
                self.now = s[1]
                t = self.g.type(s[3], s[1], self.find) if s[3] else gives
                if gives is None:
                    self.fail(s[1], f"this gives nothing, so there is nothing to call {s[2]}")
                c = self.local(s, s[2], t, s[1])
                self.put(f"{c} = {self.given_up(t, self.fit(gives, x, t, s[1]), s[1])};")
                if x in self.held:
                    self.nothing(t, x)
                self.keeps(c, t, s[1])
                if s[0] == "let":
                    self.fixed.add(c)
                self.bind(s[2], t, c, s[0])
            elif isinstance(gives, tuple) and gives[0] == "or":
                self.fail(s[1], "this can fail. Give what it says a name")

    def by_value(self, at, names, lent):
        """What turns need and get as a value is read once, before the first one begins. So it can't be a name for something that they change."""
        for n in names:
            try:
                self.sees(("name", at, n), [x for x in lent if x[0]], True)
            except Wrong:
                self.fail(at, f"a turn uses {n.strip()}, which is a name for something in what the turns change. Say what it is before the loop: `let` gives a word a name of its own")

    def sees(self, e, edits, lent=False):
        """A value that is worked out for a later call must not be one that an earlier call changes. What is lent is looked at elsewhere, and how long a piece with a name is doesn't change."""
        if e[0] == "edit" or lent and e[0] in PLACES and self.lendable(e):
            return self.sees_way(e[2] if e[0] == "edit" else e, edits)
        if e[0] == "dot" and e[3] == "len" and loan(self.type_of(e[2])):
            return e[2][0] == "name" or self.sees(e[2], edits)
        if e[0] in PLACES and (e[0] != "name" or self.find(e[2])):
            p = self.dry(lambda: self.place(e))
            for _, root, way, n, *_ in edits:
                if any(r == root and meet(way, w) != "no" for r, w in p.places()):
                    self.fail(e[1], "an earlier call may change this, and here all are given what they need before the first one begins")
            return self.sees_way(e, edits)
        if e[0] == "call" and e[2][0] == "dot":             # `x.f(a)` looks at x, and has no field f
            e = "several", e[2][2], *e[3]
        if e[0] == "make":                                  # a record, and each part is a name and a value
            e = "several", *(x for _, x in e[3])
        for x in e[2:] if isinstance(e[0], str) and e[0] != "several" else e:
            if isinstance(x, (tuple, list)) and x:
                self.sees(x, edits)

    def sees_way(self, e, edits):
        """What somebody looks at on the way to a place: the numbers, and what it begins with, if that isn't a name."""
        while e[0] in PLACES and e[0] != "name":
            for x in e[3:]:
                if isinstance(x, tuple):
                    self.sees(x, edits)
            e = e[2]
        if e[0] != "name":
            self.sees(e, edits)

    def lendable(self, e):
        t = self.dry(lambda: self.place(e)).t if e[0] != "name" or self.find(e[2]) else None
        return t is not None and (loan(t) or not self.g.small(t))

    def put_off(self, d, params, texts, lent):
        """A call that somebody else will make: what it is given, and a place for what it gives."""
        later, self.later = self.later, None
        texts = [c if self.settled(c) or c[0] == "&" else self.hold(t, c) for (_, _, t), c in zip(params, texts)]
        gives, x = self.g.function(d)["gives"], ""
        if gives and self.g.owns(gives):
            x = self.own(gives, f"({self.g.c(gives)}){{0}}")
        elif gives:
            x = self.fresh()
            self.put(f"{self.declare(x, gives)};")
            self.fixed.add(x)
        later.append((d, params, texts, lent, gives, x))
        return gives, x

    def given_to(self, name, calls, sure):
        """One C function for all of these, and a record with what they are given."""
        g, given = self.g, f"Given_{name}"
        fields, values, lines, k = [], [], [], 0
        for j, (f, params, texts, gives, x) in enumerate(calls):
            out = []
            for (mode, n, t), c in zip(params, texts):
                if c in ("from", "to"):
                    out.append(c)
                    continue
                place = mode == "edit" and not loan(t) or not g.small(t)
                fields.append(f"{'const ' if place and mode == 'read' else ''}{g.at(t) if place else g.c(t)} {'*' if place else ''}a{k};")
                values.append(f"({g.at(t)} *){c}" if place and mode == "edit" else c)
                out.append(f"g->a{k}")
                k += 1
            if x:
                fields.append(f"{g.c(gives)} *r{j};")
                values.append(f"&{x}")
            lines.append(f"{f'*g->r{j} = ' if x else ''}{g.cname(g.decls[f])}({', '.join(out)});")
        g.types.append(f"typedef struct {{ {' '.join(fields)} }} {given};")
        run = f"run_{name}"
        text = f"    {given} *g = given; " + (lines[0] if sure else f"(void)g; for (; from < to; from++) switch (from) {{ {' '.join(f'case {j}: {x} break;' for j, x in enumerate(lines))} }}")
        g.made[run] = {"gives": None, "record": [], "places": {}, "at": self.now, "calls": {g.cname(g.decls[f]) for f, *_ in calls}, "text": text, "head": f"void {run}(void *given, u32 from, u32 to)"}
        self.calls.add(run)
        a = self.fresh("given")
        self.put(f"{given} {a} = {{{', '.join(values)}}};")
        return run, a

    def hand_out(self, name, calls, many, sure, overlap, plain=None):
        """Calls that overlap run one after the other. Turns can't do that in here, because a function relies on it that what it may change lies apart from the rest: then the `plain` loop runs where it stands."""
        run, a = self.given_to(name, calls, sure)
        go = f"once_({run}, &{a}, {many}, {sure});"
        self.put(f"if ({' && '.join(overlap)}) {go}{'' if plain else f' else {run}(&{a}, 0, {many});'}" if overlap else go)
        if overlap and plain:
            self.put("else {")
            self.s_for(plain)
            self.put("}")
