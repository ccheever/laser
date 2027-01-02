"""What a proof knows about the elements of an array, beside what is written: facts about all of them, and guesses for loops. LLP 0068.005.

To show a fact about all elements is to show it for ANY1, which may be any. A fact about two of them is shown for ANY1 and ANY2. What is taken for granted is said of
all places that somebody looks at: see points.py. So nobody says "for all" to the prover."""
import re

from unseen import whole_name
from each import facts_of
from every import BEHIND, everies, old_way, olds, pairs
from names import Frame, Name, ends_with, facts, nodes
from points import NOTHING, At, places
from program import cid, listed, loan, word
from syntax import Wrong

NO = "__CPROVER_assume(0)"
SEEN = re.compile(r"\bSEEN([cptv]|_?\d*)\((\d+), (\w+),")
PLACES = "//PLACES\n"
TAKEN = re.compile(r"\bTAKEN\((\w+),")


class Near(str):
    """C for the content of an array, and the type of its elements."""

    def __new__(cls, c, t):
        x = str.__new__(cls, c)
        x.t = t
        return x


def with_name(e, name, new):
    """The same expression with something else for a name."""
    if isinstance(e, tuple):
        return new if e[:1] == ("name",) and e[2] == name else tuple(with_name(x, name, new) for x in e)
    return [with_name(x, name, new) for x in e] if isinstance(e, list) else e


def again(e):
    """The same once more. C variables go by where it is, and those of the first have another type."""
    return with_name(e, "", None)


def own_names(e):
    """The same fact with names that nobody else has, because the loop may use them too."""
    if e[0] != "every":
        return e
    _, at, n, i, m, xs, c = e
    for x in (n, i, m):
        c = with_name(c, x, ("name", at, " its " + x)) if x and x != "_" else c
    n, i, m = (x and x != "_" and " its " + x or x for x in (n, i, m))
    return "every", at, n, i, m, xs, own_names(c)


def said_of(g, t, e):
    """What this type of record says of its elements, for the one that `e` stands for."""
    out, at = [], e[1]
    for f in facts_of(g, t):
        _, _, n, i, m, xs, c = own_names(("every", at, f.n, f.i, None, ("dot", at, e, f.list), f.cond))
        for x in f.words | f.lens:
            c = with_name(c, x, ("dot", at, e, x))
        out.append(("every", at, n, i, m, xs, c))
    return out


