"""Numbers that are not known yet, for `same.py`.

Every word is a whole number from 0 up, written as a sum of parts: a constant, and parts times a constant. A part is a byte of
memory, a variable, 0 or 1 for a condition, a product, or something that is only given a name. What a word of w bits drops
is written as `mod`, and it goes away as soon as the facts say that nothing was dropped. So whatever order numbers are added
in, whichever halves they are cut into and however they lie in a vector, equal sums come out as the same text."""
import itertools
from math import gcd

PARTS, BY = [], {}                                          # each part once: (kind, …), smallest, largest
KIND, LO, HI = 0, 1, 2


def part(what, lo=None, hi=None):
    """`lo` and `hi` have to follow from `what` alone. What is known on one way only is no reason for them, because the next
    way finds the same part here."""
    n = BY.get(what)
    if n is None:
        if lo is None:
            lo, hi = nature(what)
        n = BY[what] = len(PARTS)
        PARTS.append((what, lo, hi))
    elif lo is not None and PARTS[n][1:] != (lo, hi):
        raise Broken(f"{what[0]} was from {PARTS[n][LO]} to {PARTS[n][HI]}, and now from {lo} to {hi}")
    return n


def var(name, most):
    return one(part(("var", name, most), 0, most))


def nature(what):
    """The smallest and the largest that this can be, whatever is known."""
    if what[0] == "high":
        lo, hi = ends(what[2])
        return lo >> what[1], hi >> what[1]
    (la, ha), (lb, hb) = ends(what[1]), ends(what[2])
    if la < 0 or lb < 0:
        raise Beyond(f"{what[0]} of something that may be below 0")
    return 0, min(ha, hb) if what[0] == "and" else (1 << max(ha, hb).bit_length()) - 1


def ends(x):
    both = [sorted((c * PARTS[p][LO], c * PARTS[p][HI])) for p, c in x[1]]
    return x[0] + sum(b[0] for b in both), x[0] + sum(b[1] for b in both)


def num(n):
    return n, ()


def one(p, c=1):
    return 0, ((p, c),)


def add(a, b, k=1):
    """a + k * b"""
    if not b[1]:
        return a[0] + k * b[0], a[1]
    d = dict(a[1])
    for p, c in b[1]:
        c = d.get(p, 0) + k * c
        if c:
            d[p] = c
        else:
            d.pop(p, None)
    return a[0] + k * b[0], tuple(sorted(d.items()))


def times(a, k):
    return (a[0] * k, tuple((p, c * k) for p, c in a[1])) if k else num(0)


def factors(p):
    what = PARTS[p][KIND]
    return what[1] if what[0] == "mul" else (p,)


def product(p, q):
    fs = sorted(factors(p) + factors(q))
    fs = [f for i, f in enumerate(fs) if not (i and fs[i - 1] == f and PARTS[f][KIND][0] == "bit")]        # 0 and 1 are their own squares
    if len(fs) == 1:
        return fs[0]
    lo = hi = 1
    for f in fs:                                            # with a number below 0 any two ends may be the ones
        both = [x * y for x in (lo, hi) for y in PARTS[f][1:]]
        lo, hi = min(both), max(both)
    return part(("mul", tuple(fs)), lo, hi)


def mul(a, b):
    if not a[1] or not b[1]:
        return times(b, a[0]) if not a[1] else times(a, b[0])
    if len(a[1]) * len(b[1]) > 300:
        raise Beyond("a product of two large sums")
    out = add(times(b, a[0]), times((0, a[1]), b[0]))
    for (p, c), (q, d) in itertools.product(a[1], b[1]):
        out = add(out, one(product(p, q), c * d))
    return out


def remainder(c, size):
    return c % size if c >= 0 else -(-c % size)


class Beyond(Exception):
    """This is more than the tool can follow."""


class Broken(Exception):
    """What was shown does not fit a real run, so there is a mistake in this tool."""


# Conditions: True, False, ("le", x) for x <= 0, ("eq", x) for x == 0, ("or", …), and ("not", …) of the last two.
def step(x):
    return gcd(*(c for _, c in x[1])) if len(x[1]) > 1 else abs(x[1][0][1])


