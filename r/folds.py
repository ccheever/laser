"""A function that goes once through a list, for a proof: `total(rows)` is what its loop has after all of them. So a loop that adds up as it goes can keep
`sum == total(rows[0..<i])`, and a table that knows its sum can say so. LLP 0068.009.

Any function will do that changes nothing, has one plain loop over one list, and keeps words, flags and numbers from one turn to the next. This is the trick behind `count`:
beside its elements at the chosen places (points.py), a content has what such a loop has when it gets to each place. Where somebody asks for `total(xs[a..<b])`,
the last turn before `b` is worked out, and nothing else ever is. A write leaves alone what the loop had before it. And if all that the loop does is to add
something for each element, a write in the middle changes what comes later by the difference.

The turns are worked out without checks here, so that this is a number for every list there is. Whether one of the checks can fail is asked where the function itself is
asked about."""
import re

from generic import edits_in
from names import FACTS, Name, leaves, nodes, uses
from program import bare, cid, listed, loan, real, vec, word
from syntax import Wrong

ADDS = ("+=", "-=", "+%=", "-%=")


class Odd(Exception):
    """Not one of these functions."""


def swap(x, old, new):
    """The same tree with something else for each place that is `old`."""
    if isinstance(x, tuple):
        return new if x[:1] == old[:1] and bare(x) == old else tuple(swap(y, old, new) for y in x)
    return [swap(y, old, new) for y in x] if isinstance(x, list) else x


