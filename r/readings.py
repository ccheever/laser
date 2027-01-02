"""What a function says that its author can't have meant: a comparison with one answer, upper bits that are gone, a result that nobody uses. LLP 0068.028.001."""
import re

import generic
from adds import same, shown
from generic import plainly, said
from names import PLACES, leaves, line_in, nodes
from program import BITS, CHECKED, REALS, loan, say, word
from syntax import LEVELS, SHIFT, SIGNS

TURNED = {"<": ">", ">": "<", "<=": ">=", ">=": "<="}
SIGNS_OF = {v: k for k, v in SIGNS.items()}
GIVES_ONLY = {"fine", "min", "max", "abs", "rotl", "copy", "floor", "ceil", "trunc", "nearest", "sqrt", "is_nan", "is_finite", "bits", "of_bits", "min_number", "max_number", "alike", "hash", "rank"}      # built in, and they change nothing
ONCE_OF = re.compile(r"_once\d+_at\d+$")


def may_fail(t):
    """What it gives if it doesn't."""
    return t[1] if isinstance(t, tuple) and t[0] == "or" else None


def may_go_wrong(e):
    """Does something in here have a check of its own? Whether it can fail with these numbers is another question."""
    return any(x[0] in ("at", "cut", "as") or x[0] == "bin" and x[2] in CHECKED or x[0] == "un" and x[2] == "-" or x[0] == "set" and x[3][:-1] in CHECKED
               or x[0] == "call" and x[2][0] == "name" and x[2][2] in BITS for x in nodes(e))


def whole(t):
    return (-(1 << BITS[t] - 1), (1 << BITS[t] - 1) - 1) if t[0] == "i" else (0, (1 << BITS[t]) - 1)


def reach(b, e, t):
    """The least and the greatest number that this can be, as far as its form shows it."""
    low, high = whole(t)
    n = b.const(e)
    if type(n) is int:
        return n, n
    if e[0] == "call" and e[2][0] == "name" and word(e[2][2]) and len(e[3]) == 1 and word(small := b.what_type(e[3][0])):      # `u32(c)` is no larger than a `c: u8` can be
        ends = reach(b, e[3][0], small)
        return (max(low, ends[0]), min(high, ends[1])) if ends[0] >= low else (low, high)
    if e[0] == "bin" and e[2] in ("&", "%", ">>", "/"):
        n, m = b.const(e[4]), b.const(e[3])
        if e[2] == "&" and type(n if type(n) is int else m) is int and (n if type(n) is int else m) >= 0:
            return 0, min(high, n if type(n) is int else m)
        if type(n) is int and n > 0 and low == 0:
            high = reach(b, e[3], t)[1]
            return 0, min(high, n - 1) if e[2] == "%" else high >> n if e[2] == ">>" else high // n
        if type(n) is int and 0 <= n < BITS[t] and e[2] == ">>":
            return low >> n, high >> n
        if type(n) is int and n > 0 and e[2] == "%":
            return 1 - n, n - 1
    return low, high


def spans(op, n, ends):
    """Where a number between these two may lie so that this comparison with `n` is so."""
    low, high = ends
    return [(a, b) for a, b in {"==": [(n, n)] if low <= n <= high else [], "!=": [(low, min(n - 1, high)), (max(n + 1, low), high)] if low <= n <= high else [(low, high)],
                          "<": [(low, min(n - 1, high))], "<=": [(low, min(n, high))], ">": [(max(n + 1, low), high)], ">=": [(max(n, low), high)]}[op] if a <= b]


