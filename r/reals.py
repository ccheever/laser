"""Floats: what is written is what is done, each operation is rounded by itself, and none of them stops. What each of them gives is in rt.h, and one file in Rust
says the same in another way: one/float/reference.rs."""
import math, re, struct
from fractions import Fraction

from generic import given, ours, plain_word
from names import FIT
from program import BITS, fraction, real, say, vec, word

# What takes floats, and how many.
MATH = {"floor": 1, "ceil": 1, "trunc": 1, "whole": 1, "nearest": 1, "sqrt": 1, "abs": 1, "is_nan": 1, "is_finite": 1, "bits": 1, "of_bits": 1, "rounded": 1, "fused": 3, "min_number": 2, "max_number": 2}

GIVES = {"is_nan": "bool", "is_finite": "bool", "bits": "u", "whole": "i"}      # all others give what they take

SUMS = {"*": "times", "/": "over", "+": "plus", "-": "minus"}         # what the prover knows about these is in rt.h


def gives(name, t):
    """What an operation on this float gives. A letter is a word of the same size."""
    to = GIVES.get(name, t)
    return to + t[1:] if len(to) == 1 else to


WRITTEN = re.compile(r"[-(]*(0x[\da-f.]+p[-+]?\d+|\d[\d.]*(e[-+]?\d+)?)f?\)*|[-(]*INF_f\d\d\)*")


def ordered(op, x, y):
    """C that asks which of two floats is the smaller one. A NaN that signals mustn't get there: joins.py. A number that is written there is none."""
    a, b = (WRITTEN.fullmatch(z) for z in (x, y))
    return f"({x} {op} {y})" if a and b else f"(QUIET({x}) {op} {y})" if b else f"({x} {op} QUIET({y}))" if a else f"BOTH({x}, {op}, {y})"


def rounded_to(x, t):
    """The nearest float of this type."""
    try:
        return x if t == "f64" else struct.unpack("f", struct.pack("f", x))[0]
    except OverflowError:
        return math.copysign(math.inf, x)


def nearest(x, t):
    """The same for any fraction. From a number to an f64 and on to an f32 would be rounded twice."""
    try:
        f = rounded_to(float(x), t)
    except OverflowError:
        return math.inf if x > 0 else -math.inf
    if t == "f64" or f - f:
        return f
    n = struct.unpack("I", struct.pack("f", f))[0]
    near = [struct.unpack("f", struct.pack("I", k))[0] for k in (n, n + 1, n - 1) if k & 0x7fffffff < 0x7f800000 and k >= 0]
    return min(near, key=lambda y: (abs(Fraction(y) - x), struct.unpack("I", struct.pack("f", y))[0] & 1))


def worked(op, x, y, t):
    """x op y, rounded once. Of two f32 an f64 has so many digits that rounding it again changes nothing."""
    if op == "/" and y == 0:
        return math.nan if x == 0 or x != x else math.copysign(math.inf, x) * math.copysign(1, y)
    return rounded_to({"+": lambda: x + y, "-": lambda: x - y, "*": lambda: x * y, "/": lambda: x / y}[op](), t)


def same_real(n, t):
    """Is there a float that is equal to this whole number?"""
    try:
        return float(n) == n and (t == "f64" or struct.unpack("f", struct.pack("f", float(n)))[0] == n)
    except OverflowError:
        return False


class Numbers:
    """What numbers take from what is next to them. The C is written by Body, and own.py says what a turn does: both have to read this in the same way."""

    def loose(self, e):
        """Does this take its type from what is next to it?"""
        return self.free(e) or e[0] in ("str", "real") or e[0] == "un" and self.loose(e[3]) or self.odd_one(e)

    def untyped(self, e):
        """Numbers alone, of which nobody has said how many bits they have."""
        if e[0] == "pick":
            return self.untyped(e[3]) and self.untyped(e[4])
        if e[0] == "call" and e[2][0] == "name":
            name = plain_word(self.g, e[2][2], e[1])
            return name == "rounded" or (name in ("min", "max") and len(e[3]) == 2 or name in MATH and name not in GIVES and name != "of_bits") and all(self.untyped(x) for x in e[3])
        return self.loose(e) or e[0] == "un" and e[2] == "-" and self.untyped(e[3]) or e[0] == "bin" and self.untyped(e[3]) and (e[2] in ("<<", ">>", "<<%") or self.untyped(e[4]))

    def light(self, e):
        """The same as `loose`, and also what is worked out from fractions alone."""
        return self.loose(e) or self.untyped(e) and real(self.what_type(e))

    def beside_it(self, a, b):
        """What a takes from b, which stands behind it: `0.1 * 3 == x` has to be what `x == 0.1 * 3` is."""
        t = given(self.what_type(b)) if not self.loose(a) and self.untyped(a) and not self.untyped(b) else None
        return t if real(t[1] if vec(t) else t) else None

    def alone(self, e):
        """Numbers that nobody gave a type, if this is one or a choice between some."""
        if e[0] != "pick":
            return [e] * (self.loose(e) and e[0] != "str")
        b = self.alone(e[4])                                # each side once, because a long chain of choices stands in here as often as it is deep
        a = b and self.alone(e[3])
        return a and a + b

    def two_sides(self, a, b):
        """Both sides of a choice, and first the one that says how many bits both have."""
        late = self.loose(a) and not (fraction(a) and self.const(b) is not None) or self.alone(a) and not self.alone(b) or self.beside_it(a, b)
        return ((1, b), (0, a)) if late else ((0, a), (1, b))

    def from_side(self, x, y, t):
        """The type that numbers alone take from the other side of a choice. What is wanted around both comes behind it, or `(y if c else -5) << 28` would be done in more bits than `y << 28`."""
        t, some = given(t), self.alone(x)
        return t if some and (real(t) or word(t) and all((n := self.const(e)) is not None and Numbers.has_room(n, t) for e in some)) and not self.alone(y) else None

    @staticmethod
    def has_room(n, t):
        return -(1 << BITS[t] - 1) <= n < 1 << BITS[t] - 1 if t[0] == "i" else 0 <= n < 1 << BITS[t]

    def two(self, a, b, want=None):
        """Two operands, done in order. A number takes the type of what is next to it."""
        if self.loose(a) and not (fraction(a) and self.const(b) is not None):
            y = self.expr(b, want)
            return self.expr(a, given(y[0])), y
        return self.pair(a, b, self.beside_it(a, b) or want)


