"""What a function does: expressions, statements, and what `wait` becomes."""
import re

from adds import Adds, shown
from change import Changes
from counts import Counts
from each import Each
from every import Facts
from generic import called_before, Generic, given, ours, plain_word, surely
from keys import KEYED, Keys, text
from judged import Judged
from jumps import Jumps
from lanes import LANEWISE, Lanes
from lists import MOVES, Lists, nothing_in
from once import Once
from names import ALL, ASSERT, COPY, FIT, NO_CASE, OVER, PLACES, SUM, TRY, TWO, VALUE, Frame, Name, Quiet, along, below, bound, dies, ends_with, facts, free, leaves, line_in, meet, nodes, only_looks, piece, tries, uses
from naming import no_function
from raw import leaves_it, no_device
from rows import Rows
from special import SPECIAL, Special, only_a_hint
from program import BITS, CHECKED, REALS, cid, fraction, gap, holds, lanes, listed, loan, number, promise, real, say, vec, word
from places import Places
from share import Shares
from tasks import OURS, Tasks
from readings import NOTHING, ONE_OF_TWO, Readings, copied, may_fail, may_go_wrong
from reals import MATH, Reals, ordered, same_real
from syntax import Far, Wrong
from within import Within


def nowhere(p):
    """Is this the length of an array? That is a number, and lies in no place that C could point at."""
    return p.c.startswith(("((u32)", "((u64)", "((void)"))


NEVER = "nothing in this line can fail, so its `else` would never happen"

# What the language has, and how much each of these takes.
OWN = {"min": 2, "max": 2, "rotl": 2, "clear": 1, "fine": 1, "odd": 2, "any": 2, "guess": 1, "take": 1, "old": 1, "copy": 1, "alike": 2, "count": 2, "same_items": 2, "offset_of": 1, **KEYED, **{w: 1 for w in (*BITS, *REALS)}, **MATH, **SPECIAL}


STAYS = {"n", "ids", "typed", "types", "asked", "calls", "allowed"}     # numbers that are used up, what was found out about a place in the tree, and what can only refuse more