class Content:
    """A part of Proof."""

    level = 0                                               # how many `each` we are in
    rows = 0                                                # and how many of those that take a short array element by element
    guessing = False
    silent = 0                                              # what is read now has a place already
    telling_all = False                                     # is this the C function that tells a fact for each place? Then nothing in there may stop
    taking = False                                          # this is a fact that is taken for granted
    second = 0                                              # it is told of ANY2 now

    # A place has a `span`: which elements of the array around it, as the type of one, the first and how many. `fields` is the way from there to the place, if it
    # only goes through records. `apart` is a name for a piece whose elements have other numbers than those of what it is cut from.
    def counted(self, p):
        """Do the elements of this have the same numbers as those of what is changed with them?"""
        return p.direct or self.inner(p) == self.content(p)[0]

    def spanned(self, q, p, *own):
        """The span of something in `p`."""
        q.span, q.fields = (own, ()) if self.counted(p) else (p.span, None)
        q.apart = p.apart
        return q

    def anew(self, t):
        """Anything, as the content of an array of these."""
        return f"{self.g.on('any', t)}()"

    def equal(self, t, x, t2, y, at, how="eq"):
        """Of two lists that are equal, or of a list and what it was, more is known than a yes. A name for a piece may be older than what is there now, so it says no more than that."""
        got, sides = super().equal(t, x, t2, y, at, how), []
        for u, c in ((t, x), (t2, y)):
            if listed(u):
                sides.append((f"{c}.v", "0", f"{c}.len"))
            elif loan(u) and (c in self.were or c in self.lent_lists):
                sides.append((f"{c}.v", f"{c}.off", f"{c}.len"))
        if how != "eq" or len(sides) < 2 or self.g.reals(t):
            return got
        (v, o, n), (v2, o2, n2) = sides
        yes = f"({n} == {n2} && ({o} == {o2} ? {self.g.on('equal', t[1])}({v}, {v2}, {o}, (u32)({o} + {n})) : nondet_bool()))"
        whole = whole_name(self.g, t[1])
        yes = f"ALIKE({yes}, {n} == {n2} && {whole}({v}, {o}, {n}) == {whole}({v2}, {o2}, {n2}))"
        if not self.claims or self.silent:
            return yes
        yes, k = self.hold("bool", yes), self.hold("u32", "any_u32()")       # this has to be shown. If two that are equally long are not equal, there is a place where they differ
        i = self.see(t[1], f"{o} + {k}")
        a, b = (self.hold(t[1], self.at(t[1], x, i)) for x in (v, v2))
        self.put(f"if (!{yes} && {n} == {n2} && {o} == {o2}) __CPROVER_assume({k} < {n} && !{super().equal(t[1], a, t[1], b, at)});")
        return yes

    # CBMC 6.11 gets some addresses of an element wrong if nobody knows which one it is. Of the offset, C + K * i, it looks up what lies at C, and if that is the first element of an array inside of
    # that element, it goes on by K * i in there and not in the array around it. So what is read is anything, but what is written is lost, and then a proof would show what isn't so.
    # @ref LLP 0068.023#an-address-that-cbmc-takes-apart — a place like that goes by its own text. Where it takes an address, its offset is a number that nobody can take apart: AWAY in question.py
    def unsure_of(self, c):
        """Is there an index in this place that isn't known?"""
        return any(not self.is_constant(i) for i in re.findall(r"\[([^\[\]]*)\]", c))

    def in_any_element(self, p):
        """Is this in an element of an array, and nobody knows in which one?"""
        return p.exact and not loan(p.t) and self.unsure_of(p.c)

    def here(self, t, c):
        return f"AWAY({self.g.at(t)}, {c})" if self.unsure_of(c) else super().here(t, c)

    def elements_at(self, t, c):
        if self.unsure_of(c) and re.match(r"\w+\(", c):      # what a function gives lies nowhere, whatever it got
            c = self.hold(t, c)
        return f"AWAY({self.g.at(t[1])}, {c}.a)" if self.unsure_of(c) else super().elements_at(t, c)

    def viewed(self, t, have, c):
        return super().viewed(t, have, f"(*{self.here(have, c)})" if not loan(have) and self.unsure_of(c) else c)

    def hold_content(self, near):
        x = self.fresh("was")
        self.put(f"{self.g.content(near.t)} {x} = {near};")
        return Near(x, near.t)

    def moved(self, near, span, op="but", *more):
        """Something else is there now, but only in the span."""
        if not span or span[0] != near.t:
            return self.put(f"{near} = {self.anew(near.t)};")
        self.put(f"{near} = {self.g.on(op, near.t)}({', '.join([near, *map(str, span[1:]), *more])});")

    def see(self, t, i, why="", what=None):
        """Somebody looks at this element. `what` is how its number is written. If the same words mean the same number, this is the place that is there already."""
        i = At(i)
        if self.silent and self.taking and why == "":
            why = "tv"[self.second]                         # what a fact looks at that is taken for granted has a place too, if it doesn't go without
        if not self.silent or why in ("t", "v"):
            key = what and (self.g.content(t), what, self.moves, *(self.moved_on.get(x, 0) for x in (re.findall(r"\b\w+\b(?!\.off)", what) if isinstance(what, str) else ())))
            i.spot = self.spots.get(key)
            if not i.spot:
                self.g.sites += 1
                i.spot = self.g.sites
                self.spots[key or i.spot] = i.spot
            self.put(f"SEEN{why}({i.spot}, {self.g.content(t)}, {i})")
        return i

    def follow(self, t, lo, n, v):
        """A piece is copied to there. What is known of any element in `v` is known of where it goes, so that one is looked at too."""
        for j in ("ANY1", "ANY2"):
            i = self.fresh("from")
            self.put(f"if ({'PAIRS && ' * (j == 'ANY2')}{j} >= {lo} && {j} - {lo} < {n}) {{ u32 {i} = (u32)({v}.off + ({j} - {lo}));")
            self.see(t, i, "p" * (j == "ANY2"))
            self.put("}")

    def at(self, t, near, i):
        """The element that is there."""
        f = self.g.on("at", t)
        return f"{f}({near}, {i})" if getattr(i, "spot", None) is None else f"SPOT({i.spot}, {f}, {near}, {i})"

    def plain(self, t):
        """An array of fixed length that is there as it is."""
        return isinstance(t, tuple) and t[0] == "array" and not self.g.vague(t)

    def content_of(self, t, c):
        """What such an array holds, as the content of a piece."""
        return f"{self.g.on('of', t[1])}({self.elements_at(t, c)}, {t[2]})"

    # Facts.
    def every(self, e, n, act, some):
        p = self.path[-1].names[f" list{everies(e)}"]
        if self.plain(p.t):         # so few that each has a variable of its own: no need to choose
            self.rows += 1
            super().every(e, n, act, None)
            self.rows -= 1
            return
        names = self.path[-1].names
        if act == NO and not self.level and not self.guessing and e[6][0] != "every":
            self.path[-1].names = dict(names)               # if some fact speaks of two, this one may be needed for the other one as well
            self.put("AT_ANY2(")
            self.second = 1
            self.for_any(e, n, act, some)
            self.second = 0
            self.put(")")
        self.path[-1].names = names
        self.for_any(e, n, act, some)

    def for_any(self, e, n, act, some):
        _, off = self.content(self.path[-1].names[f" list{everies(e)}"])
        j, k = "(ANY2)" if self.second else f"ANY{self.level + 1}", self.fresh("k")
        self.put(f"u32 {k} = {j} - (u32){off};")
        self.fixed.add(k)
        self.put(f"if ({f'{j} > ANY1' if id(e) in BEHIND else f'{j} >= {off}'} && {k} < {n}) {{")
        self.silent, self.level = self.silent + 1, self.level + 1
        self.one_of(e, k, self.level - 1 + self.second)
        self.silent -= act != NO                            # what is taken for granted is said of all places anyway
        was, self.taking = self.taking, act == NO and not self.guessing
        self.check(e[6], act)
        self.taking = was
        self.silent -= act == NO
        self.level -= 1
        self.put("}")

    def check(self, e, act, some=False):
        code = re.search(r"AT\((\d+)\)", act)
        if e[0] == "every" and not self.guessing:
            self.put(f"//EACH {code[1]}" if code and not self.level else "//EACH")
        if code and not self.level:                         # only this check asks for these places
            keep, self.out = self.out, []
            self.claims = True
            super().check(e, act, some)
            self.claims = False
            if any("ITEMS(" in x or "what_C_" in x or "FOLD(" in x for x in self.out):
                self.put(f"//COUNTS {code[1]}")
            self.out = keep + [re.sub(r"\bSEEN\(", f"SEEN_{code[1]}(", x) for x in self.out]
            return
        if act != NO or self.silent or self.level:
            return super().check(e, act, some)
        no, yes, other = self.fresh("no"), self.fresh("yes"), self.orelse
        self.orelse = no                                    # whoever has shown it has worked it out, so nothing in it can fail
        super().check(e, act, some)
        self.orelse = other
        self.put(f"goto {yes}; {no}: {NO}; {yes}:;")
        if e[0] == "every" and not self.rows and not self.plain(self.dry(lambda: self.place(pairs(e)[5])).t):
            self.know(e)

    def know(self, e):
        """This is so for every element. What it speaks of stays as it is now, and a function in C says it of any one place, or of any two."""
        e = pairs(e)
        name = f"known{len(self.g.knowns)}"
        self.g.knowns[name] = None
        inside, names = {n for x in nodes(e) if x[0] == "every" for n in x[2:5] if n}, {}
        before = {id(y) for x in nodes(e) if old_way(x) for y in nodes(x[3][0])}
        for x in nodes(e):
            n = "old " + old_way(x) if old_way(x) else x[2] if x[0] == "name" and id(x) not in before else None
            got = n and n not in inside and self.find(n)
            if got:
                names[n] = got
        fixed = {n: (p.t, f"{name}_{i}", p.c) for i, (n, p) in enumerate(names.items())}
        text, types = self.saying(name, e, fixed)
        self.g.knowns[name] = types
        self.g.helpers[name] = "\n".join(["#ifdef CONTENT", *(f"static {self.g.c(t)} {c};" for t, c, _ in fixed.values()), text, "#endif"])
        self.put(f"TAKEN({name}, {' '.join(f'{c} = {was};' for _, c, was in fixed.values())})")

    def hushed(self, before, after):
        """A call that belongs to a fact takes no places from the body."""
        return (f"HUSH {before}", f"{after} HEARD") if self.taking or self.telling_all else (before, after)

    def saying(self, name, e, fixed):
        """The C function that says it: a and b are numbers of places. Where something in it can't be worked out, it says nothing."""
        b = self.g.body(self.d)
        b.path = [Frame([], names={n: b.whole_place(Name(t, c, "read")) for n, (t, c, _) in fixed.items()})]
        b.telling_all = True
        b.sure, b.silent, b.doubted, types, row = True, 1, (*self.doubted, *(x.t for x in self.torn())), [], e
        while row[0] == "every":
            k = "ab"[len(types)]
            b.orelse = f"no_{k}" if types else "no"         # the list itself is worked out once for all of its elements
            if types:
                b.orelse = "no_a"
            n = b.list_of(row)
            p = b.path[-1].names[f" list{everies(row)}"]
            v, off = b.content(p)
            types.append(self.g.content(p.t[1]))
            j = f"P_{types[-1]}[{k}]"
            if not types[1:] or id(row) not in BEHIND:
                end = b.hold("u64", f"(u64){off} + {n}")
            b.put(f"for (u32 {k} = 0; {k} < POINTS_{types[-1]}; {k}++) {{ if ({f'{j} <= P_{types[0]}[a]' if id(row) in BEHIND else f'{j} < {off}'} || {j} >= {end}) continue;")
            b.orelse = f"no_{k}"
            b.one_of(row, b.hold("u32", f"(u32)({j} - {off})"), k)
            row = row[6]
        c = b.value(row, "bool")
        b.put(f"__CPROVER_assume({c});")
        for k in "ab"[:len(types)][::-1]:
            b.put(f"goto no_{k}; no_{k}:; }}")
        local = " ".join(f"{b.declare(x, t)};" for x, t in b.locals.items())
        self.calls |= b.calls                               # these come later in the C, so they are only announced here
        return "".join(f"static {self.g.made[x]['head']};\n" for x in sorted(b.calls)) + f"static void {name}_now(void) {{ {local} " + "\n".join(b.out) + " goto no; no:; }", types

    def was(self, d, names, params, texts):
        """What `old` means to whoever calls: what is there before the call."""
        for n in sorted(olds(d)):
            t, c = next((t, c) for (_, m, t), c in zip(params, texts) if m == n.split(".")[0])
            lent = loan(t)
            t, c = self.field_of(t, self.pointed_at(c), n)
            c = self.hold(t, c)
            if loan(t) and not lent:                        # a list, as it is right now
                self.were.add(c)
            names["old " + n] = self.as_place(Name(t, c, "read"), not loan(t))

    def pointed_at(self, c):
        """What stands there, if this is an address. An element is named as it is and not by its address: see `unsure_of`."""
        return (c[1:] if "[" in c else f"(*{c})") if c.startswith("&") else c

    def first(self, p, n):
        x = self.hold(p.t, p.c)
        if loan(p.t):
            self.first_of[x] = p.c
            self.were.add(x)
        return self.as_place(Name(p.t, x, "read"), not loan(p.t))

    # What a loop may keep: guesses.
    def content_guesses(self, start, mark, s, mine, turn=None):
        """For a loop that changes arrays: that it has left alone what it has not come to yet, or what it has left behind, and that what the function gives in the
        end, or was given, is already so for a part of the array. Each guess comes three times: at `start`, for granted, and after a turn. What has not changed is put at
        `mark`, before anything is said of the array, because it makes another array of it."""
        out, moving, changed = [[], [], []], self.words(mine), []
        for t, c, there in (self.where(*x) for x in mine):
            if loan(t) or self.g.vague(t) or listed(t):
                changed.append((f"{c}.v", t[1], f"{c}.off" if loan(t) else "0", f"{t[2]}u" if t[0] == "array" else f"{c}.len"))
        by = {n.c: k for f in self.path for k, n in f.names.items() if (k[:1] != " " or re.match(r" n\d", k)) and word(n.t)}       # also the number that `for edit x in xs` doesn't name
        spots = [(t, c, by[c]) for t, c in [*([turn[:2]] if turn else []), *moving] if t == "u32" and c in by][:4]
        at = [c for _, c, _ in spots]
        begin = {c: self.fresh("from") for c in at}
        out[0] += [f"u32 {x} = {c};" for c, x in begin.items()]
        for near, t, off, n in dict.fromkeys(changed):
            was = self.fresh("was")
            out[0].append(f"{self.g.content(t)} {was} = {near};")
            ranges = [x for c in at for x in ((begin[c], c), (c, begin[c]), ("0", c), (c, n))] + [(a, b) for a in at for b in at if a != b]
            for lo, hi in ranges[:12]:
                self.guess_untouched(out, t, near, was, off, lo, hi)
        self.out[mark:mark] = out[1]
        out[1] = []
        for e in self.templates(s, spots):
            self.guess_fact(out, e)
        self.out[start:start] = out[0]
        self.out += out[1]
        return out[2]

    def number_of_guess(self):
        self.tried += 1
        return self.tried - 1

    def guess_untouched(self, out, t, near, was, off, lo, hi):
        """Nothing outside of lo..<hi has changed since the loop began."""
        k = self.number_of_guess()
        for i in (0, 2):                                    # a range that is upside down says nothing, so that it isn't is a part of the guess
            out[i].append(f"CLAIM({k}, {lo} <= {hi} && (ANY1 >= {off} + {lo} && ANY1 < {off} + {hi} || {self.g.on('still', t)}({near}, {was})));")
        out[1].append(f"if (G{k}) {{ __CPROVER_assume({lo} <= {hi}); {near} = {self.g.on('frame', t)}({near}, {was}, {off} + {lo}, {hi} - {lo}); }}")

    def templates(self, s, spots):
        """The facts of this function about elements, and for each the same about the part before and the part behind a number that the loop moves."""
        have = [x[2] for x in facts(s[-1], "keep")]
        given = {x[2][2]: 0 for x in nodes(self.d[5]) if x[0] == "return" and x[2] and x[2][0] == "name"}       # what will be the result
        out = [e for x in self.torn() for e in said_of(self.g, x.t, ("name", s[1], x.name))]     # a loop may well keep what a record says that need not be whole in here
        for f in ends_with(self.d) + facts(self.d[5], "needs"):
            if f[2][0] != "every" or f[2] in have:
                continue
            e = own_names(f[2])
            result = any(x[:1] == ("name",) and x[2] == "result" for x in nodes(e))
            some = [with_name(e, "result", ("name", e[1], v)) for v in [*(v for _, _, v in spots), *given]] if result else [e]
            if not result and f[0] != "needs":
                xs, at = e[5], e[1]
                for _, _, v in spots:
                    v = "name", at, v
                    one = "bin", at, "+", v, ("num", at, 1)
                    cuts = [("cut", at, xs, ("num", at, 0), v, False), ("cut", at, xs, v, ("dot", at, xs, "len"), False), ("cut", at, xs, one, ("dot", at, xs, "len"), False)] if xs[0] != "cut" else [
                        ("cut", at, xs[2], xs[3], v, False), ("cut", at, xs[2], v, xs[4], False)] if not xs[5] else []
                    if e[3] and any(x[:1] == ("name",) and x[2] == e[3] for x in nodes(e[6])):
                        cuts = cuts[:1]                     # the number of an element is another one in a piece that begins later
                    some += [(*e[:5], c, e[6]) for c in cuts]
            out += [x for x in some if x not in have and x not in out]
        self.g.kept_alive.append(out)                       # C variables go by where these are
        return out

    def guess_fact(self, out, e):
        k, texts, self.guessing = self.number_of_guess(), [], True
        path, sure, silent, level, rows = list(self.path), self.sure, self.silent, self.level, self.rows
        try:
            for i in range(3):
                keep, self.out, other, self.orelse = self.out, [], self.orelse, None
                try:
                    if i == 1:
                        self.check(e, NO)
                    else:
                        bad, fine = self.fresh("bad"), self.fresh("fine")
                        self.orelse, sure, self.sure = bad, self.sure, True
                        self.check(e, f"goto {bad}")
                        self.sure = sure
                        self.put(f"goto {fine}; {bad}: CLAIM({k}, 0); {fine}:;")
                    texts.append(f"if (G{k}) {{ " + "\n".join(self.out).replace("SEEN(", f"SEEN{k}(") + " }")
                finally:
                    self.out, self.orelse = keep, other
        except Wrong:                                       # it makes no sense here, and may have stopped halfway
            self.path[:], self.sure, self.silent, self.level, self.rows = path, sure, silent, level, rows
            return
        finally:
            self.guessing = False
        for x, text in zip(out, texts):
            x.append(text)


