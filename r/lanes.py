"""Words side by side. `u8x16` is sixteen bytes that one instruction works on at once.

What these types can do is all here. Lanes never stop: arithmetic on words drops what does not fit and says so (`+%`), and to look at memory is checked as
everywhere else. A comparison gives lanes that are all ones or all zeros.

Everything that is more than an operator has two texts. The first one is a loop over the lanes: that is what it means, and what the prover sees. The second
one is for Clang, and `tests/lanes.py` holds it against the first."""
import x86
from names import all_or_none
from program import BITS, REALS, cid, listed, loan, number, real, say, vec, word
from reals import SUMS, ordered
from rows import spread
from special import LANED
from syntax import TYPES

COMPARE = {"eq": "==", "ne": "!=", "lt": "<", "le": "<=", "gt": ">", "ge": ">="}
MIX = ("evens", "odds", "even_pairs", "odd_pairs")          # which lanes of two vectors go into the new one
NEW = [f"__builtin_{x}" for x in ("elementwise_minimum", "elementwise_maximum", "reduce_minimum", "reduce_maximum", "elementwise_popcount")]      # Clang has these since 20
ONCE = {"abs": "abs", "sqrt": "sqrt", "floor": "floor", "ceil": "ceil", "trunc": "trunc", "nearest": "rint"}      # for each lane by itself, and what Clang calls it
LANEWISE = {"min": 2, "max": 2, "fused": 3, **{x: 1 for x in ONCE}}
ASKS = ("any", "all", "first", "last", "bits")                      # what only words can be asked
NONE = (*ASKS, "sum", "total", "least", "most", "low", "high", "narrow", "rounded", "whole")      # what stands behind a dot: with nothing
OTHER = ("add_sat", "sub_sat", "avg", "join", "dot", "look")      # with one other vector, as COMPARE and MIX
ONE = {"any": "bool", "all": "bool", "first": "u32", "last": "u32", "bits": "u64"}
WIDER = {"u8": "u16", "u16": "u32", "u32": "u64", "i8": "i16", "i16": "i32", "i32": "i64", "f32": "f64"}
NARROW = {v: k for k, v in WIDER.items()}


def wide(w):
    return BITS.get(w) or REALS[w]


def mask(t):
    """The lanes that say yes or no for these."""
    return "vec", {"f32": "u32", "f64": "u64"}.get(t[1], t[1]), t[2]