def written(e, to=None):
    """What somebody could write for this, with `to(…)` around what stands at the very left, because that says how many bits all of it has."""
    if e[0] == "un":
        return f"{e[2]}{written(e[3], to) if e[3][0] != 'bin' else f'({written(e[3], to)})'}"
    if e[0] == "bin":
        level = lambda x: next(i for i, ops in enumerate(LEVELS) if SIGNS_OF.get(x[2], x[2]) in ops)
        part = lambda x, left, to=None: f"({written(x, to)})" if x[0] == "bin" and (level(x) < level(e) + (not left) or level(x) != level(e) and SHIFT in (level(x), level(e))) else written(x, to)
        return f"{part(e[3], True, to)} {SIGNS_OF.get(e[2], e[2])} {part(e[4], False)}"
    name = str(e[2]) if e[0] == "num" else shown(e) if e[0] in PLACES and "this" not in shown(e) else "…"
    return f"{to}({name})" if to else name


def after(stmts, s, then, out=()):
    """What comes behind this statement, in here or in the block around it: nothing if the function ends there, and None if it isn't in here. A loop goes on with its next turn. If a line of the same block leaves, but not the next one, or with a `break`, it is one `left` with what comes then, and so it is
    if the next line is a `return` of the block around this one, where others get to as well."""
    for i, x in enumerate(stmts):
        rest, loop = stmts[i + 1:] or then, x[0] in ("while", "for")
        if x is s:
            leaves = next((k for k, y in enumerate(stmts[i + 1:]) if y[0] in ("return", "break")), None)
            if leaves is None and not stmts[i + 1:] and rest and rest[0][0] in ("return", "break"):
                leaves = 0
            elif not leaves and stmts[i + 1:] and rest[0][0] == "return":
                leaves = None
            return rest if leaves is None else [("left", rest[leaves:] if rest[leaves][0] == "return" else out)]
        for part in x:
            blocks = [part] if isinstance(part, list) else []
            if x[0] == "match" and isinstance(part, list):
                blocks = [b for _, b in part]
            for b in blocks:
                if b and isinstance(b[0], tuple) and (got := after(b, s, [x] if loop else rest, rest if loop else out)) is not None:
                    return got
    return None


NOTHING = "this gives nothing to compare. What a function gives stands behind `->`, as in `fn f(x: u32) -> u32:`"
ONE_OF_TWO = "`… if … else …` chooses between two values. To do one of two things, write `if …:` and `else:`"


def copied(t):
    return f"{say(t)} has a list, and `… if … else …` doesn't choose between such things. So write `if …:` and `else:`, and in each what is done with it"