class Body(Each, Changes, Facts, Counts, Generic, Keys, Lists, Lanes, Once, Tasks, Adds, Places, Shares, Reals, Judged, Jumps, Rows, Readings, Within, Special):
    parts = True                                            # is an index that is a sum written in two parts? See places.py

    def __init__(self, program, d):
        self.g, self.d, self.out, self.locals, self.ids = program, d, [], {}, {}
        self.n, self.record, self.waits, self.todo, self.places = 0, [], {}, [], {"Start": 0}
        self.calls, self.fixed, self.edits, self.orelse, self.within, self.sure, self.arms = set(), set(), [], None, None, d[0] == "law", {}
        self.chosen, self.lasting, self.lasts, self.half_as_large, self.yes_or_no = {}, 0, {}, {}, set()     # pieces that a run chooses, variables that outlive their block, lanes that were made larger, and what has only ones or zeros in each
        self.held, self.over, self.asked, self.shakes, self.shifts, self.open_names = {}, {}, [], [], [], []    # see lists.py
        program.open_names.append(self.open_names)
        self.typed, self.sums, self.elses, self.seen_as = {}, {}, {}, {}      # see generic.py, `parted` and `as_a_whole` in places.py, and `set_or` in readings.py
        self.now, self.lending, self.assigned = d[1], [], set()       # the statement that is being compiled, the places that a call may change, and what a `=` changes
        self.waiting, names = program.waits(d), {}
        self.gives = program.type(d[4], d[1]) if d[4] and d[0] != "law" else None
        for mode, n, t in program.params(d) if d[0] != "law" else []:
            place = mode != "read" and not loan(t) or not program.small(t)
            names[n] = Name(t, f"(*p_{n})" if place else f"p_{n}", mode, kind="lent")
            if mode == "read":
                self.fixed.add(f"p_{n}")
        self.path, self.lent = [Frame([], names=names)], names
        self.takes_whole(d, names)

    def fail(self, at, what):
        raise Wrong(at, what)

    def fresh(self, stem="t"):
        self.n += 1
        name = f"{stem}{self.n}"
        self.half_as_large.pop(name, None)                  # after a trial a number is there again, for something else
        self.yes_or_no.discard(name)
        return name if name not in self.g.decls else self.fresh(stem)       # C may have a function of that name

    def put(self, text):
        if self.g.apart and text.startswith("FACT("):       # `build` leaves those out. See lists.h
            return
        self.out.append(self.g.mark(self.now) + "    " + text)

    def stop(self, kind, at):
        return f"stops({self.code(kind, at)})"

    def code(self, kind, at):
        """What a check says that fails: its kind, and where it stands."""
        return f"AT${at | kind << 24}" if self.g.apart else str(at | kind << 24)

    # Names. A local is the same C variable in every copy of the code that declares it.
    def find(self, name, path=None):
        for f in reversed(self.path if path is None else path):
            if name in f.names:
                return f.names[name]

    def stacked(self, name, t, at):
        """This is to be a value on the stack."""
        if isinstance(t, tuple) and (room := self.g.room_of(t)) > 1 << 26:
            self.fail(at, f"{name or 'what is made here'} would need {room >> 20} MB of the stack, and none is that large. Whoever calls this can lend it: `edit {name or 'x'}: {say(t)}`")

    def local(self, node, name, t, at=None, stack=True):
        if at is not None and self.find(name):
            self.fail(at, f"{name} is already the name of something here")
        if at is not None and stack:
            if not loan(t) and not self.of_a_law():
                no_device(self.g, t, at, "a variable")
            self.stacked(name, t, at)
        c, _ = self.ids.setdefault((id(node), name, t), (f"l{len(self.ids)}_{name.strip().replace(' ', '_')}", node))     # with its node: if that were gone, another one could get its address
        if c not in self.locals:
            self.locals[c] = t
            if self.waiting and not loan(t) and t[0] != "pointer":
                self.record.append((c, t))
        return f"me->{cid(c)}" if self.waiting and t[0] != "pointer" and not self.g.small(t) else c

    def const(self, e):
        """The number that this is, if it is known now."""
        return self.g.const(e, self.find)

    def free(self, e):
        """Is this a number that takes the type of what is next to it?"""
        return self.const(e) is not None and self.g.says(e, self.find) is None

    def bind(self, name, *what, **more):
        if name != "_":
            self.path[-1].names[name] = Name(*what, **more)

    def hold(self, t, c):
        """Keep a value as it is now."""
        self.stacked("", t, self.now)
        x = self.fresh()
        if self.lasting:
            self.lasts[x] = t
        self.put(f"{x} = {c};" if self.lasting else f"{self.g.c(t)} {x}{self.even(t)} = {c};")
        self.stands_for(x, c)
        return self.placed(x, self.chosen.get(c) if self.by_place(t, c) else ()) if isinstance(t, tuple) else x

    def declare(self, c, t):
        return f"{self.g.at(t[1])} *{c}" if t[0] == "pointer" else f"{self.g.c(t)} {c}{self.even(t)}"

    def even(self, t):
        return self.g.evenly(t)

    def is_constant(self, c):
        """Is this a constant in C?"""
        return bool(re.fullmatch(r"\(\(\w+\)-?\d+u?ll\)|[01]|\(?-?\(?(\d[\d.]*(e[+-]?\d+)?f?|(NAN|INF)_f\d\d)\)*", c))

    def settled(self, c):
        return self.is_constant(c) or re.sub(r"\.(x|p|len)$", "", c) in self.fixed

    def together(self, jobs, lent=()):
        """Do these in order. Each sees what the ones before it left behind, and none sees what a later one does. Each leaves in `lent` where its pieces are, and then a call asks."""
        got, where = [], []
        for job in jobs:
            mark, shakes, had, now = len(self.out), len(self.shakes), len(lent), self.marked()
            x = job()
            for t, c, _ in got if lent == () and self.marked() != now else ():
                self.in_use(self.lies_at(t, c), now)
            safe = lambda t, places: loan(t) and places and not any(self.meets(root, way, places) for root, way in self.shakes[shakes:])
            if len(self.shakes) > shakes and any((loan(t) or self.g.owns(t) and c not in self.held) and not safe(t, places) for (t, c, _), places in zip(got, where)):
                self.fail(self.now, "a list or a piece is used here, and what comes after it in the same line may change a list. That can go into a `let` on the line before")
            if len(self.out) > mark:
                late, self.out[mark:] = self.out[mark:], []
                got = [(t, c if place or t is None or self.settled(c) else self.hold(t, c), place) for t, c, place in got]
                self.out += late
            got.append((*x, False)[:3])
            where.append([x[1:3] for x in lent[had:]])
        return got

    def dry(self, job):
        """What this would give, without doing it. What is known by the name of a variable would be about another one later, and what has moved here hasn't moved."""
        with only_looks([self, *self.path], STAYS):
            self.out, self.edits, self.sure, self.looks = [], [], True, self.looks or not self.sure
            return job()

    def plant(self, at, what):
        """The number of a small mistake that a run can switch on, to see whether a law notices. Or 0, if nobody asked."""
        if self.sure or at in OURS or self.g.files[at >> 16] not in self.g.doubt or only_a_hint(self.path[-1], self.g):
            return 0
        self.g.planted.append((at, what, self.d[2]))
        return len(self.g.planted)

    # Expressions. Each gives its type and a C expression. Calls run first, in order, into variables of their own.
    def expr(self, e, want=None):
        n = self.const(e)
        own = None if n is None else self.g.says(e, self.find)
        if own:                                             # like a `let` of that type
            want = own
        elif own is not None:
            n = None
        if real(want) and n is not None:                    # a whole number is one of these too, and 1 / 2 is a half here
            if e[0] not in ("un", "bin"):
                return want, repr(float(n)) + "f" * (want == "f32") if self.fits(n, want) else self.fail(e[1], f"no {want} is equal to {n}")
        elif n is not None:
            t = want if word(want) and self.fits(n, want) else "u32" if 0 <= n < 1 << 32 else "u64" if n >= 0 else "i64"
            if not self.fits(n, t):
                self.fail(e[1], f"{n} does not fit any word")
            return t, self.word_of(n, t)
        return getattr(self, "e_" + e[0])(e, want)

    def fits(self, n, t):
        if real(t):
            return same_real(n, t)
        return -(1 << BITS[t] - 1) <= n < 1 << BITS[t] - 1 if t[0] == "i" else 0 <= n < 1 << BITS[t]

    def word_of(self, n, t):
        return f"(({t}){n}{'u' if n >= 0 else ''}ll)" if n != -(1 << 63) else "INT64_MIN"

    def value(self, e, want):
        """This expression as a value of a type that is known. A smaller word grows without being asked."""
        n = self.const(e) if self.free(e) else None
        if n is not None and number(want) and not self.fits(n, want):
            self.fail(e[1], f"no {want} is equal to {n}" if real(want) else f"{n} does not fit {want}")
        t, c = self.expr(e, want)
        self.lost(e, t, want)
        self.g.lent(want, e[1], True)
        return self.fit(t, c, want, e[1])

    def had(self, e, want):
        """The same with an `else:` around it, which also takes a failure."""
        have, v = self.expr(e, want)
        if isinstance(have, tuple) and have[0] == "or" and want != have:
            v = self.still_there(have, v)
            self.put(f"if ({self.unheard(v + '.why')}) goto {self.orelse};")
            have, v = have[1], self.part_of(have, v) if v in self.held else self.fine_part(v)
        return have, v

    def fit(self, t, c, want, at):
        if t == want:
            return c
        if holds(want, t):
            return f"(({want}){c})"
        if loan(want) and isinstance(t, tuple) and t[0] in ("array", "list") and t[1] == want[1]:
            return self.lend(t, c)[1]
        self.fail(at, f"wanted {say(want)}, found {say(t)}" + (". Say `copy(…)`" if loan(t) and listed(want) and t[1] == want[1] else f". A vector goes into a piece of it: `…[0..+{t[2]}] = …`" if vec(t) and isinstance(want, tuple) and want[0] in ("array", "loan", "list") and want[1] == t[1] else ""))

    def alike(self, t, x, t2, y, at):
        """Two values as one type: the wider one, if both are words."""
        if t == t2:
            return t, x, y
        if holds(t, t2):
            return t, x, f"(({t}){y})"
        if holds(t2, t):
            return t2, f"(({t2}){x})", y
        self.fail(at, f"{say(t)} and {say(t2)} do not go together" + (f", so write {t if real(t) else t2}(...) around the word" if number(t) and number(t2) and real(t) != real(t2) else ""))

    def unrelated(self, t, c):
        """This will be compared, and Clang for x86-64 must not know what it is a part of: see PART_ in rt.h."""
        return c if self.is_constant(c) else f"PART_({c})" if t is None or word(t) or isinstance(t, tuple) and t[0] == "enum" and self.g.flat(t) else c

    def checked(self, op, t, x, y, at):
        if self.orelse:
            r = self.fresh()
            self.put(f"{t} {r}; if ({self.unheard(f'!try_{op}_{t}({x}, {y}, &{r})')}) goto {self.orelse};")
            self.fixed.add(r)
            return r
        c = f"{op}_{t}({x}, {y}, {self.code(SUM, at)})"
        if op == "add" and t == "u64":
            self.sums[c] = t, x, y, self.code(SUM, at)
        return c

    def e_bool(self, e, want):
        return "bool", str(int(e[2]))

    def e_str(self, e, want):
        if isinstance(want, tuple) and want[0] == "array" and want[1] == "u8":
            if len(e[2]) > want[2]:
                self.fail(e[1], f"{len(e[2])} letters do not fit {say(want)}")
            return want, f"(({self.g.c(want)}){{{{{', '.join(map(str, e[2])) or '0'}}}}})"
        text = "".join("\\%03o" % b for b in e[2])
        t = "loan", "u8"
        return t, self.placed(f'(({self.g.c(t)}){{(u8 *)"{text}", {len(e[2])}}})', ())

    def e_name(self, e, want):
        if self.odd_one(e):
            t = want if real(want) else "f64"
            return t, f"{e[2].upper()}_{t}"
        p = self.place(e)
        return p.t, self.placed(p.c, p.places()) if isinstance(p.t, tuple) else p.c

    e_at = e_cut = e_as = e_name

    def e_dot(self, e, want):
        if self.is_case(e):
            return self.make_case(e[2][2], e[3], [], e[1])
        return self.e_name(e, want)

    def is_case(self, e):
        return e[0] == "dot" and e[2][0] == "name" and not self.find(e[2][2]) and self.g.decls.get(e[2][2], [""])[0] == "enum"

    def e_list(self, e, want):
        inner = want[1] if isinstance(want, tuple) and want[0] in ("array", "loan") else None
        if listed(want):
            return self.filled(e, want)
        if not e[2] and loan(want):                         # an empty piece, for who only wants to read one
            return want, self.placed(f"(({self.g.c(want)}){{0}})", ())
        if not e[2]:
            self.fail(e[1], "an array has at least one element")
        inner = inner or self.g.part(self.dry(lambda: self.expr(e[2][0]))[0], e[1], "an element")
        got = self.together([lambda x=x: (inner, self.value(x, inner)) for x in e[2]])
        t = "array", inner, len(got)
        return t, self.made(t, self.placed(self.listed(t, [c for _, c, _ in got]), ()), [(x, c) for x, c, _ in got], e[1])

    def listed(self, t, cs):
        return f"(({self.g.c(t)}){{{{{', '.join(cs)}}}}})"

    def e_label(self, e, want):
        self.fail(e[1], f"nothing here is called {e[2]}")

    def bare(self, names, args):
        """What stands behind the names in a call. They may be left out, but a wrong one is told."""
        for n, a in zip(names, args):
            if a[0] == "label" and a[2] != n:
                self.fail(a[1], f"{n} comes here, not {a[2]}")
        return [a[3] if a[0] == "label" else a for a in args]

    def e_make(self, e, want):
        e = self.meant(e, want)
        if self.g.decls.get(e[2], [""])[0] in ("fn", "pub", "extern", "anyfn"):
            return self.call(self.g, e[2], [("label", x[1], n, x) for n, x in e[3]], e[1])
        t = self.g.type(e[2], e[1])
        if t[0] != "struct":
            self.fail(e[1], f"{e[2]} is no record")
        if not self.of_a_law():
            no_device(self.g, t, e[1], "made here")
        if not e[3]:                                        # all of it is zeros, as with `var x: T`
            r = self.made(t, f"(({self.g.c(t)}){{0}})", [], e[1])
            self.made_record(t, r, {})
            return t, r
        fields = self.all_fields(e, t)
        jobs = [lambda n=n, x=x: (fields[n], self.value(x, fields[n])) for n, x in e[3]]
        parts = self.together(jobs)
        got = [f".{cid(n)} = {c}" for (n, _), (_, c, _) in zip(e[3], parts)]
        r = self.made(t, f"(({self.g.c(t)}){{{', '.join(got) or '0'}}})", [(x, c) for x, c, _ in parts], e[1])
        self.made_record(t, r, dict(e[3]))
        return t, r

    def all_fields(self, e, t):
        """The fields of a record that is being made, each of them there once."""
        fields, there = {n: x for n, x in self.g.fields(t) if not gap(n)}, [n for n, _ in e[3]]
        for n in there:
            if n not in fields or there.count(n) > 1:
                self.fail(e[1], f"`_` is a gap in {e[2]} and always zeros, so leave it out" if n == "_" else f"{n} is here twice" if n in fields else f"{e[2]} has no {n}. It has {', '.join(fields)}")
        missing = set(fields) - set(there) - {n for n, x in fields.items() if listed(x)}      # a list may be left out, and is empty
        if missing:
            self.fail(e[1], f"{e[2]} also needs {', '.join(sorted(missing))}. Only {e[2]}() with nothing in it is all zeros")
        return fields

    def make_case(self, enum, case, args, at):
        t = self.g.type(enum, at)
        for i, (k, fs) in enumerate(self.g.cases(t)):
            if k == case and len(fs) == len(args):
                args = self.bare([n for n, _ in fs], args)
                if self.g.flat(t):
                    return t, f"(({self.g.c(t)}){i}ull)"
                got = self.together([lambda a=a, x=x: (x, self.value(a, x)) for (n, x), a in zip(fs, args)])
                parts = [f".u.{cid(k)}.{cid(n)} = {c}" for (n, _), (_, c, _) in zip(fs, got)]
                return t, self.made(t, f"(({self.g.c(t)}){{{', '.join([f'.tag = {i}', *parts])}}})", [(x, c) for x, c, _ in got], at)
        size = [len(fs) for k, fs in self.g.cases(t) if k == case]
        self.fail(at, f"{enum}.{case} has {size[0]} part{'s' * (size[0] != 1)}" if size else f"{enum} has no {case}")

    def e_un(self, e, want):
        _, at, op, x = e
        if op == "!":
            return "bool", f"(!{self.value(x, 'bool')})"
        t, c = self.expr(x, want)
        if vec(t) and (op == "~" and word(t[1]) or op == "-" and t[1][0] != "u"):
            return t, f"({op}{c})" if op == "~" or real(t[1]) else self.both("-%", t, f"(({self.g.c(t)}){{}})", t, c, at)[1]
        if real(t) and op == "-":
            return t, f"(-({c}))" if c[0] == "-" else f"(-{c})"      # `--` is something else in C
        if not word(t) or op == "-" and t[0] == "u":
            self.fail(at, f"{say(t)} has no negative numbers" if word(t) else f"{op} takes a word, not {say(t)}")
        return t, f"(({t})~{c})" if op == "~" else self.checked("sub", t, f"(({t})0)", c, at)

    def worked(self, op, t, x, y, at):
        """What an operator gives for two values of one type."""
        if real(t):
            return self.rounded(op, t, x, y, at)
        return self.checked(CHECKED[op], t, x, y, at) if op in CHECKED else self.wrapped(op, t, x, y, at)

    def e_bin(self, e, want):
        _, at, op, a, b = e
        if op in ("&&", "||"):
            x = self.value(a, "bool")
            mark = len(self.out)
            y = self.value(b, "bool")
            self.both_answers(op, a, b, at)
            said = {"&&": "and", "||": "or"}[op]
            left, right = self.plant(at, f"what is left of `{said}` does not count"), self.plant(at, f"what is right of `{said}` does not count")
            if len(self.out) == mark:
                return "bool", f"(M({left}) ? {y} : M({right}) ? {x} : {x} {op} {y})" if left else f"({x} {op} {y})"
            late, self.out[mark:] = self.out[mark:], []
            t = self.fresh()
            go = f"{'' if op == '&&' else '!'}{t}"
            self.put(f"bool {t} = {x}; if ({f'!M({right}) && (M({left}) || {go})' if left else go}) {{")
            self.out += late
            self.put(f"{t} = {y}; }}")
            self.fixed.add(t)
            return "bool", t
        ask = None if op in ("==", "!=", "<", ">", "<=", ">=") else want if number(want) else None
        if op in ("<<", ">>", "<<%"):
            seen = []
            (t, x, _), (t2, y, _) = self.together([lambda: seen.append(self.expr(a, None if real(want) else want)) or seen[0], lambda: self.expr(b) if vec(seen[0][0]) else ("u32", self.value(b, "u32"))])
            if vec(t):
                return self.shifted(op, t, x, b, t2, y, at)
            if not word(t):
                self.fail(at, f"{op} takes a word, not {say(t)}")
            self.far_enough(op, t, a, b, at)
            if op == "<<%" and want is None and self.untyped(a) and self.const(b) is None:       # it would be a u32, and whoever wants a bit of a u64 would hear nothing of the lost ones
                self.fail(at, "nothing here says how many bits this has, and `<<%` drops the others. Give the number a type, as in `u64(1) <<% n`")
            return t, self.wrapped(op, t, x, y) if op == "<<%" else self.checked(CHECKED[op], t, x, y, at)
        (t, x), (t2, y) = self.two(a, b, ask)
        if vec(t) or vec(t2):
            return self.both(op, t, x, t2, y, at)
        self.beside(op, a, t, b, t2, at)
        if op in ("==", "!="):
            return "bool", f"{'!' if op == '!=' else ''}{self.equal(t, x, t2, y, at)}"
        if text(t) and text(t2) and op[0] in "<>":
            return self.texts_by(op, t, x, t2, y, at)
        t, x, y = self.alike(t, x, t2, y, at)
        if not number(t):
            self.fail(at, f"{op} takes words, not {say(t)}")
        if op in ("<", ">", "<=", ">="):
            near, x, y = op[0] if op[1:] else op + "=", self.unrelated(t, self.compared(a, x)), self.unrelated(t, self.compared(b, y))
            k = self.plant(at, f"{op} is read as {near}")
            return "bool", f"(M({k}) ? {x} {near} {y} : {x} {op} {y})" if k else ordered(op, x, y) if real(t) else f"({x} {op} {y})"
        n = self.const(b)
        k = n is not None and self.plant(at, f"{op} {n} is left out")
        x = self.hold(t, x) if k else x
        c = f"BETWEEN({t}, {x}, {y}, {self.code(SUM, at)})" if word(t) and self.between(e) else self.worked(op, t, x, y, at)
        return t, f"(M({k}) ? {x} : {c})" if k else c

    def equal(self, t, x, t2, y, at, how="eq"):
        """C that compares two values. Something that may have failed can be compared with what it should give, or with the failure."""
        for u, p, v, q in ((t, x, t2, y), (t2, y, t, x)):
            if isinstance(u, tuple) and u[0] == "or" and u != v:
                why = self.unrelated(None, p + ".why")
                return f"({why} == {q} + 1)" if v == u[2] else f"(!{why} && {self.equal(u[1], p + '.x', v, q, at, how)})"
        if isinstance(t, tuple) and not self.g.flat(t):
            if t != t2 and isinstance(t2, tuple) and {t[0], t2[0]} <= {"array", "loan", "list"}:
                (t, x), (t2, y) = self.lend(t, x), self.lend(t2, y)
            if t != t2:
                self.fail(at, f"{say(t)} and {say(t2)} do not go together")
            self.g.lent(t, at)
            return self.unrelated(None, f"{self.g.helper(how, t)}({self.address(t, x)}, {self.address(t, y)})")
        t, x, y = self.alike(t, x, t2, y, at)
        if how == "alike" and real(t):
            return f"({self.unrelated(None, f'bits_{t}({x})')} == {self.unrelated(None, f'bits_{t}({y})')})"
        return f"({self.unrelated(t, x)} == {self.unrelated(t, y)})"

    def pair(self, a, b, want=None):
        """Two operands in order. A number in the second one takes the type of the first."""
        seen = []
        got = self.together([lambda: seen.append(self.expr(a, want)) or seen[0], lambda: self.expr(b, given(seen[0][0]))])
        return [(t, c) for t, c, _ in got]

    def e_pick(self, e, want):
        _, at, cond, a, b = e
        c, sides = self.value(cond, "bool"), {}
        kind = lambda x, y: "loan" if nothing_in(x) and not nothing_in(y) else (self.what_type(x, want) or " ")[0] if self.const(x) is None else ""
        if (one := kind(a, b)) in (several := ("loan", "list", "array")) and (two := kind(b, a)) in several and not one == two == "array":
            return self.choose(at, c, a, b)
        def side(k, x):
            nonlocal want
            keep, self.out = self.out, []
            sides[k] = (*self.expr(x, want), self.out)
            self.out, want = keep, self.from_side(a if k else b, x, sides[k][0]) or want or may_fail(sides[k][0]) or sides[k][0]
        self.fork([(lambda k=k, x=x: side(k, x), False) for k, x in self.two_sides(a, b)])      # what is over on one side isn't on the other
        if (sides[0][0] != sides[1][0] or sides[0][0] is None) and (both := self.either(sides, want, at)):
            sides = both
        (t, x, xs), (t2, y, ys) = sides[0], sides[1]
        self.lost(a, t, t2)
        self.lost(b, t2, t)
        t, x, y = self.alike(t, x, t2, y, at)
        if self.g.owns(t):
            self.fail(at, copied(t))
        self.stacked("one", t, at)
        if not xs and not ys and not (isinstance(t, tuple) and t[0] == "array"):
            return t, f"({c} ? {x} : {y})"
        r = self.fresh()
        self.put(f"{self.declare(r, t)}; if ({c}) {{")
        self.out += [*xs, f"    {r} = {x}; }} else {{", *ys, f"    {r} = {y}; }}"]
        self.fixed.add(r)
        return t, self.placed(r, ())

    def e_try(self, e, want):
        t, c = self.expr(e[2])
        if not (isinstance(t, tuple) and t[0] == "or"):
            self.fail(e[1], f"{say(t)} cannot fail, so there is nothing to try")
        x = self.still_there(t, c)
        if self.d[0] == "law":
            show = self.g.helper("show", t)
            self.put(f"if ({x}.why) {{ if (showing) {{ printf(\"  it says \"); {show}(&{x}); printf(\"\\n\"); }} {self.stop(TRY, e[1])}; }}")
        elif self.turn_out:                                 # see adds.py
            self.put(f"if ({x}.why) {{")
            self.adds_out(e[1], self.turn_out)
            self.put("}")
        else:
            if not (isinstance(self.gives, tuple) and self.gives[0] == "or" and self.gives[2] == t[2]):
                self.fail(e[1], f"this fails with {say(t[2])}, and {self.d[2]} does not say `or {say(t[2])}`")
            why = f"({self.g.c(self.gives)}){{.why = WHY({self.g.c(self.gives)}, {x})}}"
            says = facts(self.d[5], "fails")
            if self.owning() or says or self.torn() or self.undoes():
                r = self.fresh()
                self.put(f"if ({x}.why) {{ {self.g.c(self.gives)} {r} = {why};")
                self.mend(self.path)
                if says:
                    self.given(r)
                self.ends(reversed(self.path))
                self.put(f"{'me->at_ = DONE; ' if self.waiting else ''}return {r}; }}")
            else:
                self.put(f"if ({x}.why) {{ {'me->at_ = DONE; ' if self.waiting else ''}return {why}; }}")
        if x in self.held and t[1]:
            return t[1], self.part_of(t, x)
        return t[1], self.fine_part(x) if t[1] else ""

    def lend(self, t, c):
        if loan(t):
            return t, c
        x, there = ("loan", t[1]), () if c in self.held else self.chosen.get(c)
        if listed(t):
            c = c if re.fullmatch(r"[\w.()*>\-]+", c) else f"(*{self.pointed(t, c)})"
            return x, self.placed(f"(({self.g.c(x)}){{{c}.p, {c}.len}})", there, ALL)
        self.g.piecemeal(t, self.now)
        return x, self.placed(f"(({self.g.c(x)}){{({self.g.at(t[1])} *){c}.a, {t[2]}}})", there)

    def pointed(self, t, c):
        x = self.fresh()
        self.put(f"const {self.g.c(t)} *{x} = {self.address(t, c)};")
        return x

    def address(self, t, c):
        return "&" + (c if re.fullmatch(r"\(\*\w+\)[\w.>\-]*|[A-Za-z_][\w.>\-]*", c) else self.hold(t, c))

    # What reaches memory.
    def start(self, t, c, unset):
        self.put(f"UNSET({c});" if unset else f"memset(&{c}, 0, sizeof {c});")

    def wipe(self, p):
        if self.g.owns(p.t[1] if loan(p.t) else p.t):
            if loan(p.t):
                self.fail(self.now, "each of these has an owner, so clear them one by one")
            self.shaken(p.places(), self.now)
            x = self.fresh("list")
            self.put(f"{self.g.c(p.t)} *{x} = &{p.c};")
            self.drop(f"*{x}", p.t)
            return self.nothing(p.t, f"*{x}")
        self.put(f"memset({p.c}.p, 0, {p.c}.len * sizeof *{p.c}.p);" if loan(p.t) else f"memset(&{p.c}, 0, sizeof {p.c});")

    def store(self, p, v):
        if isinstance(p.t, tuple) and not self.g.flat(p.t) and not self.settled(v) and not re.match(r"\(\(\w+\)\{", v):
            return self.put(f"memmove(&{p.c}, {self.address(p.t, v)}, sizeof {p.c});")      # C has no `=` for two places that share some of their bytes
        self.put(f"{p.c} = {v};")

    def update(self, p, named, new):
        """Put there what comes of what is there."""
        c = p.c
        if not named:
            c = self.fresh()
            self.put(f"{self.g.at(p.t)} *{c} = &{p.c};")
            c = f"(*{c})"
        self.put(f"{c} = {new(c)};")

    def copy(self, p, v):
        self.put(f"copy_({p.c}.p, {v}.p, {p.c}.len * (u64)sizeof *{p.c}.p);")

    def apart(self, p, size, p2, size2, at):
        if self.overlap is not None:
            return self.overlap.append(f"lie_apart({p}, {size}, {p2}, {size2})")
        self.put(f"if ({self.unheard(f'!lie_apart({p}, {size}, {p2}, {size2})')}) goto {self.orelse};" if self.orelse else f"apart({p}, {size}, {p2}, {size2}, {self.code(TWO, at)});")

    # Calls.
    def e_edit(self, e, want):
        self.fail(e[1], "`edit` lends a place to a function that may change it, and here is none")

    def e_call(self, e, want):
        _, at, f, args = e
        g = self.g
        if f[0] == "dot" and f[2][0] == "name" and not self.find(f[2][2]):
            if f[2][2] == "old" and (type(f[2][2]) is not Far or f[2][2].refuse()):
                return self.call(g.old or self.fail(at, "there is no old version"), called_before(g, f[3], at), args, at)
            if g.decls.get(f[2][2], [""])[0] == "enum":
                return self.make_case(f[2][2], f[3], args, at)
        if f[0] == "dot" and (got := self.by_dot(f)):
            return self.call(g, got[0], [got[1], *args], at)
        if f[0] == "dot" and (p := self.shared_place(f[2], f[3])):
            return self.step_shared(f[2], p, f[3], args, at)
        if f[0] == "dot" and f[2][0] in PLACES and listed(t := self.type_of(f[2])):
            return self.list_call(f[2], t, f[3], args, at)
        if f[0] == "dot":
            t, c = self.expr(f[2])
            if vec(t):
                return self.method(t, c, f[3], args, at)
        if f[0] != "name":
            self.fail(at, "this cannot be called" if f[0] != "dot" else f"only a list that owns its elements has {f[3]}, like u32[+]" if f[3] in MOVES else no_function(g, f[3]))
        name, mine = plain_word(g, f[2], at) or f[2], f[2] in g.decls and plain_word(g, f[2], at) is None
        need = OWN.get(name)
        if need is None and name not in g.decls and vec(t := lanes(name)):
            return self.make(t, args, at) if len(args) in (1, 2) else self.fail(at, f"{name} takes one {t[1]}, or a piece with {t[2]}, or `piece, 0` if that may be shorter")
        if not args and g.decls.get(name, " ")[0] in ("struct", "anystruct"):
            return self.e_make(("make", at, name, []), want)
        if need is None or mine:
            return self.call(g, surely(g, name, args, at) if mine else name, args, at)
        if len(args) != need:
            self.fail(at, f"{name} takes {need}")
        if name == "old":
            return self.old_name(e, at)
        if name == "take":
            return self.take(args[0], at)
        if name in ("count", "same_items"):
            return self.counting(name, args, at)
        if name == "copy":
            return self.copied(args[0], at, want)
        if name == "guess":
            self.fail(at, "`guess` stands around the whole condition of an `if` with lines below it. It keeps the jump, and doesn't say that something is rare. For one part, put an `if` into the other: `if a:`, and in there `if guess(b):`")
        if name in LANEWISE and vec(t := next((self.what_type(x) for x in args if not self.untyped(x)), None)):
            return self.lanewise(name, t, args, want, at)
        if name in SPECIAL or name in KEYED:
            return self.special(name, args, at, want) if name in SPECIAL else self.keyed(name, args, at)
        if name in MATH:
            return self.math(name, args, want, at)
        if name == "alike":
            a, b = args[::-1] if self.loose(args[0]) else args
            (t, x), (t2, y) = self.two(a, b)
            return "bool", self.equal(t, x, t2, y, at, "alike")
        if number(name):
            t, c = self.expr(args[0], name if real(name) else None)
            if g.flat(t):
                return self.expr_as(name, "u32", f"{g.helper('number', t)}({c})", at)
            if isinstance(t, tuple) and t[:2] == ("or", None):      # 0, or the number of what went wrong
                if 0 in g.numbers(t[2]):
                    self.fail(at, f"0 says that nothing failed, and {say(t[2])} uses it too")
                return self.expr_as(name, "u32", f"({c}.why ? {g.helper('number', t[2])}(({g.c(t[2])})((u32){c}.why - 1)) : 0u)", at)
            if not number(t) and t != "bool":
                self.fail(at, f"{say(t)} is not a number")
            return self.expr_as(name, t, c, at)
        if name in ("min", "max"):
            a, b = args[::-1] if self.loose(args[0]) else args
            (t, x), (t2, y) = self.two(a, b, want)
            number(t) or self.fail(at, f"{name} takes two numbers, and this is {say(t)}")
            self.at_the_edge(name, [a, b], t, t2, at)
            t, x, y = self.alike(t, x, t2, y, at)
            j, k = self.plant(at, f"{name} takes the first"), self.plant(at, f"{name} takes the second")
            return t, f"(M({j}) ? {x} : M({k}) ? {y} : {name}_{t}({x}, {y}))" if j else f"{name}_{t}({x}, {y})"
        if name == "rotl":
            (t, x, _), (_, y, _) = self.together([lambda: self.expr(args[0], want), lambda: ("u32", self.value(args[1], "u32"))])
            number(t) and not real(t) or self.fail(at, f"rotl turns the bits of a whole number, and this is {say(t)}")
            return t, f"rotl_text_{t}({x}, {y})"
        if name == "fine":
            t, c = self.expr(args[0])
            return ("bool", f"(!{self.unrelated(None, c + '.why')})") if t and t[0] == "or" else self.fail(at, f"{say(t)} cannot fail")
        if args[0][0] != "edit":
            self.fail(at, f"{name} needs `edit`")
        p = self.place(args[0][2])
        self.may_change(p, at)
        if name == "clear":
            self.edits += p.places()
            was = self.before([p])
            self.wipe(p)
            self.after(p, "content" if loan(p.t) else "set", was and was[0])
            return None, ""
        if p.t != "Luck":
            self.fail(at, f"{name} takes `edit` luck and a number")
        self.edits += p.places()
        return "u32", self.hold("u32", f"pick_{name}({self.value(args[1], 'u32')})")

    def expr_as(self, name, t, c, at):
        """A number as another one. It stops if there is none that is equal. Only a f32 is the nearest that there is."""
        if t == name or t == "bool" or holds(name, t) or (name, t) == ("f32", "f64") or real(name) and word(t) and BITS[t] <= (32 if name == "f64" else 16):
            return name, c if t == name else f"(({name}){self.unrelated(t, c) if real(name) else c})"      # a float that comes from a word is compared as one
        if real(name) or real(t):
            return self.equal_one(name, t, c, at)
        if self.orelse:
            r = self.fresh()
            self.put(f"{name} {r}; if ({self.unheard(f'NARROW({c}, {t}, &{r})')}) goto {self.orelse};")
            self.fixed.add(r)
            return name, r
        return name, f"to_{name}_{t}({c}, {self.code(FIT, at)})"

    def argument(self, mode, n, t, a, at, lent):
        if "shared" in (mode, a[0]) and self.allowed is not a[2]:
            return self.argument_shared(mode, n, t, a, at, lent)
        g, edit = self.g, a[0] in ("edit", "shared") and a[0]
        if bool(edit) != (mode != "read"):
            self.fail(at, f"{n} may change, so write `edit`" if mode == "edit" else f"{n} may not change, so leave out `edit`, or write `edit {n}` where {n} is declared")
        a = a[2] if edit else a
        by_place = edit or not g.small(t) or loan(t)
        if not (by_place and a[0] in PLACES and self.const(a) is None and not self.is_case(a)):
            if edit:
                self.fail(at, f"{n} has to be a place that can change")
            c = self.named_list(a, t) if a[0] == "list" and a[2] and loan(t) and not self.lasting else self.value(a, t)
            for root, way in self.lies_at(t, c):
                lent.append((False, root, way, n, *((f"{c}.p", f"{c}.len * (u64)sizeof *{c}.p") if loan(t) else (f"&{c}", f"sizeof {c}")), len(self.edits), False))
            return (t, c) if g.small(t) else (t, "&" + (c if c in self.fixed else self.hold(t, c)), True)
        self.lends = edit and a
        p = self.place(a)
        edit and self.may_change(p, at, f"{n} would change something that may not change", edit)
        if not loan(t) and "ix(" in p.c:
            x = self.fresh()
            self.put(f"{self.g.at(p.t)} *{x} = {self.here(p.t, p.c)};")
            p.c = f"(*{x})"
        c = self.fit(p.t, p.c, t, at) if loan(t) else p.c if p.t == t else self.fail(at, f"{n} is {say(t)}, not {say(p.t)}")
        if loan(t):
            c = c if self.settled(c) else self.hold(t, c)
        if edit:
            self.lending.append((p, "content" if loan(t) else "set", None))
        if listed(p.t) and loan(t):                         # its elements are lent, and they are somewhere else than the list
            p = p.step(t, c, ALL)
        for root, way in p.places():
            lent.append((edit, root, way, n, *((f"{c}.p", f"{c}.len * (u64)sizeof *{c}.p") if loan(t) else (f"&{c}", f"sizeof {c}")), len(self.edits), not p.more))
        if p.whole and not loan(t):
            self.seen_as[f"&{c}"] = f"&{p.known(c)}"
        return t, c if loan(t) else f"&{c}", True

    def named_list(self, a, t):
        """An array that is made for this call. It gets a name, because Clang only knows of names when they end, and gives all others a place on the stack for as long as the function runs."""
        have, c = self.expr(a, t)
        return self.fit(have, self.hold(have, c), t, a[1])

    def lent_late(self, params, jobs, args, lent):
        """In which order the arguments are worked out. `f(edit m, g(edit m, x))`: what is lent to `edit` is lent when the call begins, so a name, or a field of one, that something after it changes is looked up last."""
        late = []
        for i, a in enumerate(args):
            root = a[2] if a[0] == "edit" else ("none",)
            while root[0] == "dot":
                root = root[2]
            if root[0] == "name" and any(x[0] in ("edit", "call") and root[2] in uses(x) for b in args[i + 1:] for x in nodes(b)) and self.would_change(params[i][2], a[2], jobs[i + 1:], lent):
                late.append(i)
        return [i for i in range(len(jobs)) if i not in late] + late

    def would_change(self, t, e, jobs, lent):
        """Would one of these change something in this place, or what is around it? For an owner any list that may move counts, as in `together`. Nothing has happened after this."""
        def seen():
            self.on_way, self.allowed = True, e             # nothing is used here, not even if threads share it
            p, mark = self.place(e), len(self.shakes)
            for job in jobs:
                job()
            return any(r == p.root and meet(w, p.way) != "no" for r, w in self.edits) or any(self.g.owns(t) or self.meets(r, w, p.places()) for r, w in self.shakes[mark:])
        n, fixed, lending, many = self.n, set(self.fixed), list(self.lending), len(lent)
        found = self.dry(seen)
        self.n, self.fixed, self.lending[:], lent[many:] = n, fixed, lending, []
        return found

    def call(self, g, name, args, at):
        d = g.decls.get(name)
        if d and d[0] == "anyfn":
            d, args = self.copy_for(g, d, args, at)
            name = d[2]
        if not d or d[0] not in ("fn", "pub", "extern"):
            self.fail(at, no_function(self.g, name))
        made, lent = g.function(d), []
        if "wrong" in made:
            raise Quiet(at, "")
        params, (later, self.later) = g.params(d), (self.later, None)
        if g.waits(d):
            params = [("edit", "me", ("struct", name)), *params]
        if len(params) != len(args):
            hides = ", and hides the one of the language" if self.g.plan.outer.get(name, name) in OWN and self.g is g else ""
            self.fail(at, f"{name}{self.elsewhere(d, at)} takes {len(params)}, not {len(args)}{hides or self.besides(name, len(args))}")
        args, types = self.bare([n for _, n, _ in params], args), {n: t for _, n, t in params}
        if d[0] == "extern" and any(self.g.owns(t) or self.g.device(t) for t in types.values()):
            self.fail(at, "C is lent pieces and words, and nothing that has a list or stands for a device")
        self.kept_by_c(d, params, args, at)
        self.asked_for_c(d, params, args, at)
        outer, self.lending, others, self.restless = self.lending, [], self.restless, ()
        jobs = [lambda m=m, n=n, t=t, a=a: self.argument(m, n, t, a, at, lent) for (m, n, t), a in zip(params, args)]
        order = self.lent_late(params, jobs, args, lent)
        got = self.lent_openly(d, params, [x for _, x in sorted(zip(order, self.together([jobs[i] for i in order], lent)), key=lambda x: x[0])])
        self.lending, lending = outer, [x for x in self.lending if x[0].into]
        if d[2] in self.g.raw and self.is_begun(args):
            if said := next((p.into[-1] for p, *_ in lending for edit, root, way, *_ in lent if edit == "shared" and root == p.root and way[:len(p.way)] == p.way), None):
                self.fail(at, f"{say(said.t)} says something of its elements that rests on {said.field}, and nobody makes sure of that while {name} has it as `shared`. Lend it something else, and take over from there what is right")
            self.restless = ()                              # they are among these
            self.till_end = self.held_on([(edit or "read", ((root, way),), d[2], at, p, size, g.device(types[n])) for edit, root, way, n, p, size, *_ in lent])
        for i, (edit, root, way, n, p, size, mark, sure) in enumerate(lent):
            if any(r == root and meet(w, way) != "no" for r, w in self.edits[mark:]):
                k = [x for _, x, _ in params].index(n)
                self.fail(at, f"{name}{self.elsewhere(d, at)} looks at {shown(args[k])}, and " + self.who_changes(root, way, args[k + 1:]))
            owns = lambda x: self.g.owns(types[x][1] if loan(types[x]) else types[x])
            for edit2, root2, way2, n2, p2, size2, _, sure2 in lent[:i]:
                how = meet(way, way2) if (edit or edit2) and root == root2 and not edit == edit2 == "shared" else "no"
                if how == "yes" and sure and sure2:
                    self.fail(at, f"{n2} and {n} are the same thing, and one may change it. The function can look for {n if edit2 else n2} in {n2 if edit2 else n}")
                if how != "no" and along(way, way2) and any(map(dies, below(way, way2) + below(way2, way))):    # the bytes would not tell
                    self.fail(at, f"{n2} may lie in a list of {n}, or {n} in one of {n2}, and one may change it")
                elif how != "no":
                    self.apart(p, size, p2, size2, at)
        self.edits += [(root, way) for edit, root, way, *_ in lent if edit]
        for edit, root, way, n, *_ in lent:
            if edit and owns(n):                            # a loan has a fixed length, so its elements stay, and only what is in them may go
                step = (*way, None) if loan(types[n]) and not (way and piece(way[-1])) else way
                self.shaken([(root, step)], at, None if loan(types[n]) or d[0] == "extern" or g.waits(d) else (g.cname(d), n))
        texts = []
        for (_, _, t), (_, c, _) in zip(params, got):
            if d[0] == "extern" and loan(t):
                c = c if self.settled(c) else self.hold(t, c)
                texts += [f"{c}.p", f"{c}.len"]
            else:
                texts.append(c)
        for i in range(1, len(params) if d[0] != "extern" else 0):
            (m, n, t), (m2, n2, t2) = params[i - 1:i + 1]
            k = (m, t) == (m2, t2) and texts[i - 1] != texts[i] and self.plant(at, f"{n} and {n2} are swapped")
            if k:
                one = "&*" if texts[i][0] == "&" == texts[i - 1][0] else ""       # still the place of something
                texts[i - 1:i + 1] = f"{one}(M({k}) ? {texts[i]} : {texts[i - 1]})", f"{one}(M({k}) ? {texts[i - 1]} : {texts[i]})"
        was, self.later = self.before([p for p, _, _ in lending]), later
        over, self.restless = self.restless and self.moves_there(self.restless), others
        gave = self.enter(g, d, params, texts, lent, at) if later is None else self.put_off(d, params, texts, lent)
        if over and later is None:
            self.put(over)
        for k, (p, how, c) in enumerate(lending):
            self.after(p, how, was and was[k], c)
        return gave

    def hushed(self, before, after):
        return before, after

    def enter(self, g, d, params, texts, lent, at):
        """The call itself, with everything that it is given at hand."""
        self.calls.add(g.cname(d))
        if d[0] != "extern":                                # what is still to be worked out comes before the call, and so does what goes wrong there
            texts = [self.hold(t, c) if "(" in c and c[0] != "&" and not self.settled(c) else c for (_, _, t), c in zip(params, texts)]
        told = d[0] == "extern" and g.cname(d) == d[2]      # as at a door: C says the number of a case, and here it is which one
        for i, (mode, _, t) in enumerate(params) if told else ():
            if mode == "read" and g.flat(t):
                i += sum(loan(x) for _, _, x in params[:i])
                texts[i] = f"({g.hand(d, t)}){g.helper('number', t)}({texts[i]})"
        if told:
            self.for_c(params, texts, at)
        gives, c = g.function(d)["gives"], f"{g.cname(d)}({', '.join(texts)})"
        c = f"({g.hand(d, gives)}){g.helper('case', gives)}({c})" if told and g.flat(gives) else c
        before, after = (f"CALL({g.number_of(d[2])}, {self.code(0, at)}); ", " BACK();") if d[0] != "extern" and not g.apart else ("", "")
        before, after = self.hushed(before, after)
        if g.new:
            before, after = before + "era++; ", " era--;" + after
        if g.timed and g.timed in (d[2], g.copies.get(d[2], " ")[0]):
            before, after = "START(); ", " STOP();"
        if gives is None:
            self.put(f"{before}{c};{after}")
            return None, ""
        if self.g.owns(gives):
            return gives, self.own(gives, c, before, after)
        x = self.fresh()
        self.put(f"{before}{g.hand(d, gives)} {x}{' __attribute__((aligned(16)))' if told and isinstance(gives, tuple) else self.even(gives)} = {c};{after}")      # C may write it there by itself, and counts on that
        self.fixed.add(x)
        if told and g.flat(gives):
            self.put(f"if ({x} >= {len(g.cases(gives))}) {self.stop(NO_CASE, at)};")
        if d[0] == "extern" and g.flat(gives):
            x = self.hold(gives, f"({g.c(gives)}){x}")
        return gives, self.placed(x, ())

    # Statements.
    def block(self, stmts, start=0, *, empty_at=None):
        self.path.append(Frame(stmts))
        self.went(stmts, empty_at)
        self.go(stmts, start)
        self.nobody_there(stmts)
        if not leaves(stmts):
            self.ends([self.path[-1]])
        self.path.pop()

    def does(self, s):
        k = s[0] in ("set", "do") and self.plant(s[1], "this is left out")
        if k:
            self.put(f"if (!M({k})) {{")
        self.asserts = s[0] == "assert"
        getattr(self, "s_" + s[0])(s)
        if k:
            self.put("}")

    def go(self, stmts, start):
        for i in range(start, len(stmts)):
            if i < self.path[-1].past:
                continue
            self.path[-1].at = i
            s = stmts[i]
            self.now = s[1]
            path, depth, out = self.path, len(self.path), self.out
            try:
                self.does(s)
            except Wrong as e:                              # go on, so that everything wrong is told at once
                if not isinstance(e, Quiet):
                    self.g.errors.append(e)
                self.orelse, self.path, self.out, path[depth:] = None, path, out, []
                for n in bound(s):
                    self.bind(n, "?", "", "var")

    # Facts. A run checks them like an `assert`, and what ships leaves them out: they take no other check away.
    def must_leave(self, stmts, at):
        if not leaves(stmts):
            self.fail(at, "what follows `else` has to leave: return, break or continue")

    def otherwise(self, stmts, at, to=None):
        """The rest of `let … else`: what happens if the value cannot be had. Another value goes `to` the variable, of this type."""
        self.instead, instead = to, to and stmts and stmts[0][0] == "instead"
        if not instead:
            self.must_leave(stmts, at)
        no, yes = self.orelse, self.fresh("yes")
        self.orelse = None
        self.put(f"goto {yes}; {no}:;")
        self.put("{")
        self.fork([(lambda: self.block(stmts), not instead), (lambda: None, False)])
        self.put(f"}} {yes}:;")

    def can_fail(self, mark, at, e):
        """One text for many types may need its `else` for some of them, and a sum with the number that a constant has now, for another one."""
        if not self.g.many_types(self.d[2]) and not any(f"goto {self.orelse};" in x for x in self.out[mark:]) and not may_go_wrong(e):
            self.fail(at, "`try` leaves with what fails, so this `else` would never happen. Without the `try`, the `else` gets it" if any(x[0] == "try" for x in nodes(e)) else NEVER)

    def s_instead(self, s):
        t, c = self.instead
        v = self.value(s[2], t)
        self.put(f"{c} = {self.given_up(t, v, s[1])};")
        if v in self.held:
            self.nothing(t, v)

    def s_check(self, s):
        """`PLACE = VALUE else: …`, and the same behind `read` and `edit`."""
        _, at, one, other = s
        if other and other[0][0] == "instead":
            return self.set_or(one, other)
        self.orelse, mark, names = self.fresh("no"), len(self.out), self.path[-1].names
        self.path[-1].names = dict(names)
        self.does(one)
        if one[0] == "place" and one[3] != "_" and isinstance(t := self.find(one[3]).t, tuple) and t[0] == "or":
            self.fail(at, f"`let {one[3]} = … else: …` takes what a call gives if it doesn't fail. `{one[2]}` is for a place")
        self.can_fail(mark, at, one)
        named, self.path[-1].names = self.path[-1].names, names     # what follows `else` doesn't have this place
        self.otherwise(other, at)
        self.path[-1].names = named

    def s_let(self, s):
        word_, at, name, t, e, other = s
        t = self.g.type(t, at, self.find) if t else None
        if loan(t):
            self.fail(at, f"{name} would be a loan. Say `read {name} = …` or `edit {name} = …`")
        if name[:5] == " list" and loan(self.what_type(e)):       # `for x in xs if c else ys`
            return self.call_it(s, name, self.place(e), "read", at)
        unset = word_ == "var" and e and e[0] == "name" and e[2] == "unset" and not self.find("unset")
        if e is None or unset:
            if not t:
                self.fail(at, f"{name} needs a type" if unset else f"{name} needs a type or a value")
            if other is not None:
                self.fail(at, NEVER)
            if unset and not self.g.size(t):
                self.fail(at, f"only words can be unset, and {say(t)} is more than that")
            c = self.local(s, name, t, at)
            self.start(t, c, unset)
            self.keeps(c, t, at)
            return self.bind(name, t, c, word_)
        mark = len(self.out)
        if other is not None:
            self.orelse = self.fresh("no")
        have, v = self.expr(e, t) if other is None else self.had(e, t)
        if other is not None:
            self.can_fail(mark, at, e)
        if name == "_" and (self.dropped(s, have) or other is not None and have is None):      # `let _ = xs.add(x) else: …`
            return self.otherwise(other, at)
        if have is None:
            self.fail(at, f"this gives nothing, so there is nothing to call {name}")
        if t:
            v = self.widened(e, have, v, t, at)
        elif loan(have):
            self.fail(at, f"{name} would be a loan. Say `read {name} = …` or `edit {name} = …`")
        t = t or have
        c = self.local(s, name, t, at)
        self.put(f"{c} = {self.given_up(t, v, at)};")
        if v in self.held:
            self.nothing(t, v)
        self.keeps(c, t, at)
        if other is not None:
            self.otherwise(other, at, (t, c))
        if word_ == "let":
            self.stands_for(c, v if other is None else None)
        self.bind(name, t, c, word_)

    s_var = s_let

    def look(self, e):
        """A place that is read piece by piece, with nothing in between that could change it."""
        return self.place(e)

    def s_open(self, s):
        """`let Kind.Case(a, b) = e else: …`"""
        _, at, kind, case, names, e, other = s
        self.orelse = self.fresh("no")                      # for the checks in `e` too, as behind any `let`
        p = self.look(e)
        test, parts = self.case_of(p.t, p.c, kind, case, names, at)
        self.put(f"if (!({test})) goto {self.orelse};")
        self.otherwise(other, at)
        for i, (n, (t, c)) in enumerate(zip(names, parts)):
            if n != "_" and self.g.owns(t):
                self.call_it(s, n, self.like(p.step(t, c, ("of", case, i)), p), "edit" if p.mode in ("var", "edit") else "read", at)
            elif n != "_":
                x = self.local(s, n, t, at)
                self.put(f"{x} = {c};")
                self.bind(n, t, x, "let")

    def case_of(self, t, c, kind, case, names, at):
        """The C test for a case, and its parts."""
        if isinstance(t, tuple) and t[0] == "or" and kind is None:
            parts = {"Fine": [(t[1], f"{c}.x")] if t[1] else [], "Failed": [(t[2], f"({self.g.c(t[2])})((u32){c}.why - 1)")]}.get(case)
            test = f"{self.unrelated(None, c + '.why')} {'==' if case == 'Fine' else '!='} 0"
        else:
            if not (isinstance(t, tuple) and t[0] == "enum") or kind is not None and (kind != t[1] or type(kind) is Far) and self.g.decls.get(kind, " " * 3)[2] != t[1]:
                self.fail(at, f"{say(t)} has no {case}")
            got = [(i, fs) for i, (k, fs) in enumerate(self.g.cases(t)) if k == case]
            parts = [(x, f"{c}.u.{cid(case)}.{cid(n)}") for n, x in got[0][1]] if got else None
            test = f"{self.unrelated(None, c if self.g.flat(t) else c + '.tag')} == {got[0][0]}" if got else ""
        if parts is None:
            self.fail(at, f"{say(t)} has no {case}")
        if len(parts) != len(names) and names:
            called = "" if kind is None and case in ("Fine", "Failed") else " and ".join(n for n, _ in got[0][1]) + ", "
            self.fail(at, f"{case} has " + (f"{len(parts)} part{'s' * (len(parts) != 1)}, {called}and this names {len(names)}" if parts else f"no parts, so it is `{case}:`"))
        for n, (x, _) in zip(names, parts):
            one = isinstance(x, tuple) and x[0] == "enum" and n in dict(self.g.cases(x))
            if one or type(n) is not Far and self.g.decls.get(n, " ")[0] == "const":       # who writes that means a question, and as a name it would take whatever is there. A `Far` can't be meant
                known = f"{say(x)}.{n}" if one else say(n)
                self.fail(at, f"{known} is there already, and `{case}(…)` only gives new names to what the case has. Take another name and ask inside, as in `{case}(x): if x == {known}: …`")
        return test, parts

    def s_place(self, s):
        """A name for a place, not a copy of what is there."""
        _, at, mode, name, e = s
        self.lends = mode == "edit" and e
        p = self.place(e)
        if mode == "read" and (p.lane or p.c.startswith("as_")):
            self.fail(at, f"{'this lane is' if p.lane else 'these lanes are'} a value and lie{'s' * p.lane} nowhere, so say `let {name} = …`")
        mode == "edit" and self.may_change(p, at, f"{name} would change something that may not change")
        if self.waiting and p.c.startswith("t"):
            self.fail(at, "a function that waits cannot name a place like this")
        if name[:6] == " piece":                            # a loop wants all of it, by pieces or at once
            self.g.piecemeal(p.t, at)
        self.call_it(s, name, p, mode, at)

    def like(self, q, p):
        return q

    def keeps(self, c, t, at):
        """This variable ends with its block."""
        if self.g.owns(t):
            if self.waiting:
                self.fail(at, "a function that waits cannot own a list. It can be lent one")
            self.path[-1].own.append((c, t))

    def call_it(self, s, name, p, mode, at):
        if loan(p.t) or nowhere(p):
            c = self.local(s, name, p.t, at)
            self.put(f"{c} = {p.c};")
            self.fixed.add(c)
        else:
            x = self.local(s, name, ("pointer", p.t), at)
            self.put(f"{x} = {self.here(p.t, p.known(p.c))};")
            c = f"(*{x})"
        self.bind(name, p.t, c, mode if p.mode in ("var", "edit") else "read", p.root, p.way, kind="place", more=p.more)
        if name != "_":
            (q := self.path[-1].names[name]).into = p.into
            if (p.whole or any(isinstance(k, tuple) and k[0] == "of" for k in p.way[-1:])) and self.g.takes(p.t) not in (1, 2, 4, 8) and not loan(p.t):       # where this case has it, another one has something else
                self.as_a_whole(q, x)

    def s_set(self, s):
        _, at, left, op, e = s
        t = self.dry(lambda: self.place(left)).t
        if left[0] not in PLACES:
            self.fail(at, "this is no place")
        if vec(t) and op != "=" and left[0] == "name":
            return self.set_lanes(at, left, op, e, t)
        if loan(t):                                         # a piece takes on what another piece holds
            if op != "=":
                self.fail(at, "a piece can only be set as a whole")
            if self.g.owns(t[1]):
                self.fail(at, f"each {say(t[1])} has an owner, so set them one by one")
            if vec((got := self.had(e, t) if self.orelse else self.expr(e, t))[0]):
                got = got[0], got[1] if self.settled(got[1]) else self.hold(*got)
                p = self.place(left)
                self.changes(p, left, at)
                was = self.before([p])
                self.lay(p, *got, at)
                return self.after(p, "content", was and was[0])
            v = self.fit(*got, t, at)
            v = v if self.settled(v) else self.hold(t, v)
            used, mark = self.dry(lambda: self.place(e)).places() if e[0] in PLACES and self.const(e) is None else self.lies_at(t, v), self.marked()
            src = self.source(e, v)
            p = self.place(left)
            self.in_use(used, mark)
            self.changes(p, left, at)
            self.put(f"if ({self.unheard(f'{p.c}.len != {v}.len')}) {self.otherwise_stop(COPY, at)};")
            was = self.before([p])
            self.copy(p, v)
            return self.after(p, "content", was and was[0], src=src)
        shift = op in ("<<=", ">>=", "<<%=")
        want = "u32" if shift else t
        v = self.caught(e, want)
        shift and word(t) and self.far_enough(op[:-1], t, left, e, at)
        mark = len(self.out)
        p = self.place(left)
        self.changes(p, left, at)
        if len(self.out) > mark and not self.settled(v):    # the value comes first, whatever the way to the place does
            late, self.out[mark:] = self.out[mark:], []
            v = self.hold(want, v)
            self.out += late
        was = self.before([p])
        if op != "=" and not number(t):
            self.fail(at, f"{op} takes words, not {say(t)}")
        self.set_to(p, left, op, t, v, at)
        self.after(p, "set", was and was[0])

    def set_to(self, p, left, op, t, v, at):
        if self.g.owns(t):
            return self.over_written(p, self.given_up(t, v, at), t, at)
        if op == "=":
            return self.store(p, v)
        op = op[:-1]
        self.update(p, left[0] == "name", lambda c: self.worked(op, t, c, v, at))

    def changes(self, p, left, at):
        while left[0] != "name" and left[0] in PLACES:
            left = left[2]
        self.may_change(p, at, *[f"{left[2]} may not change{self.lent_to_read(left[2])}"] * (left[0] == "name"))
        self.assigned |= {root for root, _ in p.places()}

    def s_pass(self, s):
        """It does nothing."""

    def s_do(self, s):
        if s[2][0] not in ("call", "try"):
            self.fail(s[1], "this does nothing" if s[2][0] != "pick" else ONE_OF_TWO)
        t, _ = self.expr(s[2])
        if isinstance(t, tuple) and t[0] == "or":
            self.fail(s[1], "this can fail. Say `try`, or look at what it gives")
        self.dropped(s, t)
        self.thrown_away(s[2], t)

    jumps = True

    def guessed(self, e):
        """What a condition is about, and whether `guess` stands around it."""
        if e[0] == "call" and e[2][0] == "name" and e[2][2] == "guess" and "guess" not in self.g.decls and type(e[2][2]) is not Far and len(e[3]) == 1:
            return e[3][0], True
        return e, False

    def s_if(self, s):
        cond, guess = self.guessed(s[2])
        c = self.value(cond, "bool")
        k, j = self.plant(s[1], "this is never so"), self.plant(s[1], "this is always so")
        self.put(f"if (M({k}) ? 0 : M({j}) ? 1 : {c}) {{" if k else f"if ({c}) {{")
        jump = guess and self.jumps                         # it stands in the arm that leaves, as C forgets there what it has read
        if jump and not (leaves(s[4]) and not leaves(s[3])):
            self.put("JUMP;")
            jump = False

        def other():
            if s[4]:
                self.put("} else {")
                if jump:
                    self.put("JUMP;")
                self.block(s[4])
        self.fork([(lambda: self.block(s[3]), leaves(s[3])), (other, leaves(s[4]))])
        self.put("}")

    def s_while(self, s, again=None):
        go, end = again or (self.fresh("go"), self.fresh("end"))
        state = self.turning()
        self.path.append(Frame(loop=s, labels=(go, end)))
        self.put(f"{go}:;")
        self.path[-1].top = len(self.out), []
        self.each_turn(s)
        cond = self.value(s[2], "bool")
        self.path[-1].outs.append(dict(self.over))          # the loop ends behind its head, too, whatever its body does
        self.put(f"if (!{cond}) goto {end};")
        self.put("{")
        self.block(s[3])
        self.after_two()
        self.put(f"}} goto {go}; {end}:;")
        self.turned(state, self.path[-1], leaves(s[3]))
        self.ends([self.path[-1]])
        self.path.pop()

    def s_for(self, s, again=None):
        _, at, name, lo, hi, body = s
        if self.g.shown.get(self.d[2], (None,))[0] and self.g.shown[self.d[2]][0].loop is s:
            return self.shown(s)
        go, end = again or (self.fresh("go"), self.fresh("end"))
        top, quick, soon, state = self.fresh("top"), [], 0, self.turning()
        self.path.append(Frame(loop=s, labels=(go, end)))
        if again:
            i, last = self.again
            self.path[-1].names.update({name: i, " turn": i, " end": last} if name != "_" else {" turn": i, " end": last})
            i, last = i.c, last.c
        else:
            t, x, y = self.span(s)
            state = self.turning()                          # from where to where is worked out once, so nobody looks at that in the next turn
            if not word(t):
                self.fail(at, f"for counts with words, not {say(t)}")
            i, last = self.local(s, name, t, at if name != "_" else None), self.local(s, " end", t)
            self.bind(name, t, i, "let")
            self.bind(" turn", t, i, "let")
            self.bind(" end", t, last, "let")
            self.fixed |= {i, last}
            self.put(f"{i} = {self.unrelated(t, x)}; {last} = {self.unrelated(t, y)};")
            k = self.plant(at, "one turn less")
            if k:
                self.put(f"if (M({k}) && {last} > {i}) {last}--;")
            if self.g.slow is not None and not self.waiting:        # only in what ships
                from own import ahead
                quick, soon = ahead(self, s, i, last, t)
                soon = 0 if promise(self.d) and promise(self.d)[3] else soon      # or there would be a loop around another one, and no turn to count
            if soon:                                        # so many turns come first, as they were written
                self.put(f"{t} {top}_ = {i} < {last} && {last} - {i} > {soon} ? {i} + {soon} : {last};")
            else:
                self.out += quick
            self.put(f"goto {top};")
        begin = len(self.out)
        self.path[-1].outs.append(dict(self.over))          # as in `s_while`
        self.put(f"{go}:; {i}++;")
        self.put(f"{top}:;")
        self.path[-1].top = len(self.out), [f"    {i}++;"]
        self.each_turn(s)
        if soon:
            self.put(f"if (!({i} < {top}_)) {{ if ({i} >= {last}) goto {end};")
            self.out += quick
            self.put(f"{top}_ = {last}; goto {top}; }} __builtin_assume({i} < {last});")
        else:
            self.put(f"if (!({i} < {last})) goto {end};")
        self.put("{")
        self.block(body)
        self.after_two()
        self.put(f"}} goto {go}; {end}:;")
        self.turned(state, self.path[-1], leaves(body))
        self.ends([self.path[-1]])
        self.path.pop()
        if self.g.slow is not None and not self.waiting and not again and not quick:
            from roomy import roomy
            roomy(self, body, begin, go, last)

    def span(self, s):
        """From where to where a `for` goes, and the type of its number."""
        lo, hi = self.has_turns(*s[3:5], s[1])
        if self.const(lo) is not None and self.const(hi) is None:
            t, y = self.expr(hi)
            return t, self.value(lo, t), y
        (t, x), (t2, y) = self.pair(lo, hi)
        return self.alike(t, x, t2, y, s[1])

    def s_break(self, s):
        self.jump(s, 1)

    def s_continue(self, s):
        self.jump(s, 0)

    def jump(self, s, to):
        loop = self.loop(s[1])
        over = self.mend(self.path[self.path.index(loop) + 1:])
        self.ends(reversed(self.path[self.path.index(loop) + 1:]))
        (loop.outs if to else loop.again).append(over)
        self.put(f"goto {loop.labels[to]};")

    def loop(self, at):
        for f in reversed(self.path):
            if f.loop:
                return f
        self.fail(at, "there is no loop here")

    def s_match(self, s):
        _, at, e, arms = s
        p = self.look(e)
        t, c, g, story = p.t, p.c, self.g, self.g.story(p.t)
        if word(t):
            return self.match_word(s, t, c)
        either = isinstance(t, tuple) and t[0] == "or"
        if not (story or either or isinstance(t, tuple) and t[0] == "enum"):
            self.fail(at, f"match takes a word, an enum or something that can fail, not {say(t)}")
        cases = list(story) if story else ["Fine", "Failed"] if either else [k for k, _ in g.cases(t)]
        left = list(cases)
        tag = self.unrelated(None, f"{c}.at_") if story else f"({self.unrelated(None, c + '.why')} != 0)" if either else self.unrelated(None, c if g.flat(t) else c + ".tag")
        self.put(f"switch ({tag}) {{")
        start, after, names_, rest = dict(self.over), [], list(left), False
        for items, body in arms:
            self.over = dict(start)
            if rest:
                self.fail(items[0][1], "nothing gets here, because `_` takes the rest. So `_` comes last")
            names, parts = [], []
            for kind, here, case, *more in items:
                if kind != "case" or case == "_":
                    if kind != "case" or len(items) > 1:
                        self.fail(here, f"{say(t)} has cases, not numbers")
                    left, rest = [], True
                    self.put("default:")
                    continue
                if case not in left:
                    if story and g.errors and case not in names_ and any(x[0] == "wait" and x[3] == case for x in nodes(g.decls[t[1]][5])):
                        raise Quiet(here, "")           # it stands there, in lines that were refused
                    self.fail(here, f"{say(t)} has {', '.join(names_)}, and no {case}" if case not in names_ else f"{case} is here twice")
                left.remove(case)
                self.put(f"case {story[case] if story else cases.index(case)}:")
                if more[0]:
                    if len(items) > 1:
                        self.fail(here, "a case with names stands alone")
                    names, (_, parts) = more[0], self.case_of(t, c, None, case, more[0], here)
            self.put("{")
            self.path.append(Frame([]))
            for i, (n, (x, v)) in enumerate(zip(names, parts)):
                if n != "_" and self.g.owns(x):
                    self.call_it(body, n, self.like(p.step(x, v, ("of", case, i)), p), "edit" if p.mode in ("var", "edit") else "read", at)
                elif n != "_":
                    y = self.local(body, n, x, at)
                    self.put(f"{y} = {v};")
                    self.bind(n, x, y, "let")
            self.block(body, empty_at=items[0][1])
            self.path.pop()
            after += [] if leaves(body) else [self.over]
            self.put("} break;")
        self.over = {k: v for x in after or [start] for k, v in x.items()}
        if left:
            self.fail(at, f"match leaves out {', '.join(left)}")
        self.put("}" if any(i[0][2] == "_" for i, _ in arms if i[0][0] == "case") else f"default: {self.stop(VALUE, at)}; }}")

    def s_assert(self, s):
        _, at, e = s
        if e[0] == "every":
            return self.check(e, self.stop(ASSERT, at))
        if e[0] == "bin" and e[2] == "==":
            (t, x), (t2, y) = self.two(e[3], e[4])
            self.beside("==", e[3], t, e[4], t2, at)
            self.g.lent(t, at) if t and t2 else self.fail(at, NOTHING)
            x, y = self.hold(t, x), self.hold(t2, y)
            left, right = self.g.helper("show", t), self.g.helper("show", t2)
            return self.put(f"if (!{self.equal(t, x, t2, y, at)}) {{ if (showing) {{ printf(\"  left:  \"); {left}(&{x}); printf(\"\\n  right: \"); {right}(&{y}); "
                            f"printf(\"\\n\"); }} {self.stop(ASSERT, at)}; }}")
        self.put(f"if (!{self.value(e, 'bool')}) {self.stop(ASSERT, at)};")

    def s_note(self, s):
        edits = len(self.edits)
        self.put("if (showing) { printf(\"    \");")
        for e in s[2]:
            t, c = self.expr(e)
            if t is None:
                self.fail(s[1], "this gives nothing to show")
            c = self.hold(t, c)
            self.put(f"printf(\"%s \", (char *){c}.p);" if e[0] == "str" else f"{self.g.helper('show', t)}(&{c}); printf(\" \");")
        self.put("printf(\"\\n\"); }")
        if len(self.edits) > edits or tries(s[2]):
            self.fail(s[1], "a note only looks, because it is there only while somebody reads it")

    def result(self, e, at):
        """What the function hands back, as C."""
        gives = self.gives
        either = isinstance(gives, tuple) and gives[0] == "or"
        nothing = f"({self.g.c(gives)}){{0}}" if gives else ""
        if e and e[0] in ("call", "try") and (gives is None or either and gives[1] is None and self.dry(lambda: self.expr(e))[0] is None) and self.expr(e)[0] is None:      # `return f(x)`, where both give nothing
            return nothing
        if gives is None and e or e is None and gives and not (either and gives[1] is None):
            self.fail(at, self.no_value(e))
        if e is None:
            return nothing
        if self.g.owns(gives) and e[0] == "name" and (n := self.find(e[2])) and any(x == n.c for f in self.path for x, _ in f.own) and n.t in (gives, gives[1]):
            self.still_undone(self.usable(self.reached(n, at, False), e[2], at) or n, e[2], at)
            t, c = n.t, self.own(n.t, n.c)                  # it would end here, so it can go out as it is
            self.nothing(t, n.c)
        elif not either:
            return self.given_up(gives, self.value(e, gives), at)
        else:
            t, c = self.expr(e, gives[1])
        if self.g.owns(t):
            self.given_up(t, c, at)
        if t == gives:
            return c
        if t == gives[2]:
            return f"({self.g.c(gives)}){{.why = {c} + 1}}"
        if gives[1] is None:
            self.fail(at, f"wanted {say(gives[2])}, found {say(t)}")
        c = self.widened(e, t, c, gives[1], at)
        return self.made(gives, f"({self.g.c(gives)}){{.x = {c}}}", [(gives[1], c)], at)

    def s_return(self, s):
        v = self.result(s[2], s[1])
        if ends_with(self.d) or self.torn() or self.undoes():
            v = v if v in self.held else self.hold(self.gives, v) if self.gives else v
            self.mend(self.path)
            self.given(v)
        if self.owning():                                   # first what goes out, and then the end of all that stays
            r = self.fresh()
            if self.gives:
                self.put(f"{self.g.c(self.gives)} {r} = {v};")
            if v in self.held:
                self.nothing(self.gives, v)
            self.ends(reversed(self.path))
            v = r if self.gives else v
        self.put(("me->at_ = DONE; " if self.waiting else "") + f"return {v};")

    # `wait v` is `return v`, and the next call goes on after it. The arguments are lent anew. A step
    # first finishes the turns it was in, outside the loops, and then enters the outermost loop at its top.
    def s_wait(self, s):
        at, v = s[1], self.result(s[2], s[1])
        looped = any(f.loop for f in self.path)
        if id(s) not in self.waits:
            keep, late = {}, set().union(*(free([f.loop] if f.loop else f.stmts[f.at + 1:]) for f in self.path))
            for n, got in ((n, got) for f in self.path for n, got in f.names.items()):
                if got.kind == "place" and n in late:
                    self.fail(at, f"{n} is a name for a place, and such a name ends at `wait`" if n[0] != " " else "a loop goes through this place, and a name for a place ends at `wait`. So count: `for i in 0..<xs.len:`")
                if got.kind == "local":                     # all that a law can look at, needed or not
                    keep[got.c] = got.t
            self.waits[id(s)] = len(self.waits) + 1, [(c, self.g.wide(t)) for c, t in keep.items() if not c.startswith("me->")]
            if s[3] in self.places:
                self.fail(at, f"there are two places called {s[3]}")
            self.places[s[3] or f"line {line_in(self.g, at)}"] = len(self.waits)
            self.todo.append((id(s), [f.copy() for f in self.path], looped))
        n, keep = self.waits[id(s)]
        self.put("".join(f"WRITE_(&me->{cid(c)}, {c}); " if vector else f"me->{cid(c)} = {c}; " for c, vector in keep) + f"me->at_ = {n}; return {v};")
        if not looped:
            self.put(f"after{n}:;")

    def resume(self, key, path, looped):
        n, keep = self.waits[key]
        self.put(f"case {n}:; " + "".join(f"READ_({c}, &me->{cid(c)}); " if vector else f"{c} = me->{cid(c)}; " for c, vector in keep))
        if not looped:
            self.put(f"goto after{n};")
            return
        first = next(i for i, f in enumerate(path) if f.loop)
        for f in path[first + 1:]:
            if f.loop:
                f.labels = self.fresh("go"), self.fresh("end")
        gone = False
        for k in range(len(path) - 1, first, -1):
            f = path[k]
            self.path = path[:k + 1]
            if not f.loop:
                if not gone:
                    self.go(f.stmts, f.at + 1)
                gone = gone or leaves(f.stmts)              # nothing gets to what follows, and names may be missing there
                continue
            gone, self.path = False, path[:k]
            if f.loop[0] == "for":
                self.again = f.names[" turn"], f.names[" end"]
                self.s_for(f.loop, f.labels)
            else:
                self.s_while(f.loop, f.labels)
        self.put(f"goto {path[first].labels[0]};")

    def whole(self):
        d, end = self.d, ""
        if self.waiting:
            self.record.append(("at", "u32"))
        self.keep_olds()
        self.block(d[5])
        leaves_it(self)
        if self.gives:
            self.stacked("result", self.gives[1] if self.gives[0] == "or" else self.gives, d[1])
        if self.gives and self.gives[:2] != ("or", None) and not leaves(d[5]):
            self.fail(d[5][-1][1] if d[5] else d[1], f"{d[2]} can end after this, and gives no value then")
        if self.gives:
            end = f"return ({self.g.c(self.gives)}){{0}};" if isinstance(self.gives, tuple) and self.gives[:2] == ("or", None) else f"{self.stop(VALUE, d[1])};"
        if ends_with(d) and not leaves(d[5]):       # it runs off its end, and that is a return as well
            self.given(self.hold(self.gives, f"({self.g.c(self.gives)}){{0}}") if self.gives else "")
        if self.waiting:
            self.put("me->at_ = DONE; " + (end or "return;"))
            main, self.out = self.out, []
            while self.todo:
                self.resume(*self.todo.pop())
            start = ["    switch (me->at_) {", "    case 0: break;", f"    default: {self.stop(OVER, d[1])};", *self.out, "    }"]
            self.out = start + main
        elif end:
            self.put(end)
        if not leaves(d[5]) and self.path[0].own:           # what a law was given
            self.ends([self.path[0]])
        head = [f"    {self.g.c(t)} {x} = {{0}};" for x, t in self.held.items()] + self.taken_whole()
        head += [f"    {self.declare(c, t)};" for c, t in self.lasts.items()]
        for c, t in self.locals.items():
            if t[0] == "pointer" or not (self.waiting and not self.g.small(t)):
                head.append(f"    {self.declare(c, t)}{' = {0}' if t[0] != 'pointer' and self.g.owns(t) else ''};")
        return "\n".join(head + self.g.marked(self.out))

    def still(self, e, t):
        """A value that is known now, as C wants to read it in a table."""
        at = e[1]
        if word(t):
            n, own = self.g.number(e, self.find, t)
            if n is None:
                self.fail(*self.g.unknown(e, self.find, t))
            c, own = self.dry(lambda: self.value(e, t)) if own or e[0] == "bin" and e[2][1:] == "%" else self.value(e, t), own or e[0] == "bin"
            if own and not self.fits(n, t):
                self.fail(at, "the result does not fit")
            return self.value(("num", at, n), t) if own else c      # C knows of no checks here, and it fits
        if real(t):
            return self.known_real(e, t)
        if t == "bool" and e[0] == "bool":
            return str(int(e[2]))
        if t[0] == "array" and e[0] == "str" and t[1] == "u8" and len(e[2]) <= t[2]:
            return "{{" + (", ".join(map(str, e[2])) or "0") + "}}"
        if t[0] == "array" and e[0] == "list" and len(e[2]) == t[2]:
            return "{{" + ", ".join(self.still(x, t[1]) for x in e[2]) + "}}"
        if t[0] == "struct" and e[0] == "make" and self.g.type(e[2], at) == t:
            fields = self.all_fields(e, t)
            return "{" + ", ".join(f".{cid(n)} = {self.still(x, fields[n])}" for n, x in e[3]) + "}"
        if self.g.flat(t) and self.is_case(e) and self.g.type(e[2][2], at) == t:
            return self.value(e, t)
        self.fail(at, f"a table of {say(t)} needs a value that is known now, and all of it")