class Reals(Numbers):
    """What a function does with floats, as a part of Body."""

    def odd_one(self, e):
        return e[0] == "name" and e[2] in ("inf", "nan") and (e[2] not in self.g.decls or ours(self.g, e[1])) and not self.find(e[2])

    def e_real(self, e, want):
        t = want if real(want) else "f64"
        if float(e[2]) >= (3.4028235677973366e38 if t == "f32" else float("inf")):
            self.fail(e[1], f"{e[2]} is larger than any {t}")
        return t, e[2] + "f" * (t == "f32")

    def rounded(self, op, t, x, y, at):
        if op not in ("+", "-", "*", "/", "%"):
            self.fail(at, f"{op} takes words, not {t}")
        return f"{'rem' if op == '%' else 'over'}_{t}({x}, {y})" if op in "%/" else f"({x} {op} {y})"      # what `over` is to the prover stands in rt.h

    def math(self, name, args, want, at):
        """What is there for floats. Everything here is exact, or the nearest that there is, on every machine."""
        some = want if real(want) else "f64"
        if name in ("rounded", "of_bits"):
            t, c = self.expr(args[0], None if name == "rounded" else "u32" if some == "f32" else "u64")
            if not (word(t) if name == "rounded" else t in ("u32", "u64")):
                self.fail(at, f"{name} takes {'a word' if name == 'rounded' else 'the bits of a float, a u32 or a u64'}, not {say(t)}")
            return (some, f"(({some}){self.unrelated(t, c)})") if name == "rounded" else ("f" + t[1:], f"of_bits_{t}({c})")
        t = next((self.what_type(x) for x in args if not self.untyped(x)), some)
        if name == "abs" and word(t) and t[0] == "i":       # it stops where -x does, for the lowest number there is
            x = f" {self.hold(t, self.value(args[0], t))}"
            self.bind(x, t, x[1:], "let")
            got = self.expr(("call", at, ("name", at, "$max"), [("name", at, x), ("un", at, "-", ("name", at, x))]), t)
            del self.path[-1].names[x]                      # nobody can write it, and it isn't needed after a `wait`
            return got
        if not real(t):
            self.fail(at, f"{name} takes {'a float' if len(args) == 1 else 'floats'}, not {say(t)}")
        cs = [c for _, c, _ in self.together([lambda x=x: (t, self.value(x, t)) for x in args])]
        return gives(name, t), f"{name}_{t}({', '.join(cs)})"

    def equal_one(self, name, t, c, at):
        """The word that is equal to this float, or the other way round. It stops if there is none."""
        c = self.unrelated(t, c)                            # a float that comes from a word is compared as one
        if self.orelse:
            r = self.fresh()
            self.put(f"{name} {r}; if ({self.unheard(f'!try_{name}_{t}({c}, &{r})')}) goto {self.orelse};")
            self.fixed.add(r)
            return name, r
        return name, f"to_{name}_{t}({c}, {self.code(FIT, at)})"

    def known_real(self, e, t):
        """A float that is known now, for a table."""
        self.dry(lambda: self.value(e, t))                  # what is wrong with it is told as everywhere
        x = self.worked_out(e, t)
        return f"NAN_{t}" if x != x else f"{'-' * (x < 0)}INF_{t}" if x - x else x.hex() + "f" * (t == "f32")

    def worked_out(self, e, want):
        """What it is, worked out here, so that C, a run and the prover have the same number."""
        t, n = self.dry(lambda: self.expr(e, want))[0], self.const(e)
        if word(t) and self.g.says(e, self.find) is not None:       # whole numbers that have a type, so 1 / 3 is 0
            if n is None or not self.fits(n, want):
                self.fail(e[1], "the result does not fit" if n is None else f"no {want} is equal to {n}")
            return nearest(Fraction(n), want)
        kind, t = e[0], t if real(t) else want
        if kind == "bin" and e[2] in SUMS:                  # first, because 1 / 3 of whole numbers would be 0
            return worked(e[2], self.worked_out(e[3], t), self.worked_out(e[4], t), t)
        if kind == "un" and e[2] == "-":              # and so would be 1 / 2 in -(1 / 2)
            return -self.worked_out(e[3], t)
        if kind == "real" or n is not None:
            return nearest(Fraction(e[2] if n is None else n), t)
        if self.odd_one(e):
            return float(e[2])
        if kind == "call" and e[2][0] == "name" and real(e[2][2]) and len(e[3]) == 1:
            return rounded_to(self.worked_out(e[3][0], e[2][2]), e[2][2])
        self.fail(e[1], "this is not known now")
