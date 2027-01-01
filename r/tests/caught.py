"""Programs that were compiled wrongly once, each found by somebody who looked for that. python3 -B tests/caught.py [NAME …]

tests/caught has them. Each is built as it stands, once more without its blocks, and as C that somebody else compiles, and all three have to do the same. Whether a block ships doesn't matter here: that it is refused is one way to be right."""
import ctypes
import math
import mmap
import os
import random
import re
import resource
import struct
import subprocess as sp
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.append(str(HERE.parent))
from joins import NO_SLP  # noqa: E402
LASER = HERE.parent / "laser.py"
u8, u16, u32, u64, length = ctypes.c_uint8, ctypes.c_uint16, ctypes.c_uint32, ctypes.c_uint64, ctypes.c_size_t      # the last one is what a door takes for a length


def b(*xs):
    return (u8 * len(xs))(*xs), length(len(xs))


def reals(kind, *xs):
    return (kind * len(xs))(*xs), length(len(xs))


def whole(*xs):
    return (ctypes.c_int32 * len(xs))(*xs), length(len(xs))


def filled(f, kind, xs):
    """What it wrote into as many places, each value once."""
    out = (kind * len(xs[0]))()
    f(*xs, out, length(len(out)))
    return sorted(set(out))


def truth(f, *a):
    f.restype = ctypes.c_bool
    return f(*a)


def big(f, *a, kind=u64):
    f.restype = kind
    return f(*a)


MASKED = (5, 1 << 32, 1 << 40, 0x923456789abcdef0)          # above their lower half, 48 bits of these count


def multiplied(f, n, k):
    """Where does this not give each number times the lower 48 bits of `k`?"""
    xs, out = [7, 9, 0x123456789abcdef, 1 << 63][:n], (u64 * n)()
    f(*reals(u64, *xs), u64(k), out, length(n))
    return [i for i in range(n) if out[i] != xs[i] * (k & 0xffffffffffff) % (1 << 64)]


def mix(x, again=0):
    """What the functions with that name do in upper_half_….lsr."""
    w = (1 << 64) - 1
    y = (x ^ x << 13 & w) + (x >> 7 ^ x << 17 & w) & w
    z = (y ^ y << 5 & w) + (y >> 9 ^ y << 31 & w) & w
    return (z ^ z << 13 & w) + (z >> 7 ^ z << 17 & w) & w if again else z


def words(f, k, n=2):
    """What `f` makes of the numbers 54 and 84, or of nothing."""
    out = (u64 * n)(54, 84)
    f(u64(k), out, length(n))
    return [*out]


def low(k, *how):
    """The same by Python. `how` says what becomes of a word and of the lower 48 bits of `k`."""
    return [f(s, k & 0xffffffffffff) % (1 << 64) for f, s in zip(how, (54, 84))]


def by_proof(f, how):
    """For how many turns is what a proved loop gives another number than here?"""
    out = []
    for n in range(5, 40):
        want, ms, two = 0, [MASKED[i * 7 % 4] + i for i in range(n)], (lambda x, m, k: x * m) if how == "products" else lambda x, m, k: x + k * m
        for i, m in enumerate(ms):
            want ^= (two(mix(i, 1), m & 0xffffffffffff, 3) ^ two(mix(i + 1, 1), m & 0xffffffffffff, 5)) & (1 << 64) - 1
        out += [n] * (big(f, *reals(u64, *ms), *reals(u64, *range(n + 4))) != want)
    return out


