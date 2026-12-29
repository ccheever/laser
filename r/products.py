"""Products of two unknowns, for a proof. Whether two multipliers give the same is among the hardest things to ask a solver, even if both get the same two numbers.
So each product is also what one function that nobody knows gives for these two numbers, in either order. That is true of products, so it only adds a fact.
Where what does not fit is dropped (`*%`), the first question goes without the multiplier: see `answer` in stops.py. LLP 0068.009."""
import re

from program import BITS, word

C = """u64 __CPROVER_uninterpreted_product(u64 a, u64 b);
static inline u64 product(u64 a, u64 b) { u64 r = a < b ? __CPROVER_uninterpreted_product(a, b) : __CPROVER_uninterpreted_product(b, a);
    if (!a || !b) __CPROVER_assume(!r); if (a == 1) __CPROVER_assume(r == b); if (b == 1) __CPROVER_assume(r == a); return r; }
#define ALSO_PRODUCT(t, a, b, r) ({ t r_ = (r); __CPROVER_assume(r_ == (t)product((u64)(a), (u64)(b))); r_; })
#ifdef ROUGH
#define ROUGH_PRODUCT(t, a, b, r) ((t)product((u64)(a), (u64)(b)))
#else
#define ROUGH_PRODUCT(t, a, b, r) ALSO_PRODUCT(t, a, b, r)
#endif"""


class Products:
    """A part of Proof."""

    def unknown(self, op, t, x, y):
        return op in ("*%", "mul") and word(t) and BITS[t] >= 32 and not any(re.fullmatch(r"\(*(\w+\))?-?\d+u?l*\)*", c) for c in (x, y))

    def wrapped(self, op, t, x, y, at=None):
        if not self.unknown(op, t, x, y):
            return super().wrapped(op, t, x, y)
        x, y = self.hold(t, x), self.hold(t, y)
        return f"ROUGH_PRODUCT({t}, {x}, {y}, {super().wrapped(op, t, x, y)})"

    def checked(self, op, t, x, y, at):
        if op != "mul" or not self.unknown(op, t, x, y):
            return super().checked(op, t, x, y, at)
        x, y = self.hold(t, x), self.hold(t, y)
        return f"ALSO_PRODUCT({t}, {x}, {y}, {super().checked(op, t, x, y, at)})"
