"""What x86-64 has one instruction for. Each stands behind the name of the instruction set that it needs, as Clang tells it, so C takes it only where it may. Which ones may run is
decided in targets.py. LLP 0068.011."""
from program import BITS

# The state of SHA-256 lies here as f e b a and h g d c, and one instruction does two rounds.
ROUNDS = ("typedef u32 Q_ __attribute__((vector_size(16))); typedef int I_ __attribute__((vector_size(16))); Q_ x = __builtin_shufflevector({p}, {q}, 5, 4, 1, 0), y = __builtin_shufflevector({p}, {q}, 7, 6, 3, 2); "
          "y = (Q_)__builtin_ia32_sha256rnds2((I_)y, (I_)x, (I_)c); x = (Q_)__builtin_ia32_sha256rnds2((I_)x, (I_)y, (I_)__builtin_shufflevector(c, c, 2, 3, 2, 3)); ")
def crc32(n):
    """One step of CRC-32 is a remainder, and that is two products without carries. What is added stands at the end of the 32 bits, where it is worth most."""
    pair = "typedef long long D_ __attribute__((vector_size(16)));"
    one = lambda t: (f"{{ u64 t = {t}; D_ m = __builtin_ia32_pclmulqdq128((D_){{(long long)t}}, (D_){{0x1f7011641ll}}, 0); m = __builtin_ia32_pclmulqdq128((D_){{m[0] & 0xffffffffll}}, (D_){{0x1db710641ll}}, 0); "
                     f"r = {'(r >> %d) ^ ' % n if n < 32 else ''}(u32)((u64)(m[0] ^ (long long)t) >> 32); }}")
    if n == 64:
        return f"{pair} {one('(u32)(r ^ (u32)x)')} {one('(u32)(r ^ (u32)(x >> 32))')} return r;"
    return f"{pair} {one(f'(u64)(u32)((r ^ x) & {(1 << n) - 1}u) << {32 - n}')} return r;"


WORDS = {
    **{f"crc32c_u{n}": ("defined __CRC32__", f"return (u32)__builtin_ia32_crc32{x}i(r, x);") for n, x in ((8, "q"), (16, "h"), (32, "s"), (64, "d"))},
    **{f"crc32_u{n}": ("defined __PCLMUL__", crc32(n)) for n in (8, 16, 32, 64)},
    "carryless_u64": ("defined __PCLMUL__", "typedef long long D_ __attribute__((vector_size(16))); D_ p = {(long long)x}, q = {(long long)y}; return (V2_u64)__builtin_ia32_pclmulqdq128(p, q, 0);"),
    "js_i32_f64": ("1", "long long y = __builtin_ia32_cvttsd2si64((__attribute__((vector_size(16))) double){x}); if (y != INT64_MIN) return (i32)(u32)y; PLAIN_"),
    "sha256_next_": ("defined __SHA__", "typedef int I_ __attribute__((vector_size(16))); V4_u32 t = (V4_u32)__builtin_ia32_sha256msg1((I_)a, (I_)b) + __builtin_shufflevector(c, d, 1, 2, 3, 4); return (V4_u32)__builtin_ia32_sha256msg2((I_)t, (I_)d);"),
    "sha256_abcd_": ("defined __SHA__", ROUNDS.format(p="a", q="b") + "return __builtin_shufflevector(x, y, 3, 2, 7, 6);"),
    "sha256_efgh_": ("defined __SHA__", ROUNDS.format(p="b", q="a") + "return __builtin_shufflevector(x, y, 1, 0, 5, 4);"),
    **{f"{name}_": ("defined __AES__", f"typedef long long D_ __attribute__((vector_size(16))); return (V16_u8)__builtin_ia32_{how}128((D_)a, (D_)b);")
       for name, how in (("aes", "aesenc"), ("aes_last", "aesenclast"), ("aes_back", "aesdec"), ("aes_back_last", "aesdeclast"))},
    "aes_back_key_": ("defined __AES__", "typedef long long D_ __attribute__((vector_size(16))); return (V16_u8)__builtin_ia32_aesimc128((D_)a);"),
}