class Fold:
    """The parts of such a function: what it begins with, one turn, and what it says at the end, each as a function of its own."""

    def __init__(self, g, d):
        self.g, self.d, at = g, d, d[1]
        body = [s for s in d[5] if s[0] not in (*FACTS, "note")]
        turns = [i for i, s in enumerate(body) if s[0] == "for"]
        if len(turns) != 1 or sum(x[0] in ("for", "while") for x in nodes(body)) != 1:
            raise Odd
        before, (_, _, turn, lo, hi, inside), then = body[:turns[0]], body[turns[0]], body[turns[0] + 1:]
        inside = [s for s in inside if s[0] not in (*FACTS, "note")]
        if any(s[0] not in ("let", "var") or s[5] for s in before) or lo[0] != "num" or lo[2] != 0 or hi[0] != "dot" or hi[3] != "len":
            raise Odd
        root, self.way = hi[2], []
        while root[0] == "dot":
            root, self.way = root[2], [root[3], *self.way]
        params = {n: t for _, n, t in g.params(d)}
        if root[0] != "name" or root[2] not in params:
            raise Odd
        self.root, t = root[2], params[root[2]]
        for k in self.way:
            t = dict(g.fields(t))[k] if isinstance(t, tuple) and t[0] == "struct" else None
        if not (loan(t) or listed(t)):
            raise Odd
        self.t = t[1]
        # Names that nobody has.
        used = set(params) | uses(body) | {x for s in nodes(body) for x in s[2:5] if isinstance(x, str)}
        new = lambda x: x if x not in used and x not in g.decls else new(x + "_")
        self.it, self.i, was, out, gave, state = (new(x) for x in ("it", "nr", "was", "out", "gave", f"{d[2]}_so_far"))
        one = swap(inside, ("at", bare(hi[2]), ("name", turn)), ("name", at, self.it))
        self.by_number = any(x[:1] == ("name",) and x[2] == turn for x in nodes(one))
        one = swap(one, ("name", turn), ("name", at, self.i))
        # What it keeps from turn to turn.
        named = {s[2]: s for s in before}
        mine = {s[2] for s in nodes(one) if s[0] in ("let", "var")} | {n for s in nodes(one) for n in ([s[3]] if s[0] == "place" else s[4] if s[0] == "open" else [])}
        sets = [s for s in nodes(one) if s[0] == "set"]
        roots = {self.root_of(s[2]) for s in sets} | {self.root_of(x) for x in edits_in(g, one)} | {self.root_of(s[4]) for s in nodes(one) if s[0] == "place" and s[2] == "edit"}
        kept = [n for n in named if n in roots]
        if roots - set(kept) - mine or any(s[0] == "var" and s[2] not in kept and s[2] in uses(one) for s in before) or {self.root} & (uses(before) | uses(one)):
            raise Odd
        if any(set(kept) & uses(s[4]) for s in before):     # it would be worked out again with what they are by then
            raise Odd
        types = self.types_of(before, kept)
        self.kept = [(n, types[n]) for n in kept]
        gives = g.type(d[4], at)
        simple = lambda t: word(t) or real(t) or t == "bool"
        ways = {x[0] for x in nodes(one) if x[0] in ("break", "return")}
        sites = [x[2] for x in nodes(one) if x[0] == "return"]
        plain = all(e and e[0] in ("bool", "num") for e in sites)       # then the number of the way out says it all
        self.outs = [0, *[1] * ("break" in ways), *range(2, 2 + len(sites))]
        if not kept and not ways or any(not (simple(t) or g.flat(t)) for _, t in self.kept) or "return" in ways and not simple(gives):
            raise Odd
        self.others = [(mode, n, t) for mode, n, t in d[3] if n != self.root]
        if any(mode != "read" for mode, _, _ in d[3]) or any(self.has_lists(params[n]) for _, n, _ in self.others):
            raise Odd
        # Does each element add something, whatever was there before?
        rest = [x for x in nodes(inside) if x[0] == "name" and x[2] in kept]
        self.adds = not ways and not self.by_number and not any(x[0] == "check" for x in nodes(inside)) and all(word(t) for _, t in self.kept) and all(s[3] in ADDS and s[2][0] == "name" for s in sets if self.root_of(s[2]) in kept) and len(rest) == sum(
            self.root_of(s[2]) in kept for s in sets)
        zero = lambda t: ("bool", at, False) if t == "bool" else ("num", at, 0)
        self.fields = [*self.kept, *([(out, "u32")] if ways else []), *([(gave, gives)] if "return" in ways and not plain else [])]
        value = lambda n: ("name", at, n)
        so_far = lambda o=0, e=None: ("return", at, ("make", at, state, [(n, value(n)) for n in kept] + ([(out, ("num", at, o))] if ways else []) + ([(gave, e or zero(gives))] if "return" in ways and not plain else [])))
        go = {"continue": lambda s: so_far(), "break": lambda s: so_far(1), "return": lambda s: so_far(2 + next(i for i, e in enumerate(sites) if e is s[2]), s[2])}
        again = lambda x: (go[x[0]](x) if x and isinstance(x[0], str) and x[0] in go else tuple(map(again, x))) if isinstance(x, tuple) else [again(y) for y in x] if isinstance(x, list) else x
        had = [("var", s[1], s[2], types[s[2]], ("dot", at, value(was), s[2]), None) if s[2] in kept else s for s in before]
        done = lambda n, e: [("if", at, ("bin", at, "!=" if n == 0 else "==", ("dot", at, value(was), out), ("num", at, n)), [("return", at, e)], [])]
        left = [x for i, e in enumerate(sites) for x in done(2 + i, e if plain else ("dot", at, value(was), gave))]
        if self.adds:                                       # the function itself never gets to a sum that does not fit, and here it may begin anywhere
            wraps = lambda x: [wraps(y) for y in x] if isinstance(x, list) else x if not isinstance(x, tuple) else (*x[:3], x[3].replace("%", "").replace("=", "%="), *x[4:]) if x[:1] == ("set",) and x[3] in ADDS and self.root_of(x[2]) in kept else tuple(map(wraps, x))
            one = wraps(one)
        one = again(one)
        self.words = [(cid(n), t) for n, t in self.fields]  # as C has them
        self.out = cid(out) if ways else None
        struct = "struct", state
        for p in (g, g.plain):
            p.decls.setdefault(state, ("struct", at, state, [(n, at, t) for n, t in self.fields], []))
        name = lambda what: new(f"{d[2]}_{what}")
        self.state = struct
        self.begin = "fn", at, name("begin"), self.others, state, [*before, so_far()]
        self.step = "fn", at, name("step"), [("read", was, state), *self.others, ("read", self.it, self.t), ("read", self.i, "u32")], state, [
            *(done(0, value(was)) if ways else []), *had, *one, *([] if leaves(one) else [so_far()])]
        self.end = "fn", at, name("end"), [("read", was, state), *d[3]], d[4], [*left, *had, *then]
        for p in (g, g.plain):                              # nobody can call them, but they call others
            p.decls.update({x[2]: x for x in (self.begin, self.step, self.end)})

    def root_of(self, e):
        while isinstance(e, tuple) and e[0] in ("dot", "at", "cut", "as"):
            e = e[2]
        return e[2] if isinstance(e, tuple) and e[0] == "name" else None

    def types_of(self, before, kept):
        from body import Body
        g, errors = self.g.plain, len(self.g.plain.errors)
        b = Body(g, ("fn", self.d[1], self.d[2], self.d[3], None, before))
        b.whole()
        if len(g.errors) > errors:
            del g.errors[errors:]
            raise Odd
        return {n: next(t for c, t in b.locals.items() if re.fullmatch(rf"l\d+_{n}", c)) for n in kept}

    def has_lists(self, t):
        return t == "Luck" or self.g.hazy(t) or loan(t) or any("on_" in k or ".v)" in k for k in self.g.keys(t, "x") or [".v)"])


