"""Words that threads share for longer than a call. LLP 0068.011.

`shared r: Ring` is a third way to lend something, beside `read` and `edit`: other threads may change it at any time, and so may this function. So nobody can look at it, or
write to it, like at anything else. There are five things that can be done with a word in there, each as one step that no other thread sees half of: `load`, `store`, `swap`,
`add` and `swap_if`. What they give is a value of its own, and nothing is known about it but its type.

Nothing that is only read or edited can be such a place. So `read` still says that nothing changes, and `edit` that nobody else is there. Threads come from outside, through `pub`
functions: nothing in here begins one, and `at once` has no part in this."""
from math import gcd

from names import INDEX, PLACES, UNEVEN, Name, Wrong, nodes
from program import BITS, listed, loan, say, word

# How much else becomes certain with a step, as C calls it: for looking, for writing, and for both.
ORDERS = {None: ("SEQ_CST",) * 3, "handoff": ("ACQUIRE", "RELEASE", "ACQ_REL"), "relaxed": ("RELAXED",) * 3}
STEPS = {"load": 0, "store": 1, "swap": 1, "add": 1, "swap_if": 2}
HOW = "is shared with other threads, so it is only used in steps, word by word: `x.load()`, `x.store(y)`, `x.swap(y)`, `x.add(y)` and `x.swap_if(old, new)`"


def begins(g, t):
    """C sees to it that something like this begins at a multiple of that, wherever it lets it lie with gaps before it. What is nothing but words begins where its words want it: see `even`."""
    if g.size(t) is not None:
        return min(g.even(t), 16)
    if listed(t) or loan(t):
        return 4
    return max((begins(g, x) for _, x in g.fields(t)), default=1) if isinstance(t, tuple) and t[0] == "struct" else begins(g, t[1]) if isinstance(t, tuple) and t[0] == "array" else 1


def widest(g, t):
    """The size of the largest word in here."""
    return BITS[t] // 8 if word(t) else widest(g, t[1]) if t[0] in ("array", "loan") else max(widest(g, x) for _, x in g.fields(t))