def machinery(g, text):
    """What has to stand before everything else: which facts there are to be told, and to which content."""
    return " ".join(sorted({t for k in dict.fromkeys(TAKEN.findall(text)) for t in g.knowns.get(k) or ()}))


def counted_values(text):
    values = {n: [[], True] for n in re.findall(r"\bITEMS\((\w+),", text)}
    for x, n in dict.fromkeys(re.findall(r"\bV(\d+)_(C_\w+)\b", text)):
        values.setdefault(n, [[], False])[0].append(x)
    return values


def turns(body):
    """Where the loops of C begin and end that have more than one line."""
    body, out = re.sub(r'"(?:[^"\\\n]|\\.)*"', lambda m: " " * len(m[0]), body), []
    for m in re.finditer(r"\b(?:for|while) \(.*\{$", body, re.M):
        depth = 0
        for x in re.finditer(r"[{}]", body[m.start():]):
            depth += 1 if x[0] == "{" else -1
            if depth == 0 and "\n" in body[m.start():m.start() + x.start()]:
                break
        else:
            x = None
        out.append((m.start(), m.start() + x.end() if x else len(body)))
    return out


def until(text):
    """A question about one check needs nothing of what comes after it in the function, because only a loop with a few turns goes back in there. Also gives where that begins
    and ends. What stands behind the function is what it calls, so that has to stay."""
    one = re.search(r"^#define ASKED\(x\) \(x\) == (\d+)$", text[:text.index("#define PROVE")], re.M)
    start = text.index("({ if (ASKED(at))")
    end = text.index("\n}\n", start)
    at = max((m.end() for m in re.finditer(rf"\b{one[1]}\b", text[start:end])), default=0) if one else 0
    if not at:
        return text, 0, 0
    at = start + max([at, *(b for a, b in turns(text[start:end]) if a < at < b)])
    rest = text[at:end].replace("\n    HIT(", "\n    __CPROVER_assume(0); HIT(")
    return text[:at] + rest + text[end:], at, at + len(rest)