def le(x):
    if not x[1]:
        return x[0] <= 0
    g = step(x)
    return "le", x if g == 1 else (-(-x[0] // g), tuple((p, c // g) for p, c in x[1]))


def eq(x):
    if not x[1]:
        return x[0] == 0
    g = step(x) if x[1][0][1] > 0 else -step(x)
    if x[0] % g:
        return False
    x = x[0] // g, tuple((p, c // g) for p, c in x[1])
    if x[0] == 0 and all(c > 0 and PARTS[p][LO] >= 0 for p, c in x[1]):     # nothing in there is below 0, so all of it is 0
        each = [no(PARTS[p][KIND][1]) if PARTS[p][KIND][0] == "bit" else ("eq", one(p)) for p, _ in x[1]]
        return both(each) if len(each) > 1 else each[0]
    return "eq", x


def no(c):
    if c is True or c is False:
        return not c
    return c[1] if c[0] == "not" else le(add(num(1), c[1], -1)) if c[0] == "le" else ("not", c)


def either(cs):
    out = set()
    for c in cs:
        if c is True:
            return True
        if c is not False:
            out |= c[1] if c[0] == "or" else {c}
    if any(no(c) in out for c in out):
        return True
    return ("or", frozenset(out)) if len(out) > 1 else out.pop() if out else False


def both(cs):
    return no(either([no(c) for c in cs]))


def bit(c):
    """0 or 1"""
    if c is True or c is False:
        return num(int(c))
    if c[0] == "not" or c[0] == "le" and c[1][1][0][1] < 0:
        return add(num(1), one(part(("bit", no(c)), 0, 1)), -1)
    return one(part(("bit", c), 0, 1))


def as_bit(x):
    """The condition and the number k, if this is k where the condition holds and 0 elsewhere."""
    if len(x[1]) == 1 and PARTS[x[1][0][0]][KIND][0] == "bit":
        c, k = PARTS[x[1][0][0]][KIND][1], x[1][0][1]
        return (c, k) if x[0] == 0 else (no(c), x[0]) if x[0] == -k else None


def pick(c, a, b):
    if c is True or c is False or a == b:
        return a if c is not False else b
    return add(b, mul(bit(c), add(a, b, -1)))


class Facts:
    """What is known on the way that a run has taken."""

    def __init__(self, other=None):
        self.lines = dict(other.lines) if other else {}     # each is <= 0, with its parts by name
        self.sure = dict(other.sure) if other else {}
        self.range = dict(other.range) if other else {}
        self.open = list(other.open) if other else []       # conditions of which at least one holds
        self.put = dict(other.put) if other else {}         # variables that are known to be something else
        self.past = other.past if other else None           # what is known of the turns that the plain loop has behind it
        self.known = dict(other.known) if other else {}     # what `holds` has found: more facts cannot change it
        self.memo, self.dead = {}, bool(other and other.dead)
        self.keep = bool(other and other.keep)              # say things as they were, so that two ways can be put together again

    def here(self, p, lo, hi):
        """On this way it is known to be in there."""
        was = self.ends(p)
        self.range[p] = max(was[0], int(lo)), min(was[1], int(hi))
        return p

    def ends(self, p):
        return self.range.get(p) or PARTS[p][1:]

    def rough(self, x):
        """The least that this can be, looking at each part by itself."""
        out = x[0]
        for p, c in x[1]:
            lo, hi = self.ends(p)
            out += c * (lo if c > 0 else hi)
        return out

    def corners(self, x):
        """A product of different things is largest or smallest where each of them is, so it is enough to look there. With
        something times itself that is not so: it counts as a thing of its own."""
        flat = {p for p, _ in x[1] if PARTS[p][KIND][0] == "mul" and len(set(factors(p))) == len(factors(p))}
        base = sorted({f for p in flat for f in factors(p)})
        if not base or len(base) > 7:
            return None
        out = None
        rest = x[0], tuple((p, c) for p, c in x[1] if p not in flat and p not in base)
        mine = [(factors(p), c) for p, c in x[1] if p in flat or p in base]
        for values in itertools.product(*(self.ends(f) for f in base)):
            at, v = dict(zip(base, values)), 0
            for fs, c in mine:
                for f in fs:
                    c *= at[f]
                v += c
            out = v if out is None else min(out, v)
        return out + self.rough(rest)

    def least(self, x, deep=3):
        key = x, deep
        if key not in self.memo:
            self.memo[key] = self.least_(x, deep)
        return self.memo[key]

    def least_(self, x, deep):
        best = self.rough(x)
        got = self.corners(x)
        if got is not None:
            best = max(best, got)
        if not x[1]:
            return best
        if deep and self.lines and len(x[1]) <= 300:
            # Adding something that is at most 0 cannot make it larger. So get rid of the parts that may be far off.
            slack = sorted(((abs(c) * (self.ends(p)[1] - self.ends(p)[0]), p, c) for p, c in x[1]), reverse=True)
            for _, p, c in slack[:2]:
                for line, has in (*self.lines.items(), *self.own(p)):
                    d = has.get(p, 0)
                    if d * c < 0:
                        g = gcd(c, d)
                        m = abs(d) // g
                        y = add(times(x, m), line, abs(c) // g)
                        if len(y[1]) <= len(x[1]) + 2:
                            best = max(best, -(-self.least(y, deep - 1) // m))
        g = step(x)                                         # and it can only be one of the numbers that such a sum can be
        return x[0] - (x[0] - best) // g * g

    def own(self, p):
        """What a part that was moved to the right says about what it was."""
        what = PARTS[p][KIND]
        if what[0] != "high":
            return ()
        up = one(p, 1 << what[1])
        out = add(up, what[2], -1), add(add(what[2], up, -1), num((1 << what[1]) - 1), -1)
        return [(y, dict(y[1])) for y in out]

    def most(self, x):
        return -self.least(times(x, -1))

    def holds(self, c):
        """True, False, or None if the facts do not say."""
        if self.put:
            c = self.now(c)
        if c is True or c is False:
            return c
        if c in self.sure:
            return self.sure[c]
        if c in self.known:
            return self.known[c]
        if c not in self.memo:
            self.memo[c] = None
            got = self.memo[c] = self.holds_(c)             # working it out can bring new facts
            if got is not None:
                self.known[c] = got
        return self.memo[c]

    def holds_(self, c):
        kind, x = c
        if kind == "not":
            got = self.holds(x)
            return None if got is None else not got
        if kind == "or":
            got = [self.holds(y) for y in x]
            return True if True in got else None if None in got else False
        if kind == "le":
            return True if self.rough(times(x, -1)) >= 0 or self.most(x) <= 0 else False if self.least(x) > 0 else self.before(c)
        if self.least(x) > 0 or self.most(x) < 0:
            return False
        if self.least(x) == 0 == self.most(x):
            return True
        return self.before(c)

    def before(self, c):
        if self.past:
            past, self.past = self.past, None               # not while it is being worked out
            try:
                for d in past(self, c):
                    self.assume(d)
                if c in self.sure or no(c) in self.sure:
                    return self.sure[c] if c in self.sure else not self.sure[no(c)]
            finally:
                self.past = past

    def assume(self, c):
        c = self.now(c) if self.put else c
        if c is True or c in self.sure and self.sure[c]:
            return self
        if c is False:
            self.dead = True
            return self
        self.sure[c], self.sure[no(c)] = True, False
        self.memo = {}
        kind, x = c
        if kind == "not" and x[0] == "or":
            for y in x[1]:
                self.assume(no(y))
        elif kind == "or":
            self.open.append(c)
        elif kind == "not":                                 # not 0, but at least or at most 0: so it is one more, or one less
            if self.least(x[1]) == 0:
                self.assume(le(add(num(1), x[1], -1)))
            elif self.most(x[1]) == 0:
                self.assume(le(add(num(1), x[1])))
        elif kind == "eq" and not self.keep and (v := next(((p, k) for p, k in x[1] if k in (1, -1) and PARTS[p][KIND][0] == "var" and p not in inside(add(one(p), x, -k))), None)):
            self.instead(v[0], add(one(v[0]), x, -v[1]))
        elif kind in ("le", "eq"):
            for y in (x,) if kind == "le" else (x, times(x, -1)):
                if len(y[1]) > 1:
                    if kind == "le" and self.sure.get(eq(y)) is False:
                        self.assume(le(add(num(1), y)))
                    elif y not in self.lines:
                        self.lines[y] = dict(y[1])
                    continue
                (p, k), = y[1]                              # k * p <= -y[0]
                lo, hi = self.ends(p)
                self.range[p] = (lo, min(hi, -y[0] // k)) if k > 0 else (max(lo, -(-y[0] // -k)), hi)
                self.dead |= self.range[p][0] > self.range[p][1]
        for o in list(self.open):
            left = [y for y in o[1] if self.holds(y) is not False]
            if not left:
                self.dead = True
            elif len(left) == 1 and o in self.open:
                self.open.remove(o)
                self.assume(left[0])
        return self

    def fewer(self):
        """Forget each line that follows from the others."""
        for y in sorted(self.lines, key=lambda y: -len(y[1])):
            self.memo, has = {}, self.lines.pop(y)
            if self.most(y) > 0:
                self.lines[y] = has
        self.memo = {}

    def instead(self, p, x):
        """This variable is that number, so say all that is known without it."""
        old, lines, opened, (lo, hi) = dict(self.sure), list(self.lines), self.open, self.ends(p)
        self.put = {q: swap(y, {p: x}) for q, y in self.put.items()} | {p: x}
        self.sure, self.known, self.lines, self.open, self.memo = {}, {}, {}, [], {}
        self.assume(le(add(num(lo), x, -1))).assume(le(add(x, num(hi), -1)))
        for y in lines:
            self.assume(le(self.again(y)))
        for c, yes in old.items():
            if yes:
                self.assume(self.now(c))
        for o in opened:
            self.assume(self.now(o))

    def now(self, c):
        """A condition as it is to be said now."""
        if c is True or c is False:
            return c
        kind, x = c
        return no(self.now(x)) if kind == "not" else either([self.now(y) for y in x]) if kind == "or" else {"le": le, "eq": eq}[kind](self.again(x))

    def also(self, c):
        return Facts(self).assume(c)

    def between(self, x, size):
        lo, hi = self.rough(x) // size, -self.rough(times(x, -1)) // size
        return (lo, hi) if lo == hi else (self.least(x) // size, self.most(x) // size)

    # Words of w bits.
    def fit(self, x, w):
        """This number without what a word of w bits has no room for."""
        size, x = 1 << w, self.say(x)
        if not x[1]:
            return num(x[0] % size)
        lo, hi = self.between(x, size)
        if lo == hi:
            return add(x, num(lo * size), -1)
        y = loose(x, w)
        if y != x:
            lo, hi = self.between(y, size)
            if lo == hi:
                return add(y, num(lo * size), -1)
            z = y[0], tuple((p, c % size) for p, c in y[1])
            if self.least(z) >= 0 and self.most(z) < size:
                return z
        return one(part(("mod", w, y), 0, size - 1)) if y[1] else y

    def high(self, x, k):
        """x >> k"""
        size, x = 1 << k, self.say(x)
        rest = x[0] % size, tuple((p, r) for p, c in x[1] for r in [remainder(c, size)] if r)
        up = add(x, rest, -1)
        up = up[0] >> k, tuple((p, c >> k) for p, c in up[1])
        if not rest[1]:
            return up
        lo, hi = self.between(rest, size)
        if lo == hi:
            return add(up, num(lo))
        near = tuple((p, r) for p, c in rest[1] for r in [(c + (size >> 1)) % size - (size >> 1)] if r)
        if near != rest[1]:                                 # -255 times something is that thing less 256 of it
            lo2, hi2 = self.between((rest[0], near), size)
            if lo2 == hi2:
                return add(up, add(num(lo2), self.high(add(rest, (rest[0], near), -1), k)))
        (p, c), what = rest[1][0], PARTS[rest[1][0][0]][KIND]
        if len(rest[1]) == 1 and what[0] == "bit":
            none, some = rest[0] >> k, rest[0] + c >> k
            return add(up, add(num(none), one(p), some - none))
        if len(rest[1]) == 1 and what[0] == "first":
            return add(up, self.first([(d, rest[0] + c * v >> k) for d, v in what[1]], rest[0] + c * what[2] >> k))
        if len(rest[1]) == 1 and rest[0] == 0 and rest[1][0][1] == 1 and PARTS[rest[1][0][0]][KIND][0] == "mul":
            fs = factors(rest[1][0][0])                     # 0 or something, moved, is 0 or that thing moved
            bits = [f for f in fs if PARTS[f][KIND][0] == "bit"]
            if bits:
                y = num(1)
                for f in fs:
                    if f not in bits:
                        y = mul(y, one(f))
                y = self.high(y, k)
                for f in bits:
                    y = mul(one(f), y)
                return add(up, y)
        for j in (32, 16, 8, 4):                            # where the lower half stays in its place, only the upper one counts
            if j < k:
                low = rest[0] % (1 << j), tuple((p, r) for p, c in rest[1] for r in [remainder(c, 1 << j)] if r)
                top = add(rest, low, -1)
                if top[1] and self.least(low) >= 0 and self.most(low) < 1 << j:
                    return add(up, self.high((top[0] >> j, tuple((p, c >> j) for p, c in top[1])), k - j))
        return add(up, one(self.here(part(("high", k, rest)), lo, hi)))

    def low(self, x, k):
        return add(x, self.high(x, k), -(1 << k))

    def masked(self, x, m, w):
        """x & m, for a number m that is known"""
        out, at = num(0), 0
        while m >> at:
            if m >> at & 1:
                n = at
                while m >> n & 1:
                    n += 1
                out = add(out, times(self.low(self.high(x, at), n - at) if n < w else self.high(x, at), 1 << at))
                at = n
            else:
                at += 1
        return out

    def logic(self, op, a, b, w):
        full = (1 << w) - 1
        if not a[1] and not b[1]:
            return num({"and": a[0] & b[0], "or": a[0] | b[0], "xor": a[0] ^ b[0]}[op])
        if not a[1]:
            a, b = b, a
        if not b[1]:
            if op == "and":
                return self.masked(a, b[0], w)
            got = self.masked(a, b[0], w)                   # what they share is counted twice
            return add(add(a, b), got, -1 if op == "or" else -2)
        for x, y in ((a, b), (b, a)):
            got = as_bit(x)
            if got and got[1] == full:
                if op == "and":
                    return mul(bit(got[0]), y)
                if op == "or":
                    return pick(got[0], num(full), y)
                return pick(got[0], add(num(full), y, -1), y)
        x, y = as_bit(a), as_bit(b)
        if x and y and x[1] == y[1] and op != "xor":
            return times(bit((both if op == "and" else either)([x[0], y[0]])), x[1])
        hi = min(self.most(a), self.most(b)) if op == "and" else (1 << max(int(self.most(a)), int(self.most(b))).bit_length()) - 1
        return one(self.here(part((op, *sorted((a, b)))), 0, hi))

    def say(self, x):
        """Without the variables that are known to be something else."""
        return swap(x, self.put) if self.put and any(p in self.put for p in inside(x)) else x

    def below(self, a, b):
        """a < b. A sum that may have dropped one 2^w is two cases, and mostly only one of them is possible."""
        for x, y, turn in ((a, b, 0), (b, a, 1)):
            if len(x[1]) == 1 and x[0] == 0 and x[1][0][1] == 1 and PARTS[x[1][0][0]][KIND][0] == "mod":
                _, w, whole = PARTS[x[1][0][0]][KIND]
                size = 1 << w
                if self.least(whole) >= 0 and self.most(whole) < 2 * size:
                    over = le(add(num(size), whole, -1))
                    few, many = (whole, y), (add(whole, num(size), -1), y)
                    say = lambda p: self.sharp(le(add(add(p[turn], p[1 - turn], -1), num(1))))
                    return either([both([over, say(many)]), both([no(over), say(few)])])
        return le(add(add(a, b, -1), num(1)))

    def sharp(self, c):
        c = self.now(c) if self.put else c
        got = self.holds(c)
        return c if got is None else got

    # The same once more, with what is known now.
    def again(self, x):
        if x not in self.memo:
            out = num(x[0])
            for p, c in x[1]:
                out = add(out, self.part_again(p), c)
            self.memo[x] = out if out == x else self.again(out)
        return self.memo[x]

    def part_again(self, p):
        what = PARTS[p][KIND]
        if p in self.put:
            return self.put[p]
        lo, hi = self.ends(p)
        if lo == hi:
            return num(lo)
        if what[0] == "bit":
            c = self.now(what[1])
            got = self.holds(c)
            return bit(c) if got is None else num(int(got))
        if what[0] == "mul":
            out = num(1)
            for f in what[1]:
                out = mul(out, self.part_again(f))
            return out
        if what[0] == "mod":
            return self.fit(self.again(what[2]), what[1])
        if what[0] == "high":
            return self.high(self.again(what[2]), what[1])
        if what[0] in ("and", "or", "xor"):
            a, b = self.again(what[1]), self.again(what[2])
            return one(p) if (a, b) == what[1:] else self.logic(what[0], a, b, max(1, int(max(self.most(a), self.most(b))).bit_length()))
        if what[0] == "first":
            return self.first([(self.now(c), v) for c, v in what[1]], what[2])
        if what[0] == "byte":
            off = self.again(what[2])
            return one(p) if off == what[2] else one(part(("byte", what[1], off), 0, 255))
        return one(p)

    def first(self, cases, none):
        """The number that stands beside the first condition that holds."""
        left = []
        for c, v in cases:
            got = self.holds(c)
            if got is True:
                none = v
                break
            if got is None:
                left.append((c, v))
        if not left:
            return num(none)
        values = [v for _, v in left] + [none]
        return one(part(("first", tuple(left), none), min(values), max(values)))

    def differ(self, a, b, w):
        """What is left between two words of w bits, 0 if they are the same."""
        return loose(add(self.again(a), self.again(b), -1), w)


def loose(x, w):
    """A number of which only the lowest w bits count, with every inner `mod` gone that does not matter for them."""
    size, out, more = 1 << w, num(x[0]), True
    while more:
        more, out = False, num(x[0])
        for p, c in x[1]:
            what = PARTS[p][KIND]
            k = c % size
            if not k:
                more = True
            elif what[0] == "mod" and (what[1] >= w or k % (size >> what[1]) == 0):
                out, more = add(out, what[2], c), True
            else:
                out = add(out, one(p, k if k <= size >> 1 else k - size))
        x = out
    return x[0] % size, x[1]


def undecided(x, facts):
    """A condition in here that could be settled either way."""
    for p, _ in x[1]:
        what = PARTS[p][KIND]
        if what[0] == "bit":
            c = what[1]
            while c[0] in ("or", "not"):
                c = c[1] if c[0] == "not" else next(iter(sorted((y for y in c[1] if facts.holds(y) is None), key=repr)), None)
                if c is None:
                    break
            if c and facts.holds(c) is None:
                return c
        elif what[0] == "first":
            return what[1][0][0]
        for y in what[1:]:
            if what[0] == "mul":
                got = undecided((0, tuple((f, 1) for f in what[1])), facts)
            elif isinstance(y, tuple) and len(y) == 2 and isinstance(y[1], tuple) and what[0] in ("mod", "high", "and", "or", "xor", "byte"):
                got = undecided(y, facts)
            else:
                continue
            if got:
                return got


def swap(x, to):
    """The same number with other things in the place of some variables."""
    out = num(x[0])
    for p, c in x[1]:
        out = add(out, swap_part(p, to), c)
    return out


def swap_part(p, to):
    if p in to:
        return to[p]
    what = PARTS[p][KIND]
    lo, hi = PARTS[p][LO], PARTS[p][HI]
    if what[0] == "var":
        return one(p)
    if what[0] == "mul":
        out = num(1)
        for f in what[1]:
            out = mul(out, swap_part(f, to))
        return out
    if what[0] == "bit":
        return bit(swap_all(what[1], to))
    if what[0] == "first":
        return one(part(("first", tuple((swap_all(c, to), v) for c, v in what[1]), what[2]), lo, hi))
    if what[0] == "byte":
        return one(part(("byte", what[1], swap(what[2], to)), lo, hi))
    new = tuple(swap(y, to) if isinstance(y, tuple) else y for y in what)
    return one(part(new, lo, hi) if what[0] == "mod" else part(new))


def swap_all(c, to):
    if c is True or c is False:
        return c
    kind, x = c
    return no(swap_all(x, to)) if kind == "not" else either([swap_all(y, to) for y in x]) if kind == "or" else {"le": le, "eq": eq}[kind](swap(x, to))


def inside(x, out=None):
    """All parts that a number or a condition is made of, however deep."""
    out = set() if out is None else out
    if x is True or x is False or x is None:
        return out
    if isinstance(x[0], str):
        for y in x[1] if x[0] == "or" else (x[1],):
            inside(y, out)
        return out
    for p, _ in x[1]:
        if p not in out:
            out.add(p)
            what = PARTS[p][KIND]
            if what[0] == "mul":
                inside((0, tuple((f, 1) for f in what[1])), out)
            elif what[0] == "bit":
                inside(what[1], out)
            elif what[0] == "first":
                for c, _ in what[1]:
                    inside(c, out)
            else:
                for y in what[1:]:
                    if isinstance(y, tuple):
                        inside(y, out)
    return out


class Real:
    """What all this is for real numbers: `names` says what each variable is, and `memory` what each piece holds."""

    def __init__(self, names, memory):
        self.names, self.memory, self.memo = names, memory, {}

    def number(self, x):
        return x[0] + sum(c * self.part(p) for p, c in x[1])

    def part(self, p):
        if p not in self.memo:
            self.memo[p] = out = self.part_(PARTS[p][KIND])
            if not PARTS[p][LO] <= out <= PARTS[p][HI]:
                raise Broken(f"{PARTS[p][KIND][0]} is {out} and not between {PARTS[p][LO]} and {PARTS[p][HI]}")
        return self.memo[p]

    def part_(self, what):
        kind = what[0]
        if kind == "var":
            return self.names[what[1]]
        if kind == "byte":
            at = self.number(what[2])
            if not 0 <= at < len(self.memory[what[1]]):
                raise IndexError(at)
            return self.memory[what[1]][at]
        if kind == "bit":
            return int(self.holds(what[1]))
        if kind == "mul":
            out = 1
            for f in what[1]:                               # what is multiplied by 0 may look anywhere
                out = out and out * self.part(f)
            return out
        if kind == "mod":
            return self.number(what[2]) % (1 << what[1])
        if kind == "high":
            return self.number(what[2]) >> what[1]
        if kind == "first":
            return next((v for c, v in what[1] if self.holds(c)), what[2])
        a, b = self.number(what[1]), self.number(what[2])
        return a & b if kind == "and" else a | b if kind == "or" else a ^ b

    def holds(self, c):
        if c is True or c is False:
            return c
        kind, x = c
        return not self.holds(x) if kind == "not" else any(self.holds(y) for y in x) if kind == "or" else self.number(x) <= 0 if kind == "le" else self.number(x) == 0

    def fits(self, facts):
        """Is all that is known there true here?"""
        try:
            return (all(self.holds(c) for c, yes in facts.sure.items() if yes) and all(lo <= self.part(p) <= hi for p, (lo, hi) in facts.range.items())
                    and all(self.part(p) == self.number(x) for p, x in facts.put.items() if PARTS[p][KIND][1] in self.names))
        except IndexError:                                  # it speaks of bytes that are not there, so of another case
            return False
