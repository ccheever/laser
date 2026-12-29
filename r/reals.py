"""Floats: what is written is what is done, each operation is rounded by itself, and none of them stops. What each of them gives is in rt.h, and one file in Rust
says the same in another way: one/float/reference.rs."""
import math, struct
from fractions import Fraction

from generic import ours
from names import FIT
from program import BITS, fraction, real, say, word

# What takes floats, and how many.
MATH = {"floor": 1, "ceil": 1, "trunc": 1, "whole": 1, "nearest": 1, "sqrt": 1, "abs": 1, "is_nan": 1, "is_finite": 1, "bits": 1, "of_bits": 1, "rounded": 1, "fused": 3, "min_number": 2, "max_number": 2}

GIVES = {"is_nan": "bool", "is_finite": "bool", "bits": "u", "whole": "i"}      # all others give what they take

SUMS = {"*": "times", "/": "over", "+": "plus", "-": "minus"}         # what the prover knows about these is in rt.h


def gives(name, t):
    """What an operation on this float gives. A letter is a word of the same size."""
    to = GIVES.get(name, t)
    return to + t[1:] if len(to) == 1 else to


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


class Reals:
    """What a function does with floats, as a part of Body."""

    def loose(self, e):
        """Does this take its type from what is next to it?"""
        return self.free(e) or e[0] == "str" or e[0] == "real" or e[0] == "un" and self.loose(e[3]) or self.odd_one(e)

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
            return (some, f"(({some}){c})") if name == "rounded" else ("f" + t[1:], f"of_bits_{t}({c})")
        t = next((t for t in (self.dry(lambda: self.expr(x))[0] for x in args if not self.loose(x))), some)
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
        if self.orelse:
            r = self.fresh()
            self.put(f"{name} {r}; if (!try_{name}_{t}({c}, &{r})) goto {self.orelse};")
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
