"""Places: names, parts of records, elements and pieces. Whoever wants to read or change something asks for its place first."""
import re
from pathlib import Path

from naming import nowhere
from names import CUT, INDEX, PLACES, VIEW, Name, Quiet, facts
from program import BITS, cid, gap, listed, loan, long_, say, vec, word


class Places:
    """A part of Body."""

    # A place: its type, its C text, how it may be used, the variable that it is part of, and the way there.
    def place(self, e):
        kind, at, step, self.on_way, allowed, self.allowed = e[0], e[1], self.on_way, False, self.allowed, None
        if kind == "name":
            got = self.find(e[2])
            if got:
                if got.t == "?":
                    raise Quiet(at, "")
                self.ids[e[2], "used"] = True
                self.usable(got, e[2], at)
                return self.look_shared(e, self.reached(got, at, step), allowed)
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
            return Name(t, self.hold(t, c), "let", more=self.chosen.get(c, ()))
        e = self.number_first(e) if kind == "at" and e[3][0] == "call" else e
        self.on_way, self.allowed = True, e[2]              # what counts is where it leads
        p, self.on_way = self.place(e[2]), False
        return self.look_shared(e, self.reached(self.leads(kind, e, p, getattr(self, "p_" + kind)(e, p)), at, step), allowed)

    def p_dot(self, e, p):
        t, at = p.t, e[1]
        if isinstance(t, tuple) and t[0] in ("array", "loan", "list") and e[3] == "len":
            if long_(t):
                return Name("u64", f"((u64){t[2]}ull)", "let", p.root, p.way)
            return Name("u32", f"((u32){t[2]}ull)" if t[0] == "array" else f"{p.c}.len", "let", p.root, p.way, more=p.more)
        fields = self.g.by_dot(t) if isinstance(t, tuple) and t[0] == "struct" else {}
        if self.g.story(t):
            same = [(n, x) for n, x in fields.values() if self.g.plan.written(n.split("_", 1)[-1]) == e[3]]
            fields = {e[3]: same[0]} if len(same) == 1 else {}
        if e[3] not in fields:
            self.fail(at, f"{say(t)} has no {e[3]}")
        if t[1] in self.g.devices and not self.g.believes(self):
            self.fail(at, f"{say(t)} stands for a device, and what is in it is only what we believe. A `raw` function can ask the device itself, and facts and laws may look here")
        n, x = fields[e[3]]
        return p.step(x, f"{p.c}.{cid(n)}", n)

    def elements(self, p, at, whole=True):
        if vec(p.t):
            self.fail(at, f"{say(p.t)} is a value and no array")
        if not (isinstance(p.t, tuple) and p.t[0] in ("array", "loan", "list")):
            self.fail(at, f"{say(p.t)} has no elements")
        if whole:
            self.g.piecemeal(p.t, at)
        return (f"{p.c}.a", f"{p.t[2]}u" + "ll" * long_(p.t)) if p.t[0] == "array" else (f"{p.c}.p", f"{p.c}.len")

    def steady(self, base, n, p, mark):
        """Where these elements are, and how many, although working out the index did something. Both come from one look: a number on the way
        may be another one by now."""
        if len(self.out) == mark or "ix(" not in base or loan(p.t):
            return base, n
        late, self.out[mark:] = self.out[mark:], []
        x = self.fresh()
        self.put(f"{self.g.c(p.t)} *{x} = ({self.g.c(p.t)} *)&{p.c};")
        self.out += late
        return (f"{x}->p", f"{x}->len") if listed(p.t) else (f"{x}->a", n)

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
            self.put(f"u64 {x} = {i}; if ({x} >= {n}) goto {self.orelse};")
        else:
            x, parts = f"{self.near}ix({i}, {n}, {self.code(INDEX, at)})", self.parted(p, i)
            if parts:
                _, a, b, code = parts
                base, x = f"({base} + to_ix({a}, {b}, {n}, {code}, {self.code(INDEX, at)}))", b
        if listed(p.t):
            k = "in", k
        return p.step(p.t[1], f"{base}[{x}]", k)

    def vast(self, e, p):
        """The type of a piece that is longer than a piece can be, if its length is known now: an array like any other of that length."""
        k = self.const(e[4]) if e[5] and long_(p.t) else None
        if k is None or not k >> 31:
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
            mark, shakes, i, s = len(self.out), len(self.shakes), self.index(lo, at), self.fresh()
            self.quiet(p, shakes, at)
            base, _ = self.steady(base, n, p, mark)
            if parts := self.parted(p, i):
                _, a, b, code = parts
                self.put(f"u64 {s}a = {a};")
                i, base, to = f"add_u64({s}a, {b}, {code})", f"{base} + {s}a", b
            self.put(f"u64 {s}i = {i}; if ({s}i > {p.t[2] - t[2]}ull) {f'goto {self.orelse}' if self.orelse else self.stop(CUT, at)};")
            self.put(f"{self.g.at(t)} *{s} = ({self.g.at(t)} *)({base} + {to if parts else f'{s}i'});")
            self.fixed.add(s)
            return p.step(t, f"(*{s})", (s,))
        base, n = self.elements(p, at, False)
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
        self.put(f"{max(t1, t2)} {s}i = {i}, {s}n = {j}; " + (f"if ({s}i > {n} || {s}n > {n} - {s}i) {else_};" if plus else f"if ({s}i > {s}n || {s}n > {n}) {else_}; {s}n -= {s}i;"))
        if long_(p.t):
            self.put(f"if ({s}n > MOST) {else_};")          # a piece is never longer than that
        self.put(f"{self.g.c(t)} {s} = {{({self.g.at(p.t[1])} *){base} + {f'{s}a + {b}' if parts else f'{s}i'}, (u32){s}n}};")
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
        if self.g.device(p.t) or self.g.device(t):
            self.fail(at, f"{say(p.t if self.g.device(p.t) else t)} stands for a device, and has no bytes that anybody else could have")
        have, want = self.g.size(p.t[1] if loan(p.t) else p.t), self.g.size(t[1] if loan(t) else t)
        if not have or not want:
            other = p.t if not have else t
            self.fail(at, f"only words can be seen as other words, and {say(other)} {self.no_word(other)}")
        if self.g.with_reals(p.t):
            self.g.made.get(self.g.cname(self.d), {})["bytes"] = True       # which NaN it is shows here
        else_ = f"goto {self.orelse}" if self.orelse else self.stop(VIEW, at)
        ptr, n = (f"{p.c}.p", f"{p.c}.len * (u64){have}") if loan(p.t) else (f"&{p.c}", f"{have}ull")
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
            if not loan(p.t) and have // want >> 31:
                self.fail(at, f"{have // want} are too many for a loan")
            if loan(p.t) and have % want:
                self.put(f"if ({n} % {want}) {else_};")
            if loan(p.t) and have > want:
                self.put(f"if ({n} / {want} > MOST) {else_};")
            self.put(f"{self.g.c(t)} {s} = {{({self.g.at(t[1])} *){ptr}, (u32)({n} / {want})}};")
            self.fixed.add(s)
            return p.step(t, s, (s,))
        if loan(p.t):
            self.put(f"if ({n} != {want}) {else_};")
        elif have != want:
            self.fail(at, f"{say(p.t)} has {have} bytes, and {say(t)} has {want}")
        self.put(f"{self.g.at(t)} *{s} = ({self.g.at(t)} *){ptr};")
        return p.step(t, f"(*{s})", (s,))