def gives(t, name, others):
    """The type of `x.name(…)` for a vector of type t, from the types of what it is given. None if those are not known and it hangs on them."""
    _, w, n = t
    if name in COMPARE:
        return mask(t)
    if name in ("low", "high", "join", "order"):
        return "vec", w, {"low": n // 2, "high": n // 2, "join": n * 2}.get(name, len(others))
    if name in ("pick", "look"):
        return next((u for u in others if vec(u)), None)
    if name in ("narrow", "rounded", "whole", "dot"):
        return ("vec", w[0] + "32", n // 4) if name == "dot" else ("vec", NARROW.get(w), n) if name == "narrow" else ("vec", ("f" if name == "rounded" else "i") + w[1:], n)
    if name in NONE:
        return ONE.get(name) or (w[0] + "64" if name == "total" else w)
    return t


def fits(w, n):
    return n > 1 and wide(w) * n in (64, 128, 256, 512)


def pieces(t, size=128):
    """How many registers this takes."""
    return max(1, wide(t[1]) * t[2] // size)


def shuffled(x, y, pick):
    return f"__builtin_shufflevector({x}, {y}, {', '.join(map(str, pick))})"


def helper(g, what, t, to=None):
    """The C function for one of the things that need more than an operator. `to` is what it gives, if that isn't clear."""
    with all_or_none(g.helpers):
        return helper_for(g, what, t, to)


def helper_for(g, what, t, to):
    c, (_, w, n) = g.c(t), t
    name = f"{'some' if what == 'any' else what}_{c}" + (f"_{g.c(to)}" if to else "")      # a proof has an `any` of its own
    if name in g.helpers:
        return name
    g.helpers[name] = ""
    m = g.c(mask(t))
    each = lambda e, r=c: f"{r} r; for (u32 i = 0; i < {n}; i++) r[i] = {e}; return r;"
    down = lambda e: f"{w} r = x[0]; for (u32 i = 1; i < {n}; i++) r = {e}; return r;"
    half = lambda k: shuffled("x", "x", range(k * n // 2, (k + 1) * n // 2))
    U = "u" + str(wide(w))
    hide = "WHOLE_LANES(x) " * (U == "u64" and not real(w))
    ones = f"({m})x" if to and what in ASKS else f"({m})(x != 0)"      # or Clang, which doesn't see the comparison any more, would do one more
    gives, params, fast = c, f"{c} x", ""
    if what == "any":
        gives, plain, fast = "bool", f"for (u32 i = 0; i < {n}; i++) if (x[i]) return 1; return 0;", "return PART_(__builtin_reduce_max(ASKED_(x))) != 0;" if w[0] == "u" else f"return {helper(g, 'any', ('vec', 'u' + w[1:], n))}(({g.c(('vec', 'u' + w[1:], n))})x);"
    elif what == "all":
        gives, plain, fast = "bool", f"for (u32 i = 0; i < {n}; i++) if (!x[i]) return 0; return 1;", f"return !{helper(g, 'any', mask(t))}(({m})(x == 0));"
    elif what in ("first", "last"):                         # and how many there are, if there is none
        up = what == "first"
        gives, plain = "u32", f"for (u32 i = 0; i < {n}; i++) if (x[i]) return i; return {n};" if up else f"u32 r = {n}; for (u32 i = 0; i < {n}; i++) if (x[i]) r = i; return r;"
        at = lambda each: f"m ? (u32)__builtin_ctzll(m) / {each} : {n}" if up else f"m ? (u32)(63 - __builtin_clzll(m)) / {each} : {n}"
        if n * wide(w) > 128:                               # in halves
            h = "vec", w, n // 2
            fast = f"{g.c(h)} a = {half(0)}, b = {half(1)}; " + (f"return {helper(g, 'any', h)}(a) ? {helper(g, what, h)}(a) : {n // 2} + {helper(g, what, h)}(b);" if up else
                                                                 f"return {helper(g, 'any', h)}(b) ? {n // 2} + {helper(g, what, h)}(b) : {helper(g, 'any', h)}(a) ? {helper(g, what, h)}(a) : {n};")
        elif n * wide(w) == 128:                            # four bits of each byte fit one word
            for u in (("vec", "u16", 8), ("vec", "u8", 16), ("vec", "u8", 8)):
                g.c(u)
            fast = f"V8_u16 y; u64 m; V16_u8 z = (V16_u8){ones}; memcpy(&y, &z, 16); V8_u8 s = __builtin_convertvector(y >> 4, V8_u8); memcpy(&m, &s, 8); return {at(64 // n) if not up else f'(u32)(m ? __builtin_ctzll(m) : 64) / {64 // n}'};"
        else:
            fast = f"u64 m = 0; {c} z = ({c}){ones}; memcpy(&m, &z, {n * wide(w) // 8}); return {at(wide(w))};"
    elif what == "bits":                                    # one bit for each lane, the first one lowest
        gives, plain = "u64", f"u64 r = 0; for (u32 i = 0; i < {n}; i++) r |= (u64)(x[i] != 0) << i; return r;"
        b = g.c(("vec", "u8", n)) if fits("u8", n) else None
        if n > 16:                                          # neighbors are added up until each byte has the bits of eight
            q, full = g.c(("vec", "u8", 16)), range(16)
            fast = f"{b} y = __builtin_convertvector({ones}, {b}); const {q} bit = {{{', '.join(str(1 << i % 8) for i in full)}}}; "
            parts = []
            for k in range(n // 16):
                fast += f"{q} a{k} = {shuffled('y', 'y', range(16 * k, 16 * k + 16))} & bit; "
                parts.append(f"a{k}")
            pair = lambda p, q_: f"({shuffled(p, q_, range(0, 32, 2))} + {shuffled(p, q_, range(1, 32, 2))})"
            for turn in range(3):
                now = []
                for k in range(0, max(len(parts), 1), 2):
                    fast += f"{q} b{turn}{k} = {pair(parts[k], parts[min(k + 1, len(parts) - 1)])}; "
                    now.append(f"b{turn}{k}")
                parts = now
            fast += f"u64 r; memcpy(&r, &{parts[0]}, 8); return r{' & 0xffffffff' if n == 32 else ''};"
        elif n == 16:
            h = g.c(("vec", "u8", 8))
            fast = (f"{b} y = __builtin_convertvector({ones}, {b}) & ({b}){{{', '.join(str(1 << i % 8) for i in range(16))}}}; "
                    f"return (u64)__builtin_reduce_add(ASKED_({shuffled('y', 'y', range(8))})) | (u64)__builtin_reduce_add(ASKED_({shuffled('y', 'y', range(8, 16))})) << 8;")
        else:
            fast = f"{m} y = {ones} & ({m}){{{', '.join(str(1 << i) for i in range(n))}}}; return (u64)({U})__builtin_reduce_add(ASKED_(y));"
    elif what == "sum" and real(w):                         # neighbors first, so the order is always this one
        gives, plain = w, f"for (u32 m = {n}; m > 1; m /= 2) for (u32 i = 0; i < m / 2; i++) x[i] = x[2 * i] + x[2 * i + 1]; return x[0];"
        k, last, fast = n, "x", ""
        while k > 2:
            h = f"__typeof__({shuffled(last, last, range(0, k, 2))})"
            fast += f"{h} h{k} = {shuffled(last, last, range(0, k, 2))} + {shuffled(last, last, range(1, k, 2))}; "
            k, last = k // 2, f"h{k}"
        fast += f"return {last}[0] + {last}[1];"
    elif what == "sum":
        gives, plain = w, f"{U} r = 0; for (u32 i = 0; i < {n}; i++) r = ({U})(r + ({U})x[i]); return ({w})r;"
        fast = f"{hide}return __builtin_reduce_add(ASKED_(x));"
    elif what == "total":                                   # with room for all of them
        to_, sum_ = (w[0] + "64", w[0] + ("32" if BITS[w] < 32 else "64"))
        gives, plain = to_, f"{to_} r = 0; for (u32 i = 0; i < {n}; i++) r += x[i]; return r;"
        fast = f"typedef {sum_} W __attribute__((vector_size({n * BITS[sum_] // 8}))); return __builtin_reduce_add(ASKED_(__builtin_convertvector(x, W)));" if U != "u64" else f"return {helper(g, 'sum', t)}(x);"
    elif what in ("least", "most"):
        op = "min" if what == "least" else "max"
        gives, plain, fast = w, down(f"{op}_{w}(r, x[i])"), f"return __builtin_reduce_{op}{'imum(SIDE_(x))' if real(w) else '(ASKED_(x))'};"
    elif what in ("min", "max"):
        params, plain, fast = f"{c} x, {c} y", each(f"{what}_{w}(x[i], y[i])"), f"return __builtin_elementwise_{what}imum(SIDE_(x), SIDE_(y));" if real(w) else f"return __builtin_elementwise_{what}(x, y);"
    elif what in ("plus", "minus", "times") and not real(w):      # for 64 bits see `whole_` in rt.h
        op, u = next(o for o, x in SUMS.items() if x == what), g.c(("vec", U, n))
        params, plain = f"{c} x, {c} y", each(f"({w})(({'u32' if wide(w) < 64 else 'u64'})x[i] {op} ({'u32' if wide(w) < 64 else 'u64'})y[i])")
        hide += hide.replace("(x)", "(y)")
        fast = f"{hide}return {'ADDED_' * (what != 'times')}(({c})(({u})x {op} ({u})y));"
        fast = product(g, U, n, hide, fast, to) if what == "times" else fast
    elif what in SUMS.values():
        params, plain, fast = f"{c} x, {c} y", each(f"{what}_{w}(x[i], y[i])"), f"return {'UNSEEN_(x)' if what == 'over' else 'x'} {next(o for o, x in SUMS.items() if x == what)} y;"      # 0 / 0: see rt.h
    elif what == "fused":
        params, plain, fast = f"{c} x, {c} y, {c} z", each(f"fused_{w}(x[i], y[i], z[i])"), "return FOUND_(__builtin_elementwise_fma(x, y, z));"
    elif what in ONCE:                                      # the smallest number with a sign stays what it is
        plain, fast = each(f"{what}_{w}(x[i])" if real(w) else f"x[i] < 0 ? ({w})-({U})x[i] : x[i]"), f"return __builtin_elementwise_{ONCE[what]}(x);"
    elif what in ("ones", "reverse_bits", "reverse_bytes"):
        from special import word_text
        if f"{what}_{w}" not in g.helpers:
            g.helpers[f"{what}_{w}"] = word_text(g, what, w)
        size, bytes_ = BITS[w] // 8, g.c(("vec", "u8", n * BITS[w] // 8))
        plain = each(f"({w}){what}_{w}(x[i])")
        fast = (f"return ({c})__builtin_shufflevector(({bytes_})x, ({bytes_})x, {', '.join(str(i ^ size - 1) for i in range(n * size))});" if what == "reverse_bytes" else
                f"return __builtin_elementwise_{'popcount' if what == 'ones' else 'bitreverse'}(x);")
    elif what in ("add_sat", "sub_sat"):
        op, top, low = what[:3], f"({w})(({U})~({U})0 >> {int(w[0] == 'i')})", f"({U})1 << {BITS[w] - 1}" if w[0] == "i" else "0"
        over = {"addu": top, "subu": low, "addi": f"y[i] > 0 ? {top} : ({w})({low})", "subi": f"y[i] < 0 ? {top} : ({w})({low})"}[op + w[0]]
        params, plain = f"{c} x, {c} y", f"{c} r; for (u32 i = 0; i < {n}; i++) {{ {w} v; r[i] = __builtin_{op}_overflow(x[i], y[i], &v) ? {over} : v; }} return r;"
        fast = f"{hide}{hide.replace('(x)', '(y)')}return ADDED_(__builtin_elementwise_{what}(x, y));"
    elif what == "avg":                                     # half of the sum and one more, with room for all of it
        params, plain, fast = f"{c} x, {c} y", each(f"({w})((x[i] >> 1) + (y[i] >> 1) + ((x[i] | y[i]) & 1))"), f"y = ONE_OF_(y); " + (f"return {helper(g, 'minus', t)}(x | y, (x ^ y) >> 1);" if hide else "return (x | y) - (SHIFTED_(x ^ y) >> 1);")
    elif what == "pick":
        x, y, v = g.c(to), g.c(mask(to)), to[1]
        gives, params, fast = x, f"{c} x, {x} y, {x} z", f"{y} m = ONE_OF_(({y})x); return ({x})((m & ({y})y) | (~m & ({y})z));"
        both = lambda a, b: f"({U})(({U})x[i] & {a} | ~({U})x[i] & {b})"
        plain = each(f"({v}){both(f'({U})y[i]', f'({U})z[i]')}", x)
        if real(v):                                         # CBMC takes a cast of such a vector for one of numbers, as in `recast`. And nobody knows the bits of a NaN, as in `any_nan`
            some = " ".join(f"if ({a}.f != {a}.f) {a}.f = some_nan_{v}();" for a in "ab")
            plain = (f"{x} r; for (u32 i = 0; i < {n}; i++) {{ union {{ {v} f; {U} w; }} a, b; a.f = y[i]; b.f = z[i];\n#ifdef PROVE\n    {some}\n#endif\n"
                     f"    a.w = {both('a.w', 'b.w')}; r[i] = a.f; }} return r;")
    elif what in ("left", "right"):                         # all by the same number. The prover misreads C's own operator for that
        u = g.c(("vec", "u" + w[1:], n))
        params, plain = f"{c} x, u32 k", each(f"({w})(({U})x[i] << k)" if what == "left" else "x[i] >> k")
        fast = f"{hide}{u} r = SHIFTED_(({u})x) << ({U})k; return ({c})(__builtin_constant_p(k) ? r : SHIFTED_(r));" if what == "left" else f"{c} r = SHIFTED_(x) >> ({w})k; return __builtin_constant_p(k) ? r : SHIFTED_(r);"
    elif what in ("shl", "shr"):                            # each by as much as the other one says
        op, much = ("<<", "0") if what == "shl" else (">>", f"x[i] < 0 ? ({w})-1 : ({w})0" if w[0] == "i" else "0")
        params, plain = f"{c} x, {c} y", each(f"({U})y[i] >= {BITS[w]} ? {much} : ({w})(" + (f"(u64)({U})x[i]" if what == "shl" else "x[i]") + f" {op} ({U})y[i])")
        u = g.c(("vec", "u" + w[1:], n))
        fast = (f"{hide}{u} s = ({u})y; return ({c})(SHIFTED_(SHIFTED_(({u})x) << (s & {BITS[w] - 1})) & ONE_OF_(({u})(s < {BITS[w]})));" if what == "shl" else f"{u} s = ({u})y; return ({c})(SHIFTED_(SHIFTED_(({u})x) >> (s & {BITS[w] - 1})) & ONE_OF_(({u})(s < {BITS[w]})));" if w[0] == "u"
                else f"{u} s = ({u})y; s = (({u})(s < {BITS[w]}) & ONE_OF_(s)) | (({u})(s >= {BITS[w]}) & {BITS[w] - 1}); return SHIFTED_(SHIFTED_(x) >> ({c})s);")
    elif what == "cast":                                    # each lane as another word, one that has room for it, or without its upper half
        d, v = g.c(to), to[1]
        gives, plain, fast = d, each(f"({v})x[i]", d), f"return __builtin_convertvector(x, {d});"
    elif what == "whole":                                   # cut to a whole number. NaN is 0, and what is too large is the largest
        d, v = g.c(to), to[1]
        top = "2147483648.0f" if w == "f32" else "9223372036854775808.0"
        gives, plain = d, each(f"x[i] != x[i] ? 0 : x[i] >= {top} ? ({v})(~0ull >> {65 - wide(w)}) : x[i] < -{top} ? ({v})(1ull << {wide(w) - 1}) : ({v})x[i]", d)
        if wide(w) * n in (64, 128):
            how = f"{n}{'s' if w == 'f32' else 'd'}"
            fast = f"\n#ifdef __aarch64__\n{d} r; __asm__(\"fcvtzs %0.{how}, %1.{how}\" : \"=w\"(r) : \"w\"(x)); return r;\n#else\n{plain}\n#endif\n"
        else:
            h, k = helper(g, "whole", ("vec", w, n // 2), ("vec", v, n // 2)), n // 2
            fast = f"{g.c(('vec', v, k))} a = {h}({half(0)}), b = {h}({half(1)}); return {shuffled('a', 'b', range(n))};"
    elif what == "look":                                    # a table: which of its lanes, and 0 for those it doesn't have
        i, k = g.c(to), to[2]
        gives, params, plain = i, f"{c} x, {i} y", f"{i} r; for (u32 i = 0; i < {k}; i++) r[i] = y[i] < {n} ? x[y[i]] : 0; return r;"
        q = g.c(("vec", "u8", 16))
        if k > 16:
            h = "vec", "u8", k // 2
            f = helper(g, "look", t, h)
            fast = f"{g.c(h)} a = {f}(x, {shuffled('y', 'y', range(k // 2))}), b = {f}(x, {shuffled('y', 'y', range(k // 2, k))}); return {shuffled('a', 'b', range(k))};"
        elif n == 8 or n > 64:
            fast = plain
        else:
            r = n // 16
            regs = ", ".join(f"(Q8)({shuffled('x', 'x', range(16 * j, 16 * j + 16)) if r > 1 else 'x'})" for j in range(r))
            one = "q" if k == 16 else ""
            fast = (f"\n#if defined __aarch64__ && __has_builtin(__builtin_neon_vqtbl{r}{one}_v)\n    typedef __attribute__((neon_vector_type(16))) signed char Q8; typedef __attribute__((neon_vector_type({k}))) signed char K8;\n"
                    f"    K8 r = (K8)__builtin_neon_vqtbl{r}{one}_v({regs}, (K8)y, {48 if k == 16 else 16}); return ({i}){'FOUND_(r)' if r == 2 else 'r'};\n#else\n    {plain}\n#endif\n")
    elif what == "dot":                                     # four neighbors of each, multiplied and added up
        d, s = g.c(to), to[1]
        gives, params = d, f"{c} x, {c} y"
        plain = f"{d} r; for (u32 i = 0; i < {n // 4}; i++) r[i] = " + " + ".join(f"({s})x[4 * i + {k}] * y[4 * i + {k}]" for k in range(4)) + "; return r;"
        if n > 16:
            h, k = helper(g, "dot", ("vec", w, n // 2), ("vec", s, n // 8)), n // 8
            fast = f"{g.c(('vec', s, k))} a = {h}({half(0)}, {half(0).replace('(x, x', '(y, y')}), b = {h}({half(1)}, {half(1).replace('(x, x', '(y, y')}); return {shuffled('a', 'b', range(n // 4))};"
        else:
            how, by = ("4s", "16b") if n == 16 else ("2s", "8b")
            fast = f"\n#ifdef __ARM_FEATURE_DOTPROD\n    {d} r = {{0}}; __asm__(\"{'u' if w == 'u8' else 's'}dot %0.{how}, %1.{by}, %2.{by}\" : \"+w\"(r) : \"w\"(x), \"w\"(y)); return r;\n#else\n    {plain}\n#endif\n"
    elif what == "short":                                   # the lanes from a piece, and 0 where it has no more
        a, size = g.at(w), n * wide(w) // 8
        params, plain = f"const {a} *p, u64 n", f"{c} r; for (u32 i = 0; i < {n}; i++) r[i] = i < n ? p[i] : 0; return r;"
        # Only whole units of 16 bytes are read, and only those in which some of the piece lies. No page ends inside of one, and no memory tag of Arm, so nothing can
        # object to it. C has no words for that, so it is done in assembly, and what doesn't belong to the piece is dropped before anybody sees it.
        k, some, one = max(1, size // 16), min(size, 16), g.c(("vec", w, min(n, 128 // wide(w))))
        at = ["first", *(f"first + {16 * j} < last ? first + {16 * j} : last" for j in range(1, k)), "last"]
        L = [f'Q8 u{j}; __asm__("ldr %q0, [%1]" : "=w"(u{j}) : "r"({x}) : "memory");' for j, x in enumerate(at)]
        for j in range(k):                                  # which byte goes where. One that the piece doesn't have is looked for at 255, and there `tbl` finds a 0
            L.append(f"I8 i{j} = up + (u8)((u64)p & 15) | (I8)(up >= (I8){{}} + (u8)(many > {16 * j} ? many - {16 * j} : 0));")
            L.append(f"{one} r{j} = FOUND_(({one})__builtin_neon_vqtbl2{'q' * (size > 8)}_v(u{j}, u{j + 1}, (K8)i{j}, {48 if size > 8 else 16}));")
        fast = (f"{c} r; if (n >= {n}) {{ READ_(r, p); return r; }}\n    if (!n) return ({c}){{}};\n#if defined __aarch64__ && __has_builtin(__builtin_neon_vqtbl2q_v) && !defined ALL_SEEN\n"
                f"    typedef __attribute__((neon_vector_type(16))) signed char Q8; typedef __attribute__((neon_vector_type({some}))) signed char K8; typedef u8 I8 __attribute__((vector_size({some})));\n"
                f"    const I8 up = {{{', '.join(map(str, range(some)))}}}; const u64 many = n * sizeof({a}), first = (u64)p & ~15ull, last = ((u64)p + many - 1) & ~15ull;\n    "
                + "\n    ".join(L) + f"\n    {joined(g, w, k) if k > 1 else 'r = r0;'} return r;\n#endif\n    r = ({c}){{}}; memcpy(&r, p, n * sizeof({a})); return UNSEEN_(r);")
    if x := x86.lanes(g, what, t, to, name):
        fast = f"\n#if defined __x86_64__ && ({x[0]})\n    {x[1]}\n#else\n{fast}\n#endif\n"
    text = lambda x: f"static {'INLINE' if what == 'times' else 'inline'} {gives} {name}({params}) {{ {x} }}"      # what is asked in a product is answered where it stands
    new = [f" || !__has_builtin({b})" for b in NEW if f"{b}(" in fast]
    g.helpers[name] = text(plain) if fast == plain else f"#if defined PROVE || defined PLAIN{''.join(new)}\n{text(plain)}\n#else\n{text(fast)}\n#endif"
    g.helpers[name] = g.helpers.pop(name)
    return name


def product(g, u, n, hide, seen, was):
    """The C of a product of lanes. `hide` is for 64 bits, see `whole_` in rt.h. If C must not see two factors, ONE_FACTOR there, each register is multiplied by itself, and one of the two is hidden: a known one only if both are. If both
    were made larger, from `was`, Arm has an instruction for that. It isn't the product which C looks at, so it may see what goes into that."""
    k, half = max(1, n * wide(u) // 128), wide(u) // 2
    v, last = g.c(("vec", u, n // k)), f"#if ONE_FACTOR\n    {hide}TIMES_({g.c(('vec', u, n // k))}, x, y) return x;\n#else\n    {seen}\n#endif\n"
    if was and n * 2 * half >= 128:                         # of 64 bits C must not see both up to 22, see `whole_`
        long = f"LONG_({v}, {g.c(('vec', was[1], n // k))}, {(48 if was[1][0] == 'u' else 32) + (half // 8).bit_length()}, x, y) return x;"
        return f"\n#if {'HALVES' if half == 32 else 'ONE_FACTOR && defined __aarch64__'}\n    {long}\n#el{last[1:]}"
    return "\n" + last


def joined(g, w, k):
    """C that puts registers r0, r1, ... together into r."""
    n, names, L = 128 // wide(w), [f"r{j}" for j in range(k)], []
    while len(names) > 1:
        n *= 2
        t, now = g.c(("vec", w, n)), []
        for a, b in zip(names[::2], names[1::2]):
            x = "r" if len(names) == 2 else f"{a}{b}"
            L.append(f"{'' if x == 'r' else t + ' '}{x} = {shuffled(a, b, range(n))};")
            now.append(x)
        names = now
    return " ".join(L)


class Lanes:
    """The part of a function body that is about them."""

    def make(self, t, args, at):
        """All lanes the same, or each its own: `u8x16(7)`, `u8x16(text[i..+16])`. Or those of another vector as larger words, or a piece that may be shorter."""
        _, w, n = t
        c, x = self.g.c(t), args[0]
        hidden = lambda v, y: v if self.is_constant(v) or y[0] == "at" and vec(self.what_type(y[2])) else spread(w, v)      # one lane of other lanes is nothing that comes from memory: see READ_ in rt.h
        same = lambda v, was=None: self.larger(t, was, f"(({c}){{{', '.join([v if self.is_constant(v) else self.hold(w, hidden(v, x))] * n)}}})")
        if len(args) == 2:
            if self.const(args[1]) != 0:
                self.fail(at, "what stands where the piece has no more elements is 0")
            p = self.place(x)
            self.of_these(t, p, at)
            return t, self.shorter(t, p, at)
        if self.loose(x) and x[0] != "str":
            return t, same(self.value(x, w))
        if x[0] == "list":
            if len(x[2]) != n:
                self.fail(at, f"{say(t)} has {n} lanes, not {len(x[2])}")
            got = self.together([lambda y=y: (w, self.value(y, w)) for y in x[2]])
            return t, self.larger(t, None, f"(({c}){{{', '.join(hidden(v, y) for (_, v, _), y in zip(got, x[2]))}}})")
        from_ = self.what_type(x)
        if vec(from_):
            return t, self.grown_lanes(t, from_, self.expr(x)[1], at)
        if number(from_):
            made = x[0] == "call" and x[2] == ("name", x[2][1], w) and w not in self.g.decls and len(x[3]) == 1 and self.what_type(x[3][0])
            return t, same(self.value(x, w), made)
        p = self.place(x)
        self.of_these(t, p, at)
        return t, self.loaded(t, p, at)

    def of_these(self, t, p, at):
        if not isinstance(p.t, tuple) or p.t[0] not in ("array", "loan", "list") or p.t[1] != t[1]:
            self.fail(at, f"{say(t)} is made of one {t[1]} or of {t[2]} that lie side by side, not of {say(p.t)}")

    def grown_lanes(self, t, have, c, at):
        """Each lane as a larger word."""
        w = have[1]
        while w in WIDER and w != t[1]:
            w = WIDER[w]
        if have[2] != t[2] or w != t[1] and not (have[1][0] == "u" and t[1][0] == "i" and BITS[t[1]] > BITS[have[1]]) or have == t:
            less, alike = wide(have[1]) > wide(t[1]), wide(have[1]) == wide(t[1]) and real(have[1]) != real(t[1])
            how = "`x.narrow()` gives the nearest smaller float in each" if less and real(t[1]) else "`x.narrow()` gives the lower half of each" if less else (
                f"The same numbers are `x.{'rounded()`' if real(t[1]) else 'whole()`' + ', as i%d' % wide(t[1]) * (t[1][0] == 'u')}, and the same bits `x as {say(t)}`" if alike else f"The same bytes in other lanes are `x as {say(t)}`")
            self.fail(at, f"{say(have)} has no {'smaller' if less else 'larger'} lanes like those of {say(t)}. {how}" if have[2] == t[2] and (less or alike) else f"{say(have)} has no larger lanes like those of {say(t)}. The same bytes in other lanes are `x as {say(t)}`")
        return self.larger(t, have[1], f"{helper(self.g, 'cast', have, t)}({c})")

    def larger(self, t, was, c):
        """This C makes lanes. Were they half as large before? Two such vectors have a product of their own. The same C may have said something else in a trial, so each time it is asked anew."""
        self.half_as_large.pop(c, None)
        if was and word(was) and was != "bool" and 2 * wide(was) == wide(t[1]):
            self.half_as_large[c] = "vec", was, t[2]
        return c

    def stands_for(self, x, c):
        """This name stands for that, and never changes. A `let` with an `else` stands for one of two things, so nothing more is known of it."""
        self.fixed.add(x)
        self.half_as_large.pop(x, None)
        self.yes_or_no.discard(x)
        if c in self.half_as_large:
            self.half_as_large[x] = self.half_as_large[c]
        if c in self.yes_or_no:
            self.yes_or_no.add(x)

    def loaded(self, t, p, at):
        base, size = self.elements(p, at)
        self.long(size, t[2], at)
        r = self.fresh()
        self.put(f"{self.g.c(t)} {r}; READ_({r}, {base});")
        self.fixed.add(r)
        return r

    def shorter(self, t, p, at):
        base, size = self.elements(p, at)
        return self.hold(t, f"{helper(self.g, 'short', t)}({base}, {size})")

    def long(self, size, n, at):
        from body import COPY
        self.put(f"if ({self.unheard(f'{size} != {n}')}) {f'goto {self.orelse}' if self.orelse else self.stop(COPY, at)};")

    def lay(self, p, t, v, at):
        """Put all lanes into a piece of an array."""
        if p.t[1] != t[1]:
            self.fail(at, f"{say(t)} does not fit into {say(p.t)}")
        base, size = self.elements(p, at)
        self.long(size, t[2], at)
        self.laid(p, t, v if self.settled(v) else self.hold(t, v), base)

    def laid(self, p, t, v, base):
        self.put(f"WRITE_({base}, {v});")

    def lane(self, p, k, at):
        if k is None or not 0 <= k < p.t[2]:
            self.fail(at, f"which lane of {say(p.t)} has to be a number that is known now, below {p.t[2]}")
        from body import Name
        q = Name(p.t[1], f"{p.c}[{k}]", "let")
        q.lane = True
        return q

    def instead_of(self, had, t):
        """What to write for a view that there isn't: a vector is made from elements, and only then seen as another one."""
        if vec(t) and isinstance(had, tuple) and had[0] in ("array", "loan", "list") and word(had[1]) and not (have := self.g.size(t)) % (one := self.g.size(had[1])):
            first = f"{had[1]}x{have // one}"
            if first in TYPES:
                return f". It is made from elements: `{first}(xs[from..+{have // one}]){f' as {say(t)}' * (first != say(t))}`"
        if vec(had) and word(t) and f"{t}x{self.g.size(had) // self.g.size(t)}" in TYPES:
            return f". One lane is: `(x as {t}x{self.g.size(had) // self.g.size(t)})[0]`"
        return ". Vectors are seen as others with as many bytes" if vec(had) else ""

    def recast(self, p, t, at):
        from body import Name
        if not vec(p.t) or not vec(t) or self.g.size(p.t) != self.g.size(t):
            self.fail(at, f"{say(p.t)} cannot be seen as {say(t)}{self.instead_of(p.t, t)}")
        if self.g.with_reals(p.t) and t != p.t:
            self.g.made.get(self.g.cname(self.d), {})["bytes"] = True       # as in `p_as`
        to, name = self.g.c(t), f"as_{self.g.c(p.t)}_{self.g.c(t)}"         # the same bits. CBMC takes such a cast for one of numbers
        if name not in self.g.helpers:
            self.g.helpers[name] = (f"#ifdef PROVE\nstatic inline {to} {name}({self.g.c(p.t)} x) {{ union {{ {self.g.c(p.t)} x; {to} y; }} u; u.x = x; return u.y; }}\n"
                                    f"#else\n#define {name}(x) (({to})(x))\n#endif")
        return Name(t, f"{name}({p.c})", "let")

    def both(self, op, t, x, t2, y, at):
        if t != t2:
            one = t if vec(t) else t2
            self.fail(at, f"{say(t)} and {say(t2)} do not go together" + ("" if vec(t) and vec(t2) else f". For the same number in each lane write {say(one)}(...)"))
        if op in COMPARE.values():
            self.fail(at, f"that is one answer for each lane: x.{next(k for k, v in COMPARE.items() if v == op)}(y)")
        if real(t[1]):
            return (t, f"{helper(self.g, SUMS[op], t)}({x}, {y})") if op in SUMS else self.fail(at, f"{op} takes words, not {t[1]}")
        if op in ("+", "-", "*"):
            self.fail(at, f"lanes drop what does not fit, so write {op}%")
        if op[0] not in "+-*&|^":
            self.fail(at, f"lanes have no {op}")
        if op == "*%" or op in ("+%", "-%") and wide(t[1]) == 64:
            was = self.half_as_large.get(x) if op == "*%" and self.half_as_large.get(x) == self.half_as_large.get(y) else None
            return t, f"{helper(self.g, SUMS[op[0]], t, was)}({x}, {y})"
        both = x in self.yes_or_no and y in self.yes_or_no
        y = f"ONE_OF_({y})" if op in ("&", "|") else y      # see rt.h
        if t[1][0] == "i":                                  # C may do what it likes if one with a sign doesn't fit
            u = self.g.c(("vec", "u" + t[1][1:], t[2]))
            return t, f"{'ADDED_' * (op[0] in '+-')}(({self.g.c(t)})(({u}){x} {op[0]} ({u}){y}))"
        c = f"{'ADDED_' * (op[0] in '+-')}({x} {op[0]} {y})"
        (self.yes_or_no.add if both and op in "&|^" else self.yes_or_no.discard)(c)      # asked anew each time, as in `larger`
        return t, c

    def shifted(self, op, t, x, b, t2, y, at):
        if real(t[1]):
            self.fail(at, f"{op} takes words, not {t[1]}")
        if op == "<<":
            self.fail(at, "lanes drop what does not fit, so write <<%")
        n = self.const(b)
        if n is None and t2 == t:
            return t, f"{helper(self.g, 'shl' if op == '<<%' else 'shr', t)}({x}, {y})"
        if n is None or not 0 <= n < BITS[t[1]]:
            self.fail(at, f"lanes move by a number that is known now, below {BITS[t[1]]}, or each by a lane of its own")
        u = self.g.c(("vec", "u" + t[1][1:], t[2]))
        return t, f"{helper(self.g, 'left' if op == '<<%' else 'right', t)}({x}, {n})"

    def lanewise(self, name, t, args, want, at):
        """`min(x, y)` and what else there is for one number, for each lane."""
        w = t[1]
        if name in LANED and w[0] != "u":
            self.fail(at, f"{name} takes words without a sign, not {say(t)}")
        if name not in ("min", "max", *LANED) and not real(w) and not (name == "abs" and w[0] == "i"):
            self.fail(at, f"{name} takes floats, not {say(t)}")
        cs = [c for _, c, _ in self.together([lambda x=x: (t, self.value(x, t)) for x in args])]
        return t, f"{helper(self.g, name, t)}({', '.join(cs)})"

    def method(self, t, x, name, args, at):
        _, w, n = t
        g, c = self.g, self.g.c(t)
        need = 1 if name in (*COMPARE, *MIX, *OTHER) else 2 if name == "pick" else 0 if name in NONE else None if name != "order" else len(args)
        if need is None:
            self.fail(at, f"{say(t)} has {', '.join([*COMPARE, *MIX])}, pick, order, low, high, join, narrow, look, dot, avg, add_sat, sub_sat, any, all, first, last, bits, sum, total, least, most, rounded and whole, and not {name}")
        if len(args) != need:
            self.fail(at, f"{name} takes {['nothing', 'one other vector', 'what to take where the lanes are ones, and what elsewhere'][need]}")
        if real(w) and (name in ASKS or name in ("pick", "total", "add_sat", "sub_sat", "avg", "dot", "look", "rounded")) or word(w) and name == "whole":
            self.fail(at, f"{say(t)} has no {name}, that is for {'floats' if name == 'whole' else 'words'}")
        if args:
            x = x if self.settled(x) else self.hold(t, x)
        if name in COMPARE:
            y = self.value(args[0], t)
            by = COMPARE[name]
            asks = ordered(by, f"({x})", f"({y})") if real(w) and by[0] in "<>" else f"({x} {by} {y})"
            self.yes_or_no.add(c := f"(({g.c(mask(t))}){'COMPARED_' if real(w) else 'CHOICE_'}({asks}))")
            return mask(t), c
        if name in MIX:
            y, first = self.value(args[0], t), name.startswith("odd")
            pick = [i for k in range(0, n, 2) for i in (k + first, n + k + first)] if "pairs" in name else [i + first for i in range(0, 2 * n, 2)]
            return t, shuffled(x, y, pick)
        if name in ("low", "high", "join"):
            to = "vec", w, n * 2 if name == "join" else n // 2
            if not fits(w, to[2]):
                self.fail(at, f"there are no vectors with {to[2]} lanes of {w}")
            g.c(to)
            x = x if self.settled(x) else self.hold(t, x)
            return to, shuffled(x, self.value(args[0], t) if name == "join" else x, range(2 * n) if name == "join" else range(n // 2) if name == "low" else range(n // 2, n))
        if name == "order":
            picks = [self.const(a) for a in args]
            if any(k is None or not 0 <= k < n for k in picks) or not fits(w, len(picks)):
                self.fail(at, f"order takes the numbers of lanes below {n}, known now, and as many as a vector can have")
            g.c(("vec", w, len(picks)))
            return ("vec", w, len(picks)), shuffled(x, x, picks)
        if name in ("add_sat", "sub_sat", "avg"):
            if name == "avg" and w[0] != "u":
                self.fail(at, "avg takes words without a sign")
            return t, f"{helper(g, name, t)}({x}, {self.value(args[0], t)})"
        if name == "pick":
            (to, y, _), (t2, z, _) = self.together([lambda: self.expr(args[0]), lambda: self.expr(args[1])])
            if to != t2 or not vec(to) or (mask(to)[1][1:], to[2]) != (w[1:], n):
                self.fail(at, f"lanes of {say(t)} pick between two vectors with lanes of the same size, not between {say(to)} and {say(t2)}")
            return to, f"{helper(g, 'pick', t, to)}({x}, {y}, {z})"
        if name == "narrow":                                # the lower half of each lane, or the nearest float
            if w not in NARROW or not fits(NARROW[w], n):
                self.fail(at, f"{say(t)} has no smaller lanes")
            to = "vec", NARROW[w], n
            return to, f"{helper(g, 'cast', t, to)}({x})"
        if name in ("rounded", "whole"):                    # as floats, and as whole numbers
            if wide(w) < 32:
                self.fail(at, f"floats have 32 bits or 64, so make the lanes larger first")
            to = "vec", ("f" if name == "rounded" else "i") + w[1:], n
            return to, f"{helper(g, 'cast' if name == 'rounded' else 'whole', t, to)}({x})"
        if name == "dot":
            if wide(w) != 8:
                self.fail(at, "dot takes bytes")
            to = "vec", w[0] + "32", n // 4
            if not fits(*to[1:]):
                self.fail(at, "dot takes at least eight bytes")
            return to, f"{helper(g, 'dot', t, to)}({x}, {self.value(args[0], t)})"
        if name == "look":
            to, y = self.expr(args[0])
            if w != "u8" or n < 16 or not vec(to) or to[1] != "u8":
                self.fail(at, "a table has at least 16 bytes, and look takes the numbers of some of them, as bytes")
            return to, f"{helper(g, 'look', t, to)}({x}, {y})"
        if name == "total" and BITS[w] == 64:
            self.fail(at, "no word has room for that: `sum` drops what does not fit")
        return gives(t, name, ()), f"{helper(g, name, t, t if name in ('bits', 'first', 'last') and x in self.yes_or_no else None)}({x})"
