"""Lists that grow, and who owns them. LLP 0068.002.

An owner is a value with a list in it. Its C variable starts as zeros, and zeros are an owner of nothing. Whoever hands it over leaves
zeros behind, and each way out of a block ends what the block owns. So nothing is ended twice, and nothing has to be known about it.

A name for a place in a list is over once the list may have moved, ended or been written over. `over` has the names that are, on the
way that is being compiled."""
from names import ALL, CUT, INDEX, MEMORY, PLACES, along, below, dies, far, line_in, meet
from program import called, listed, loan, say
from rows import filled


MOVES = {"add": 1, "add_all": 1, "add_many": 2, "pop": 0, "remove": 1, "cut": 1, "room": 1}


def read_to_find(e):
    """The places that somebody looks at to find out where this one is: numbers of elements, the ends of a piece, and which of two it is."""
    if e[0] == "pick":
        return [x for y in e[2:5] for x in (read_to_find(y) if y is not e[2] else outermost(y))]
    there = e[3:] if e[0] in ("at", "cut") else ()
    return [x for y in there for x in outermost(y)] + (read_to_find(e[2]) if e[0] in PLACES and e[0] != "name" else [])


def outermost(e):
    """The places in this that lie in no other place of it."""
    if not isinstance(e, (tuple, list)):
        return []
    return [e, *read_to_find(e)] if e[:1] and type(e) is tuple and e[0] in PLACES else [x for y in e for x in outermost(y)]


def nothing_in(e):
    """`[]`, which is an empty piece wherever somebody only wants to read one."""
    return e[0] == "list" and not e[2]


