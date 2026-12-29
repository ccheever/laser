"""Floats of 16 bits, as what they are good for: half the memory. A `u16` holds one, and one instruction makes an f32 of it or the other way round, for one number or for lanes. Nobody calculates with
them, so they are no type. The other kind of 16 bits, with the exponent of an f32, is the upper half of its bits, and needs nothing from here. LLP 0068.011."""
from program import real, say, vec, word
from special import two

HALVES = {"bits16": ("f32", "u16"), "of_bits16": ("u16", "f32")}
# What they mean, in whole numbers. Halves go to the even side, what is too large is infinite, and there is one NaN.
ONE = {
    "bits16": ("u32 b = bits_f32(x), s = b >> 16 & 0x8000, a = b & 0x7fffffff; if (a > 0x7f800000) return 0x7e00; if (a >= 0x477ff000) return (u16)(s | 0x7c00); "
               "if (a >= 0x38800000) { a -= 0x38000000; return (u16)(s | (a + 0xfff + (a >> 13 & 1)) >> 13); } "
               "if (a < 0x33000000) return (u16)s; u32 k = 126 - (a >> 23), m = (a & 0x7fffff) | 0x800000, r = m >> k, rest = m & ((1u << k) - 1), half = 1u << (k - 1); "
               "return (u16)(s | (r + (rest > half || rest == half && (r & 1))));"),
    "of_bits16": ("u32 s = (u32)(x & 0x8000) << 16, e = x >> 10 & 31, m = x & 1023; if (e == 31) return of_bits_u32(m ? 0x7fc00000 : s | 0x7f800000); if (e) return of_bits_u32(s | (e + 112) << 23 | m << 13); "
                  "if (!m) return of_bits_u32(s); e = 113; while (!(m & 1024)) m <<= 1, e--; return of_bits_u32(s | e << 23 | (m & 1023) << 13);")}
THERE = "defined __aarch64__ || defined __F16C__"            # and elsewhere Clang would call a function that may not be there


def call(self, name, args, at):
    """For the class Body: `bits16(x)` and `of_bits16(h)`."""
    g, (from_, to) = self.g, HALVES[name]
    t, x = self.expr(args[0], from_)
    n = t[2] if vec(t) else 0
    if (t[1] if n else t) != from_ or n and n not in (4, 8, 16):
        self.fail(at, f"{name} takes {'an f32' if from_ == 'f32' else 'a u16 with the bits of a float'}, or 4, 8 or 16 of them, not {say(t)}")
    if f"{name}_" not in g.helpers:
        fast = "__fp16 h = (__fp16)x; u16 r; __builtin_memcpy(&r, &h, 2); return x == x ? r : 0x7e00;" if name == "bits16" else "__fp16 h; __builtin_memcpy(&h, &x, 2); return (f32)h;"
        g.helpers[f"{name}_"] = two(f"{name}_", to, f"{from_} x", ONE[name], fast, THERE)
    if not n:
        return to, f"{name}_({x})"
    gives, takes, helper = g.c(("vec", to, n)), g.c(t), f"{name}_{n}"
    if helper not in g.helpers:
        half = f"typedef __fp16 H_ __attribute__((vector_size({2 * n}))); "
        fast = (f"typedef short N_ __attribute__((vector_size({2 * n}))); N_ k = __builtin_convertvector(x == x, N_); {gives} r = ({gives})__builtin_convertvector(x, H_); return (r & ({gives})k) | (0x7e00 & ~({gives})k);"
                if name == "bits16" else "return __builtin_convertvector((H_)x, " + gives + ");")
        g.helpers[helper] = two(helper, gives, f"{takes} x", f"{gives} r; for (u32 i = 0; i < {n}; i++) r[i] = {name}_(x[i]); return r;", half + fast, THERE)
    return ("vec", to, n), f"{helper}({x})"