def placed(text, on):
    """The question with a place for each spot that reads an element. What only a guess asks for has none if that is dropped."""
    text, past, on_again = until(text)
    if "#define CONTENT" not in text:
        text = re.sub(r"\bV\d+_C_\w+\b", "0", text)
        return re.sub(r"\bSEEN([cptv]|_?\d+)\(", "SEEN(", text).replace(PLACES, "#define PAIRS 1\n" + NOTHING)
    asked, counts = re.search(r"#define ASKED\(x\) (.*)", text)[1], "#define NO_COUNTS" not in text
    codes, more = set(re.findall(r"\d+", asked)), "#define MORE_PLACES" in text
    pairs = "= ANY2 - " in text
    mine = lambda k: not k or k == "c" and counts or k == "p" and pairs or k == "t" and more or k == "v" and more and pairs or k not in tuple("cptv") and (k[1:] in codes or asked == "1" if k[0] == "_" else int(k) in on)
    seen = [(i, n) for k, i, n in SEEN.findall(text[:past] + text[on_again:]) if mine(k)]
    known = list(dict.fromkeys([*re.search(r"//KNOWN (.*)", text)[1].split(), *(n for _, _, n in SEEN.findall(text)), *re.findall(r"\bELEMENT\(\w+, at_(C_\w+),", text), *re.findall(r"^#define FOLDS_(C_\w+) ", text, re.M), *counted_values(text)]))      # those that nobody asks about now are still read somewhere
    return text.replace(PLACES, places(list(dict.fromkeys(seen)), {i for _, i, _ in SEEN.findall(text)}, known, {k: mine(k) for k, _, _ in SEEN.findall(text)}, counted_values(text), counts, (re.findall(r"//FOLDED (.*)", text) or [""])[0].split(), pairs, more))