def lanes(g, what, t, to, name):
    """The same for a vector, as what it needs and its C. `x` and `y` are given. None if C finds it by itself."""
    from lanes import helper, wide
    _, w, n = t
    c, B = g.c(t), "typedef char B_ __attribute__((vector_size(16)));"
    part = lambda x, k: f"__builtin_shufflevector({x}, {x}, {', '.join(map(str, range(16 * k, 16 * k + 16)))})" if n > 16 or x != "x" and to and to[2] > 16 else x
    if what == "bits" and n >= 8:                           # one bit for each byte is what this gives
        b, m = g.c(("vec", "u8", n)), g.c(("vec", "i" + str(wide(w)), n))
        q = f"{B} {b} z = (__typeof__(z))__builtin_convertvector(({m})(x != 0), {g.c(('vec', 'i8', n))}); "
        one = lambda k: f"(u64)(u32)__builtin_ia32_pmovmskb128((B_){part('z', k) if n > 16 else 'z' if n == 16 else '__builtin_shufflevector(z, (__typeof__(z)){}, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15)'})"
        return "1", q + "return " + " | ".join(f"{one(k)} << {16 * k}" if k else one(k) for k in range(max(1, n // 16))) + ";"
    if what in ("first", "last") and 8 <= n <= 64:
        return "1", f"u64 m = {helper(g, 'bits', t)}(x); return m ? (u32){'__builtin_ctzll(m)' if what == 'first' else '(63 - __builtin_clzll(m))'} : {n};"
    if what == "look" and to[2] == 16 and 16 <= n <= 64:    # what is 16 or more gets its highest bit from the sum, and that gives 0
        i = g.c(to)
        looks = [f"(Y_)__builtin_ia32_pshufb128((B_){part('x', k)}, (B_)__builtin_elementwise_add_sat((Y_)(y - (u8){16 * k}), (Y_){{{', '.join(['112'] * 16)}}}))" for k in range(n // 16)]
        return "defined __SSSE3__", f"{B} typedef u8 Y_ __attribute__((vector_size(16))); return ({i})({' | '.join(looks)});"
    if what == "fused":                                     # one after the other, as in rt.h, because Clang would call the C library for each of them anyway
        return "!defined __FMA__", f"{c} r; for (u32 i = 0; i < {n}; i++) r[i] = fused_{w}(x[i], y[i], z[i]); return r;"
    if what == "dot" and n == 16:                           # pairs first, as words of twice the size
        h, s = "i16", to[1]
        return "1", (f"typedef short H_ __attribute__((vector_size(16))); typedef int S_ __attribute__((vector_size(16))); typedef {w} E_ __attribute__((vector_size(8))); "
                     "E_ x0 = __builtin_shufflevector(x, x, 0, 1, 2, 3, 4, 5, 6, 7), x1 = __builtin_shufflevector(x, x, 8, 9, 10, 11, 12, 13, 14, 15), "
                     "y0 = __builtin_shufflevector(y, y, 0, 1, 2, 3, 4, 5, 6, 7), y1 = __builtin_shufflevector(y, y, 8, 9, 10, 11, 12, 13, 14, 15); "
                     "S_ p = (S_)__builtin_ia32_pmaddwd128(__builtin_convertvector(x0, H_), __builtin_convertvector(y0, H_)), q = (S_)__builtin_ia32_pmaddwd128(__builtin_convertvector(x1, H_), __builtin_convertvector(y1, H_)); "
                     f"return ({g.c(to)})(__builtin_shufflevector(p, q, 0, 2, 4, 6) + __builtin_shufflevector(p, q, 1, 3, 5, 7));")
    if what == "short" and n * wide(w) >= 128:              # what lies on the same page can be read with it
        size, k = n * wide(w) // 8, n * wide(w) // 128
        m, a = g.c(("vec", "i" + str(wide(w)), n)), g.at(w)
        q = f"typedef {w} Q_ __attribute__((vector_size(16))); struct {{ Q_ q[{k}]; }} all; "
        loads = " ".join(f'__asm__(MOVDQU_ " {16 * j}(%1), %0" : "=x"(all.q[{j}]) : "r"(p) : "memory");' for j in range(k))
        keep = f"r = ({c})(({m})r & ({m})(({m}){{{', '.join(map(str, range(n)))}}} < ({m}){{}} + (i{wide(w)})n));"
        return "!defined ALL_SEEN", (f"{c} r; if (n >= {n}) {{ READ_(r, p); return r; }} if (n && ((u64)p & 4095) <= 4096 - {size}) {{ {q}{loads} memcpy(&r, &all, {size}); {keep} return r; }} "
                     f"r = ({c}){{}}; memcpy(&r, p, n * sizeof({a})); return UNSEEN_(r);")
    return None
