"""Places: names, parts of records, elements and pieces. Whoever wants to read or change something asks for its place first."""
import re
from pathlib import Path
from zlib import crc32

from naming import nowhere
from names import CUT, INDEX, PLACES, VIEW, Name, Quiet, facts
from program import BITS, cid, gap, listed, loan, long_, say, vec, word
from raw import no_device


class Places:
    """A part of Body."""

    # A place: its type, its C text, how it may be used, the variable that it is part of, and the way there.
    def place(self, e):
        kind, at, step, self.on_way, allowed, self.allowed, lent, self.lends = e[0], e[1], self.on_way, False, self.allowed, None, self.lends, None
        if kind == "name":
            got = self.find(e[2])
            if got:
                if got.t == "?":
                    raise Quiet(at, "")
                self.ids[e[2], "used"] = True
                self.usable(got, e[2], at)
                return self.used(e, self.reached(got, at, step), allowed, lent, step)
            d = self.g.decls.get(e[2], [""])
            if d[0] == "const":
                t, c = self.g.table(d)
                return Name(t, c, "read")
            used = any(Path(f).stem == e[2] for f in self.g.files)
            self.fail(at, f"{e[2]} is a file and no value, so what is in it is called by its name alone. If something else here has that name, `use {e[2]} as {e[2][0]}` puts `{e[2][0]}_` in front of the ones in there" if used else nowhere(self.g, e[2]))
        if kind not in PLACES or self.is_case(e):
            t, c = self.expr(e)
            if t is None:
                self.fail(at, "this gives nothing")
            if c in self.held:
                return Name(t, c, "var")
            there = self.lies_at(t, c)
            if there and not loan(t):                       # `try r`, where r is a variable that holds a list
                return Name(t, c, "let", *there[0], more=there[1:])
            return Name(t, self.hold(t, c), "let", more=there)
        e = self.number_first(e) if kind == "at" and e[3][0] == "call" else e
        self.on_way, self.allowed = kind, e[2]              # what counts is where it leads
        p, self.on_way = self.place(e[2]), False
        return self.used(e, self.reached(self.leads(kind, e, p, getattr(self, "p_" + kind)(e, p)), at, step), allowed, lent, step)

    def p_dot(self, e, p):
        t, at = p.t, e[1]
        if isinstance(t, tuple) and t[0] in ("array", "loan", "list") and e[3] == "len":
            there = f"(void)&{p.c}, " * (t[0] == "array" and "ix(" in p.c)      # how long it is, is known, but not that there is one
            if long_(t):
                return Name("u64", f"({there}(u64){t[2]}ull)", "let", p.root, p.way)
            return Name("u32", f"({there}(u32){t[2]}ull)" if t[0] == "array" else f"{p.c}.len", "let", p.root, p.way, more=p.more)
        fields = self.g.by_dot(t) if isinstance(t, tuple) and t[0] == "struct" else {}
        if self.g.story(t):
            same = [(n, x) for n, x in fields.values() if self.g.plan.written(n.split("_", 1)[-1]) == e[3]]
            fields = {e[3]: same[0]} if len(same) == 1 else {}
        if e[3] not in fields:
            self.fail(at, f"{say(t)} has no {e[3]}")
        if t[1] in self.g.devices and not self.g.believes(self):
            self.fail(at, f"{say(t)} stands for a device, and what is in it is only what we believe. A `raw` function can ask the device itself, and facts and laws may look here")
        n, x = fields[e[3]]
        q = p.step(x, f"{p.c}.{cid(n)}", n)
        if t[1] in self.g.devices and n in self.g.devices[t[1]][1]:
            q.mode, q.moves = "shared", f"{say(t)}.{n}"     # the device has it as well
        return q

    def elements(self, p, at, whole=True):
        if vec(p.t):
            self.fail(at, f"{say(p.t)} is a value and no array")
        if not (isinstance(p.t, tuple) and p.t[0] in ("array", "loan", "list")):
            self.fail(at, f"{say(p.t)} has no elements")
        if whole:
            self.g.piecemeal(p.t, at)
        return (f"{p.c}.a", f"{p.t[2]}u" + "ll" * long_(p.t)) if p.t[0] == "array" else (f"{p.c}.p", f"{p.c}.len")

    def here(self, t, c):
        """The address of this place, for a name that has its type."""
        return f"({self.g.at(t)} *)&{c}"

    def elements_at(self, t, c):
        """Where the elements of this array are, for a function that goes through all of them."""
        return f"{c}.a"

    def viewed(self, t, have, c):
        """The address of this place, or of what a piece shows, seen as something else."""
        return f"({self.g.at(t)} *){c + '.p' if loan(have) else '&' + c}"

    def steady(self, base, n, p, mark):
        """Where these elements are, and how many, although working out the index did something. Both come from one look: a number on the way
        may be another one by now."""
        if len(self.out) == mark or "ix(" not in base or loan(p.t):
            return base, n
        x = self.looked_up(p, mark)
        return (f"{x}->p", f"{x}->len") if listed(p.t) else (f"{x}->a", n)

    def from_before(self, p, mark):
        """The same place still, although what was put since may have changed a number on the way to it."""
        if len(self.out) > mark and "ix(" in p.c and not loan(p.t):
            p.c = f"(*{self.looked_up(p, mark)})"

    def looked_up(self, p, mark):
        """A pointer to this place, from before all that was put since."""
        late, self.out[mark:] = self.out[mark:], []
        x = self.fresh()
        self.put(f"{self.g.c(p.t)} *{x} = ({self.g.c(p.t)} *)&{p.c};")
        self.out += late
        return x

    def index(self, e, at):
        t, c = self.expr(e, "u32")
        if not word(t) or t[0] == "i":
            self.fail(at, f"an element has an unsigned number, not {say(t)}")
        self.lost(e, t, "u32")
        self.near = "w" if BITS[t] <= 32 else ""            # an index is compared in its own width
        return c

    def parted(self, p, i):
        """The two parts of an index that is a sum, if the second can stand in the text twice. `(xs + a)[b]` is where `xs[a + b]` is, and there C puts what it knows of `b` into the
        instruction. Only for a sum that stops if it doesn't fit: any other may be a place in between that isn't in these elements at all. And only if everybody knows how
        many elements there are, because then C often sees that everything fits. Elsewhere the check needs the sum, and two parts are one instruction more."""
        t, x, y, code = self.sums.get(i, (None,) * 4) if p.t[0] == "array" else (None,) * 4
        same = lambda c: self.settled(c) or self.settled(re.sub(r"^\(\(u\d\d?\)(\w+)\)$", r"\1", c))
        if t != "u64" or not self.parts:
            return None
        if self.is_constant(x):
            x, y = y, x
        return (t, x, y, code) if same(y) else None

    def row(self, c, t):
        """This element. One that has 4 GB goes through a register: see SOMEWHERE_ in rt.h."""
        return f"(*SOMEWHERE_(&{c}, 0))" if self.g.takes(t) >> 32 else c

    def p_at(self, e, p):
        if vec(p.t):
            return self.lane(p, self.const(e[3]), e[1])
        within, self.within = self.within, None             # `each` asks for an element that is there
        at, (base, n) = e[1], self.elements(p, e[1], False)
        k = self.const(e[3])
        if k is not None and p.t[0] == "array":
            if not 0 <= k < p.t[2]:
                self.fail(at, f"{say(p.t)} has no element {k}")
            return p.step(p.t[1], f"{base}[{k}]", k)
        mark, shakes = len(self.out), len(self.shakes)
        i = self.index(e[3], at)
        self.near = "" if long_(p.t) else self.near
        self.quiet(p, shakes, at)
        base, n = self.steady(base, n, p, mark)
        if within is not None:
            x = i
        elif self.orelse:
            x = self.fresh()
            self.put(f"u64 {x} = {i}; if ({self.unheard(f'{x} >= {n}')}) goto {self.orelse};")
        else:
            x, parts = f"{self.near}ix({i}, {n}, {self.code(INDEX, at)})", self.parted(p, i)
            if parts:
                _, a, b, code = parts
                base, x = f"({base} + to_ix({a}, {b}, {n}, {code}, {self.code(INDEX, at)}))", b
        if listed(p.t):
            k = "in", k
        return p.step(p.t[1], self.row(f"{base}[{x}]", p.t[1]), k)

    def vast(self, e, p):
        """The type of a piece that is longer than a piece can be, if its length is known now: an array like any other of that length."""
        k = self.const(e[4]) if e[5] and self.g.past(p.t) else None
        if k is None or k <= self.g.most(p.t[1]):
            return None
        if k > p.t[2]:
            self.fail(e[1], f"{say(p.t)} has no {k} elements")
        self.g.longs.setdefault(t := ("array", p.t[1], k), e[1])
        return t

    def p_cut(self, e, p):
        _, at, _, lo, hi, plus = e
        t = self.vast(e, p)
        if t:
            base, n = self.elements(p, at, False)
            base = p.known(base)
            mark, shakes, i, s = len(self.out), len(self.shakes), self.index(lo, at), self.fresh()
            self.quiet(p, shakes, at)
            base, _ = self.steady(base, n, p, mark)
            if parts := self.parted(p, i):
                _, a, b, code = parts
                self.put(f"u64 {s}a = {a};")
                i, base, to = f"add_u64({s}a, {b}, {code})", f"{base} + {s}a", b
            self.put(f"u64 {s}i = {i}; if ({self.unheard(f'{s}i > {p.t[2] - t[2]}ull')}) {f'goto {self.orelse}' if self.orelse else self.stop(CUT, at)};")
            there = f"({self.g.at(t)} *)({base} + {to if parts else f'{s}i'})"
            self.put(f"{self.g.at(t)} *{s} = {self.from_somewhere(there, t)};")
            self.fixed.add(s)
            return p.step(t, f"(*{s})", (s,))
        base, n = self.elements(p, at, False)
        base = p.known(base) if self.g.takes(p.t[1]) in (1, 2, 4, 8) else base      # whoever moves a piece doesn't tell C where it comes from, but one of its elements may be more than a word
        mark, shakes = len(self.out), len(self.shakes)
        end = lambda x: ("near" if (c := self.index(x, at), self.near)[1] else "u64", c)
        (t1, i, _), (t2, j, _) = self.together([lambda: end(lo), lambda: end(hi)])
        self.quiet(p, shakes, at)
        base, n = self.steady(base, n, p, mark)
        t, s, else_ = ("loan", p.t[1]), self.fresh(), f"goto {self.orelse}" if self.orelse else self.stop(CUT, at)
        if parts := self.parted(p, i):
            _, a, b, code = parts
            self.put(f"u64 {s}a = {a};")
            i = f"add_u64({s}a, {b}, {code})"
        self.put(f"{max(t1, t2)} {s}i = {i}, {s}n = {j}; if ({self.unheard(f'{s}i > {n} || {s}n > {n} - {s}i' if plus else f'{s}i > {s}n || {s}n > {n}')}) {else_};" + ("" if plus else f" {s}n -= {s}i;"))
        if self.g.past(p.t):
            self.put(f"if ({self.unheard(f'{s}n > {self.g.most(p.t[1])}u')}) {else_};")      # a piece is never longer than that
        first = f"({self.g.at(p.t[1])} *){base} + {f'{s}a + {b}' if parts else f'{s}i'}"
        self.put(f"{self.g.c(t)} {s} = {{{self.from_somewhere(first, p.t[1]) if self.g.takes(p.t[1]) >> 32 else first}, (u32){s}n}};")
        self.fixed.add(s)
        return p.step(t, s, (s, "in") if listed(p.t) else (s,))

    def no_word(self, t, way=""):
        """Which part of this is no word, for a message."""
        if isinstance(t, tuple) and t[0] == "struct":
            for f, x in self.g.fields(t):
                if not self.g.size(x):
                    return self.no_word(x, f"{way}.{f}" if way else f)
        return f"has {way}, which is {say(t)}" if way else "is more than that"

    def needed_len(self, e):
        """How long a piece is that the function takes, if it says so: `needs items.len == 4`."""
        todo = [s[2] for s in facts(self.d[5], "needs")]
        while todo:
            x = todo.pop()
            if x[0] == "bin" and x[2] == "&&":
                todo += x[3:]
            elif x[0] == "bin" and x[2] == "==":
                for a, b in ((x[3], x[4]), (x[4], x[3])):
                    if a[0] == "dot" and a[3] == "len" and a[2][0] == "name" and a[2][2] == e[2] and type(n := self.const(b)) is int and self.find(e[2]) is self.lent.get(e[2]):
                        return n

    def p_as(self, e, p):
        """The same bytes, seen as something else. Both have to be nothing but words."""
        at, t = e[1], self.g.type(e[3], e[1], self.find)
        if vec(p.t) or vec(t):
            return self.recast(p, t, at)
        if p.lane:
            p = Name(p.t, self.hold(p.t, p.c), "let")
        no_device(self.g, t, at, "seen in something else")
        have, want = self.g.size(p.t[1] if loan(p.t) else p.t), self.g.size(t[1] if loan(t) else t)
        if not have or not want:
            other = p.t if not have else t
            self.fail(at, f"only words can be seen as other words, and {say(other)} {self.no_word(other)}")
        if self.g.with_reals(p.t):
            self.g.made.get(self.g.cname(self.d), {})["bytes"] = True       # which NaN it is shows here
        else_ = f"goto {self.orelse}" if self.orelse else self.stop(VIEW, at)
        parted = want not in (1, 2, 4, 8)                   # what somebody else sees here may share some of its bytes, and what has no register is copied by `memmove`
        n, c = (f"{p.c}.len * (u64){have}", p.c) if loan(p.t) else (f"{have}ull", p.known(p.c))
        s = self.fresh()
        lo, hi = [self.const(x) for x in e[2][3:5]] if e[2][0] == "cut" and loan(p.t) else (0, None)
        many = self.needed_len(e[2]) if e[2][0] == "name" and loan(p.t) else hi - (0 if e[2][5] else lo) if hi is not None and (e[2][5] or lo is not None) else None
        if many is not None and many >= 0:                  # what is wrong for each input needs no program that runs
            if loan(t) and many * have % want or not loan(t) and many * have != want:
                self.fail(at, f"{many} of {say(p.t[1])} have {many * have} bytes, and " + (f"that is no whole number of {say(t[1])}, which has {want}" if loan(t) else f"{say(t)} has {want}"))
        if loan(p.t) and not loan(t) and want % have:
            self.fail(at, f"{say(t)} has {want} bytes, and that is no whole number of {say(p.t[1])}, which has {have}")
        if loan(t):
            if not loan(p.t) and have % want:
                self.fail(at, f"{have} bytes are no whole number of {say(t[1])}, which has {want}")
            if not loan(p.t) and have // want > self.g.most(t[1]):
                self.fail(at, f"{have // want} are too many for a loan")
            if loan(p.t) and have % want:
                self.put(f"if ({self.unheard(f'{n} % {want}')}) {else_};")
            if loan(p.t) and have > want:
                self.put(f"if ({self.unheard(f'{n} / {want} > {self.g.most(t[1])}u')}) {else_};")
            many = self.viewed(t[1], p.t, c)
            self.put(f"{self.g.c(t)} {s} = {{{self.from_somewhere(many, t[1]) if parted else many}, (u32)({n} / {want})}};")
            self.fixed.add(s)
            return p.step(t, s, (s,))
        if loan(p.t):
            self.put(f"if ({self.unheard(f'{n} != {want}')}) {else_};")
        elif have != want:
            self.fail(at, f"{say(p.t)} has {have} bytes, and {say(t)} has {want}")
        self.put(f"{self.g.at(t)} *{s} = {self.viewed(t, p.t, c)};")
        q = p.step(t, f"(*{s})", (s,))
        return self.as_a_whole(q, s) if parted else q

    def lent_openly(self, d, params, got):
        """The arguments of a call. Where a function only reads and writes single words of something, C may know where that is."""
        return [(t, self.seen_as[c], *more) if c in self.seen_as and mode in ("read", "edit") and self.only_words(d, n, t) else (t, c, *more) for (mode, n, t), (_, c, *more) in zip(params, got)]

    def takes_whole(self, d, names):
        """What the callers of this function lend it openly it hides itself wherever it takes all of it. So if `only_words` says yes to a function that does more, that costs an instruction and no answer."""
        for n, p in names.items():
            if p.c == f"(*p_{n})" and isinstance(p.t, tuple) and self.only_words(d, n, p.t) and self.g.takes(p.t) not in (1, 2, 4, 8):
                p.c, p.whole = f"(*pw_{n})", (f"pw_{n}", f"p_{n}")      # not `p_{n}w`, which may be another parameter
                self.fixed |= {f"pw_{n}"} if p.mode == "read" else set()

    def taken_whole(self):
        return [f"    {'const ' * (p.mode == 'read')}{self.g.at(p.t)} *pw_{n} = {self.from_somewhere(f'p_{n}', p.t)};" for n, p in self.lent.items() if p.whole and any(f"pw_{n}" in x for x in self.out)]

    def only_words(self, d, n, t):
        """Does the text of this function say so? It may give a part another name, and see it as something else. Whatever else it does with more than a word is a no, also if it only lends it."""
        if d[0] not in ("fn", "pub") or d[2] in self.g.fast or self.g.waits(d):
            return False
        types = {n: t}

        def part(e):
            """The type of this, if it is a part of what was lent."""
            x = types.get(e[2]) if e[0] == "name" else part(e[2]) if e[0] in PLACES else None
            if x is None or e[0] == "name":
                return x
            if e[0] == "dot":
                return "u32" if x[0] in ("array", "loan") and e[3] == "len" else dict(self.g.fields(x)).get(e[3], x) if x[0] == "struct" else x
            return self.g.type(e[3], e[1]) if e[0] == "as" else x if x[0] not in ("array", "loan") else x[1] if e[0] == "at" else ("loan", x[1])

        def fine(x, named=False):
            if type(x) is list or type(x) is tuple and not (x and type(x[0]) is str):
                return all(fine(y) for y in x if type(y) in (list, tuple))
            if x[0] == "place" and (k := part(x[4])) is not None:
                if types.setdefault(x[3], k) != k or not fine(x[4], True):
                    return False
                return True
            if x[0] == "call" and x[2][0] == "dot":                 # `x.f(a)` lends x, also if it has a field f
                return fine(x[2][2]) and fine(x[3])
            if x[0] in PLACES and (k := part(x)) is not None:       # what stands in its index isn't a part of it
                return (named or isinstance(k, str)) and all(fine(y) for y in x[3:] if type(y) is tuple and x[0] in ("at", "cut")) and (x[0] == "name" or fine(x[2], True))
            return all(fine(y) for y in x if type(y) in (list, tuple))
        return fine(d[5])

    def from_somewhere(self, c, t):
        """C that points at the same `t`, and Clang doesn't know where that is. The same bytes can be seen in more than one way through a piece, through `as`, and through the cases of a sum. Two that see them in the same way may have one pointer, and no others."""
        return f"SOMEWHERE_({c}, {crc32(self.layout(t).encode()) >> 1})"

    def layout(self, t):
        """What lies where in a `t`, without names."""
        if isinstance(t, str) and t in BITS:
            return f"{BITS[t]}"
        inner = [x for _, x in self.g.fields(t)] if t[0] == "struct" else None
        return f"({' '.join(map(self.layout, inner))})" if inner else f"{self.layout(t[1])}[{t[2]}]" if t[0] == "array" else self.g.c(t)

    def as_a_whole(self, q, s):
        """All of this place goes through a register, and its single words don't. `s` points at it."""
        w = re.sub(r"^([lt]\d+)", r"\1w", s)
        if s in self.locals:
            self.locals[w] = self.locals[s]
        self.put(f"{'' if s in self.locals else f'{self.g.at(q.t)} *'}{w} = {self.from_somewhere(s, q.t)};")
        q.c, q.whole = f"(*{w})", (w, s)
        return q