class Folds:
    """A part of Model."""

    def fold(self, d):
        """This function as one of these, or None."""
        if not hasattr(self, "folded"):
            self.folded, self.uses_of = {}, {}
        if d[2] not in self.folded:
            self.folded[d[2]] = None                        # while this is worked out
            errors, self.errors = self.errors, []
            try:
                f = Fold(self, d) if self.pure(d) else None
                if f and all(not self.function(x).get("why") and not self.function(x).get("wrong") for x in (f.begin, f.step, f.end)):
                    self.folded[d[2]] = f
            except (Odd, Wrong, StopIteration):
                pass
            self.errors = errors
        return self.folded[d[2]]

    def soft(self, x):
        return "soft_" + self.cname(x)


class FoldsShown:
    """A part of Proof."""

    def hold(self, t, c):
        x = super().hold(t, c)
        if listed(t):
            self.lens[x] = self.length_of(c)
        if loan(t):
            whole = re.match(r"\(\(\w+\)\{.*, 0, ([^,]*)\.len\}\)$", c)
            self.lens[x] = self.length_of(whole[1] if whole else c)
            self.starts[x] = "0" if whole else self.starts.get(c, x + ".off")
        return x

    def length_of(self, c):
        """What is the same for two lists or pieces that are equally long because one of them is the other one."""
        c = re.sub(r"^\(\*&(.*)\)$", r"\1", c)
        while c[:1] == "(" and c[-1:] == ")" and re.fullmatch(r"[\w.]+", c[1:-1]):
            c = c[1:-1]
        return self.lens.get(c) or ("fold", c, self.moves, *(self.moved_on.get(("len", x), 0) for x in re.findall(r"\w+", c)))

    def begins(self, s, off, i):
        """A piece begins so many behind where the other one does. If two begin at the same place, it is best that they say so with the same words."""
        i = re.sub(r"^\(\(\w+\)(\d+)ull\)$", r"\1", i)
        base = self.start_of(off)
        self.starts[s] = base if i == "0" else i if base == "0" else f"{base} + {i}"

    def start_of(self, off):
        return re.sub(r"\b(\w+)\.off\b", lambda m: self.starts.get(m[1], m[0]), self.same_end(off))

    def as_if_0(self, start):
        """Two parameters that are equal have equal sums, so both have to be about the same sum, and that goes by its words. In the question about their own function both begin at 0."""
        return re.sub(r"\b(\w+)\.off\b( \+ )?", lambda m: m[0] if m[1] not in self.lent_lists else "" if m[2] else "0", start)

    def folded(self, d, gives, r, names, texts):
        """Somebody asks what this function gives for a list. That is what its loop has at the end of it, and there the last turn is worked out."""
        g, f = self.g, self.g.fold(d)
        if not f or self.silent or gives is None:
            return
        p = names[f.root]
        for k in f.way:
            p = Name(dict(g.fields(p.t))[k], f"{p.c}.{cid(k)}", "read")
        g.c(f.state)
        (v, off), n, c = self.content(self.whole_place(p)), f"{p.c}.len", g.content(f.t)
        end = self.hold("u32", f"(u32)({off} + {n})")
        others = [t for (_, x, _), t in zip(d[3], texts) if x != f.root]
        start = self.start_of(off)
        first = "0" if f.adds or off == "0" else self.hold("u32", f"(u32)({off})")
        key = d[2], c, "0" if f.adds else self.as_if_0(start), *others
        j = g.uses_of.setdefault(key, len(g.uses_of))
        self.calls |= {g.cname(x) for x in (f.begin, f.step, f.end)}
        held = [t if t.startswith("&") else f"({t})" for t in others]
        S, more = g.c(f.state), "".join(f", {x}" for x in held)

        def there(i, x, real, *same):
            """What the loop has when it gets to `i`, and that this follows from what it had one before. If the function did this turn (`real`, in C), no check of it failed.
            Two calls with the same words may be about other numbers, and then one of them isn't `mine`, and nothing is said about it."""
            at, last = self.see(f.t, i, "c", ("to", *same)), self.fresh("last")
            self.put(f"u32 {last} = {i} - 1;")
            back = self.see(f.t, last, "c", ("last", *same))
            element = self.hold(f.t, self.at(f.t, v, back))
            has = lambda s: " ".join(f"FO({s.spot}, {v}, fo${j}_{m}, any_{g.c(t)}())," for m, t in f.words)
            it = f"&{element}" if not g.small(f.t) else element
            self.put(f"FOLD({j}, {x} = ({S}){{ {has(at)} }}; if (!{mine}) {{ }} else if ({i} == {first}) __CPROVER_assume({g.helper('same', f.state)}(&{x}, &FO_BEGIN{j}));"
                     f" else if ({i} > {first}) {{ {S} had_ = {{ {has(back)} }}; bool was_ = BROKEN; BROKEN = 0; {S} now_ = {g.soft(f.step)}(&had_{more}, {it}, {i} - 1 - {first}); bool bad_ = BROKEN; BROKEN = was_;"
                     f" __CPROVER_assume({f'!{real} || !bad_ &&' if real else 'bad_ ||'} {g.helper('same', f.state)}(&{x}, &now_)); }})")
        x, y, mine, e = self.fresh("so_far"), self.fresh("so_far"), self.fresh("mine"), self.fresh("gives")
        self.put(f"FOLD({j}, bool {mine} = FO_MINE{j}({first}{more}); {S} {x}; {S} {y};)")
        there(end, x, n, start, self.length_of(p.c))        # it did none in an empty piece
        if f.adds and start != "0":
            there(self.hold("u32", f"(u32)({off})"), y, None, start, self.moves)
            self.put(f"FOLD({j}, {' '.join(f'{x}.{m} = ({g.c(t)})({x}.{m} - {y}.{m});' for m, t in f.words)})")
        whole = f"{g.soft(f.begin)}({', '.join(held)})"
        plus = f"{S} from_ = {whole}; {' '.join(f'{x}.{m} = ({g.c(t)})({x}.{m} + from_.{m});' for m, t in f.words)}" if f.adds else ""
        self.put(f"FOLD({j}, if ({mine}) {{ bool was_ = BROKEN; BROKEN = 0; {plus} {g.c(gives)} {e} = {g.soft(f.end)}(&{x}{''.join(', ' + t for t in texts)}); bool bad_ = BROKEN; BROKEN = was_; __CPROVER_assume(!bad_ && {self.alike_as(gives, r, e)}); }})")

    def alike_as(self, t, a, b):
        g = self.g
        if word(t) or t == "bool" or g.flat(t):
            return f"{a} == {b}"
        if real(t):                                         # nobody promises which NaN it is
            return f"({a} == {b} || {a} != {a} && {b} != {b})"
        if t[0] == "or":
            return f"{a}.why == {b}.why" + (f" && ({a}.why || {self.alike_as(t[1], a + '.x', b + '.x')})" if t[1] else "")
        if t[0] == "struct" and not g.hazy(t):
            return " && ".join(f"({self.alike_as(x, f'{a}.{cid(n)}', f'{b}.{cid(n)}')})" for n, x in g.fields(t)) or "1"
        return "1"