class Lists:
    # Owners.
    def own(self, t, c, before="", after=""):
        """A value that nobody else has, in a variable of the block that we are in."""
        if self.waiting:
            self.fail(self.now, "a function that waits cannot own a list. It can be lent one")
        x, f = self.fresh("own"), self.path[-1]
        self.held[x] = t
        if f.loop:                                          # what a loop asks before each turn
            self.drop(x, t)
        f.own.append((x, t))
        if f.turns:                                         # a fact looks at one element after the other
            self.drop(x, t)
        self.put(f"{before}{x} = {c};{after}")
        self.fixed.add(x)
        return x

    def drop(self, c, t):
        self.put(f"{self.g.helper('drop', t)}(&{c});")

    def ends(self, frames):
        for f in frames:
            for x, t in reversed(f.own):
                self.drop(x, t)

    def owning(self):
        return any(f.own for f in self.path)

    def nothing(self, t, c):
        self.put(f"{c} = ({self.g.c(t)}){{0}};")

    def given_up(self, t, c, at):
        """Only what nobody else has can go somewhere else."""
        if self.g.owns(t) and c not in self.held:
            self.fail(at, f"{say(t)} stands for a device, and there is only one of it. Lend it with `edit`" if self.g.device(t) else f"this has a list, and two cannot own it. Say `copy(…)`, or `take(edit …)`, which leaves an empty one")
        return c

    def made(self, t, c, parts, at):
        """A record, a case or an array that was just put together from these."""
        if not self.g.owns(t):
            return c
        for x, y in parts:
            self.given_up(x, y, at)
        r = self.own(t, c)
        for x, y in parts:
            if y in self.held:
                self.nothing(x, y)
        return r

    def part_of(self, t, c):
        """What did not fail, out of a value that could."""
        x = self.own(t[1], f"{c}.x")
        self.nothing(t, c)
        return x

    def still_there(self, t, c):
        """A value to look at twice. What owns a list and lies in a variable stays there: this is another name for that place, and no copy, which wouldn't hear if the list moves."""
        if c in self.held or not self.by_place(t, c):
            return c if c in self.held else self.hold(t, c)
        x = self.fresh()
        self.put(f"{self.g.at(t)} *{x} = ({self.g.at(t)} *)&{c};")
        return self.placed(f"(*{x})", self.chosen.get(c))

    def fine_part(self, c):
        """What did not fail in a variable, which keeps it."""
        return self.placed(f"{c}.x", self.chosen.get(c), ("of", "Fine", 0))

    # Names that are over.
    def meets(self, root, way, more):
        return any(r == root and along(w, way) for r, w in more)

    def by_place(self, t, c):
        """Is this something that C only has the place of: a list, a piece, or what owns a list? What nobody else has doesn't count."""
        return (loan(t) or self.g.owns(t)) and c not in self.held

    def placed(self, c, places, *k):
        """This C leads to these places, or to a part of them. Whoever keeps it while the line goes on, or gives it a name, asks `lies_at`."""
        self.chosen.pop(c, None)
        if places is not None:
            self.chosen[c] = tuple((root, (*way, *k)) for root, way in places)
        return c

    def lies_at(self, t, c):
        """Where this lies, as far as somebody else could change it."""
        if not self.by_place(t, c):
            return ()
        if c not in self.chosen:
            self.fail(self.now, "nobody knows where this lies, so it can't be used here. Say `copy(…)`")
        return self.chosen[c]

    def in_use(self, places, mark, own=0):
        """What was worked out at `mark` is a piece of these places, and what came after it in this line must leave it alone. A run would see the new elements, or
        memory that somebody else has by now. The last `own` changes are what the line itself is about."""
        shakes, edits = mark
        if any(self.meets(root, way, places) for root, way in self.shakes[shakes:]) or any(r == root and meet(w, way) != "no" for r, w in self.edits[edits:len(self.edits) - own] for root, way in places):
            self.fail(self.now, "a list or a piece is used here, and what comes after it in the same line may change it. That can go into a `let` on the line before")

    def marked(self):
        return len(self.shakes), len(self.edits)

    def shaken(self, places, at, by=None):
        """What is owned here may have moved, ended or been written over. So may all that lies in its lists. `by` is a function and its parameter if that depends on what
        the function does, and nobody knows it yet: then whoever uses such a name asks, and `Program.names_over` answers when all is compiled."""
        for root, way in places:
            self.shakes.append((root, way))
            self.shifts.append((root, way, by, at))
            for f in self.path:
                for n in f.names.values():
                    if n.kind == "place" and any(self.meets(root, way, [(r, w)]) and any(map(dies, below(way, w))) for r, w in n.places()):
                        self.over.setdefault((id(n), by and (by, root, way)), (n, at))

    def may_have_moved(self):
        """For each parameter, the ways to what may have moved, ended or been written over in here, which function that depends on, and where it stands."""
        mine, out = {self.lent[n].root: n for _, n, _ in self.g.params(self.d)}, {}
        for root, way, by, at in self.shifts:
            if root in mine:
                short = far(way)
                out.setdefault((mine[root], short, by if len(short) == len(way) else None), at)      # behind a way that was cut nothing can be put
        return out

    def usable(self, n, name, at, turn="", over=None):
        self.asked.append((n, name, at))
        for (i, by), (_, where) in (self.over if over is None else over).items():
            if i == id(n):
                if not by:
                    self.gone(name, at, where, turn)
                self.open_names.append((by[0], by[2], [w for r, w in n.places() if r == by[1]], self.over_said(name, where, turn), at))

    def over_said(self, name, where, turn):
        who, then = ("what the loop goes through", "Change it after the loop, or go through a `copy`") if name[0] == " " else (name, "Name the place again")
        return f"{who} is over{turn}: what it leads to may have moved or ended at line {line_in(self.g, where)}{{}}. {then}"

    def gone(self, name, at, where, turn=""):
        self.fail(at, self.over_said(name, where, turn).format(""))

    def fork(self, jobs):
        """Ways that part and meet again. What is over on one of them is over afterwards, unless that way leads out."""
        start, after = dict(self.over), {}
        for job, leads_out in jobs:
            self.over = dict(start)
            job()
            if not leads_out:
                after.update(self.over)
        self.over = after or start

    def turning(self):
        """Before the first turn of a loop. What comes back is for after the last one."""
        outside = {id(n) for f in self.path for n in f.names.values()}
        return dict(self.over), len(self.asked), outside

    def turned(self, state, frame, leads_out):
        start, mark, outside = state
        back = {k: v for x in [*([] if leads_out else [self.over]), *frame.again] for k, v in x.items() if k not in start}
        for n, name, at in self.asked[mark:]:
            if id(n) in outside:
                self.usable(n, name, at, " in the next turn", back)
                self.asked.pop()
        self.over = {**start, **back, **{k: v for x in frame.outs for k, v in x.items()}}

    def quiet(self, p, mark, at):
        """Nothing that was worked out since may have changed the list that this is a place in."""
        if any(self.meets(root, way, p.places()) for root, way in self.shakes[mark:]):
            self.fail(at, "the list may change while the number of its element is worked out, so give the number a name first")

    def number_first(self, e):
        """`m.entries[m.entry(x)].many += 1`: the call that gives the number may change the list, so it is over before anybody looks where the list is."""
        def changes():
            mark, edits = self.marked()
            self.index(e[3], e[1])
            self.on_way, self.allowed = True, e[2]          # nothing is used here, not even if threads share it
            p, now = self.place(e[2]), self.edits[edits:]
            first = any(self.meets(root, way, p.places()) for root, way in self.shakes[mark:])
            for x in read_to_find(e[2]) if first else ():   # the list is looked up after the call, and nobody should have to know that
                if any(r == root and meet(w, way) != "no" for r, w in now for root, way in self.place(x).places()):
                    self.fail(e[1], "the call that gives the number may change the list, so it comes first. It also changes what says which elements these are, so give the number a name on the line before")
            return first
        n, fixed = self.n, set(self.fixed)
        first = not called(e[2]) and self.dry(changes)      # with a call on the way to the list as well, somebody else has to say which comes first
        self.n, self.fixed = n, fixed
        if not first:
            return e
        t, c = self.expr(e[3], "u32")
        c = self.hold(t, c)
        self.bind(f" {c}", t, c, "let", kind="line")        # only for this line, so no `wait` has to keep it
        return (*e[:3], ("name", e[1], f" {c}"), *e[4:])

    def choose(self, at, c, a, b):
        """One of two pieces. It may be in the place of either, and what it is a piece of lives as long as the function."""
        sides, places = [], []
        def side(x, other):
            keep, self.out = self.out, []
            if nothing_in(x):
                sides.append((*self.expr(x, ("loan", self.what_type(other)[1])), self.out))
            else:
                p = self.place(x)
                self.whole_list(p.t, at)
                sides.append((*((p.t, p.c) if loan(p.t) else self.lend(p.t, p.c)), self.out))
                places.extend([(r, (*w, ALL)) for r, w in p.places()] if listed(p.t) else p.places())
            self.out = keep
        self.lasting += 1
        self.fork([(lambda x=x, y=y: side(x, y), False) for x, y in ((a, b), (b, a))])
        self.lasting -= 1
        (t, x, xs), (t2, y, ys) = sides
        t, x, y = self.alike(t, x, t2, y, at)
        r = self.fresh()
        self.put(f"{self.declare(r, t)}; if ({c}) {{")
        self.out += [*xs, f"    {r} = {x}; }} else {{", *ys, f"    {r} = {y}; }}"]
        self.fixed.add(r)
        self.chosen[r] = tuple(places)
        return t, r

    # What can be done with a list.
    def type_of(self, e):
        """The type of a place, and nothing has happened."""
        n, fixed = self.n, set(self.fixed)
        t = self.dry(lambda: self.place(e)).t
        self.n, self.fixed = n, fixed
        return t

    def to_change(self, e, at):
        p = self.place(e)
        if p.mode not in ("var", "edit"):
            who = e
            while who[0] in ("dot", "at", "cut", "as"):
                who = who[2]
            self.fail(at, "this list may not change" + (f", because {who[2]} is only there to be read. `edit` belongs in front of a name that is lent for a change" if who[0] == "name" else ""))
        x = self.fresh("list")
        self.put(f"{self.g.c(p.t)} *{x} = &{p.c};")
        self.edits += p.places()
        return p, x

    def otherwise_stop(self, kind, at):
        return f"goto {self.orelse}" if self.orelse else self.stop(kind, at)

    def unheard(self, test):
        """What a check asks. With an `else:` something may be chosen by the answer, and then Clang doesn't hear the question: see PART_ in rt.h."""
        return f"PART_({test})" if self.orelse else test

    def more(self, x, n, at):
        self.put(f"if ({self.unheard((f'SHORT({self.code(MEMORY, at)}) || ' if self.orelse else '') + f'FULL({x}, {n})')}) {self.otherwise_stop(MEMORY, at)};")

    def list_call(self, e, t, name, args, at):
        if name not in MOVES:
            self.fail(at, f"a list has {', '.join(MOVES)} and len, and no {name}")
        if len(args) != MOVES[name]:
            self.fail(at, f"{name} takes {MOVES[name] or 'nothing'}")
        inner = t[1]
        if name == "add":
            v = self.given_up(inner, self.value(args[0], inner), args[0][1])
            v = v if self.settled(v) else self.hold(inner, v)
            p, x = self.to_change(e, at)
            self.more(x, 1, at)
            was = self.before([p])
            self.added(p, x, inner, v)
            self.after(p, "add", was and was[0], first="LIST.len - 1")
        elif name == "add_all":
            if self.g.owns(inner):
                self.fail(at, f"each {say(inner)} has an owner, so add them one by one")
            q = self.place(args[0]) if args[0][0] in PLACES and self.const(args[0]) is None else None
            v = self.fit(q.t, q.c, ("loan", inner), args[0][1]) if q else self.value(args[0], ("loan", inner))
            v = v if self.settled(v) else self.hold(("loan", inner), v)
            mark, src = self.marked(), self.source(args[0], v)
            p, x = self.to_change(e, at)
            from_ = q.places() if q else self.lies_at(("loan", inner), v)
            self.in_use(from_, mark, len(p.places()))
            moves = any(self.meets(root, way, from_) for root, way in p.places())
            v, start = self.itself(x, v, ("loan", inner)) if moves else (v, None)
            self.more(x, f"{v}.len", at)
            if start:
                self.put(f"if ({start} != ~0ull) {v}.p = (void *)((char *){x}->p + {start});")
            was = self.before([p])
            self.joined(p, x, v)
            self.after(p, "add", was and was[0], first=f"LIST.len - {v}.len", src=src)
        elif name == "add_many":
            if self.g.owns(inner) and not self.g.many_types(self.d[2]):      # one text for many types: there it adds copies
                self.fail(at, f"each {say(inner)} has an owner, so add them one by one")
            if self.g.owns(inner):
                self.no_other(at)
            (_, n, _), (_, v, _) = self.together([lambda: ("u32", self.value(args[0], "u32")), lambda: (inner, self.value(args[1], inner))])
            n, v = n if self.settled(n) else self.hold("u32", n), v if self.settled(v) else self.hold(inner, v)
            mark, from_ = self.marked(), self.lies_at(inner, v)     # each copy is made of what is in there
            p, x = self.to_change(e, at)
            self.in_use(from_, mark, len(p.places()))
            self.more(x, n, at)
            was = self.before([p])
            self.repeated(p, x, inner, n, v)
            self.after(p, "add", was and was[0], first=f"LIST.len - {n}", one=v)
        elif name == "pop":
            p, x = self.to_change(e, at)
            was = self.before([p])
            r = self.popped(p, x, inner, self.otherwise_stop(INDEX, at))
            self.after(p, "less", was and was[0])
            self.shaken(p.places(), at)
            return inner, r
        elif name == "remove":                              # from the middle, and those behind it move up
            n = self.value(args[0], "u32")
            n = n if self.settled(n) else self.hold("u32", n)
            p, x = self.to_change(e, at)
            was = self.before([p])
            r = self.removed(p, x, inner, n, self.otherwise_stop(INDEX, at))
            self.after(p, "out", was and was[0], first=n)
            self.shaken(p.places(), at)
            return inner, r
        else:
            n = self.value(args[0], "u32")
            n = n if self.settled(n) else self.hold("u32", n)
            p, x = self.to_change(e, at)
            if name == "room":
                self.more(x, n, at)
            else:
                was = self.before([p])
                self.shortened(p, x, inner, n, self.otherwise_stop(CUT, at))
                self.after(p, "less", was and was[0])
        self.shaken(p.places(), at)
        return None, ""

    # What that does to memory. For a proof it is something else: see stops.py.
    def itself(self, x, v, t):
        """This piece may lie in the list that takes it on, which may move. So: a name for it that can follow, and how far from the start of the list it is.
        That is asked before the list grows: what lies behind it now may be another one's, and closer than the list will be long."""
        v = self.hold(t, v)
        return v, self.hold("u64", f"{v}.len && (u64)(uintptr_t){v}.p - (u64)(uintptr_t){x}->p < {x}->room * (u64)sizeof *{v}.p ? (u64)(uintptr_t){v}.p - (u64)(uintptr_t){x}->p : ~0ull")

    def added(self, p, x, inner, v):
        self.put(f"{x}->p[{x}->len++] = {v};")
        if v in self.held:
            self.nothing(inner, v)

    def joined(self, p, x, v):
        self.put(f"if ({v}.len) append_({x}->p + {x}->len, {v}.p, {v}.len * (u64)sizeof *{v}.p, ({x}->room - {x}->len) * (u64)sizeof *{v}.p), {x}->len += {v}.len;")

    def repeated(self, p, x, inner, n, v):
        one, v = ("", f"{self.one_more(inner, self.now)}(&{v}, {self.code(MEMORY, self.now)})") if self.g.owns(inner) else (filled(self.g, inner, v) + " ", "one")
        self.put(f"{{ {one}{self.g.at(inner)} *new = {x}->p + {x}->len; for (u32 k = 0; k < {n}; k++) new[k] = {v}; {x}->len += {n}; }}")

    def popped(self, p, x, inner, else_):
        self.put(f"if ({self.unheard(f'!{x}->len')}) {else_};")
        last = f"{x}->p[--{x}->len]"
        return self.own(inner, last) if self.g.owns(inner) else self.hold(inner, last)

    def removed(self, p, x, inner, n, else_):
        self.put(f"if ({self.unheard(f'{n} >= {x}->len')}) {else_};")
        r = self.own(inner, f"{x}->p[{n}]") if self.g.owns(inner) else self.hold(inner, f"{x}->p[{n}]")
        self.put(f"{x}->len--, copy_({x}->p + {n}, {x}->p + {n} + 1, ({x}->len - {n}) * (u64)sizeof *{x}->p);")
        return r

    def shortened(self, p, x, inner, n, else_):
        self.put(f"if ({self.unheard(f'{n} > {x}->len')}) {else_};")
        self.put(f"while ({x}->len > {n}) {{ JUMP; {self.g.helper('drop', inner)}(&{x}->p[--{x}->len]); }}" if self.g.owns(inner) else f"{x}->len = {n};")

    def taken(self, p):
        x = self.fresh("list")
        self.put(f"{self.g.c(p.t)} *{x} = &{p.c};")
        r = self.own(p.t, f"*{x}")
        self.nothing(p.t, f"*{x}")
        return r

    def replaced(self, p, v):
        x = self.fresh("list")
        self.put(f"{self.g.c(p.t)} *{x} = &{p.c};")
        self.drop(f"*{x}", p.t)
        self.put(f"*{x} = {v};")
        self.nothing(p.t, v)

    def one_more(self, t, at):
        """The C function that makes one more of these, with memory of its own."""
        if self.g.device(t):
            self.fail(at, f"{say(t)} stands for a device, and there is only one of it. Lend it with `edit`")
        return self.g.helper("copy", t)

    def copy_of(self, t, c, at):
        c = (c if self.settled(c) else self.hold(t, c)) if loan(t) else self.address(t, c)
        return self.own(("list", t[1]) if loan(t) else t, f"{self.one_more(t, at)}({c}, {self.code(MEMORY, at)})")

    def filled_with(self, r, inner, got, at):
        self.more(f"(&{r})", len(got), at)
        for c in got:
            self.put(f"{r}.p[{r}.len++] = {c};")
            if c in self.held:
                self.nothing(inner, c)

    def take(self, e, at):
        """All of it, and an empty one stays behind."""
        if e[0] != "edit":
            self.fail(at, "take needs `edit`, because it leaves an empty one behind")
        if self.g.many_types(self.d[2]) and not self.g.owns(t := self.type_of(e[2])) and not loan(t):       # one text for many types: some have no list
            return self.expr(e[2])
        p = self.place(e[2])
        if self.g.device(p.t):
            self.fail(at, f"{say(p.t)} stands for a device, and an empty one says nothing about it")
        if not self.g.owns(p.t) or loan(p.t):
            self.fail(at, f"{say(p.t)} has no list of its own, so there is nothing to take")
        if p.mode not in ("var", "edit"):
            self.fail(at, "this may not change")
        was = self.before([p])
        r = self.taken(p)
        self.after(p, "set", was and was[0])
        self.edits += p.places()
        self.shaken(p.places(), at)
        return p.t, r

    def no_other(self, at):
        if self.orelse:
            self.fail(at, "if there is no memory left for a copy, the program stops, and no `else` takes that. So copy in a line before, or leave out the `else`")

    def copied(self, e, at, want=None):
        """The same once more, with memory of its own."""
        t, c = self.expr(e)
        if t is not None and not loan(t) and c in self.held:
            return t, c
        if self.g.many_types(self.d[2]) and t is not None and not loan(t) and not self.g.owns(t) and (t == want or t[0] != "array"):
            return t, c
        self.no_other(at)
        if loan(t) or isinstance(t, tuple) and t[0] == "array" and not self.g.owns(t):
            return ("list", t[1]), self.copy_of(*self.lend(t, c), at)
        if t is None or not self.g.owns(t):
            self.fail(at, f"{say(t)} has no list, so it is copied without being asked")
        return t, self.copy_of(t, c, at)

    def filled(self, e, t):
        """`[]`, or a list with these in it."""
        inner = t[1]
        got = self.together([lambda x=x: (inner, self.given_up(inner, self.value(x, inner), x[1])) for x in e[2]])
        r = self.own(t, f"({self.g.c(t)}){{0}}")
        if got:
            self.filled_with(r, inner, [c for _, c, _ in got], e[1])
        return t, r

    def over_written(self, p, v, t, at):
        """Something else takes the place of an owner, which ends."""
        self.replaced(p, v)
        self.edits += p.places()
        self.shaken(p.places(), at)


class ListsShown:
    """The same in a proof."""

    def lies_at(self, t, c):
        """What ships is refused if nobody knows where this lies. A proof has copies of its own of many things, and looks at what changes in another way."""
        return self.chosen.get(c, ())