class Readings:
    """A part of Body."""

    asserts = False                                         # in an `assert` or a fact, where it is right that something is always so

    def refuse(self, at, what):
        """What was right before these rules stays right for `--old`."""
        if not self.g.new:
            self.fail(at, what)

    def of_a_law(self):
        """A law may try anything. Whoever asks for every value makes a function of it, and so does a loop at once in it."""
        n = ONCE_OF.sub("", self.d[2])
        return self.d[0] == "law" or n in self.g.laws or self.g.decls.get(n, " ")[0] == "law"

    def named(self, e):
        """Is there a number in this that has a name? It may be another one tomorrow."""
        return any(x[0] == "size" or (x[0] == "name" or x[0] == "call" and x[2][0] == "name" and x[2][2] == "offset_of") and self.const(x) is not None for x in nodes(e))

    def set_from_outside(self, e):
        """Is there one in it that whoever uses this file says? `use ring with N = SMALL`"""
        told = {n for given in self.g.loaded.values() for ts in given.values() for n in ts}
        return any(x[0] == "name" and x[2] in told for x in nodes(e))

    def beside(self, op, x, t, y, t2, at):
        """Two values of the types `t` and `t2` with an operator between them."""
        if t is t2 is None:
            self.fail(at, NOTHING)
        t, t2 = may_fail(t) or t, may_fail(t2) or t2            # `get(n) == 300` is as false as `n == 300`
        self.lost(x, t, t2)
        self.lost(y, t2, t)
        if op[0] in "=!<>" and not self.of_a_law() and not self.g.many_types(self.d[2]):      # types are different in each copy
            self.one_answer(op, x, t, y, t2, at)

    def drops(self, e, t):
        """The part of this that loses upper bits of what it works out, if they are missing in all of it."""
        if self.const(e) is not None:
            return None
        if e[0] == "un":
            return e if e[2] == "~" and t[0] == "u" else self.drops(e[3], t)
        if e[0] == "pick":
            return self.drops(e[3], t) or self.drops(e[4], t)
        if e[0] == "call" and e[2][0] == "name" and e[2][2] in ("min", "max") and e[2][2] not in self.g.decls:
            return next((d for x in e[3] if (d := self.drops(x, t))), None)
        if e[0] != "bin" or e[2] in ("&&", "||", "==", "!=", "<", ">", "<=", ">="):
            return None
        _, _, op, a, b = e
        n = self.const(b)
        if op == "*%" or op == "<<%":
            (low, high), k = reach(self, a, t), 1 << n if op == "<<%" and type(n) is int and 0 <= n < 64 else None
            (low2, high2) = (k, k) if k else (0, 1 << 64) if op == "<<%" else reach(self, b, t)
            ends = [x * y for x in (low, high) for y in (low2, high2)]
            if min(ends) < whole(t)[0] or max(ends) > whole(t)[1]:
                return e
        if op == "-%" and self.const(a) == 0 and t[0] == "u":
            return e
        left, right = self.drops(a, t), None if op in ("<<", ">>", "<<%") else self.drops(b, t)
        return left and right if op == "&" else left or right       # what one side of `&` has no bits for is 0, whatever the other one has there

    def lost(self, e, t, want):
        """`let x: u64 = a *% b`: the upper half is gone before it could get there. `c -% '0' < 10` and `HEAP | p +% 8` are meant so."""
        if not (word(t) and word(want) and BITS[want] > BITS[t] and e[0] in ("un", "bin", "pick", "call") and (d := self.drops(e, t))):
            return
        while e[0] == "pick":
            e = e[3] if self.drops(e[3], t) else e[4]
        short = f"{want}({written(e)})" if e[0] in ("un", "bin") else f"{want}(…)"
        self.refuse(d[1], f"`{d[2]}` works with the {BITS[t]} bits of a {t} here, and what it gives becomes a {want} only then. For all {BITS[want]} bits write `{written(d, want)}`, and `{short}` if {BITS[t]} are enough")

    def caught(self, e, want):
        """`value`, in a line that may have an `else:`."""
        if not self.orelse or self.free(e):
            return self.value(e, want)
        have, v = self.had(e, want)
        self.lost(e, have, want)
        self.g.lent(want, e[1], True)
        return self.fit(have, v, want, e[1])

    def widened(self, e, t, c, want, at):
        """This value of the type `t` as one of the type `want`."""
        self.lost(e, t, want)
        return self.value(e, want) if self.free(e) else self.fit(t, c, want, at)

    def either(self, sides, want, at):
        """Both sides of `a if c else b` as something that may have failed, if one of them is that, or if this is what the function gives and one side is why it fails."""
        t, t2 = sides[0][0], sides[1][0]
        if t is t2 is None:
            self.fail(at, ONE_OF_TWO)
        gives = t if may_fail(t) else t2 if may_fail(t2) else self.gives if may_fail(self.gives) and want == self.gives[1] and self.gives[2] in (t, t2) else None
        if not gives or gives[1] is None:
            if may_fail(self.gives) and self.gives[2] in (t, t2):
                self.fail(at, f"{say(t)} and {say(t2)} do not go together. Only behind `return` can one side be the value and the other the failure")
            return None

        self.whole_list(gives, at)

        def one(t, c, out):
            if t == gives:
                return t, c, out
            if t == gives[2]:
                return gives, f"({self.g.c(gives)}){{.why = {c} + 1}}", out
            keep, self.out = self.out, out
            c = self.fit(t, c, gives[1], at)
            out, self.out = self.out, keep
            return gives, f"({self.g.c(gives)}){{.x = {c}}}", out
        return {k: one(*x) for k, x in sides.items()}

    def whole_list(self, t, at):
        if may_fail(t) and self.g.owns(t):
            self.fail(at, copied(t))

    # What messages say.
    def as_written(self, at, behind=""):
        """What stands in this line behind that word."""
        line = self.g.texts[at >> 16].split("\n")[line_in(self.g, at) - 1].split("//")[0].strip()
        return line.partition(behind)[2] or "…"

    def besides(self, name, many):
        """Another function with that name, in a file that is used, that takes as many as the author has written. The own one hides it."""
        n = self.g.plan.outer.get(name, name)
        its = [w for m in self.g.ends_in.get(n, ()) if m != name and (d := plainly(self.g.decls[m]))[0] in ("fn", "pub", "extern") and len(d[3]) == many for w in [self.g.where(d[1])]]
        return f". The {n} at {its[0]} takes {many}, and this one hides it. After `use {its[0].split('.')[0]} as x` that one is `x_{n}`" if its else ""

    def no_value(self, e):
        """Why this `return` doesn't fit the function."""
        nothing = e and e[0] == "pick" and all(x[0] == "call" and self.dry(lambda: self.expr(x))[0] is None for x in e[3:5])
        return ONE_OF_TWO if nothing else "a return needs a value exactly if the function gives one"

    def set_or(self, one, other):
        """`x = f() else: 0`: the same as `let v = f() else: 0` and then `x = v`."""
        _, at, left, op, e = one
        root = left
        while root[0] == "dot":
            root = root[2]
        if op != "=" or root[0] != "name":
            self.fail(at, "another value behind `else:` is for a name or a field. " + ("Here the place itself can be missing, so first `let v = … else: …` and then store it" if op == "=" else f"With `{op}` first `let v = … else: …`"))
        t, n = self.dry(lambda: self.place(left)).t, " or"
        if loan(t):
            self.fail(at, "a piece takes no other value behind `else:`, only something that leaves, like `return` or `fail`")
        lists, new = self.g.owns(t), ("name", at, n)
        self.s_let(self.elses.setdefault(id(one), ("var" if lists else "let", at, n, generic.written(t), e, other)))
        self.s_set(("set", at, left, "=", ("call", at, ("name", at, "$take"), [("edit", at, new)]) if lists else new))
        del self.path[-1].names[n]

    def set_lanes(self, at, left, op, e, t):
        """`x +%= f(edit x)` for a vector: what `f` does to `x` comes first, as it does for a word."""
        n = " late"                                         # without its line: that changes, and what is kept has the old one
        if any(x[0] == "call" for x in nodes(e)) and self.const(e) is None:
            want = None if op[:-1] in ("<<", ">>", "<<%") else t
            have, v = self.had(e, want) if self.orelse else self.expr(e, want)
            v, have = self.widened(e, have, v, want, at) if want else v, want or have
            c = self.local(e, n, have, at)
            self.put(f"{c} = {v};")
            self.bind(n, have, c, "let")
            e = "name", at, n
        self.s_set(("set", at, left, "=", ("bin", at, op[:-1], left, e)))
        self.path[-1].names.pop(n, None)

    def far_enough(self, op, t, x, y, at):
        n = self.const(y)
        if type(n) is int and n >= BITS[t] and not self.g.many_types(self.d[2]) and not self.named(y) and not self.of_a_law():
            more = next((k for k in (16, 32, 64) if k > n), None)
            self.refuse(at, f"{'an' if t[0] == 'i' else 'a'} {t} has {BITS[t]} bits, so {op} {n} {'always gives 0' if op == '<<%' else 'always stops the program'}" + (f". With more bits it is `{written(x, t[0] + str(more))} {op} {n}`" if more and "<" in op and x[0] != "bin" else ""))

    def nobody_there(self, stmts):
        for i in range(1, len(stmts)):
            if stmts[i - 1][0] not in ("assert", "while") and leaves(stmts[i - 1:i]):       # many write a `return 0` for the compiler behind `assert false` and `while true:`
                self.refuse(stmts[i][1], "nothing gets here, as what stands above always leaves")

    def thrown_away(self, e, t):
        """`sorted(xs)` in a line of its own, by somebody who takes it for `sort(edit xs)`."""
        if not t or e[0] != "call" or self.of_a_law():
            return
        f, g = e[2], self.g
        n = (self.by_dot(f) or (None,))[0] if f[0] == "dot" else f[2] if f[0] == "name" else None
        if n in g.decls and (d := plainly(g.decls[n]))[0] in ("fn", "pub") and all(mode == "read" for mode, _, _ in d[3]):
            if any(x[0] in ("extern", "raw") or m in g.raw or x[0] in ("fn", "pub") and any(y[0] == "assert" for y in nodes(x[5])) for m in g.reach(n, True) | {n} if (x := plainly(g.decls[m]))):
                return                                      # it may be called for what these do
        elif n in g.decls or n not in GIVES_ONLY:
            return
        self.refuse(e[1], f"{said(n)} changes nothing that it is given, and here nobody uses what it gives. If it is called for something else, write `let _ = {'….' if f[0] == 'dot' else ''}{said(n)}(…)`")

    def dropped(self, s, t):
        """`fail(m, "…")` without its `return`: what it gives is only ever a failure, and nobody looks at it. A door for C drops it and leaves. And `let _ = half(m)` without `try`, where this function can fail like that itself."""
        ends = self.gives[2] if isinstance(self.gives, tuple) and self.gives[0] == "or" else t if t and self.gives == t else None      # one that is only there to fail, or that can
        half = ends and isinstance(t, tuple) and t[0] == "or" and t[2] == ends
        if not half and not self.only_fails(t, ends) or self.of_a_law():
            return
        then, e, door = after(self.d[5], s, []), s[4] if s[0] in ("let", "var") else s[2], self.d[0] == "pub" or self.d[2] == "main" or s is self.d[5][-1]      # who calls one that always fails knows it
        left = then and then[0][0] == "left"
        last = next((x[2] for x in then[0][1] if x[0] == "return"), None) if left else then[0][2] if then and then[0][0] == "return" else None
        if then is None or (last and self.what_type(last) == ends if ends else then[0][0] == "return" and (door or self.gives is not None) or left and (not last or self.the_same(last) or self.as_given(s, last)) if then else door):
            return
        seen = ends or then and (then[0][0] != "return" or self.gives is not None)      # otherwise it leaves, and only whoever called it could want to know
        f = said(e[2][-1]).rpartition(".")[2] if e[0] == "call" and type(e[2][-1]) is not tuple else ""
        n, fails, name = f or "this", said(say(ends if half else t)).rpartition(".")[2], f"give it a name: `let wrong = {f and f + '('}…{f and ')'}`"
        back = f"`return {f and f + '('}…{f and ')'}`"
        if half:
            self.refuse(s[1], f"{n} can fail with {fails}, and here nobody looks at that and all goes on. `let _ = try …` hands it on. If nobody has to know, {name}")
        how = f"{back} hands it on" if ends == t else f"The next line has to leave, or this one, if the function gives a `… or {fails}`: {back}" if seen else f"{back} hands it on, if {said(self.d[2])} says `or {fails}` behind what it is given"
        self.refuse(s[1], f"{n} gives {fails}, so something went wrong, and " + ("here nobody looks at that and all goes on" if seen else f"whoever calls {said(self.d[2])} can't see that") + f". {how}. If somebody asks for it in another way, {name}")

    def as_given(self, s, e):
        """Does a door for C say `let _ = fail(…)`, and then give back what it was handed? It has no other way to say that it failed."""
        return self.d[0] == "pub" and s[0] == "let" and s[2] == "_" and e[0] == "name" and any(n == e[2] and mode == "read" for mode, n, _ in self.d[3])

    def the_same(self, e):
        """Is this the same whatever has happened? A number that is known, one case of a sum, a record or a list of such, or one of them as another type."""
        return all(x[0] not in ("name", "call", "try", "at", "cut", "match") or x[0] == "name" and not self.find(x[2]) and self.g.decls.get(x[2], (None if x[2] in ("nan", "inf", *BITS, *REALS) else "fn",))[0] in (None, "const", "struct", "enum", "type")
                   or x[0] == "call" and x[2][0] in ("name", "dot") for x in nodes(e))

    def only_fails(self, t, own):
        """Can somebody want this for anything but to hand it on? It is what this function gives when it fails, or a sum with one part that says nothing."""
        return isinstance(t, tuple) and t[0] == "enum" and (own == t or [x for _, x in self.g.cases(t)] == [[]])

    def one_answer(self, op, x, t, y, t2, at):
        """Fails if both sides are the same, or if one is a number that is known, and the other one can't get to it or past it."""
        answer = lambda always: f"so this is always {'true' if always else 'false'}"
        if (word(t) or t == "bool" or self.g.flat(t)) and same(x, y) and self.const(x) is None and not any(e[0] in ("call", "try") for e in nodes(x)):
            self.refuse(at, f"both sides are the same, {answer(op in ('==', '<=', '>='))}")
        n, m = self.const(x), self.const(y)
        if type(m) is not int:
            x, t, y, m, n, op = y, t2, x, n, m, TURNED.get(op, op)
        if type(m) is not int or n is not None or not word(t) or self.set_from_outside(x) or self.set_from_outside(y):
            return
        name, equal, (low, high) = written(x), op in ("==", "!="), reach(self, x, t)
        k = self.const(x[4]) if x[0] == "bin" and x[2] in ("&", "|") else None
        if equal and type(k) is int and k >= 0 and m >= 0 and (m & ~k if x[2] == "&" else k & ~m):
            always = op == "!="
            return None if always and self.asserts else self.refuse(at, f"`{name}` is never {m}, {answer(always)}")
        if not equal and (self.named(x) or self.named(y)):      # `n >= LEAST`, and today LEAST is 0
            return
        left = spans(op, m, (low, high))
        always = bool(left)
        if left not in ([], [(low, high)]) or always and self.asserts:      # a claim is there to say what is always so
            return
        less = m > high if equal else always == (op[0] == "<")
        kind = f" {'an' if t[0] == 'i' else 'a'} {t} and" if (low, high) == whole(t) else ""
        self.refuse(at, f"{f'`{name}`' if name != '…' else 'one side'} is{kind} never {f'more than {high}' if less else f'less than {low}'}{f', and the other side is {m}' if self.named(y) else ''}, {answer(always)}")

    def both_answers(self, op, a, b, at):
        """`c != 'a' or c != 'b'` is always true, and `x < 3 and x > 5` never."""
        def compared(e):
            if e[0] != "bin" or e[2] not in ("==", "!=", "<", ">", "<=", ">="):
                return None
            n, m = self.const(e[3]), self.const(e[4])
            x, n, how = (e[3], m, e[2]) if type(m) is int and n is None else (e[4], n, TURNED.get(e[2], e[2])) if type(n) is int and m is None else (None, None, None)
            return x and not any(z[0] in ("call", "try") for z in nodes(x)) and not self.set_from_outside(e) and (how in ("==", "!=") or not self.named(e)) and (x, how, n)
        two, t = compared(b), None
        if not two or self.of_a_law() or self.g.many_types(self.d[2]) or op == "||" and self.asserts:
            return
        while a:
            c, a = (a[4], a[3]) if a[0] == "bin" and a[2] == op else (a, None)
            one = compared(c)
            if any(z[0] in ("edit", "shared", "try") or z[0] == "call" and z[2][0] == "dot" for z in nodes(c)):      # it may have changed what `b` looks at
                return
            if not one or not same(one[0], two[0]):
                continue
            t = t or self.dry(lambda: self.expr(two[0]))[0]
            if not word(t):
                return
            here = [(max(p, r), min(q, s)) for p, q in spans(one[1], one[2], whole(t)) for r, s in spans(two[1], two[2], whole(t)) if max(p, r) <= min(q, s)]
            if op == "&&" and not here:
                self.refuse(at, f"no {t} is both `{written(c)}` and `{written(b)}`, so this is always false")
            if op == "||":
                out = {"==": "!=", "!=": "==", "<": ">=", ">": "<=", "<=": ">", ">=": "<"}
                if not [1 for p, q in spans(out[one[1]], one[2], whole(t)) for r, s in spans(out[two[1]], two[2], whole(t)) if max(p, r) <= min(q, s)]:
                    self.refuse(at, f"each {t} is `{written(c)}` or `{written(b)}`, so this is always true" + ". Here `and` is what most people mean" * (one[1] == two[1] == "!="))

    def at_the_edge(self, name, args, t, t2, at):
        """`max(a - b, 0)` with words that are never less than 0, and `min(big, a *% b)`. These are the types of the two."""
        self.lost(args[0], t, t2)
        self.lost(args[1], t2, t)
        if not word(t) or self.of_a_law() or self.g.many_types(self.d[2]):
            return
        for x, k in (args, args[::-1]):
            n = self.const(k)
            if type(n) is int and self.const(x) is None and not self.named(k) and not self.named(x):
                low, high = reach(self, x, t)
                if n <= low or n >= high:
                    way = "is always the other one" if (n <= low) == (name == "max") else f"is always {n}"
                    minus = name == "max" and n == 0 and x[0] == "bin" and x[2][0] == "-"
                    self.refuse(at, f"{'an' if t[0] == 'i' else 'a'} {t} is never {f'less than {low}' if n <= low else f'more than {high}'} here, so `{name}(…, {n})` {way}" + (". For a difference that is 0 where it would be less write `a - b if a > b else 0`" if minus else ""))

    def has_turns(self, lo, hi, at):
        """The two ends of a `for`. `for i in n..<0` never runs."""
        a, b = self.const(lo), self.const(hi)
        if type(b) is int and (b == 0 if a is None else type(a) is int and a > b) and not self.named(hi) and not self.named(lo) and not self.of_a_law() and not self.g.many_types(self.d[2]):
            self.refuse(at, f"`for` only counts up, so from {written(lo)} to {written(hi)} there is no turn. To go down, write `for k in 0..<n:` and in it `let i = n - 1 - k`")
        return lo, hi

    def may_change(self, p, at, what="this may not change", *of):
        """`what` says what is wrong otherwise. Of what instructions read until a block ends, it is the block."""
        if p.mode not in ("var", "edit", *of):
            self.fail(at, f"{what.split(', because')[0]}, because {p.until.replace(' until ', ' read it until ')}. End the block first" if p.until and p.mode == "read" else what)

    def lent_to_read(self, name):
        """Why it may not change, if this name stands for something that the function takes. What a loop at once takes, its author hasn't written."""
        t = next((t for mode, n, t in self.d[3] if mode == "read" and n == name), None)
        if t is None or "_once" in self.d[2]:
            return ""
        return f", because {name} is only there to be read. " + ("A `var` that begins with it can" if self.g.small(t) and not loan(t) else "`edit` belongs in front of a name that is lent for a change")

    def between(self, e):
        """`a + (b - a) / 2` lies between a and b, so it fits, and the finished code need not look."""
        _, _, op, a, part = e
        if op != "+" or a[0] != "name" or part[0] != "bin" or part[2] not in ("/", ">>"):
            return False
        n, far = self.const(part[4]), part[3]
        return isinstance(n, int) and n >= (part[2] == "/") and far[:1] == ("bin",) and far[2] == "-" and far[3][0] == "name" and far[4][0] == "name" and far[4][2] == a[2]