def fit_to_share(g, t, at):
    """Threads share words, and what is made of them. Each has to lie where the processor can change it in one step."""
    def look(t, start, what):
        if word(t):
            if start % (BITS[t] // 8):
                raise Wrong(at, f"{what} would begin at byte {start}. What threads share has to begin at a multiple of its size, so put the larger words first")
        elif isinstance(t, tuple) and t[0] in ("array", "loan"):
            look(t[1], start, what)
            if g.size(t[1]) % widest(g, t[1]):
                raise Wrong(at, f"{say(t[1])} has {g.size(t[1])} bytes, so in the next one the words would not begin at a multiple of their size")
        elif isinstance(t, tuple) and t[0] == "struct" and g.size(t):
            for n, x in g.fields(t):
                look(x, start, f"{n} of {say(t)}")
                start += g.size(x)
        else:
            raise Wrong(at, f"threads share words, and records and arrays of them, not {say(t)}")
    look(t, 0, "this")


def even_words(g, t, n, size, at):
    """C that looks if what somebody hands over begins where its words can be changed in one step."""
    w = widest(g, t)
    return f"if ((uintptr_t){n} % {w}{f' && {size}' if size else ''}) stops({at});" if w > 1 else ""


class Shares:
    """A part of Body."""
    allowed = None                                          # the place that is about to be used in a way that is fine for what threads share

    def shared_place(self, e, step=None):
        """The place, if threads share it and this is one."""
        if e[0] not in PLACES or self.is_case(e) or not any(n.mode == "shared" for n in map(self.find, {x[2] for x in nodes(e) if x[0] == "name"}) if n):
            if step in STEPS and step != "add":
                self.fail(e[1], f"only what a function is lent as `shared` has {step}")
            return None
        self.allowed = e
        p = self.dry(lambda: self.place(e))
        return p if p.mode == "shared" else None

    def look_shared(self, e, p, allowed):
        """All ways to use a place come through here."""
        if p.mode == "shared" and allowed is not e:
            self.fail(e[1], ("this " if e[0] != "name" else f"{e[2]} ") + HOW)
        return p

    def argument_shared(self, mode, n, t, a, at, lent):
        """Lend something so that other threads may have it too."""
        if mode != "shared" or a[0] != "shared":
            self.fail(at, f"other threads may have {n} too, so write `shared`" if mode == "shared" else f"{n} is lent {'to be changed, so write `edit`' if mode == 'edit' else 'to be read, so leave out `shared`'}")
        have = self.shared_place(a[2])
        self.allowed = a[2]
        got = self.argument("shared", n, t, ("shared", at, a[2]), at, lent)
        w = widest(self.g, t)
        if w > 1 and (not have or any(x[0] == "as" for x in nodes(a[2]))):       # what is shared already begins right, but not what is seen as larger words
            self.even_start(a[2], t, got[1], w, at)
        return got

    def even_start(self, e, t, c, w, at):
        """It has to begin where its words can be changed in one step."""
        c = f"(uintptr_t){c}{'.p' * loan(t)} % {w}"
        self.put(f"if ({self.unheard(c)}) {self.otherwise_stop(INDEX, at)};")

    def for_c(self, params, texts, at):
        """C may read a word only where it may begin, and counts on that. A variable begins right, and so do a list, a table and what has no name. But nobody knows it of bytes that are seen as words, of a
        part of a record whose words lie side by side, and of what was lent to this function. And an empty list lies nowhere, but C may ask for a place, as `nonnull` and `memcpy` do."""
        k = 0
        for mode, _, t in params:
            much, to = f"{texts[k + 1]} && " if loan(t) else "", self.wanted(mode, t)
            if to > 1:
                self.put(f"if ({much}(uintptr_t){texts[k]} % {to}) {self.stop(UNEVEN, at)};")
            if loan(t):
                texts[k] = f"LENT({texts[k]}, {texts[k + 1]})"
            k += 1 + loan(t)

    def wanted(self, mode, t):
        """C counts on it that what it is lent like this begins at a multiple of that."""
        from js_types import layout
        return layout(self.g, t[1] if loan(t) else t)[1] if mode != "shared" and self.g.lies(mode, t) else 1

    def asked_for_c(self, d, params, args, at):
        """Only a proof has to ask whether that can fail: see SharesShown."""

    def kept_by_c(self, d, params, args):
        """C may keep a place and give it to a thread, and so may instructions. So what it is lent like that has to be shared here too, however many calls lie between. A law stands for those outside who share
        something, so what it calls may hand that on."""
        from generic import gets_to_c
        if d[0] != "extern" and (self.d[0] == "law" or self.d[2] in getattr(self.g, "laws", ())):
            return
        for (mode, n, _), a in zip(params, args):
            by = mode == "shared" and a[0] == "shared" and not self.shared_place(a[2]) and gets_to_c(self.g, d, n)
            if by:
                self.fail(a[1], f"C may keep {n} and give it to a thread, so it has to be shared here too" if by[0] == "extern" else
                          f"the instructions of {by[2]} may keep {n}, and then an interrupt or a thread has it as well. So it has to be shared here too, and comes in through a `pub fn`")

    def e_shared(self, e, want):
        self.fail(e[1], "only a function can be lent something, as `shared` too")

    def step_shared(self, e, p, name, args, at):
        """One step with a word that threads share."""
        w, need = p.t, STEPS.get(name)
        if need is None or not word(w):
            self.fail(at, f"this {HOW}" if word(w) else f"{say(w)} is not one word. It {HOW}")
        order = self.g.plan.written(args[need][2]) if len(args) == need + 1 and args[need][0] == "name" else None
        order = order if order in ORDERS else None
        if len(args) != need + bool(order):
            self.fail(at, f"{name} takes {['nothing', 'one word', 'what it was and what it will be'][need]}, and then perhaps `handoff` or `relaxed`")
        self.allowed = e
        p = self.place(e)
        if BITS[w] > 8 and any(x[0] == "as" for x in nodes(e)):
            self.even_start(e, w, f"&{p.c}", BITS[w] // 8, at)
        mark = len(self.out)
        got = self.together([lambda x=x: (w, self.value(x, w)) for x in args[:need]])
        values = [c if self.settled(c) else self.hold(w, c) for _, c, *_ in got]
        self.from_before(p, mark)                           # the word is looked up first, as in any other call by a dot
        if name != "load":
            self.edits += p.places()
        looks, writes, both = ORDERS[order]
        return self.stepped(p, w, name, values, writes if name == "store" else looks if name == "load" else both, looks)

    def stepped(self, p, w, name, values, how, fails):
        text = f"{name.upper()}_({', '.join([w, p.c, *values, how, *[fails] * (name == 'swap_if')])})"
        if name == "store":
            self.put(text + ";")
            return None, ""
        return w, self.hold(w, text)


class SharesShown:
    """The same for the prover: what a word gives is any value."""

    def even_start(self, e, t, c, w, at):
        """The prover has a copy and doesn't know where it came from."""
        self.put(f"if ({'nondet_bool()' if self.begins_at(e, False)[0] % w else '0'}) {self.otherwise_stop(INDEX, at)};")

    def asked_for_c(self, d, params, args, at):
        """Does what C is lent begin where C may read it? What this function was lent begins where its type wants it, as whoever calls is asked for that, like for what a function `needs`:
        if it gets to C from there, and isn't sure to begin right, the check can fail here. C itself may hand over nothing else."""
        from generic import gets_to_c
        told = d[0] == "extern" and self.g.cname(d) == d[2]
        for (mode, n, t), a in zip(params, args):
            a, x = a[2] if a[0] == "edit" else a, t[1] if loan(t) else t
            words = self.g.size(x) is not None and mode != "shared" and self.g.lies(mode, t)      # of anything else nobody has seen other bytes, so it lies where C has put it
            to = self.wanted(mode, t) if told else begins(self.g, x) if words else 1
            there = loan(t) or a[0] in PLACES and self.const(a) is None and not self.is_case(a)      # what isn't is made for this call
            odd = to > 1 and words and there and self.begins_at(a)[0] % to
            if to > 1 and told or odd and gets_to_c(self.g, d, n, False):
                self.put(f"if ({'nondet_bool()' if odd else '0'}) {self.stop(UNEVEN, at)};")

    def begins_at(self, e, lent=True):
        """This place begins at a multiple of that, always. And its type. What C laid out begins right, and so does what a list owns. But in a record of nothing but words they lie side by side, so there it
        depends on what comes before, and `bytes[1..+8]` begins anywhere. `lent`: may we count on what this function was lent? Nothing is worked out here, as that has checks of its own."""
        g, kind = self.g, e[0]
        if kind == "name" and ((n := self.find(e[2])) or g.decls.get(e[2], " ")[0] == "const"):
            t = n.t if n else g.table(g.decls[e[2]])[0]
            if n and (n.kind in ("lent", "place") or loan(t)):
                part = n.way and isinstance(n.way[-1], tuple) and n.way[-1][0] == "of"       # of a sum, and there C leaves gaps
                return 1 if not lent else self.begins_at(n.made_of)[0] if n.made_of else begins(g, t[1] if loan(t) else t) if n.kind == "lent" or part else 1, t
            return 16 if n and isinstance(t, tuple) and g.size(t) else begins(g, t), t
        if kind in ("pick", "try"):
            some = [self.begins_at(x, lent) for x in e[3:5] or e[2:]]
            return gcd(*[s for s, _ in some]), some[0][1]
        if kind == "as":                                    # the same bytes
            return self.begins_at(e[2], lent)[0], g.type(e[3], e[1], self.find)
        if kind not in PLACES:                              # what has no name has a variable of its own, or it is nothing that we know here
            t = self.type_of(e) if kind != "list" else None
            return 1 if loan(t) else 16 if t is None or isinstance(t, tuple) and g.size(t) else begins(g, t), t
        start, t = self.begins_at(e[2], lent)
        if kind != "dot" and isinstance(t, tuple) and t[0] in ("array", "loan", "list"):
            each, k = begins(g, t[1]) if g.size(t[1]) is None else g.size(t[1]), self.const(e[3])
            return gcd(16 if listed(t) else start, each if k is None else each * k), t[1] if kind == "at" else ("loan", t[1])
        fields = g.fields(t) if kind == "dot" and isinstance(t, tuple) and t[0] == "struct" else []
        for k, (name, x) in enumerate(fields):
            if name == e[3]:
                return begins(g, x) if g.size(t) is None else gcd(start, sum(g.size(y) for _, y in fields[:k])), x       # with gaps, C sees to it
        return 1, None

    def stepped(self, p, w, name, values, how, fails):
        if name != "load":
            self.written(p)
        return (None, "") if name == "store" else (w, self.hold(w, f"{self.g.helper('any', w)}()"))