# After a check has failed nothing is known: what a function gives is only so if it got what it needs.
SOFT = """#undef stops
#undef SIZED
#define stops(at, more) ((void)(BROKEN = 1))
#define SOFT_ASSUME(x) __CPROVER_assume(BROKEN || (x))
#define SIZED(x) SOFT_ASSUME((x).len <= MOST)
"""


def promises(g, t):
    """Does a record in here say something about its lists? While it is written to, that may not be so, and then the turns must not count on it."""
    from each import facts_of
    if not isinstance(t, tuple) or g.flat(t):
        return False
    parts = [t[1]] if t[0] in ("array", "loan", "list", "or") else [x for _, x in g.fields(t)] if t[0] == "struct" else [x for _, fs in g.cases(t) for _, x in fs] if t[0] == "enum" else []
    return t[0] == "struct" and bool(facts_of(g, t)) or any(promises(g, x) for x in parts)


def folding(g, text, zeros):
    """For the folds in this question: its text, what a content has more, the C that says what happens to it, and all that a turn calls, without checks. `zeros()` tells if something in it begins as zeros."""
    ours = lambda c: list(dict.fromkeys(int(x) for x in re.findall(r"\bFOLD\((\d+),", c)))
    used, names_of = ours(text), {j: k for k, j in getattr(g, "uses_of", {}).items()}
    if not used:
        return text, "", "", ""
    for j in used:                                          # a turn may use another one
        f = g.folded[names_of[j][0]]
        used += [k for k in ours("\n".join(g.bodies([g.cname(x) for x in (f.begin, f.step, f.end)]))) if k not in used]
    keys = {i: names_of[j] for i, j in enumerate(used)}
    again = lambda c: re.sub(r"\b(FOLD\(|fo\$|FO_MINE|FO_BEGIN)(\d+)(?=,|_|\(|\b)", lambda m: f"{m[1]}{used.index(int(m[2]))}", c)      # so that a question does not depend on the others
    text = again(text)
    more, L, per, bodies, choose, fresh, zeros = [], [], {}, set(), [], zeros(), []
    kind = lambda t: {"f32": "u32", "f64": "u64"}.get(t, t) if isinstance(t, str) else "u32"
    for j in range(len(used)):
        name, n, *_ = keys[j]
        f = g.folded[name]
        per.setdefault(n, []).append((j, f))
        S, params = g.c(f.state), [(g.c(t), "" if g.small(t) else "*", t) for _, _, t in g.params(f.begin)]
        bodies |= {g.cname(x) for x in (f.begin, f.step, f.end)}
        args = ", ".join(f"{'&' if p else ''}FO_ARG{j}_{i}" for i, (_, p, _) in enumerate(params))
        L += [f"static {g.made[g.cname(x)]['head'].replace(g.cname(x) + '(', g.soft(x) + '(', 1)};" for x in (f.begin, f.step, f.end)]
        L += [f"static u32 FO_FIRST{j}; static {S} FO_BEGIN{j}; static bool FO_SAID{j};", *(f"static {c} FO_ARG{j}_{i};" for i, (c, _, _) in enumerate(params))]
        same = " && ".join([f"first == FO_FIRST{j}", *(f"{g.helper('same', t) if isinstance(t, tuple) else g.same(t)}({'' if p else '&'}a{i}, &FO_ARG{j}_{i})" for i, (_, p, t) in enumerate(params))])
        L.append(f"static bool FO_MINE{j}(u32 first{''.join(f', const {c} {p}a{i}' for i, (c, p, _) in enumerate(params))}) {{ bool same = {same}; if (!FO_SAID{j}) {{ FO_SAID{j} = 1; __CPROVER_assume(same); }} return same; }}")
        choose += [f"FO_FIRST{j} = {'0' if f.adds else 'any_u32()'};", *(f"FO_ARG{j}_{i} = {g.helper('any', t)}();" for i, (_, _, t) in enumerate(params)),
                   f"FO_BEGIN{j} = " + (f"({S}){{0}};" if f.adds else f"{g.soft(f.begin)}({args});")]
        step = lambda e, f=f, args=args: f"{g.soft(f.step)}(&zero_{''.join(', ' + a for a in args.split(', ') if a)}, {e if not g.small(f.t) else '*' + e}, 0)"
        f.deltas = getattr(f, "deltas", {})
        f.deltas[j] = step
    for n, mine in per.items():
        T = g.c(mine[0][1].t)
        fields = [(j, f, m, t, f"fo${j}_{m}") for j, f in mine for m, t in f.words]
        same = lambda t, a, b: f"bits_{t}({a}) == bits_{t}({b})" if real(t) else f"{a} == {b}"
        of = lambda x, k: f"OF_{x}(v->{x}[{k}], {k})"
        more.append(f"#define FOLDS_{n} {' '.join(f'{kind(t)} {x}[POINTS_{n}];' for _, _, _, t, x in fields)}")
        # Zeros in here mean what these loops have in a content of zeros, however it came to be. OF_ is what it is, for the place `k`.
        # A sum of numbers takes the prover much longer, so that is only so where something begins as zeros.
        for _, _, _, t, x in fields:
            a = f"((a) ^ ZERO_{x}[k])" if fresh and (real(t) or t == "bool") else f"((a) + ZERO_{x}[k])" if fresh else "(a)"
            zeros.append(f"static {kind(t)} ZERO_{x}[POINTS_{n}];\n" * fresh + f"#define OF_{x}(a, k) " + (f"of_bits_{kind(t)}({a})" if real(t) else f"(({kind(t)}){a})"))
            choose += [f"for (u32 k = 0; k < POINTS_{n}; k++) ZERO_{x}[k] = any_{kind(t)}();"] * fresh
        choose += [f"{{ {n} zeros = {{0}}; folds_{n}(&zeros); }}"] * fresh
        each = f"for (u32 k = OWN_{n}; k < POINTS_{n}; k++)"
        # After a change of so many from `lo` on, or of one element, and what has to be so of any content.
        L.append(f"static void kept_{n}({n} *r, const {n} *v, u64 lo, u64 n) {{ " + " ".join(
            f"{{ {g.c(t)} by = n ? any_{g.c(t)}() : 0; {each} if (P_{n}[k] <= lo) r->{x}[k] = v->{x}[k]; else if (P_{n}[k] >= lo + n) r->{x}[k] = ({g.c(t)})(v->{x}[k] + by); }}" if f.adds else
            f"{each} if (P_{n}[k] <= lo || lo + n <= FO_FIRST{j}) r->{x}[k] = v->{x}[k];" for j, f, m, t, x in fields) + " }")
        sure = [f"if (P_{n}[k] == FO_FIRST{j}) __CPROVER_assume({same(t, of(x, 'k'), f'FO_BEGIN{j}.{m}')}); for (u32 m = OWN_{n}; m < k; m++) if (P_{n}[m] == P_{n}[k]) __CPROVER_assume({same(t, of(x, 'm'), of(x, 'k'))});"
                for j, f, m, t, x in fields]
        for j, f in mine:                                   # how it left is one of its ways out
            if f.out:
                left = of(f"fo${j}_{f.out}", "k")
                sure.append(f"__CPROVER_assume({' || '.join(f'{left} == {o}' for o in f.outs)});")
        sure += [f"__CPROVER_assume({of(x, 'k')} < {len(g.cases(t))});" for _, _, _, t, x in fields if isinstance(t, tuple)]
        L.append(f"static void folds_{n}({n} *v) {{ {each} {{ {' '.join(sure)} }} }}")
        L.append(f"static bool same_folds_{n}(const {n} *a, const {n} *b, u32 end) {{ {each} if (P_{n}[k] <= end) {{ " + " ".join(f"if (a->{x}[k] != b->{x}[k]) return 0;" for _, _, _, t, x in fields) + " } return 1; }")
        L.append(f"static void like_folds_{n}({n} *v, const {n} *b) {{ {each} {{ {' '.join(f'v->{x}[k] = b->{x}[k];' for _, _, _, _, x in fields)} }} }}")
        one = []
        for j, f in mine:
            S = g.c(f.state)
            if f.adds:
                one.append(f"{{ {S} zero_ = {{0}}, new, was; BROKEN = 0; if (known) {{ new = {f.deltas[j]('e')}; was = {f.deltas[j]('(&old)')}; }} {each} if (i < P_{n}[k]) {{ " + " ".join(
                    f"v->fo${j}_{m}[k] = known && !BROKEN ? ({g.c(t)})(v->fo${j}_{m}[k] - was.{m} + new.{m}) : any_{g.c(t)}();" for m, t in f.words) + " } }")
            else:
                one.append(f"{each} if (FO_FIRST{j} <= i && i < P_{n}[k]) {{ " + " ".join(f"v->fo${j}_{m}[k] = any_{kind(t)}();" for m, t in f.words) + " }")
        L.append(f"static void one_{n}({n} *v, u32 i, const {T} *e) {{ {T} old; bool known = 0, was_ = BROKEN; {f'for (u32 k = 0; k < POINTS_{n}; k++) if (P_{n}[k] == i) {{ old = v->at[k]; known = 1; }}' * (not promises(g, mine[0][1].t))} {' '.join(one)} BROKEN = was_; folds_{n}(v); }}")
    L.append(f"static void choose_folds(void) {{ {' '.join(choose)} }}")
    names = g.reached(sorted(bodies))
    soft = again("\n".join(g.bodies(sorted(bodies)))).replace("__CPROVER_assume(", "SOFT_ASSUME(")
    soft = re.sub(rf"\b({'|'.join(sorted(names))})\b", r"soft_\1", soft)
    first = [x for x in L if x.endswith(";") and not x.startswith("static u32 FO_FIRST") and " FO_ARG" not in x]
    state = [x for x in L if x not in first and x.endswith(";")]
    works = [x for x in L if not x.endswith(";")]
    first += [x[:x.index(" {")] + ";" for x in works]
    head = "//FOLDED " + " ".join(per) + "\n#ifdef FOLDING\n" + "\n".join(more) + "\n#endif\n"
    return text, head, "#ifdef FOLDING\nstatic bool BROKEN;\n" + "\n".join(state + zeros + first) + "\n#endif\n", "#ifdef FOLDING\n" + SOFT + "\n".join(works) + "\n" + soft + "\n#endif\n"
