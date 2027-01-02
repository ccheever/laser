"""What a function needs, gives and keeps, also of every element: `gives each x, i in xs: i == 0 or xs[i - 1] <= x`. LLP 0068.005.

A run goes through the elements. A proof never says "for all". To show a fact it takes any one element. To use it, it takes the fact for just those numbers of
elements that somebody looks at, and for these it also knows what a change of other elements has left alone."""
from names import FACTS, KEEP, NEEDS, Frame, Name, ends_with, facts, nodes, tries
from generic import meant_in
from program import called, cid, listed, loan, number, real, say
from raw import lets_in
from syntax import Wrong

LISTS = ("name", "dot", "at", "cut", "call")


def everies(e):
    """How many `each` stand in one another here."""
    return 1 + everies(e[6]) if e[0] == "every" else 0


PAIRS = {}                                                  # what has been made of a line stays, because C variables go by it
BEHIND = {}                                                 # the inner ones of those, and what the number of the outer element is called


def pairs(e):
    """`each x before y in xs: c` is `each x, i in xs: each y in xs[i + 1..<xs.len]: c`."""
    if id(e) not in PAIRS:
        PAIRS[id(e)] = e, paired(e)
        if e[4]:
            BEHIND[id(PAIRS[id(e)][1][6])] = PAIRS[id(e)][1][3]
    return PAIRS[id(e)][1]


def paired(e):
    _, at, n, i, m, xs, c = e
    if not m:
        return e
    k = "number of " + n
    return "every", at, n, k, None, xs, ("every", at, m, None, None, ("cut", at, xs, ("bin", at, "+", ("name", at, k), ("num", at, 1)), ("dot", at, xs, "len"), False), c)


def olds(d):
    """What is asked for as it was at first: the name of a parameter, or the way to a field in one, as in old(xs) or old(d.text.len)."""
    return {old_way(x) for s in nodes(d[5]) if s[0] in FACTS for x in nodes(s) if old_way(x)}


def old_way(x):
    if x[0] != "call" or x[2][0] != "name" or x[2][2] != "old" or not x[3]:
        return None
    way, e = [], x[3][0]
    while e[0] == "dot":
        way, e = [e[3], *way], e[2]
    return ".".join([e[2], *way]) if e[0] == "name" else None