def taken_off(f, n, k):
    """Is it the sum of 1 to `n`, less the lower 48 bits of `k` for each?"""
    return big(f, *reals(u32, *range(1, n + 1)), u64(k)) == (n * (n + 1) // 2 - n * (k & 0xffffffffffff)) % (1 << 64)


def looked_up(l):
    """Which lanes of the four are wrong? The tables have 1 to 64, and a place that isn't there gives 0."""
    at = lambda table, i: table[i] if i < 32 else 0
    xs, one, two = [*range(1, 65)], [*range(1, 33)], [*range(33, 65)]
    even = lambda a, b: a[::2] + b[::2]
    same, i, j = [255, 0, 16] + [0] * 13, [0, 40, 16, 32, 63, 5, 1, 2] + [0] * 8, [0, 1, 16, 31, 30, 5, 1, 2] + [0] * 8
    p, q, r = 33, 63, 40
    k, m = [p, q, r, 3, 17, p, q, r] + [0] * 8, [0, 1, 16, 20, 30, 24, 1, 2] + [0] * 8
    want = {"second": even([at(one, x) for x in same], [at(xs[1:33], x) for x in same]), "first": even([at(one, x) for x in i], [at(two, x) for x in j]), "first_from_outside": even([at(one, x) for x in k], [at(two, x) for x in m]),
            "of_a_short_one": ([2, 4] + [0] * 30) * 2}
    bad = []
    for f, lanes in want.items():
        out = (u8 * len(lanes))()
        getattr(l, f)(*b(*xs), *[u8(x) for x in (p, q, r)] * (f == "first_from_outside"), out, length(len(lanes)))
        bad += [(f, n) for n, x in enumerate(lanes) if out[n] != x]
    return bad


def minus_nothing(l):
    """What doesn't give -0, or -inf where that is divided by, though nothing is left?"""
    d, f = ctypes.c_double, ctypes.c_float
    minus = lambda x: x == 0 and math.copysign(1, x) == -1
    for name, kind in ("minus", d), ("minus_small", f), ("over", d), ("by_minus_one", d):
        getattr(l, name).restype = kind
    out, xs = (d * 5)(), (d * 5)(1, 1, 1, 1, 1)
    l.in_a_loop(xs, ctypes.c_size_t(5), out, ctypes.c_size_t(5))
    return [n for n, ok in (("minus", minus(l.minus(d(1), d(1), d(-1)))), ("minus_small", minus(l.minus_small(f(1), f(1), f(-1)))), ("over", minus(l.over(d(1), d(1), d(-1), d(1)))),
                            ("by_minus_one", minus(l.by_minus_one(d(1), d(1), d(-1)))), ("in_a_loop", list(out) == [-math.inf] * 5)) if not ok]


def no_minus(l):
    """What gives -0 where 0 comes out? Each gets -0 and 1."""
    d, f = ctypes.c_double, ctypes.c_float
    minus, bad = lambda x: x == 0 and math.copysign(1, x) == -1, []
    for name, kind in ("one", f), ("least", d), ("of_what_has_no_sign", d):
        getattr(l, name).restype = kind
        bad += [name] * minus(getattr(l, name)(kind(-0.0), kind(1)))
    for name, n, more in ("lanes", 4, 0), ("turns", 40, 1):
        x, y, out = (f * n)(*[-0.0] * n), (f * n)(*[1] * n), (f * n)(*[5] * n)
        getattr(l, name)(*(z for a in (x, y, out) for z in (a, *[ctypes.c_size_t(n)] * more)))
        bad += [name] * (any(map(minus, out)) or 5 in out)
    return bad


def joined(l):
    """Which lanes of known_lanes_joined.lsr are wrong? The numbers stand in there."""
    by, some = (eval(x) for x in re.findall(r"u8x64\((\[.*?\])\)", (HERE / "caught/known_lanes_joined.lsr").read_text()))
    x, out = (u8 * 64)(*[i * 37 + 11 & 255 for i in range(64)]), (u8 * 64)()
    l.joined(x, out)
    return [i for i in range(64) if out[i] != (255 if some[i] else x[i] << by[i] & 255 if by[i] < 8 else 0)]


def products(l):
    """Which of these isn't lane by lane what the two factors give?"""
    w, y, z, out, x = ((u32 * 16)(*[(k + 3) ** e & 0xffffffff for k in range(16)]) for e in (3, 9, 13, 1, 5))
    l.evens(w, y, z, out)
    a = [1803070110, y[1], 4294967295, y[3], 0, 233288807, 4294967295, y[7], y[8], y[9], 4294967295, y[11], 24, y[13], y[14], 4294967271]
    b = [2147483647, z[1], z[2], z[3], z[4], 2, 4294967280, z[7], 2147483648, z[9], 2, 2147483647, 2, z[13], 0, 5]
    bad = ["evens"] * (list(out) != [*w[::2], *(p * q & 0xffffffff for p, q in zip(a[::2], b[::2]))])
    l.low_half(77, w, out)
    bad += ["low_half"] * (out[:4] != [0, 15, w[0], w[1]])
    few, got = (ctypes.c_uint16 * 8)(*range(50, 58)), (ctypes.c_uint16 * 8)()
    l.of_words(ctypes.c_uint16(77), few, got)
    return bad + ["of_words"] * (list(got) != [0, 4, 0, 0, 50, 51, 52, 53])


def in_rows(f, n, even):
    """Which of `n` records don't have both products? In every second one only 48 bits of the factor count."""
    ks = [MASKED[i // 2 % 4] | i for i in range(n)]
    xs = (u64 * (4 * n))(*(y for i in range(n) for y in (i, i + 7, ks[i], 0)))
    f(xs, u32(4 * n))
    cut = lambda i: ks[i] & (0xffffffffffff if i % 2 == even else (1 << 64) - 1)
    return [i for i in range(n) if [*xs[4 * i:4 * i + 2]] != [mix(x) * cut(i) % (1 << 64) for x in (i, i + 7)]]


def in_long(ask, size=1):
    """What this says of an array with 2^32 bytes. Only the few pages that somebody writes to are there: bytes from 100 on are 0 to 199, some words of 32 bits from the 1,000th on, and so are the last ones of all."""
    def call(lib):
        m = mmap.mmap(-1, 1 << 32) if size == 1 else mmap.mmap(-1, 1 << 33)
        m[100:300] = bytes(range(200))
        m[4000:4800] = m[-800:] = b"".join(struct.pack("<I", 7 if i != 17 else 1) for i in range(200))
        return ask(lib, (u8 * len(m)).from_buffer(m), m)
    return call


def far_behind(f, size=8, loan=False, at=0, front=0):
    """Is what this read 4 GB and one element behind `at` the number that stands there? And were all lanes the one at `at`?"""
    class Out(ctypes.Structure):
        _fields_ = [("a", u32 * 4), ("b", u64 * 2), ("c", u64)]

    def call(lib):
        m, out = mmap.mmap(-1, 1 << 34), (u64 * 5)()
        for k, x in enumerate((0x0f0f, 0xbad, 0xff) if size > 1 else (0x0f, 0xad, 0xff)):      # the first one, the one right behind it, and the far one
            m.seek(front + ((at + k % 2) * size if k < 2 else (at + 1) * size + (1 << 32)))
            m.write(x.to_bytes(size, "little"))
        p = (u8 * len(m)).from_buffer(m)
        getattr(lib, f)(p, *[u32((1 << 31) - 1)] * loan, *[ctypes.c_uint16(at)] * (f in ("element", "lent", "by_a_factor", "by_a_shift", "there_and_back", "masked", "of_bytes", "by_an_and", "by_a_quotient", "shifted_by_nothing")), out)
        o = Out.from_buffer(out)
        if f == "of_bytes":
            return [*o.a, *o.b, o.c]
        return [*(o.a if size == 4 else o.b), o.c]
    return call


def far_before(lib):
    """The number that stands 4 GB before what is right behind the one that is in both lanes."""
    m, out = mmap.mmap(-1, 1 << 34), (u64 * 5)()
    for at, x in (3, 0xff), (3 + 0x1fffffff, 0x0f0f), (4 + 0x1fffffff, 0xbad):
        m.seek(8 * at)
        m.write(x.to_bytes(8, "little"))
    lib.before_it((u8 * len(m)).from_buffer(m), ctypes.c_uint16(3), out)
    return out[2:]


def long_piece(lib):
    m = mmap.mmap(-1, 1 << 33)
    m[(1 << 32) + 5] = 77
    return lib.long_piece((u8 * len(m)).from_buffer(m), u64(5))


def by_turns(lib):
    m, out = mmap.mmap(-1, (1 << 32) + 64), (u32 * 64)()
    return lib.by_turns((u8 * len(m)).from_buffer(m), u32(0x40000002), u32(7), out, length(64))


def byte_far_behind(lib):
    """The byte that stands 4 GB and four bytes behind a number, and what is in both lanes of a vector of that number."""
    m, out = mmap.mmap(-1, (1 << 32) + 4096), (u64 * 5)()
    m[:12], m[(1 << 32) + 4] = (0x0f0f).to_bytes(8, "little") + b"\1" * 4, 7
    lib.byte_in_a_record((u8 * len(m)).from_buffer(m), out)
    return out[2:]


HEAP = {                                                    # of each in turns_in_a_heap.lsr: the byte `b` or the lowest one of the word `w` with this number, for turn `i`, and what `out` held is `x`
    "known_bytes": lambda b, w, x, i, k: b(i) ^ b(0) ^ b((1 << 32) + 1), "known_words": lambda b, w, x, i, k: w(i) ^ w(0) ^ w((1 << 29) + 1), "one_from_outside": lambda b, w, x, i, k: b(i) ^ b(k) ^ b(k + (1 << 32) + 1),
    "words_from_outside": lambda b, w, x, i, k: w(i) ^ w(k) ^ w(k + (1 << 29) + 1), "both_by_turns": lambda b, w, x, i, k: b(i) ^ b(i + (1 << 32) + 1), "far_by_turns": lambda b, w, x, i, k: b(k + i) ^ b(k + i + (1 << 32) + 1),
    "a_gigabyte": lambda b, w, x, i, k: b(i) ^ b(i + (1 << 31)), "written_far": lambda b, w, x, i, k: b(k) ^ x(i), "cut_down": lambda b, w, x, i, k: x(i) + 300 & 255 ^ b(k + (1 << 32) + 1), "to_the_end": lambda b, w, x, i, k: b((1 << 33) + 56 + k + i),
    "few_known": lambda b, w, x, i, k: (x(i) ^ b(0)) + b((1 << 32) + 1) & 255 if i < 32 else x(i), "few_from_outside": lambda b, w, x, i, k: (x(i) ^ b(k)) + b(k + (1 << 32) + 1) & 255 if i < 32 else x(i),
    "pairs_by_turns": lambda b, w, x, i, k: b(16 * i) ^ b(16 * i + 8) ^ b(16 * i + (1 << 32) + 32), "pairs_from_outside": lambda b, w, x, i, k: b(16 * (k + i)) ^ b(16 * (k + i) + 8) ^ b(16 * (k + i) + (1 << 32) + 32),
    "pairs_in_place": lambda b, w, x, i, k: b(16 * (k + i)) ^ 1 ^ b(16 * (k + i) + 8) ^ b(16 * k + (1 << 32) + 32)}


def in_a_heap(f, k, n):
    """In which turns is the byte that it leaves behind not the right one?"""
    def call(lib):
        words, size = (1 << 33) + 256, (1 << 33) + 256 + 8 * ((1 << 30) + 256)
        m, was, byte = mmap.mmap(-1, size), bytes(i * 7 & 255 for i in range(n)), lambda at: at * 167 + (at >> 8) * 91 + (at >> 30) * 59 + 13 & 255
        for at in (*(g << 30 for g in range(8)), (1 << 33), *(words + (g << 30) for g in range(8))):       # around each full gigabyte, and the rest is 0
            at = max(at - 512, 0)
            m[at:at + 1280] = bytes(map(byte, range(at, at + 1280)))
        there = lambda at: m[at]
        want = [HEAP[f](there, lambda at: there(words + 8 * at), lambda i: was[i], i, k) for i in range(n)]
        out = (u8 * n).from_buffer_copy(was)
        getattr(lib, f)((u8 * size).from_buffer(m), out, length(n), u64(k))
        return [i for i in range(n) if out[i] != want[i]]
    return call


SPREAD = {                                                  # what each in spread_from_far.lsr has read far behind `k`: the byte or the lowest one of a word that is `at` there
    **dict.fromkeys(("in_all", "through_an_array", "through_a_copy", "left_in_an_array", "one_for_all", "written_out", "filled", "how_many"), lambda at, k: at(k + (1 << 32) + 1)), **dict.fromkeys(("every_other", "in_turns", "shorter"), lambda at, k: at(k + (1 << 32) + 32)),
    **dict.fromkeys(("words_in_all", "floats_in_all", "multiplied"), lambda at, k: at(k + (1 << 29) + 1)), "by_a_list": lambda at, k: at(k + (1 << 29) + 1) ^ at(k + (1 << 29) + 2), "if_so": lambda at, k: 9 if at(k + (1 << 32) + 1) else 3}


def spread_out(f, k, all_):
    """Has it read the right one far behind? Or `all_` that it leaves behind."""
    def call(lib):
        m, yes = mmap.mmap(-1, (1 << 33) + 256), f == "if_so"
        for g in 0, 1 << 32:
            m[g:g + 128] = bytes((i + g // 7 & 3) == 0 if yes else (i * 167 + g // 3 + 13 & 255) >> (f in ("floats_in_all", "multiplied") and i % 8 == 7) * 2 for i in range(128))
        there = lambda i: m[i * 8 if f in ("words_in_all", "by_a_list", "floats_in_all", "multiplied") else i]
        want, out = SPREAD[f](there, k), (u8 * 64)(*(i * 7 & 255 for i in range(64)))
        getattr(lib, f)((u8 * len(m)).from_buffer(m), out, ctypes.c_uint16(k), *[u32(40)] * (f == "shorter"))
        return bytes(out) if all_ else out[63] == want or f"{out[63]}, not {want}"
    return call


def last_of(f, p, m, at, size):
    """After which second 9, beside the one of turn 10, is the answer not the number of the later one?"""
    wrong = []
    m[(at + 10) * size] = 9
    for k in range(64):
        was, m[(at + k) * size] = m[(at + k) * size], 9
        wrong += [k] * (u32(f(p, u32(at), 64)).value != 63 - max(k, 10) << 26)
        m[(at + k) * size] = was
    return wrong


def keeps(f, *a):
    """The answer, and whether the process is larger after many more."""
    got, was = f(*a), resource.getrusage(resource.RUSAGE_SELF).ru_maxrss
    for _ in range(3000):
        f(*a)
    return got, "keeps memory" * (resource.getrusage(resource.RUSAGE_SELF).ru_maxrss - was > (8 << 20 if sys.platform == "darwin" else 8 << 10))


def lent_twice(new, use, at):
    """An owner, and one of its own lists beside it. `at` says which word of the owner is its pointer."""
    def call(lib):
        owner = (u64 * 800)()
        getattr(lib, new)(ctypes.byref(owner))
        return getattr(lib, use)(ctypes.byref(owner), ctypes.c_void_p(owner[at]), 4)
    return call


def two_of_many(lib):
    """Two owners that have nothing in common."""
    a, b = (u64 * 800)(), (u64 * 800)()
    lib.many_new(ctypes.byref(a))
    lib.many_new(ctypes.byref(b))
    return lib.many_apart(ctypes.byref(a), ctypes.byref(b))


def turns(f, n, want):
    """For which two turns that have something to keep does it not keep what the later one has? One alone would always be right, and so would two on the same side of the edge."""
    f.restype = u32
    return [(i, k) for k in range(n) for i in range(k) if f(*b(*(j not in (i, k) for j in range(n)))) != want(k)][:3]


def told(f):
    """The same for two lists of numbers, where the other one has the number of the turn if there is something to keep."""
    return turns(lambda xs, n: big(f, *reals(u64, *[1] * 64), *reals(u64, *(i + x for i, x in enumerate(xs)))) - 64 >> 32, 64, lambda k: 63 - k << 26)


def beside(f, kind, word, four=False):
    """For which numbers does one of four checks beside each other say something else than it would alone? What is below zero counts as 7."""
    r, top, out = random.Random(1), 1 << 8 * ctypes.sizeof(kind) - 1, []
    for _ in range(200):
        xs, ys, got = [r.choice((-1, -7, -top, 0, 9, top - 1)) for _ in range(32)], [r.choice((0, 6, 7, 1 << 14, 1 << 31)) for _ in range(32)], (u8 * 4)()
        given = (kind * 32)(*xs), (word * 32)(*ys)
        f(*given[::-1 if four else 1], got)
        want = ((7, 15), (6, 823001088 | ys[8]), (9, 15 | ys[9]), (8, 823001088 | ys[10])) if four else enumerate(ys[:4])
        out += [(xs, ys)] * (list(got) != [y < (7 if xs[i] < 0 else xs[i]) for i, y in want])
    return out[:2]


def signals(f, kind, n, ask, want):
    """For which places of a NaN that signals and of a -1 is the answer another one? Everything else is 1."""
    out = []
    for i in range(n):
        for j in range(n):
            if i != j:
                xs = (kind * n)(*[1] * n)
                xs[j], raw = -1, (u32 if kind is ctypes.c_float else u64).from_buffer(xs, i * ctypes.sizeof(kind))
                raw.value = 0x7f800001 if kind is ctypes.c_float else 0x7ff0000000000001
                if ask(f, xs, n, kind(0)) != want:
                    out.append((i, j))
    return out[:3]


def one_from_far(f, kind, at=1 << 32):
    """For which places does an element from far away arrive as another one? A 9 is there, and a 5 is written at the place itself."""
    def ask(l):
        size, m, out, bad = ctypes.sizeof(kind), mmap.mmap(-1, (1 << 33) * ctypes.sizeof(kind) + 4096, flags=mmap.MAP_PRIVATE | mmap.MAP_ANON), (u8 * 64)(), []
        for k in range(12):
            kind.from_buffer(m, (k + at) * size).value = 9
            getattr(l, f)((u8 * 1).from_buffer(m), out, u16(k), kind(5))
            if (got := kind.from_buffer_copy(bytes(out[12:12 + size])).value) != 9:
                bad.append((k, got))
        return bad[:2]
    return ask


def rows_apart(f):
    """Which pairs of rows of 4 GB are taken for one? 5 goes to one of them and 7 to the other, or to the same."""
    def ask(l):
        m, bad = mmap.mmap(-1, 1 << 34, flags=mmap.MAP_PRIVATE | mmap.MAP_ANON), []
        for i, k in ((i, k) for i in range(3) for k in range(3)):
            got = getattr(l, f)((u8 * 1).from_buffer(m), u32(i), u32(k), u32(70)) & 255
            if got != (7 if i == k else i + 10 if f == "turns" else 5):
                bad.append((i, k, got))
        return bad
    return ask


def moved(f):
    """What is there of 100, 101, … after 25 were cleared, and 20 moved to the front from place 12 on."""
    def ask(l):
        m = (u32 * 65)(*range(100, 165))
        getattr(l, f)(m)
        return [*m[:8], *m[10:27], m[64]]
    return ask


OUT = [0] * 8, [0, 0, 0, 125, 126, 127, 128, 129, 130, 131, 0, 0, 0, 0, 0, 125, 126], [164]


def shorter(l):
    m, out = mmap.mmap(-1, 1 << 32), (u8 * 64)()
    for at, x in (6, 3), (8, 4), (2 * (3 + 1073741826), 9):
        u16.from_buffer(m, at).value = x
    l.shorter((u8 * 1).from_buffer(m), length(2_000_000_000), out, u16(3))
    return [*(u16 * 4).from_buffer_copy(bytes(out[12:20]))]


ONES = (1 << 64) - 1


def known_halves(f, kind, n, *given):
    out = (kind * n)()
    f(*[(kind * n)(*x) for x in given], out)
    return out


# Their low parts of 8, 16 and 32 bits are above 1 or not, whatever stands above them.
PARTS = [*range(4), 0x100, 0x101, 0x102, 0x10000, 0x10001, 0x2010000, 0x70002, 0xff0100ff, 1 << 32, 0x700000001, 0x900000002, 0x100000100000001, 0x3ff0000000000000, 0xc000000000000001, 0xbfe0000100010100]


def by_place(f):
    """In which lanes is it not `x - i if x > i - 1 else 0`, where nothing is larger than 0 - 1? All these functions are in lanes_that_differ.lsr."""
    def asked(l):
        bad = set()
        for k in (0, 1, 2, 9, 128, 254, 255):
            xs, out = (u8 * 16)(*[k + i & 255 if i & 1 else k for i in range(16)]), (u8 * 16)()
            getattr(l, f)(xs, out)
            bad |= {i for i, (x, y) in enumerate(zip(xs, out)) if y != (x - i if x > (i - 1 & 255) else 0)}
        return sorted(bad)
    return asked


def two_loops(f):
    """At which places is it not a 1 where the inner loop took a turn, and a 0 where it took none?"""
    def asked(l):
        go, leave = [int(i < 100) for i in range(256)], [int(i % 3 != 2) for i in range(256)]
        xs, want, i, k = (u32 * 64)(*[9] * 64), [9] * 64, 0, 0
        n = getattr(l, f)(xs, (u8 * 256)(*go), (u8 * 256)(*leave))
        while True:
            i, j, k0 = i + 1, i & 63, k
            while go[k & 255]:
                k += 1
                if leave[k - 1 & 255]:
                    break
            want[j] = int(k > k0)
            if not go[k & 255] and not (k > k0 and leave[k - 1 & 255]):
                return n - i, [at for at, (x, y) in enumerate(zip(xs, want)) if x != y]
    return asked


SIDES = {                                                   # what each in other_side_of_a_choice.lsr puts there, and None if nothing
    "by_check": lambda x, y: x if x > 20 else y if y < 1 << 24 else None, "by_fraction": lambda x, y: 3 if x > 20 else y if y < 1 << 24 else None, "by_shift": lambda x, y: 1 << (x & 7) if x > 20 else y if y < 256 else None,
    "by_try": lambda x, y: 1 << (x & 7) if x > 20 else y if y <= 1000 else None, "by_light_try": lambda x, y: x if x > 20 else y if y <= 1000 else None, "which": lambda x, y: 1 if x > 1000 else 2 if y > 1000 else 0,
    "by_sum": lambda x, y: 7 if (y if x < 50 else x) > 1000 else 70000 if x < 50 else 1 << (x & 7) ^ x}


def sides(f):
    """For which x and y is it something else?"""
    def asked(l):
        pairs = [(x, y) for x in (3, 20, 21, 77, 5000) for y in (0, 9, 200, 1000, 5001, (1 << 32) - 1)] * 3
        out = (u32 * len(pairs))(*[12345] * len(pairs))
        getattr(l, f)(*reals(u32, *(x for x, _ in pairs)), *reals(u32, *(y for _, y in pairs)), out, length(len(out)))
        return [(x, y, got) for (x, y), got in zip(pairs, out) if got != {None: 12345}.get(w := SIDES[f](x, y), w)][:4]
    return asked


def half_a_gigabyte(f):
    """At which places does another byte make no difference?"""
    def asked(l):
        n, bad, g = 0x20000004, [], getattr(l, f)
        g.restype, held = ctypes.c_bool, [mmap.mmap(-1, n) for _ in range(2)]
        xs, ys = [(u8 * n).from_buffer(x) for x in held]
        given = (xs, length(n), ys, length(n)) if f[:6] == "pieces" else (xs, ys)
        for at in (0, 1, 2, 5, 1 << 28, 0x20000001):
            ys[at] = 1
            bad += [at] * bool(g(*given))
            ys[at] = 0
        return bad, g(*given)
    return asked


def by_low_part(f):
    """For which numbers does `f` not give the number, or 1 if its low part is not above 1? All these functions are in low_part_and_one.lsr."""
    size, low = {"moved": (32, 8), "small_record": (32, 16), "small_array": (32, 8), "joined": (32, 8), "a_lane": (32, 8), "small_sum": (64, 8), "as_a_small_float": (64, 16)}.get(f, (64, 32))
    kind = u64 if size == 64 else u32
    right = lambda x: x if x % (1 << low) > 1 else 1

    def asked(l):
        g, bad = getattr(l, f), []
        g.restype = u64 if f in ("moved", "small_sum") else kind
        if f in ("in_turns", "that_stop", "in_blocks"):
            xs = PARTS * 9
            out = (u64 * len(xs))()
            g(*reals(u64, *xs), out, length(len(xs)), (u32 * len(xs))(), length(len(xs)))
            return [hex(x) for x, y in zip(xs, out) if y != right(x)]
        if f in ("two_products", "two_counters"):
            out = (u64 * 60)()
            g(out, length(60), (u32 * 60)(), length(60))
            return [i for i, y in enumerate(out) if y != right(i * 954437177)]
        for x in PARTS:
            place, x = (u32 * 1)(), x % (1 << size)
            if f in ("small_record", "small_array"):
                out = kind()
                g(ctypes.byref(kind(x)), ctypes.byref(out), place)
                got, want = out.value, right(x)
            elif f in ("joined", "as_words", "a_lane"):
                got, want = g((kind * 4)(x), place), right(x)
            elif f == "moved":
                got, want = g(kind(x), place), right(x >> 16)
            elif f == "small_sum":
                got, want = g(kind(x), place), right((x & 15) + (x >> 8 & 255))
            else:
                got, want = g(ctypes.c_double.from_buffer_copy(u64(x)) if f == "of_a_float" else kind(x), place), right(x)
            bad += [hex(x)] * (got != want)
        return bad
    return asked


def fused(lib):
    f, word = lib.f, lambda x: struct.unpack("Q", struct.pack("d", x))[0]
    f.argtypes, f.restype = [u64] * 3, u64
    return struct.unpack("d", struct.pack("Q", f(word(0.1), word(10.0), word(-1.0))))[0]


STOPS, FEW = "stops", (u8 * 16)(*[7] * 16)
CASES = {                                                   # what is asked of the library, and what has to come out: nothing here means the same as without blocks
    "address_in_data": [(lambda l: l.stale(*b(1, 2, 7, 4, 5)), 5), (lambda l: l.stale2(*b(1, 2, 7, 4, 5)), 5)],
    "bool_low_bit": [(lambda l: truth(l.odd, *b(1)), False), (lambda l: truth(l.way, *b(7)), False), (lambda l: truth(l.way, *b(1, 2)), True)],
    "leak_in_bound": [(lambda l: keeps(l.seven, *b(*[1] * 9999, 7)), (9999, ""))],
    "wait_not_over": [(lambda l, n=n: l.last(*b(1, 7, 7), n), None) for n in range(5)],
    "add_all_neighbour": [(lambda l, size=size: sum(l.wrong(12, i, j, size) != 0 for i in range(12) for j in range(12) if i != j), 0) for size in (4, 64, 1024, 16384)],
    "door_inner_record": [(lent_twice(*x), STOPS) for x in (("flat_new", "flat_grow", 0), ("inner_new", "inner_grow", 0), ("inner_new", "inner_write", 0), ("two_new", "two_write", 0), ("many_new", "many_write", 34), ("deep_new", "deep_write", 678), ("box_new", "box_write", 1))] + [(two_of_many, 4)],
    "door_edit_sum": [(lambda l, n=n: l.changed(ctypes.byref(u8(n))), want) for n, want in ((0, 1), (1, 2), (2, STOPS), (99, STOPS))] + [(lambda l: l.seen(10), 1), (lambda l: l.seen(0), STOPS)],
    "failing_call_beside_a_fraction": [(lambda l, n=n: l.tenths(*reals(ctypes.c_float, *[0.1] * n)), n) for n in (10, 16, 64, 100)],
    "f32_constant_as_f64": [(lambda l, n=n: filled(l.squares, ctypes.c_double, reals(ctypes.c_double, *[0.0] * n)), [float(ctypes.c_float(0.1).value) ** 2]) for n in (15, 40, 200)],
    "abs_of_whole_numbers": [(lambda l: l.far(*whole(*[3, -6, 9, -5] * 20)), 40), (lambda l: l.far(*whole(*[-(1 << 31), 9] * 32)), 32),
                             (lambda l: l.no_abs(*whole(*[1] * 20, -(1 << 31), *[1] * 43), (u32 * 64)(), 64), 20), (lambda l: l.no_abs(*whole(*[-1] * 64), (u32 * 64)(), 64), 64)],
    "c_file_fuses": [(fused, 0.0)],
    "const_loses_type": [(lambda l: l.consts(), 0), (lambda l: l.lets(), 0), (lambda l: l.consts_not(), 65534), (lambda l: l.lets_not(), 65534)],
    "elses_share": [(lambda l, f=f, x=x: big(getattr(l, f), x), want) for f, x, want in (("large_of", 1, 0x100000001), ("large_of", 0, 0x300000003), ("half_of", 1, 60000), ("half_of", 0, 1001),
                                                                                         ("two_of", 1, 0x200000002), ("two_of", 0, 0x400000004), ("real_of", 1, 50), ("real_of", 0, 25), ("names", 1, 0x100000001 + 3 + 60000), ("names", 0, 1001 + 8 + 1002))],
    "shift_by_turn": [(lambda l: l.bytes(*b(*[3] * 700), *b(*[9] * 700)), 509), (lambda l: l.halves(*reals(u16, *[3] * 66000), *reals(u16, *[9] * 66000)), 131069),
                      (lambda l: l.words(*reals(u32, *[1] * 700), *reals(u32, *[9] * 700)), -1), (lambda l: l.longs(*reals(u64, *[1] * 700), *reals(u64, *[9] * 700)), -1)],
    "blocks_as_written": [(lambda l, f=f, n=n, more=more: filled(getattr(l, f), u32, (*reals(u32, *[9] * n), *more)), w) for n in (3, 64, 200) for f, more, w in (
        ("counter", (), [9 + 255 + 0 + 1 + 2]), ("both_ways", (), [7]), ("far_away", (1, 1), [0, 9]), ("numbers", (), [10]), ("colored", (), [9]))] + [(lambda l, n=n: l.colored(*reals(u32, *[9] * n), (u32 * n)(), n), 20) for n in (3, 200)],
    "falls_from_turn_to_turn": [(lambda l: turns(l.shifted, 100, lambda k: k & 1), [])] + [(lambda l, f=f, n=n, w=w: turns(getattr(l, f), n, w), []) for f, n, w in (
        ("bytes", 64, lambda k: 252 - 4 * k), ("halves", 64, lambda k: 64512 - 1024 * k), ("words", 64, lambda k: 63 - k << 26), ("longs", 64, lambda k: 63 - k << 26), ("steps", 63, lambda k: 63 - k << 26), ("down", 63, lambda k: 63 - k << 26))]
        + [(lambda l, f=f, n=n: turns(getattr(l, f), n, lambda k: (63 - k << 26) % (1 << 32)), []) for f, n in (("adds", 128), ("arms", 64), ("again", 64), ("two", 64), ("once", 64))],
    "falls_in_other_ways": [(lambda l, f=f, n=n, w=w: turns(getattr(l, f), n, w), []) for f, n, w in (
        *((f, 64, lambda k: 63 - k << 26) for f in ("put_back", "taken_away", "other_name", "changes_name", "no_move", "two_moves", "one_of_two", "lower_half", "by_bits", "by_call", "after_call", "always_so", "by_each", "by_judged", "one_name", "hidden", "comes_round", "adds_nothing", "by_add")),
        ("narrow", 64, lambda k: 0x40000000 + (252 - 4 * k) * 0x800000), ("as_float", 64, lambda k: (21 - k << 26) % (1 << 32)), ("swallowed", 64, lambda k: (21 - k << 26) % (1 << 32)), ("as_lanes", 64, lambda k: (21 - k << 26) % (1 << 32)), ("of_two", 64, lambda k: (~k & 1) << 31),
        ("by_condition", 64, lambda k: 0x80000080 - 4 * (k + 1)), ("each_between", 64, lambda k: 252 - 4 * k))],
    "falls_as_c_knows": [(lambda l, f=f, w=w: turns(getattr(l, f), 64, w), []) for f, w in (
        *((f, lambda k: 63 - k << 26) for f in ("bit_by_bit", "piece_goes_back", "piece_steps_back", "hides_a_real", "changes_on_the_way", "by_shared", "length_of", "length_named")), ("one_or_other", lambda k: (~k & 1) << 31), ("no_equals", lambda k: (~k & 1) << 31), ("length_of_the_rest", lambda k: (64 - k << 26) % (1 << 32)))]
        + [(lambda l: turns(lambda xs, n: big(l.chain, *b(*(y for x in xs for y in (x, 1)))) & 0xffffffff, 128, lambda k: (252 - 2 * k << 24) % (1 << 32) + 1), []), (lambda l: [k for k in range(16) if big(l.comes_back, k) & 0xffffffff != (1 << 30 if k else 1 << 31)], []),
           *((lambda l, f=f: told(getattr(l, f)), []) for f in ("told", "told_later"))]
        + [(lambda l, f=f, w=w: turns(getattr(l, f), 64, w), []) for f, w in (("asked_inside", lambda k: (~k & 1) << 31), ("handed_on", lambda k: 63 - k << 26), ("by_states", lambda k: ~k & 1))]
        + [(lambda l: turns(lambda xs, n: (l.in_one_register(xs, n, out := (u32 * 2)(), 2), out[1])[1], 64, lambda k: 2147483658 - k), [])],
    "falls_by_other_words": [(lambda l: turns(l.no_min, 64, lambda k: 63 - k << 26), [])],
    "sums_that_take_away": [(lambda l, f=f, n=n: big(getattr(l, f), *reals(u32, *range(1, n + 1))) & 0xffffffff, ((5 - n * (n + 1) // 2) * 31 + (2 if n > 1 else 1000)) % (1 << 32)) for f in ("less", "plus_a_minus") for n in (1, 7, 64, 200)]
        + [(lambda l, n=n: big(l.down, *b(*(i % 4 for i in range(n)))) & 255, -(n // 2) % 256) for n in (4, 16, 64, 200, 600)],
    "distance_that_does_not_fit": [(lambda l, f=f, n=n: getattr(l, f)(*b(*[1] * n)), want) for f, n, want in (("summed", 400, 0), ("summed", 500, STOPS), ("multiplied", 600, 0), ("multiplied", 700, STOPS))],
    "four_gigabytes_behind": [(far_behind("field", 4), [0x0f0f] * 4 + [0xff])]
        + [(far_behind(f), [0x0f0f, 0x0f0f, 0xff]) for f in ("part", "known_element", "element", "of_rows", "of_many", "steps_together", "half_a_row", "by_a_factor", "by_a_shift", "there_and_back", "masked",
                                                                                "ends", "from_a_table", "by_an_and", "by_a_quotient", "shifted_by_nothing", "under_a_name", "first_of_all", "first_of_one")]
        + [(far_behind(f, loan=True), STOPS) for f in ("lent", "of_a_piece", "two_at_once")] + [(by_turns, STOPS)]
        + [(far_behind("of_bytes", 1), [15] * 6 + [0xff]), (byte_far_behind, [0x0f0f, 0x0f0f, 7]), (far_before, [0x0f0f, 0x0f0f, 0xff]), (long_piece, 77)]
        + [(far_behind("behind_two", front=(1 << 32) + 8), [0x0f0f, 0x0f0f, 0xff])] + [(far_behind(f, at=1), [0x0f0f, 0x0f0f, 0xff]) for f in ("element", "there_and_back", "masked")],
    "falls_in_a_long_array": [(in_long(lambda l, p, m, f=f, at=at, size=size: last_of(getattr(l, f), p, m, at, size), size), []) for f, size, at in (("kept", 1, 5000), ("kept", 1, (1 << 31) - 1), ("kept_of_words", 4, 5000), ("kept_of_words", 4, (1 << 30) - 1))]
        + [(in_long(lambda l, p, m: big(l.total, p, u64(100), 200)), 19900), (in_long(lambda l, p, m: big(l.total, p, u64((1 << 32) - 40), 40)), 70), (in_long(lambda l, p, m: big(l.total, p, u64((1 << 32) - 40), 41)), STOPS)]
        + [(in_long(lambda l, p, m: l.highest(p, u64((1 << 31) - 200), 200), 4), 7), (in_long(lambda l, p, m: l.highest(p, u64((1 << 31) - 200), 300), 4), STOPS), (in_long(lambda l, p, m: l.highest(p, u64(1 << 63), 1), 4), STOPS)]
        + [(in_long(lambda l, p, m: (l.written(p, u64((1 << 32) - 99), 99, 5), m[-101:])[1]), b"\0" + b"\7" + b"\5" * 99), (in_long(lambda l, p, m: l.written(p, u64((1 << 32) - 99), 100, 5)), STOPS)]
        + [(in_long(lambda l, p, m: (l.along(p, u64(100), 60), m[100:162])[1]), bytes(range(61)) + b"\x3d")],
    "upper_half_of_a_mask": [(lambda l, f=f, n=n, k=k: multiplied(getattr(l, f), n, k), []) for f, n in (("by_lanes", 2), ("by_shifts", 2), ("four_lanes", 4), ("with_sign", 2)) for k in MASKED]
        + [(lambda l, k=k: big(l.in_blocks, *reals(u32, *range(96)), (u8 * 96)(), 96, u64(k)), (4560 - 96 * (k & 0xffffffffffff)) % (1 << 64)) for k in MASKED]
        + [(lambda l, f=f, k=k: big(getattr(l, f), *reals(u32, *range(96)), u64(k)), (4560 - 96 * (k & 0xffffffffffff)) % (1 << 64)) for f in ("written_out", "by_proof", "always_so") for k in MASKED]
        + [(lambda l, k=k: big(l.one_bit, *reals(u32, *range(192)), u64(k)), (18336 - 192 * (~k & 0xbfffffffffffffff)) % (1 << 64)) for k in MASKED]
        + [(lambda l, k=k: big(l.times_by_proof, *reals(u64, 3, 5), u64(k)), 8 * (k & 0xffffffffffff) % (1 << 64)) for k in MASKED],
    "upper_half_without_a_product": [(lambda l, f=f, k=k: words(getattr(l, f), k), low(k, *how)) for f, how in (
        *((f, (lambda s, x: 3 * x, lambda s, x: 5 * x)) for f in ("by_lanes", "with_signs")), ("taken_from", (lambda s, x: -3 * x, lambda s, x: 7 - 5 * x)),
        *((f, (lambda s, x: mix(s) + 3 * x, lambda s, x: mix(s) + 5 * x)) for f in ("two_words", "added_up")), ("from_nothing", (lambda s, x: mix(s) - 3 * x, lambda s, x: mix(s) - 5 * x)),
        ("both_halves", (lambda s, x: mix(s) + (x << 48 | x) % (1 << 64), lambda s, x: mix(s) + (x << 50 | x) % (1 << 64))),
        ("more_of_it", (lambda s, x: mix((s + 7 * x) % (1 << 64)) + 7 * x, lambda s, x: mix((s + 11 * x) % (1 << 64)) + 11 * x))) for k in MASKED],
    "upper_half_found_late": [(lambda l, f=f, n=n: in_rows(getattr(l, f), n, 0), []) for f, n in (("sixteen", 16), ("twelve", 12), ("thirty_two", 32), ("table_of_twelve", 12), ("table_of_sixteen", 16))]
        + [(lambda l, k=k: words(l.known, k), [3 * x, 5 * x]) for k in MASKED for x in (((k | 0xffffffffffffff00) - 1) & 0x1ffffffff,)]
        + [(lambda l, f=f, more=more, k=k: big(getattr(l, f), *reals(u32, *range(96)), *more, u64(k)), (4560 - 96 * (k & 0xffffffffffff)) % (1 << 64)) for f, more in (("set_anew", ()), ("set_anew_in_blocks", ((u8 * 96)(), 96))) for k in MASKED]
        + [(lambda l: words(l.as_many_turns, (1 << 32) + 5), low((1 << 32) + 5, lambda s, x: s + 3 * x, lambda s, x: s + 5 * x))],
    "upper_half_in_a_proof": [*((lambda l, f=f: by_proof(getattr(l, f), f), []) for f in ("products", "sums")), *((lambda l, f=f, n=n, k=k: taken_off(getattr(l, f), n, k), True) for f, n in (("from_outside", 96), ("twice_from_outside", 192)) for k in MASKED)],
    "two_tables_in_one": [(looked_up, [])],
    "known_lanes_joined": [(joined, [])],
    "checks_beside_each_other": [(lambda l: beside(l.four, ctypes.c_int16, u32, True), [])]
        + [(lambda l, f=f, kind=kind, word=word: beside(getattr(l, f), kind, word), []) for f, kind, word in (("bytes", ctypes.c_int8, u32), ("shorts", ctypes.c_int16, u32), ("wide", ctypes.c_int32, u64))],
    "lanes_with_an_else": [(lambda l, f=f, kind=kind, n=n, more=more, big_=big_: big(getattr(l, f), *reals(kind, *[5] * n), more(big_), kind=more), want)
                           for f, kind, many, more, big_, wants in (("eights", u8, 8, u16, 0x301, (25, 0x301 * 0x301 % (1 << 16))), ("sixteens", u16, 4, u32, 0x30001, (25, 0x90003)), ("words", u32, 2, u64, 0x300000001, (25, 0x600000001)),
                                                                   ("with_sign", ctypes.c_int32, 2, ctypes.c_int64, 0x300000001, (25, 0x600000001))) for n, want in ((many, wants[0]), (many - 1, wants[1]))],
    "blocks_that_put_it_back": [(lambda l, f=f: getattr(l, f)(*b(*range(0, 128, 2))), 8064) for f in ("text_twice", "instructions_twice")] + [(lambda l: l.of_a_text(7), 2 * sum(b"0123456789abcdef") + 7)],
    "zero_before_a_maximum": [(no_minus, [])],
    "minus_a_fused": [(minus_nothing, [])],
    "nothing_times_unknown": [(products, [])],
    "elements_of_gigabytes": [(lambda l: l.overlaps(FEW, ctypes.c_size_t(1 << 30), FEW, ctypes.c_size_t(16)), STOPS), (lambda l: l.as_bytes(FEW, ctypes.c_size_t(1 << 30)), STOPS), (lambda l: l.as_bytes(FEW, ctypes.c_size_t(0)), 0),
                              (lambda l: truth(l.one_of, (u8 * 1100000001).from_buffer(mmap.mmap(-1, 1100000001)), ctypes.c_size_t(1)), False)],
    "falls_where_only_laser_knows": [(lambda l, n=n: big(l.known, (u32 * n)(), n, (u32 * n)(), n, kind=u32), 2013265920) for n in (60, 200)],
    "spread_from_far": [(spread_out(f, k, all_), want) for f in SPREAD for k in (0, 5) for all_, want in ((False, True), (True, None))],
    "turns_in_a_heap": [(in_a_heap(f, k, n), []) for f in HEAP for k, n in ((0, 200), (3, 129), (1, 1), (2, 40)) if n > 1 or f[:3] != "few"],
    "index_lost_far_away": [(lambda l, k=k: l.beyond(u64(k), u64(1)), STOPS) for k in (0, 1)] + [(lambda l, n=n: l.of_no_elements(*reals(u32, *[1] * n), u64(0)), STOPS) for n in (0, 1, 200, 400)],
    "each_step_twice": [(lambda l: l.found(*reals(u32, *range(300)), *reals(u32, *range(256)), 7), None), (lambda l: big(l.power, *reals(u32, *range(300)), 3, (u32 * 300)(), 300), None),
                        (lambda l: big(l.swapped, *reals(u32, *range(300)), *reals(u32, *[k * 7 for k in range(300)])), sum(k * 7 if f"{k:b}{k * 7 & 255:b}".count("1") & 1 else k for k in range(300))),
                        (lambda l: big(l.swapped_signs, *reals(u64, *range(300)), *reals(u64, *[k * 7 for k in range(300)]), *reals(u32, *range(300))), sum(k * 7 if bin(k & 255).count("1") & 1 else k for k in range(300))),
                        (lambda l: (xs := (u32 * 2)(7, 1 << 20), l.many_calls(xs, length(2)), [*xs])[2], [8 << 23, 1 << 23]), (lambda l: [l.arms(u32(k)) for k in (3, 24, 25)], [30, 240, 25]),
                        (lambda l: big(l.polynomial, ctypes.c_double(0.5), kind=ctypes.c_double), 0.5), (lambda l: big(l.least, *reals(ctypes.c_double, 1, 2, 77), kind=ctypes.c_double), 12.5),
                        (lambda l: l.nested(*reals(u32, *range(300))), 44850), (lambda l: l.constant(), 1 << 24)],
    "falls_in_a_block": [(lambda l: turns(l.by_block, 64, lambda k: 63 - k << 26), [])],
    "falls_behind_an_else": [(lambda l, f=f: turns(getattr(l, f), 64, lambda k: 63 - k << 26), []) for f in ("same_element", "in_a_grid", "if_asked", "by_function")],
    "length_of_no_element": [(lambda l, f=f, k=k: getattr(l, f)(k), want) for f, k, want in (("at", 3, 2), ("at", 4, STOPS), ("divides", 5, 2), ("divides", 1, STOPS), ("divides", 0, STOPS), ("of_a_record", 0, 2), ("of_a_record", 99, STOPS), ("asked", 3, 1), ("asked", 10, STOPS),
                                                                                             ("plain", 3, 1), ("plain", 4, STOPS), ("plain_part", 5, 1), ("plain_part", 0, STOPS), ("all_of_it", 3, 1), ("all_of_it", 4, STOPS))],
    "lanes_by_offset": [(lambda l: l.shifted(*reals(u32, 3, 5, 7, 9)), 10)],
    "nan_that_signals": [(lambda l, f=f, k=k, n=n, w=w: signals(getattr(l, f), k, n, lambda f, xs, n, c: truth(f, xs, length(n), c), w), []) for f, k, n, w in (
        ("either", ctypes.c_float, 2, True), ("turned", ctypes.c_float, 2, True), ("neither", ctypes.c_double, 2, True), ("returns", ctypes.c_double, 2, True), ("scaled", ctypes.c_float, 2, True), ("lanes", ctypes.c_float, 8, True),
        ("found", ctypes.c_float, 64, True), ("counted", ctypes.c_double, 64, True))]
        + [(lambda l: truth(l.called, 0x7f800001, 0xbf800000, 0), True), (lambda l: truth(l.called, 0xbf800000, 0xff800001, 0), True)]
        + [(lambda l, j=j: l.copied(*reals(u32, *[0x7f800001 if i == j else 0xbf800000 if i == 2 else 0x3f800000 for i in range(64)]), (u32 * 64)(), 64, ctypes.c_float(0)), STOPS) for j in (6, 18, 34, 50, 63)],
    "nan_that_signals_in_halves": [(lambda l, i=i, j=j: truth(l.halves, *reals(u16, *[0x7c01 if k == i else 0xbc00 if k == j else 0x3c00 for k in range(16)])), True) for k in range(8) for i, j in ((k, k + 8), (k + 8, k))],
    "names_in_c": [(lambda l: l.found_at(*b(7, 8, 9), u8(9)), 2), (lambda l: l.era(5), 4), (lambda l: l.era(0), STOPS), (lambda l: l.apart(5), 15), (lambda l: l.f32(5, 3), 8), (lambda l: l.signal((u64 * 2)(), 3), 2),
                   (lambda l: l.AT_1(*b(7, 8, 9)), 9), (lambda l: l.AT_0(*b(7, 8, 9), 2), 10), (lambda l: l.AT_0(*b(7, 8, 9), 3), STOPS)],
    "rows_of_gigabytes": [(rows_apart(f), []) for f in ("rows", "one_known", "named", "lent", "cut", "turns")],
    "low_part_and_one": [(by_low_part(f), []) for f in ("cut_out", "moved", "by_zeros", "by_least", "by_match", "by_call", "or_else", "small_sum", "of_a_float", "small_record", "small_array", "joined",
                                                        "as_words", "a_lane", "in_turns", "that_stop", "in_blocks", "else_one", "as_a_float", "as_a_small_float", "as_a_rounded_float", "two_products", "two_counters")],
    "lanes_that_differ": [(by_place(f), []) for f in ("by_turns", "the_other_way", "in_two_vectors", "by_columns", "by_call", "by_table", "by_hand", "from_tables", "by_and", "by_what_is_left", "by_the_smaller", "by_a_product", "without_asking", "by_all_ones", "by_adding", "by_large_lanes", "seen_as_bytes", "by_block", "by_wide_block")],
    "other_side_of_a_choice": [(sides(f), []) for f in SIDES],
    "store_in_two_loops": [(two_loops(f), (0, [])) for f in ("marks", "by_call")],
    "more_than_512_mb": [(half_a_gigabyte(f), ([], True)) for f in ("arrays", "records", "pieces", "words", "neither_way", "pieces_neither_way")],
    "moves_out_of_the_edge": [(moved(f), sum(OUT, [])) for f in ("pieces", "local", "through", "literal", "by_calls", "given_back", "in_two", "as_numbers", "named",
        "array_as_records", "local_as_records", "record_as_another", "as_rows", "as_rows_of_all", "in_a_loop", "part_of_rows", "by_case", "by_opened_case", "called_like_a_field")],
    "one_lane_from_far": [(one_from_far("bytes", u8, (1 << 32) + 1), []), (one_from_far("words", u32, (1 << 32) + 1), []), (shorter, [4, 3, 9, 4])]
        + [(one_from_far(f, kind), []) for f, kind in (("eights", u8), ("sixteens", u8), ("halves", u16), ("longs", u64), ("reals", ctypes.c_float), ("parts", u32))],
    "halves_with_all_bits": [(lambda l: [*known_halves(l.first_of_pairs, u64, 4, (5, 6, 7, 8), (9, 10, 11, 12), (13, 14, 15, 16), (17, 18, 19, 20))], [ONES, 13278811457333067783 | 18, ONES, 13675247514996178032 | 62]),
                             (lambda l: [*known_halves(l.in_four, u64, 8, [3] * 8, [5] * 8)][1:8:2], [ONES] * 4), (lambda l: [*known_halves(l.shifted, ctypes.c_int64, 4, (1, 2, 3, 4), (5, 6, 7, 8))], [-1, -1, -1, (-1011455889837213559 & 8) | 67108863])],
}


def without_blocks(text):
    return re.sub(r"(?m)^fast \w+ .*\n(?:(?:\t.*)?\n)*", "", text)


def said(path, cases):
    """What comes out, in a process of its own for each, because a stop ends it."""
    out = []
    for ask, _ in cases:
        r, w = os.pipe()
        if not (pid := os.fork()):
            os.dup2(w, 2)
            try:
                os.write(w, repr(ask(ctypes.CDLL(str(path)))).encode())
            except BaseException as e:                      # it must not go further up, where this process would remove the folder of the other one
                os.write(w, f"\0{type(e).__name__}: {e}".encode())
            os._exit(0)
        os.close(w)
        text = b"".join(iter(lambda: os.read(r, 4096), b"")).decode(errors="replace")
        os.close(r)
        if "\0" in text:
            raise SystemExit(f"this question can't be asked: {text}")
        out.append(text if os.waitpid(pid, 0)[1] == 0 else f"{STOPS}: {text.strip()}")
    return out


def one(name):
    text, got, cases = (HERE / "caught" / f"{name}.lsr").read_text(), [], CASES[name]
    with tempfile.TemporaryDirectory(prefix="laser-") as d:
        for how, t in ("plain", without_blocks(text)), ("shipped", text), ("as C", text):
            at = Path(d, how.replace(" ", ""))
            at.mkdir()
            (at / "p.lsr").write_text(t)                   # the same name for all, since a stop tells it
            out = at / ("p.c" if how == "as C" else "p.dylib")
            done = sp.run([sys.executable, "-B", LASER, "build", at / "p.lsr", "-o", out], capture_output=True, text=True, env={**os.environ, "LASER_CACHE": str(at / "cache")}, timeout=300)
            if how == "as C" and not done.returncode:       # by somebody who knows of no flags but those that it demands. A Mac's headers make checked calls of copies and clears, and some mistakes can't happen to those
                done = sp.run(["clang", "-w", "-O2", "-D_FORTIFY_SOURCE=0", *NO_SLP, "-shared", "-fPIC", "-o", at / "p.dylib", out], capture_output=True, text=True)
            got.append([done.stderr] * len(cases) if done.returncode else said(at / "p.dylib", cases))
    bad = [f"  {k}: plain {x[0]}, shipped {x[1]}, as C {x[2]}\n" for k, (*x, (_, want)) in enumerate(zip(*got, cases)) if len(set(x)) > 1 or want is not None and not (x[0].startswith(STOPS) if want is STOPS else x[0] == repr(want))]
    print(f"{name}: {'WRONG' if bad else 'ok'}\n{''.join(bad)}", end="", flush=True)
    return not bad


if __name__ == "__main__":
    __import__("checker").there()
    names = sys.argv[1:] or sorted(p.stem for p in (HERE / "caught").glob("*.lsr"))
    bad = [n for n in names if not one(n)]
    print(f"{len(names) - len(bad)} of {len(names)} are right now")
    sys.exit(bool(bad))