class Facts:
    """A part of Body."""

    def fact(self, s, act):
        asks = {x for w in meant_in(self.g, called(s[2])) for x in self.g.reach(w, True)}
        if tries(s[2]):
            self.fail(s[1], "a fact only looks, or what ships would do something else")
        if asks & {self.d[2], *self.g.copies.get(self.d[2], ())[:1]}:
            self.fail(s[1], f"a fact about {self.d[2]} asks {self.d[2]} again, and that never ends")
        sure, looks, self.sure, self.looks, self.asserts = self.sure, self.looks, True, False, True

        def check():
            had = len(self.edits)
            self.check(s[2], act, "SOME" if s[0] == "keep" else "MOST")
            return len(self.edits) > had
        if self.g.only_ships():
            edits = self.dry(check)
        else:
            self.put("#ifndef SHIP")
            edits = check()
            self.put("#endif")
        self.sure, self.looks, self.asserts = sure, looks, False
        if edits or any(self.g.decls[x][0] == "extern" for x in asks):
            self.fail(s[1], "a fact only looks, or what ships would do something else")

    def check(self, e, act, some=None):
        """Do this if it isn't so. Of a long list a loop looks only at some elements in each turn, the first and the last among them. Other facts do so in very long ones, and an
        `assert`, which ships, never does."""
        if e[0] != "every":
            return self.put(f"if (!{self.value(e, 'bool')}) {act};")
        e = pairs(e)
        n = self.list_of(e)
        self.every(e, n, act, some)
        self.ends([self.path[-1]])
        self.path.pop()

    def list_of(self, e):
        """Gives the list a name of its own, in a frame of its own, and tells how long it is."""
        _, at, _, _, _, xs, c = e
        if id(e) in BEHIND:                                 # the elements behind another one need no list of their own
            self.path.append(Frame([], names={" list1": self.path[-1].names[" list2"], BEHIND[id(e)]: self.path[-1].names[BEHIND[id(e)]]}))
            return self.place(("dot", at, ("name", at, " list1"), "len")).c
        if everies(e) > 2:
            self.fail(at, "two `each` in one another are as many as fit here")
        if xs[0] not in LISTS:
            self.fail(at, "`each` goes through a list that has a name, or a piece of one")
        self.path.append(Frame([]))
        p = self.place(xs)
        if not (isinstance(p.t, tuple) and p.t[0] in ("array", "loan", "list")):
            self.fail(at, f"`each` goes through a list, and this is {say(p.t)}")
        self.g.piecemeal(p.t, at)
        name = f" list{everies(e)}"
        self.call_it(e, name, p, "read", at)
        return self.place(("dot", at, ("name", at, name), "len")).c

    def one_of(self, e, k, within=0):
        """The names for one element, which is there. A proof wants to know `within` which one of those that it has chosen."""
        _, at, n, i, _, _, _ = e
        i = i or f" number{everies(e)}"
        self.bind(i, "u32", k, "let")
        if n != "_":
            self.within = within
            self.call_it(e, n, self.place(("at", at, ("name", at, f" list{everies(e)}"), ("name", at, i))), "read", at)

    def every(self, e, n, act, some):
        k = i = self.fresh("k")
        if id(e) in BEHIND:
            first = f"{self.path[-1].names[BEHIND[id(e)]].c} + 1"
            n, i = f"({n} - ({first}))", f"({first} + {k})"
        self.put(f"for (u32 {k} = 0; {k} < {n}; {k} = {f'{some}_NEXT({k}, {n})' if some else f'{k} + 1'}) {{ JUMP;")      # see rows.py
        self.one_of(e, i)
        was, self.path[-1].turns = self.path[-1].turns, True
        self.check(e[6], f"{{ if (showing) printf(\"  at element %u:\\n\", {i}); {act}; }}" if act.startswith("stops(") or act.startswith("{") else act, some)
        self.path[-1].turns = was
        self.put("}")

    def leading(self, s, block, where):
        if self.waiting or block is not self.path[-1].stmts or s not in facts(block, s[0]):
            self.fail(s[1], f"`{s[0]}` stands at the start of a {where}" + (", but not of one that waits" if self.waiting else ", above every `let`, because whoever calls it reads it. So write out what the names in it stand for" if s[0] == "needs" else "") +
                      f". To call the function {s[0]}, write `x.{s[0]}(…)`, or give it another name" * (s[0] in self.g.decls))

    def s_needs(self, s):
        self.leading(s, self.d[5], "function")
        if self.d[0] != "fn" and not lets_in(self.g, self.d, s[2]):
            of = next((n for n, p in self.lent.items() if self.g.device(p.t) and any(x[0] == "name" and x[2] == n for x in nodes(s[2]))), None)
            if of:
                self.fail(s[1], f"nobody knows how {of} is when {self.d[2]} begins. A `raw` function can bring it into a state that is known, and say so with `gives`")
            self.fail(s[1], f"nobody makes sure of what C or a law brings along. So say what happens if it isn't there: `if not ({self.as_written(s[1], 'needs ')}): return{' …' * (self.d[0] != 'law' and self.d[4] is not None)}`")
        self.fact(s, self.stop(NEEDS, s[1]))

    def s_gives(self, s):
        self.leading(s, self.d[5], "function")              # each `return` looks at it

    def s_fails(self, s):
        self.leading(s, self.d[5], "function")
        if not (isinstance(self.gives, tuple) and self.gives[0] == "or"):
            self.fail(s[1], f"{self.d[2]} cannot fail, because it does not say `or` and what goes wrong")

    def s_keep(self, s):
        self.leading(s, self.path[-2].loop and self.path[-2].loop[-1], "loop")        # and so does each turn at this

    def kept(self, body, act=None):
        for s in facts(body, "keep"):
            self.fact(s, act or self.stop(KEEP, s[1]))

    def given(self, v, act=None, names=None):
        """Look at a result, or at what a function without one leaves behind. A fact about it only sees what was lent: a local
        with the same name is something that nobody outside knows. `fails` is the same for what went wrong."""
        either = isinstance(self.gives, tuple) and self.gives[0] == "or"
        path = self.path
        for s in ends_with(self.d):
            fails = s[0] == "fails"
            if fails and not either:
                continue                                    # that was told where it stands
            t, c = (self.gives[2], f"({self.g.c(self.gives[2])})((u32){v}.why - 1)") if fails else (self.gives[1], f"{v}.x") if either else (self.gives, v)
            self.path = [Frame([], names=self.lent if names is None else names), Frame([], names={"result": Name(t, c, "read")} if t else {})]
            self.put(f"if ({'' if fails else '!'}{v}.why) {{" if either else "{")
            self.fact(s, act or self.stop(FACTS[s[0]], s[1]))
            self.ends(self.path)
            self.put("}")
            self.path = path

    # What was there when the function began.
    def old_name(self, e, at):
        n = old_way(e) or self.fail(at, "old(…) takes the name of an `edit` parameter, or of a field in one")
        got = self.find("old " + n)
        if not got:
            self.fail(at, f"old(…) is what one of the `edit` parameters was when the function began, and stands in `gives` and `keep`" + ("" if self.find(n.split(".")[0]) else f". There is no {n.split('.')[0]} here"))
        return got.t, self.placed(got.c, ())                  # a copy that nobody else has

    def keep_olds(self):
        mark = len(self.out)
        for n in sorted(olds(self.d)):
            p = self.lent.get(n.split(".")[0])
            if not p or p.mode != "edit":
                self.fail(self.d[1], f"old({n}): only what is lent to `edit` has been something else before")
            t, c = self.field_of(p.t, p.c, n)
            c = p.known(c) if isinstance(t, str) else c
            if self.g.owns(t) or loan(t) and self.g.owns(t[1]):
                self.fail(self.d[1], f"old({n}) would need a copy of all the lists in there, so name the one that is meant, as in old({n}.name)")
            self.lent["old " + n] = self.path[0].names["old " + n] = self.first(Name(t, c, "read"), cid(n.replace(".", "__")))
        if self.g.only_ships():                             # only facts speak of them
            del self.out[mark:]

    def field_of(self, t, c, n):
        """The type and the C for one field in a parameter. A list is seen as a piece, all of it."""
        for k in n.split(".")[1:]:
            if k == "len" and isinstance(t, tuple) and t[0] in ("array", "loan", "list"):
                self.g.piecemeal(t, self.d[1])
                t, c = "u32", f"{t[2]}u" if t[0] == "array" else f"{c}.len"
            elif isinstance(t, tuple) and t[0] == "struct" and k in dict(self.g.fields(t)):
                t, c = dict(self.g.fields(t))[k], f"{c}.{cid(k)}"
            else:
                self.fail(self.d[1], f"old({n}): {say(t)} has no {k}")
        return (("loan", t[1]), self.hold(("loan", t[1]), self.fit(t, c, ("loan", t[1]), self.d[1]))) if listed(t) and not self.g.owns(t[1]) else (t, c)

    def first(self, p, n):
        t = self.g.c(p.t)
        self.put("#ifndef SHIP")
        if loan(p.t):
            e = self.g.at(p.t[1])
            self.put(f"{e} *copy_{n} __attribute__((cleanup(free_copy))) = malloc({p.c}.len * sizeof({e}) + 1); memcpy(copy_{n}, {p.c}.p, {p.c}.len * sizeof({e}));")
            self.put(f"const {t} old_{n} = {{copy_{n}, {p.c}.len}};")
        else:
            self.put(f"const {t} old_{n} = {p.c};")
        self.put("#endif")
        return Name(p.t, f"old_{n}", "read")
