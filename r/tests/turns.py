"""Does every small loop do the same many turns at a time as one after the other? python3 -B tests/turns.py [FAMILY ...] [--part K/N] [--workers W] [--rounds R] [--undefined | --wasm] [--as-written]

`loops.py` writes long loops by chance, over at most 205 elements. Here are the small ones, all of them: each operation for each type of number, each of its operands once as an element, a number
that is known, a value from outside and the number of the turn, and each thing that a loop can do with the result. `FAMILIES` says what there is.

Each loop is built both ways, and both get the same arrays: as long as a block or two and a little more or less, past 256 and past 65,536, with the edges of each type in some places and numbers
that stop nothing in all others. Then they have to give the same answer, or stop with the same words, and leave the same behind, and each expression in them has to have the same type. An array
ends where a page begins that nobody may read, or begins where one ends. With --as-written it isn't blocks against plain turns but the loop as it is written, built as it ships, against the same with
little optimization. With --wasm both are WebAssembly, Node runs them, and no small lanes may be moved one by one. `--part 3/40` takes every fortieth program. LASER_AT=folder asks the compiler in there. `test.py` takes some programs by chance, as all of them take 20 minutes with 8 workers."""
import itertools, os, random, re, struct, subprocess as sp, sys, tempfile, time
from collections import Counter, namedtuple
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent), str(HERE)]                # the compiler first: there is a names.py in both
from joins import NO_SLP  # noqa: E402
BITS = {"u8": 8, "u16": 16, "u32": 32, "u64": 64, "i8": 8, "i16": 16, "i32": 32, "i64": 64}
REALS = {"f32": 32, "f64": 64}
WORDS, NONE = list(BITS), "0xffffffff"
MANY, LONG = 200, 300                                       # loops in one program, and seconds that it may take
MODES = {None: ["-O3"], "undefined": ["-O1", "-fsanitize=undefined", "-fno-sanitize-recover=all"], "wasm": ["-O3", "-fno-stack-protector"]}      # what Clang is told

Case = namedtuple("Case", "family name x y k out end before lo hi body after more near")
FAMILIES = {}


def family(f):
    """`f` gives cases. Its first line says of what."""
    FAMILIES[f.__name__] = f
    return f


def case(name, body, x="u32", y=None, k=None, out=None, end="u64", before=(), lo="0", hi="x.len", after=(), more="", near=()):
    """One loop. `x`, `y` and `out` are the types of the elements, `k` that of a value from outside, and `end` that of what is carried from turn to turn. `near` are numbers that are of interest here."""
    y, k, out, body = y or x, k or x, out or x, [body] if isinstance(body, str) else body
    if body and not re.search(r"\[[^\]]*\bi\b", "; ".join(body)) and out == x and "x.len" in hi:      # with no element there are no blocks
        body = [*body, "out[i] = x[i]"]
    return name, x, y, k, out, end, tuple(before), lo, hi, tuple(body), tuple(after), more, tuple(near)


def ends(t):
    return (0, (1 << BITS[t]) - 1) if t[0] == "u" else (-(1 << BITS[t] - 1), (1 << BITS[t] - 1) - 1)


def holds(t, u):
    """Is every `u` a `t`?"""
    if t in REALS or u in REALS:
        return t == u or t == "f64" and u == "f32"
    return ends(t)[0] <= ends(u)[0] and ends(u)[1] <= ends(t)[1]


def said(op, a, b):
    return f"{op}({a}, {b})" if op[0].isalpha() else f"({a} {op} {b})"


def number(n):
    return f"({n})" if n < 0 else str(n)


# What an operation is given. Each is a name for it and its text, and says whether it is known now.
def turns_of(t, c):
    """The number of the turn as a `t`, if the loop counts with a `c`."""
    return "i" if holds(t, c) else f"{t}(i)"


def known(op, t):
    """The numbers that are worth a look behind this operator."""
    lo, hi = ends(t)
    n = BITS[t]
    if op in ("<<", ">>", "<<%", "rotl"):
        return [0, 1, n // 2, n - 1, n]
    some = {"/": [1, 2, 3, 10, hi, lo, -1], "%": [1, 2, 3, 10, hi, lo, -1], "*": [0, 1, 2, 3, 17, hi, lo, -1], "*%": [0, 1, 3, 17, hi, lo, -1], "&": [0, 1, 15, hi // 2, hi, lo, -2]}.get(op, [0, 1, 2, hi, hi // 2, hi - 1, lo, -1])
    return [x for x in dict.fromkeys(some) if lo <= x <= hi]


def pairs(op, t, c):
    """Both operands: every kind beside every other one."""
    shift = op in ("<<", ">>", "<<%", "rotl")
    turn, first = turns_of(t, c), [number(x) for x in known(op if not shift else "+", t)]
    left = [("x", "x[i]"), ("k", "k"), ("turn", turn), ("next", f"({turn} + 1)")]
    if shift:
        right = [("y", "y[i]"), ("k", "m"), ("turn", turns_of("u32", c)), ("next", f"({turns_of('u32', c)} + 1)"), *(("known", str(n)) for n in known(op, t))]
    else:
        right = [("y", "y[i]"), ("x", "x[i]"), ("k", "k"), ("turn", turn), ("next", f"({turn} + 1)"), *(("known", number(n)) for n in known(op, t))]
    for (a, x), (b, y) in itertools.product(left, right):
        if not (a == b == "k"):
            yield a, x, b, y
    for n in first:
        for b, y in right:
            if b not in ("known", "k", "x"):
                yield "known", (f"{t}({n})" if shift or op in ("min", "max", "high") else n), b, y


def sinks(e, t, some=("store", "sum", "wide", "mix", "find")):
    """What a loop does with `e`, which is a `t`: the name of that, and what `case` needs for it."""
    wide = "u64" if t[0] == "u" else "i64" if t[0] == "i" else t
    sum_ = lambda s, line: dict(end=s, before=[f"var sum: {s}"], body=line, after=["end[0] = sum"])
    all_ = {"store": dict(out=t, body=f"out[i] = {e}"), "sum": sum_(t, f"sum += {e}"), "wide": sum_(wide, f"sum += {e}"), "mix": sum_(t, f"sum ^= {e}" if t not in REALS else f"sum = max(sum, {e})"),
            "find": dict(body=f"if {e} == 7: return u32(i)"), "both": {**sum_(t, [f"out[i] = {e}", f"sum += {e}"]), "out": t}, "in place": dict(out=t, body=f"out[i] += {e}"),
            "count": sum_("u32", f"if {e} > 3: sum += 1")}
    return [(n, all_[n]) for n in some]


ARITH = ["+", "-", "*", "/", "%", "&", "|", "^", "+%", "-%", "*%", "<<", ">>", "<<%", "min", "max", "rotl", "high"]
COMPARES = ["==", "!=", "<", ">", "<=", ">="]


@family
def ops():
    """Each operation, for each type, on every pair of operands, and each thing to do with the result."""
    for t in WORDS:
        for op in ARITH:
            if op == "high" and t[0] == "i":
                continue
            for c in dict.fromkeys(["u32", t if t[0] == "u" else "u32"]):
                for a, x, b, y in pairs(op, t, c):
                    if c != "u32" and not {a, b} & {"turn", "next"}:
                        continue
                    e = said(op, x, y)
                    for u in ("u8", "u32") if b == "y" and op in ("<<", ">>", "<<%", "rotl") else (t,):
                        for n, what in sinks(e, t):
                            yield case(f"{t} {op}: {a} {b}, {n}", x=t, y=u, k=t, lo="0", hi=length(c), near=[int(z) for z in re.findall(r"\d+", y + x) if len(z) < 21], **what)


def length(c, hi="x.len"):
    """The end of a loop that counts with a `c`."""
    return {"u32": hi, "u64": f"u64({hi})"}.get(c, f"{c}(min({hi}, {(1 << BITS[c]) - 1}))")


@family
def mixed():
    """Operands of two types, where the smaller one grows, in both orders."""
    for t, u in itertools.product(WORDS, WORDS):
        if t == u or not holds(u, t):
            continue
        for op in ["+", "-", "*", "/", "%", "&", "|", "^", "+%", "-%", "*%", "min", "max"]:
            for x, y in (("x[i]", "y[i]"), ("y[i]", "x[i]"), ("x[i]", "k"), ("k", "x[i]"), ("x[i]", turns_of(u, "u32")), (turns_of(u, "u32"), "x[i]")):
                for n, what in sinks(said(op, x, y), u, ("store", "wide", "find")):
                    yield case(f"{t} {op} {u}: {x} {y}, {n}", x=t, y=u, k=u, **what)


@family
def compares():
    """Each comparison, and each thing that may hang on it."""
    for t in [*WORDS, *REALS]:
        lo, hi = ends(t) if t in BITS else (-1, 1)
        turn = turns_of(t, "u32") if t in BITS else f"rounded(i)"
        some = [number(n) for n in dict.fromkeys([0, 1, 3, hi, hi - 1, hi // 2, lo, -1]) if lo <= n <= hi] if t in BITS else ["0", "1", "-1", "0.5", "inf", "nan", "100"]
        for op in COMPARES:
            for a, b in [("x[i]", "y[i]"), ("x[i]", "k"), ("k", "x[i]"), ("x[i]", turn), (turn, "x[i]"), *(("x[i]", n) for n in some), *((n, "x[i]") for n in some[:4]), *([("i", n) for n in ("0", "20", "255", "256", "65535")] if t == "u32" else [])]:
                if t in REALS and "rounded" in a + b:
                    a, b = (f"{t}(x[i])" if z == "x[i]" else z for z in (a, b))
                c = f"{a} {op} {b}"
                sum_ = dict(end="u32", before=["var sum: u32"], after=["end[0] = sum"])
                for n, what in (("value", dict(out="u8", body=f"out[i] = 1 if {c} else 0")), ("count", dict(**sum_, body=f"if {c}: sum += 1")), ("find", dict(body=f"if {c}: return i")),
                                ("not", dict(**sum_, body=[f"if not ({c}): continue", "sum += 3"])), ("assert", dict(out=t, body=[f"out[i] = x[i]", f"assert not ({c})"])),
                                ("either", dict(out=t, body=f"out[i] = x[i] if {c} else y[i]")), ("leave", dict(**sum_, body=[f"if {c}: break", "sum += i & 7"])), ("store", dict(out=t, body=f"if {c}: out[i] = y[i]"))):
                    yield case(f"{t} {op}: {a} {b}, {n}", x=t, near=[int(z) for z in re.findall(r"\b\d+\b", c)], **what)


@family
def casts():
    """A number as another one, with and without room for it."""
    every = [*WORDS, *REALS]
    for t, u in itertools.product(every, every):
        lo, hi = ends(u) if u in BITS else (0, 1)
        sources = [("element", "x[i]"), ("outside", "k"), ("turn", None), ("sum", "(x[i] + 1)"), ("either", "(x[i] if y[i] > 3 else k)")]
        if t in BITS:
            sources += [("masked", f"(x[i] & {n})") for n in dict.fromkeys([hi, hi + 1, hi // 2, 15]) if 0 < n <= ends(t)[1]] + [("rest", f"(x[i] % {n})") for n in (hi, hi + 1, hi + 2) if 1 < n <= ends(t)[1]]
            sources += [("shifted", f"(x[i] >> {n})") for n in dict.fromkeys([BITS[t] - BITS.get(u, 8), BITS[t] - BITS.get(u, 8) + 1, 4]) if 0 < n < BITS[t]] + ([("negative", "(-x[i])")] if t[0] == "i" else [])
        else:
            sources += [(f, f"{f}(x[i])") for f in ("floor", "nearest", "trunc")] + [("whole", None)]
        for name, e in sources:
            if name == "turn":
                e = f"{u}({turns_of(t, 'u32')})" if t in BITS else f"{u}({t}(i))"
            elif name == "whole":
                if u != ("i64" if t == "f64" else "i32"):
                    continue
                e = "whole(x[i])"
            else:
                e = f"{u}({e})"
            for n, what in sinks(e, u, ("store", "wide", "find", "count")):
                yield case(f"{u}({t}): {name}, {n}", x=t, near=[hi, hi + 1, lo, lo - 1] if u in BITS else [1 << 24, 1 << 53], **what)
        if t in BITS and u in REALS:
            for n, what in sinks("rounded(x[i])", u, ("store", "wide")):
                yield case(f"rounded {u}({t}), {n}", x=t, near=[(1 << 24) + 1, (1 << 53) + 1], **what)


@family
def carried():
    """What is carried from turn to turn: every way to change it, with every type on both sides."""
    for s, t in itertools.product(WORDS, WORDS):
        as_ = (lambda e: e) if holds(s, t) else (lambda e: f"{s}({e})")
        what = [("element", as_("x[i]")), ("masked", as_("(x[i] & 15)")), ("rest", as_("(x[i] % 10)")), ("either", as_("(x[i] if y[i] > 3 else 1)")), ("one", "1"), ("turn", turns_of(s, "u32")), ("outside", "k"),
                ("shifted", as_("(x[i] >> 3)")), ("times", as_("(x[i] * 3)"))]
        for (name, e), start in itertools.product(what, ("0", "k")):
            if t != WORDS[0] and name in ("one", "turn", "outside"):
                continue
            for line in (f"sum += {e}", f"sum -= {e}", f"sum +%= {e}", f"sum -%= {e}", f"sum *%= {e}", f"sum ^= {e}", f"sum |= {e}", f"sum &= {e}", f"sum = max(sum, {e})", f"sum = min(sum, {e})", f"sum = {e}", f"sum = {e} - sum",
                         f"sum = sum + {e}", f"sum = {e} + sum", f"if x[i] > 3: sum += {e}", f"if x[i] > 3: sum -= {e}", [f"sum += {e}", "sum += 1"], [f"sum += {e}", f"sum -= {e}"], [f"sum += {e}", "if y[i] == 3: sum = 0"],
                         [f"if y[i] == 3: end[1] = sum", f"sum += {e}"], [f"sum += {e}", "if y[i] == 3: break"]):
                yield case(f"{s} from {t}: {' and '.join(line) if isinstance(line, list) else line}, from {start}", line, x=t, k=s, end=s, before=[f"var sum: {s} = {start}"], after=["end[0] = sum"])


@family
def spans():
    """Checks that the compiler leaves out as the numbers can't be so large, just within that and just beyond."""
    for t in WORDS:
        lo, hi = ends(t)
        n, small = BITS[t], {"u16": "u8", "u32": "u16", "u64": "u32", "i16": "i8", "i32": "i16", "i64": "i32"}.get(t)
        inner = [(f"(x[i] & {c})", 0 if t[0] == "u" or c >= 0 else lo, c) for c in dict.fromkeys([1, 15, 100, hi // 2])]
        inner += [(f"(x[i] % {c})", -(c - 1) if t[0] == "i" else 0, c - 1) for c in dict.fromkeys([2, 10, 100, hi])]
        inner += [(f"(x[i] / {c})", int(lo / c) if t[0] == "i" else 0, hi // c) for c in (2, 10)] + [(f"(x[i] >> {c})", lo >> c, hi >> c) for c in (1, 4, n - 1)]
        inner += [("(100 if x[i] > 3 else 5)", 5, 100), ("min(x[i], 100)", lo, 100), ("max(x[i], 5)", 5, hi), ("(x[i] & 15) * (y[i] & 7)", 0, 105), ("((x[i] & 15) +% 7)", 7, 22), ("((x[i] & 15) *% 5)", 0, 75), ("((x[i] & 15) + (y[i] & 15))", 0, 30)]
        inner += [("((x[i] & 15) -% (y[i] & 15))", *((-15, 15) if t[0] == "i" else (0, hi)))]
        if small:
            inner += [("y[i]", *ends(small)), ("(y[i] & 63)", 0, 63), (f"{t}(y[i])", *ends(small)), (f"({t}(y[i]) * y[i])", 0 if t[0] == "u" else ends(small)[0] * ends(small)[1], ends(small)[0] ** 2 or ends(small)[1] ** 2)]
        for e, a, b in inner:
            outer = [f"({e} + {c})" for c in (hi - b, hi - b + 1) if lo <= c <= hi] + [f"({c} + {e})" for c in (hi - b, hi - b + 1) if lo <= c <= hi]
            outer += [f"({number(c)} - {e})" for c in (lo + b, lo + b - 1, hi + a, hi + a + 1) if lo <= c <= hi] + [f"({e} - {number(c)})" for c in (a - lo, a - lo + 1) if lo <= c <= hi]
            outer += [f"({e} * {number(c)})" for c in {hi // max(1, b), hi // max(1, b) + 1, *((lo // min(-1, a), lo // min(-1, a) + 1, -1) if t[0] == "i" else ())} if lo <= c <= hi]
            outer += [f"({e} << {c})" for c in {n - max(1, b.bit_length()) - (t[0] == "i"), n - max(1, b.bit_length()) - (t[0] == "i") + 1} if 0 < c < n]
            outer += [f"({e} / {number(c)})" for c in ((3, -1) if t[0] == "i" else (3,))] + [f"({e} % {number(c)})" for c in ((3, -1) if t[0] == "i" else (3,))]
            for u in WORDS:                                 # and as another type, where that is about to fit
                if u != t and (abs(ends(u)[1] - b) <= 1 or b in (15, 100, 105, 255, 127)):
                    outer.append(f"{u}({e})")
            for o in dict.fromkeys(outer):
                u = o.split("(")[0] or t
                for name, what in sinks(o, u, ("store", "wide", "both")):
                    yield case(f"{t}: {o}, {name}", x=t, y=small or t, near=[int(z) for z in re.findall(r"\b\d+\b", o)], **what)
            for s in WORDS:                                 # sums whose parts have only so many bits
                if s[0] == t[0] and BITS[s] >= n:
                    yield case(f"{s} of {t}: sum of {e}", f"sum += {e}", x=t, y=small or t, end=s, before=[f"var sum: {s}"], after=["end[0] = sum"], near=[int(z) for z in re.findall(r"\b\d+\b", e)])


@family
def counters():
    """Loops that count with each type, from anywhere to anywhere, up to the last number that there is, and elements beside the turn's own."""
    for c in ("u8", "u16", "u32", "u64"):
        top = (1 << BITS[c]) - 1
        lows = ["0", "1", "3", "16", f"{c}(min(m, {top}))", "k"] + [str(top - n) for n in (16, 18, 64, 66, 80, 130)] * (c in ("u8", "u16"))
        few = c in ("u8", "u16")                            # no number of a larger one may be the end, or a loop that looks at no element goes on for years
        highs = [length(c), f"{c}(min(m, {top}))" if few else f"{c}(min(m, x.len + 3))", length(c, "x.len / 2"), "k" if few else "min(k, x.len + 3)"] + [str(top)] * few
        bodies = [f"out[i] = {e}" for e in ("i", "i + 1", "i + 2", "i + 3", "i - 1", "i + 100", "1 + i", "i + k", "k + i", "i + k + 1", "(k + i) - 1", "k + (i - 1)", "(i - 1) + k", "(i + 1) + k", "i * 2", "i * 3", "i * i", "i << 1", "i % 7", "i / 3", "i >> 2",
                                            "k - i", "i - k", "200 - i", "i ^ k", "i & 63", "i +% k", "i -% k", "i +% 200", "min(i, k)", "i + (k & 3)", "(k & 3) + i", "i + k / 2", "(i + k) * 2", "~i", "(i + 1) - k", "(i + 2) - 1", "(i - 1) + 1", "(k + i - 1) + 1")]
        bodies += [f"out[i] = x[{e}]" for e in ("i + 1", "i - 1", "i + 2", "i + k", "k + i", "k + i - 1", "i + k + 1", "(i - 1) + k", "i + (k & 3)", "k", "0", "5", "k + 1", "i + m", "m + i", "i + m - 1")]
        bodies += [f"out[{e}] = x[i]" for e in ("i + 1", "i - 1", "i + 2", "i + k", "k + i - 1", "k + i + 1", "i + (k & 3)", "i + m")]
        bodies += [["out[i] = x[i + 1]", "sum += i"], ["sum += x[i]", "out[i + 1] = x[i]"], ["out[i] = out[i + 1]"], ["out[i] = out[i + k]"], ["out[i] = out[i] + x[i]"], ["if x[i] == i: sum += 1"]]
        bodies += [[line, "out[i] = x[i]"] for line in ("if i == k: return u32(i)", "if i + k == 100: break", "if i > 250: sum += i", "sum += i", "sum += i + 1", "sum += i * 2", "sum += i + k", "sum += k", "sum += k - i", "sum += i +% k")]
        bodies += [ ["sum += x[i + 1] & 3", "out[i] = x[i]"], ["sum += 1 if x[i] > i else 2"]]
        for lo, hi, body in itertools.product(lows, highs, bodies):
            body = [body] if isinstance(body, str) else body
            near = lo.isdigit() and int(lo) > 100           # then there are no turns, or so few that C knows it
            if re.search(r"\bk\b", lo) and re.search(r"\bk\b", hi) or "m," in lo and "m," in hi or near and (hi == "k" or "/ 2" in hi or hi.isdigit() and int(hi) - int(lo) < 64) or few and " m" in str(body).replace("(m,", ""):
                continue
            yield case(f"{c}: {lo} to {hi}, {body}", body, x=c, end="u64", lo=lo, hi=hi, before=["var sum: u64"] * ("sum" in str(body)), after=["end[0] = sum"] * ("sum" in str(body)), near=[top - n for n in (0, 1, 15, 16, 17, 63, 64, 65, 100, 255, 256, 300)] + [250, 255, 256, 257, 1 << 62, 1 << 63])


@family
def single():
    """What takes one number, and the functions on floats."""
    for t in WORDS:
        some = [("minus", "(-{})")] * (t[0] == "i") + [("not", "(~{})")] + [("abs", "abs({})")] * (t[0] == "i") + [(f, f + "({})") for f in ("reverse_bits", "reverse_bytes") if t[0] == "u"]
        for (name, f), (a, e) in itertools.product(some, (("element", "x[i]"), ("outside", "k"), ("turn", turns_of(t, "u32")), ("next", f"({turns_of(t, 'u32')} + 1)"), ("sum", "(x[i] + y[i])"), ("twice", None))):
            e = f.format("x[i]") if a == "twice" else e
            for n, what in sinks(f.format(e), t, ("store", "sum", "wide", "find", "in place")):
                yield case(f"{name} {t}: {a}, {n}", x=t, **what)
        for f, e in itertools.product(("ones", "leading", "trailing") if t[0] == "u" else (), ("x[i]", "k", turns_of(t, "u32"), "(x[i] ^ y[i])")):
            for n, what in sinks(f"{f}({e})", "u32", ("store", "sum", "find", "count")):
                yield case(f"{f} {t}: {e}, {n}", x=t, **what)
    for t in REALS:
        as_ = "rounded(i)"
        elements = [("x[i]", "y[i]"), ("x[i]", "k"), ("k", "x[i]"), ("x[i]", "x[i]"), *(("x[i]", n) for n in ("0", "1", "2", "0.5", "3", "-1", "inf", "nan")), *((n, "x[i]") for n in ("0", "1", "2.5", "inf")), ("x[i]", f"f32({as_})" if t == "f32" else as_)]
        for op, (a, b) in itertools.product(("+", "-", "*", "/", "%", "min", "max", "min_number", "max_number"), elements):
            for n, what in sinks(said(op, a, b), t, ("store", "sum", "mix", "find", "count", "in place")):
                yield case(f"{t} {op}: {a} {b}, {n}", x=t, **what)
        for f in ("floor", "ceil", "trunc", "nearest", "sqrt", "abs", "-"):
            for e, (n, what) in itertools.product(("x[i]", "(x[i] + y[i])", "k"), sinks(f"{f}({{}})", t, ("store", "sum", "mix", "find", "count"))):
                yield case(f"{t} {f}: {e}, {n}", x=t, **{**what, "body": what["body"].replace("{}", e)})
        yield from (case(f"{t} {f}", f"out[i] = 1 if {f}(x[i]) else 0", x=t, out="u8") for f in ("is_nan", "is_finite"))
        w = "u" + t[1:]
        yield case(f"bits {t}", "out[i] = bits(x[i])", x=t, out=w)
        yield case(f"of_bits {t}", "out[i] = of_bits(x[i])", x=w, out=t)
        for e in ("fused(x[i], y[i], k)", "fused(x[i], x[i], y[i])", "x[i] * y[i] + k", "x[i] * k - y[i]", "(x[i] + y[i]) + k", "x[i] + (y[i] + k)"):
            yield from (case(f"{t} {e}, {n}", x=t, **what) for n, what in sinks(e, t, ("store", "sum")))


RECORDS = [{"a": "u8", "b": "u8"}, {"a": "i8", "b": "u8"}, {"a": "u16", "b": "u16"}, {"a": "u8", "b": "i8", "c": "u16"}, {"a": "u32", "b": "u32"}, {"a": "i32", "b": "u16", "c": "bool", "d": "u8"}, {"a": "f32", "b": "u32"}, {"a": "f32", "b": "f32"}, {"a": "u8", "b": "u8", "c": "u8"},
           {"a": "u64", "b": "u64"}, {"a": "u64", "b": "i32", "c": "u32"}, {"a": "i64", "b": "f64"}, {"a": "bool", "b": "bool"}, {"a": "u16", "b": "i16", "c": "i32"}, {"a": "u32", "b": "u32", "c": "u32"}, {"a": "bool", "b": "u8", "c": "i16", "d": "i32"},
           {"a": "u16", "at": "u16[3]"}, {"a": "u32", "at": "i8[4]"}, {"a": "u32", "at": "u32[3]"}, {"a": "u16", "in": "In"}, {"a": "f32", "in": "In", "c": "i16"}, {"in": "In", "b": "In"}]
IN = {"p": "u8", "q": "i8"}


def parts(t, way=""):
    """The words in a field, each with the way to it."""
    if t == "In":
        return [(f"{way}.{n}", u) for n, u in IN.items()]
    m = re.fullmatch(r"(\w+)\[(\d+)\]", t)
    return [(f"{way}[{k}]", m[1]) for k in range(int(m[2]))] if m else [(way, t)]


@family
def records():
    """Parts of records: reading, changing, copying and comparing them, in records that are one word and in larger ones."""
    for k, r in enumerate(RECORDS):
        R, F, G = f"R{k}", *list(r)[:2]
        text = "record In:\n" + "".join(f"\t{n}: {x}\n" for n, x in IN.items()) + f"record {R}:\n" + "".join(f"\t{n}: {x}\n" for n, x in r.items())
        one = {"bool": "true", "f32": "1.5", "f64": "1.5", "In": "In(p: 1, q: 2)", "u16[3]": "[1, 2, 3]", "i8[4]": "[1, 2, 3, 4]", "u32[3]": "[1, 2, 3]"}
        made = f"{R}({', '.join(f'{n}: ' + (f'y[i].{n}' if j % 2 else f'x[i].{n}') for j, n in enumerate(r))})"
        bodies = [("copy", ["out[i] = x[i]"]), ("made", [f"out[i] = {made}"]), ("same", ["if x[i] == y[i]: sum += 1"]), ("other", ["if x[i] != y[i]: return i"]), ("either", ["out[i] = x[i] if y[i] == x[i] else y[i]"]), ("named", ["let v = x[i]", f"out[i].{F} = v.{F}", f"out[i].{G} = v.{G}"]),
                  ("zero", [f"out[i] = {R}()"]), ("known", [f"out[i] = {R}({', '.join(f'{n}: {one.get(x, 3)}' for n, x in r.items())})"]), ("edit", ["edit e = out[i]", f"e.{F} = x[i].{F}", f"e.{G} = y[i].{G}"]), ("swap", ["let was = out[i]", "out[i] = x[i]", f"out[i].{F} = was.{F}"])]
        for n, x in [(n + way, u) for n, t in r.items() for way, u in parts(t)] + [(n, t) for n, t in r.items() if len(parts(t)) > 1]:
            bodies += [(f"set {n}", [f"out[i].{n} = x[i].{n}"]), (f"set {n} if", [f"if y[i].{n} == x[i].{n}: out[i].{n} = x[i].{n}"])]
            if x in BITS:
                bodies += [(f"{o} {n}", [f"out[i].{n} {o}= x[i].{n}"]) for o in ("+", "-", "*", "+%", "^", "/")] + [(f"sum {n}", [f"sum += {'u64' if x[0] == 'i' else ''}({f'x[i].{n}'}{' & 15' if x[0] == 'i' else ''})"]), (f"turn {n}", [f"out[i].{n} = {turns_of(x, 'u32')}"]), (f"next {n}", [f"out[i].{n} = x[i + 1].{n}"]),
                           (f"far {n}", [f"out[i].{n} = x[m + i].{n}"]), (f"find {n}", [f"if x[i].{n} == 3: return i"]), (f"known {n}", [f"out[i].{n} = 7"])]
            elif len(parts(x)) > 1:
                bodies += [(f"swap {n}", [f"let was = out[i].{n}", f"out[i].{n} = x[i].{n}", f"if y[i].{n} == was: sum += 1"]), (f"known {n}", [f"out[i].{n} = {one[x]}"])]
            elif x == "bool":
                bodies += [(f"flag {n}", [f"if x[i].{n}: sum += 1"]), (f"not {n}", [f"out[i].{n} = not x[i].{n}"]), (f"and {n}", [f"out[i].{n} = x[i].{n} and y[i].{n}"])]
            else:
                bodies += [(f"{o} {n}", [f"out[i].{n} = out[i].{n} {o} x[i].{n}"]) for o in ("+", "*")]
        for name, body in bodies:
            yield case(f"{r}: {name}", body, x=R, k="u32", end="u64", before=["var sum: u64"] * ("sum" in str(body)), after=["end[0] = sum"] * ("sum" in str(body)), more=text)


@family
def flags():
    """Arrays of `bool`, which are bytes in memory and one bit in a turn."""
    values = ["x[i]", "not x[i]", "x[i] and y[i]", "x[i] or y[i]", "x[i] == y[i]", "x[i] != y[i]", "(x[i] if y[i] else out[i])", "true", "x[i] == false", "not (x[i] and out[i])", "i & 1 == 0", "i > m", "x[i] and i < m", "x[i] or y[i] and out[i]", "(true if x[i] else y[i])", "x[i + 1]", "x[m]", "x[0]"]
    for e in values:
        for line in (f"out[i] = {e}", f"if {e}: sum += 1", f"if {e}: return i", f"if {e}: continue; sum += 1", f"seen = seen or {e}; sum += 1 if seen else 0", f"seen = {e}", f"sum += u32({e})", f"assert not ({e})", f"if {e}: out[i] = y[i]", f"if seen: out[i] = {e}; seen = {e}", f"sum += 3 if {e} else 5"):
            body = line.split("; ")
            yield case(f"{line}", body, x="bool", k="bool", end="u32", before=["var sum: u32"] * ("sum" in line) + ["var seen = k"] * ("seen" in line), after=["end[0] = sum"] * ("sum" in line) + ["end[1] = 1 if seen else 0"] * ("seen" in line))
    for t in WORDS:
        for line in (f"out[i] = x[i] > 3", "out[i] = x[i] == y[i]", f"out[i] = {t}(x[i] & 1) == 1", "out[i] = x[i] != 0 and y[i] / x[i] == 1", "out[i] = k > x[i]"):
            yield case(f"{t}: {line}", line, x=t, out="bool")


@family
def flow():
    """Ways through a turn: conditions in each other, `match`, loops of a known length, functions that end early and that may fail, and names for places."""
    for t in WORDS:
        s = "u64" if t[0] == "u" else "i64"
        more = (f"fn early_{t}(a, b: {t}) -> {t}:\n\tif a > b: return a - b\n\tif a == b: return 1\n\treturn b\nfn inner_{t}(a: {t}) -> {t}:\n\tfor j in 0..<4:\n\t\tif a == {t}(j): return 9\n\treturn a\n"
                f"fn may_{t}(a: {t}) -> {t} or Bad{t}:\n\tif a == 7: return Bad{t}.One\n\tif a > 100: return Bad{t}.Two\n\treturn a + 1\nfn sure_{t}(a: {t}) -> {t}:\n\tassert a != 13\n\treturn a / 2\nfn through_{t}(a: {t}) -> {t} or Bad{t}:\n\tlet b = try may_{t}(a)\n\treturn b + 1\nsum Bad{t}: One, Two\n")
        bodies = [["if x[i] > 3:", "\tif y[i] > 3: sum += 1", "\telse: sum += 2", "else: sum += 3"], ["if x[i] > 3 and y[i] < 100: out[i] = x[i]", "else: out[i] = y[i]"], ["if x[i] > 3 or y[i] / x[i] == 1: sum += 1"], ["if x[i] != 0 and y[i] / x[i] == 1: sum += 1"],
                  ["match x[i]:", "\t0: out[i] = 1", "\t1..<5: out[i] = 2", "\t5, 7: out[i] = y[i]", "\t_: out[i] = x[i]"], ["match x[i]:", "\t0: return i", "\t1: break", "\t2: continue", "\t3: sum += 5", "\t_: pass", "sum += 1"],
                  ["for j in 0..<4: sum += 1 if x[i] > 3 else 2"], ["for j in 0..<4:", "\tif x[i] == y[i]: break", "\tsum += 1"], ["for j in 0..<5:", f"\tif x[i] == {t}(j): continue", "\tsum += 1"],
                  [f"out[i] = early_{t}(x[i], y[i])"], [f"out[i] = inner_{t}(x[i])"], [f"out[i] = sure_{t}(x[i])"], [f"let v = may_{t}(x[i]) else: 5", "out[i] = v"], [f"let v = may_{t}(x[i]) else: continue", "out[i] = v"], [f"let v = may_{t}(x[i]) else: break", "out[i] = v"], [f"let v = may_{t}(x[i]) else: return i", "out[i] = v"],
                  [f"match may_{t}(x[i]):", "\tFine(v): out[i] = v", "\tFailed(why): out[i] = 3 if why == Bad" + t + ".One else 4"], [f"if fine(may_{t}(x[i])): sum += 1"], [f"if may_{t}(x[i]) == Bad{t}.Two: sum += 1"], [f"let v = through_{t}(x[i]) else: 0", "out[i] = v"],
                  ["let v = x[i] + y[i] else: 1", "out[i] = v"], ["let v = x[i] * y[i] - 1 else: continue", "sum += 1", "out[i] = v"], ["let v = y[i + 1] else: 9", "out[i] = v"], ["let v = x[i] / y[i] else: 9", "out[i] = v"], ["out[i] = x[i] + 1 else: pass"], [f"let v = u8(x[i]) else: 200", "sum += v"],
                  ["read e = x[i]", "edit o = out[i]", "o = e", "if e == 3: o = y[i]"], ["var v = x[i]", "if v > 3: v = y[i]", "v /= 2", "out[i] = v"], ["let was = last", "last = x[i]", "out[i] = was"], ["if x[i] == last: sum += 1", "last = x[i]"], ["last = max(last, x[i])", "out[i] = last"],
                  ["if x[i] > last:", "\tlast = x[i]", "\tsum = i"], ["out[i] = x[i]", "out[i] += 1"], ["out[i] = x[i]", "if y[i] == 3: return i", "sum += 1"], ["sum += 1", "out[i] = x[i] + y[i]"], ["out[i] = x[i] + y[i]", "last = x[i] - y[i]"], ["assert x[i] != 13", "out[i] = x[i]"], ["out[i] = x[i]", "assert x[i] != 13"],
                  ["if y[i] == 3: last = x[i]", "sum += 1"], ["flag = flag or x[i] == 3", "if flag: sum += 1"], ["flag = x[i] > y[i]", "out[i] = 1 if flag else 0"], ["seen = seen or x[i] == 7", "sum += 1 if seen else 0"]]
        for body in bodies:
            text = str(body)
            before = [f"var sum: {'u64'}"] * ("sum" in text) + [f"var last: {t} = k"] * ("last" in text) + ["var flag = false"] * ("flag" in text) + ["var seen = false"] * ("seen" in text)
            for lo, hi in (("0", "x.len"), ("m", "x.len")):
                yield case(f"{t}: {'; '.join(x.strip() for x in body)}, from {lo}", body, x=t, end="u64", before=before, lo=lo, hi=hi, more=more,
                           after=["end[0] = sum"] * ("sum" in text) + [f"end[1] = u64(last & {ends(t)[1]})"] * ("last" in text), near=[100, 101, 13, 7])


@family
def homes():
    """What is carried may be a word of the caller, a part of a record, an element, or have a second name."""
    for s, t in itertools.product(WORDS, WORDS):
        if not (s == t or holds(s, t) and BITS[t] == 8):
            continue
        for line in ("{n} += x[i]", "{n} -= x[i]", "{n} +%= x[i]", "{n} ^= x[i]", "{n} = max({n}, x[i])", "{n} = x[i]", "if y[i] > 3: {n} += x[i]", "{n} += 1", "if y[i] == 3: return i; {n} += x[i]", "{n} += x[i]; if y[i] == 3: break", "out[i] = x[i]; {n} += x[i] & 15"):
            body, held = lambda n: line.replace("{n}", n).split("; "), f"record Held{s}:\n\ta: {s}\n\tn: {s}\n\tc: u8\n\t_: u8[{BITS[s] // 8 - 1}]\n".replace("\t_: u8[0]\n", "")
            given = f"x: {t}[], y: {t}[], m: u32, edit out: {t}[]) -> u32:\n\tfor i in 0..<x.len:\n\t\t"
            name = f"{s} from {t}: {line.replace('{n}', 'n')}"
            yield case(f"{name}, in a word of the caller", [], x=t, k=s, end=s, lo="0", hi="0", more=f"fn turns{{N}}(edit n: {s}, {given}" + "\n\t\t".join(body("n")) + f"\n\treturn {NONE}", before=[f"var n: {s} = k", "let gives = turns{N}(edit n, x, y, m, edit out)", "end[0] = n", "if gives != 0xffffffff: return gives"])
            yield case(f"{name}, in a record of the caller", [], x=t, k=s, end=s, lo="0", hi="0", more=held + f"fn turns{{N}}(edit s: Held{s}, {given}" + "\n\t\t".join(body("s.n")) + f"\n\treturn {NONE}", before=[f"var s: Held{s}", "s.n = k", "s.a = 1", "let gives = turns{N}(edit s, x, y, m, edit out)", "end[0] = s.n", "end[1] = s.a", "if gives != 0xffffffff: return gives"])
            yield case(f"{name}, in a record", body("s.n"), x=t, k=s, end=s, more=held, before=[f"var s: Held{s}", "s.n = k"], after=["end[0] = s.n", "end[1] = s.a"])
            yield case(f"{name}, in an array", body("ns[1]"), x=t, k=s, end=s, before=[f"var ns: {s}[3]", "ns[1] = k"], after=["end[0] = ns[1]", "end[1] = ns[2]"])
            yield case(f"{name}, in an element of C", body("end[0]"), x=t, k=s, end=s, before=["end[0] = k"])
            yield case(f"{name}, by another name", body("n"), x=t, k=s, end=s, before=[f"var s: {s}[2] = [k, 1]", "edit n = s[0]"], after=["end[0] = s[0]", "end[1] = s[1]"])
            yield case(f"{name}, read by another name", [*body("n"), f"last = too"], x=t, k=s, end=s, before=[f"var n: {s} = k", f"var last: {s}", "read too = n"], after=["end[0] = n", "end[1] = last"])


@family
def lets():
    """A smaller number that a `let`, a function or a result makes larger: by when does it have the larger type?"""
    for t, u in itertools.product(WORDS, WORDS):
        if t == u or not holds(u, t):
            continue
        hi = ends(t)[1]
        for e in ("x[i]", "~x[i]", "x[i] <<% 4", "x[i] >> 1", "x[i] +% 1", "x[i] *% 3", "x[i] -% 1", "x[i] / 3", "x[i] + 1", f"max(x[i], {hi})", f"rotl(x[i], 3)", f"({hi} if x[i] > 3 else 1)", "x[i] ^ y[i]", "x[i] & y[i]", *(["-x[i]", "abs(x[i])"] if t[0] == "i" else ["reverse_bits(x[i])"])):
            for name, use in (("store", ["out[i] = v"]), ("sum", ["sum += v"]), ("more", [f"out[i] = v + {hi}"]), ("times", ["out[i] = v * v"]), ("left", ["out[i] = v <<% 7"]), ("not", ["out[i] = ~v"]), ("less", [f"out[i] = 1 if v > {hi - 1} else 0"]), ("known", [f"out[i] = v + BIG_{t}_{u}"])):
                about = dict(x=t, y=t, k=u, out=u, end=u, more=f"const BIG_{t}_{u}: {u} = {hi + 1}\n", before=[f"var sum: {u}"] * (name == "sum"), after=["end[0] = sum"] * (name == "sum"), near=[hi, 3])
                yield case(f"{u} of {t}: let {e}, {name}", [f"let v: {u} = {e}", *use], **about)
                yield case(f"{u} of {t}: a function takes {e}, {name}", [use[0].replace("v", f"same{{N}}({e})")] if name != "sum" else [f"sum += same{{N}}({e})"], **{**about, "more": about["more"] + f"fn same{{N}}(v: {u}) -> {u}: return v"})
                yield case(f"{u} of {t}: a function gives {e}, {name}", [f"let v = made{{N}}(x[i], y[i])", *use], **{**about, "more": about["more"] + f"fn made{{N}}(a, b: {t}) -> {u}: return " + e.replace("x[i]", "a").replace("y[i]", "b")})


@family
def places():
    """Where elements lie: in arrays and lists of the function, in records, tables and rows, in pieces, and in places with two names."""
    some = lambda t: [0, 1, 2, 3, 5, 7, *ends(t), 100] if t in BITS else ["0", "1.5", "-2", "inf", "0.1"]
    for t in [*WORDS, *REALS]:
        box = f"record Box{t}:\n\titems: {t}[300]\n\tlen: u32\n\tmore: {t}[3][100]\n" + (f"\t_: u8[4]\n" if t in ("u64", "i64", "f64") else "")
        table = f"const TAB{t}: {t}[] = [{', '.join(number(x) if t in BITS else x for x in (some(t) * 20)[:90])}]\n"
        fill, back = [f"for j in 0..<min(x.len, 300): NAME[j] = x[j]"], ["for j in 0..<min(out.len, NAME.len): out[j] = NAME[j]"]
        own = lambda n, lines: [x.replace("NAME", n) for x in lines]
        for line in ("NAME[i] = y[i]", "NAME[i] += y[i]", "NAME[i] = NAME[i + 1]", "NAME[i + 1] = NAME[i]", "NAME[i] = NAME[0]", "NAME[i] = NAME[m]", "NAME[i] = NAME[i] * 2", "if NAME[i] == y[i]: return i", "NAME[m] = y[i]", "NAME[i] = y[i]; NAME[i + 1] = y[i]", "NAME[i] = y[i]; NAME[0] = 1", "sum += 1 if NAME[i] > y[i] else 0"):
            sums = dict(before=["var sum: u32"], after=["end[0] = sum"]) if "sum" in line else dict(before=[], after=[])
            for name, there, end in (("an array", [f"var own: {t}[300]"], "own"), ("a list", [f"var own: {t}[+]", "own.add_all(x)"], "own"), ("a record", [f"var box: Box{t}"], "box.items"), ("a row", [f"var box: Box{t}"], "box.more[1]"), ("some row", [f"var box: Box{t}", "let r = m & 1"], "box.more[r]"),
                                     ("a name for a row", [f"var box: Box{t}", "edit row = box.more[2]"], "row"), ("a piece", ["edit p = out[m..<out.len]"], "p"), ("a piece of so many", [f"var own: {t}[300]", "edit p = own[m & 7..+200]"], "p")):
                if name == "a list" and "= 1" in line and False:
                    continue
                first = own(end, fill) if name in ("an array", "a record") else [f"for j in 0..<min(x.len, 100): {end}[j] = x[j]"] if "row" in name else [f"for j in 0..<min(x.len, 200): p[j] = x[j]"] if name == "a piece of so many" else []
                last = own(end, back) if not name.startswith("a piece") else ["for j in 0..<min(out.len, own.len): out[j] = own[j]"] * (name != "a piece")
                yield case(f"{t} in {name}: {own(end, [line])[0]}", own(end, line.split("; ")), x=t, k="u32", end="u32", more=box, before=[*there, *first, *sums["before"]], after=[*sums["after"], *last], hi=f"min(y.len, {end}.len)")
        for line in (f"out[i] = TAB{t}[i]", f"out[i] = x[i] + TAB{t}[i]", f"if x[i] == TAB{t}[i]: sum += 1", f"out[i] = TAB{t}[m]", f"out[i] = TAB{t}[3]"):
            yield case(f"{t}, a table: {line}", line, x=t, k="u32", end="u32", more=table, before=["var sum: u32"] * ("sum" in line), after=["end[0] = sum"] * ("sum" in line))
        for line in ("q[i] = out[i]", "out[i] = q[i]", "q[i] = x[i]; out[i] = y[i]", "out[i] = x[i]; sum += 1 if q[i] == x[i] else 0", "q[i] = q[i] + out[i]", "q[0] = x[i]", "out[i] = q[0]", "q[i] = x[i]; if out[i] == y[i]: return i"):
            for lo in ("0", "1", "2", "16", "m"):
                yield case(f"{t}, two names, {lo} apart: {line}", line.split("; "), x=t, k="u32", end="u32", before=[f"edit q = out[{lo}..<out.len]", *["var sum: u32"] * ("sum" in line)], after=["end[0] = sum"] * ("sum" in line), hi="min(x.len, q.len)")
        for line in ("out[i * w + j] = x[i * w + j]", "out[i * w + j] = x[i + j]", "sum += 1 if x[i * w + j] > y[j] else 0", "out[i * w + j] += x[j]", "if x[i * w + j] == y[j]: break", "out[i * w + j] = out[j]", "out[j] = x[i * w + j]", "out[w * i + j + 1] = x[j]"):
            yield case(f"{t}, rows: {line}", ["for j in 0..<w:", "\t" + line], x=t, k="u32", end="u32", before=["let w = x.len / 3", "var sum: u32"], after=["end[0] = sum"], lo="0", hi="3")
        for head, line in (("for e in x:", "sum += 1 if e == 3 else 0"), ("for edit e in out:", "e += 1"), ("for edit e, j in out:", "e = x[j]"), ("for e in x[m..<x.len]:", "sum += 1 if e == 3 else 0"), ("for e, j in x[m..<x.len]:", "out[j] = e"), ("for edit e, j in out[1..<out.len]:", "e = x[j]"),
                           ("for edit e in out[m..<out.len]:", "e = 7"), ("for e, j in x:", "if e == y[j]: return j"), ("for edit e, j in out:", "e = e + x[j]")):
            yield case(f"{t}, {head} {line}", [], x=t, k="u32", end="u32", lo="0", hi="0", before=["var sum: u32", head, "\t" + line, "end[0] = sum"])


@family
def rooms():
    """Loops that make a list longer: see roomy.py. In the end the list is copied to where C sees it."""
    for t in [*WORDS, *REALS]:
        seven = "7"
        adds = [("element", "x[i]"), ("outside", "k"), ("known", seven), ("sum", "x[i] + y[i]"), ("either", "(x[i] if y[i] > 3 else k)"), *([("turn", turns_of(t, "u32"))] if t in BITS else [])]
        for (name, e), way, room, start in itertools.product(adds, ("", "if y[i] == 3: continue", "if y[i] == 3: break", "if y[i] == 3: return i", "if x[i] != y[i]: "), ("", "xs.room(x.len / 2)", "xs.room(x.len)", "xs.room(1)"), ("0", "m")):
            line = [f"{way}xs.add({e})"] if way.endswith(": ") else [way] * bool(way) + [f"xs.add({e})"]
            for more in ([], ["sum += 1"], ["ys.add(i)"], [f"xs.add({e})"]):
                if more and (room or start == "m"):
                    continue
                yield case(f"{t}: add {name}, {way or 'always'}, {room or 'no room'}, from {start}, {more}", line + more, x=t, end="u32", lo=start, before=[f"var xs: {t}[+]", *[room] * bool(room), *["var sum: u32"] * ("sum" in str(more)), *["var ys: u32[+]"] * ("ys" in str(more))],
                           after=["end[0] = xs.len", *["end[1] = sum"] * ("sum" in str(more)), *["for z in ys: end[1] = end[1] *% 31 +% z"] * ("ys" in str(more)), "for j in 0..<min(xs.len, out.len): out[j] = xs[j]"])


class Tree:
    """An expression by chance, of any depth, with every type in it."""

    def __init__(self, r, c):
        self.r, self.c, self.t, self.u, self.k = r, c, r.choice(WORDS), r.choice(WORDS), r.choice(WORDS)
        self.names = [("x[i]", self.t), ("x[i]", self.t), ("y[i]", self.u), ("k", self.k), ("i", c), ("m", "u32"), ("x.len", "u32")]

    def leaf(self, t):
        e, u = self.r.choice(self.names)
        if self.r.random() < 0.2:
            lo, hi = ends(t)
            return number(self.r.choice([n for n in (0, 1, 2, 3, 7, 15, 16, 100, 255, 256, 257, hi, hi - 1, hi // 2, hi // 2 + 1, lo, lo + 1, -1, -2) if lo <= n <= hi]))
        if e in ("x[i]", "y[i]") and self.r.random() < 0.06:
            e = e.replace("i]", self.r.choice(["i + 1]", "i + 2]", "i - 1]", "0]", "m]"]))
        return e if u == t or holds(t, u) and (t[0] == u[0]) and self.r.random() < 0.5 else f"{t}({e})" if self.r.random() < 0.6 else f"{t}({e} & {self.r.choice([1, 15, 63, 127])})"

    def value(self, t, deep):
        r = self.r
        if not deep or r.random() < 0.1:
            return self.leaf(t)
        a, b, how = self.value(t, deep - 1), self.value(t, r.randrange(deep)), r.random()
        a, b = (b, a) if r.random() < 0.4 else (a, b)
        if how < 0.5:
            return said(r.choice(["+", "+", "+", "-", "*", "&", "|", "^", "+%", "-%", "*%", "min", "max"]), a, b)
        if how < 0.6:
            return said(r.choice(["/", "%"]), a, r.choice([b, f"({b} | 1)", "3", "10", number(ends(t)[1])]))
        if how < 0.75:
            return said(r.choice(["<<", ">>", ">>", "<<%", "<<%", "rotl"]), a if not a.lstrip("(-").rstrip(")").isdigit() else f"{t}({a})", r.choice(["1", "3", str(BITS[t] - 1), "i", "i & 7", "m", self.leaf("u32")]) if self.c == "u32" else r.choice(["1", "3", "m", str(BITS[t] - 1)]))
        if how < 0.87:
            u = r.choice(WORDS)
            return f"{t}({self.value(u, deep - 1)})"
        if how < 0.94:
            return f"({a} if {self.truth(deep - 1)} else {b})"
        return f"(~{a})" if t[0] == "u" or r.random() < 0.3 else r.choice([f"(-{a})", f"abs({a})"])

    def truth(self, deep):
        t = self.r.choice([self.t, self.u, self.k, self.c])
        c = f"{self.value(t, deep)} {self.r.choice(COMPARES)} {self.leaf(t)}"
        return c if self.r.random() < 0.7 else f"({c} {self.r.choice(['and', 'or'])} {self.value(t, 0)} {self.r.choice(COMPARES)} {self.leaf(t)})"


@family
def trees():
    """Larger expressions by chance: 24,000 of them, and with TREES=5 five times as many others."""
    for n in range(24000 * int(os.environ.get("TREES", "0")), 24000 * (int(os.environ.get("TREES", "0")) + 1)):
        r = random.Random(f"tree {n}")
        g = Tree(r, r.choice(["u32", "u32", "u32", "u64", "u16", "u8"]))
        s, deep, before, body, after = r.choice(WORDS), r.choice([1, 2, 2, 3]), [], [], []
        o = r.choice([g.t, s, r.choice(WORDS)])
        for _ in range(r.choice([1, 1, 2, 3])):
            how = r.random()
            if how < 0.4:
                body.append(r.choice(["", "", f"if {g.truth(1)}: "]) + f"out[i] {r.choice(['=', '=', '+=', '+%=', '^='])} {g.value(o, deep)}")
            elif how < 0.75:
                body.append(r.choice(["", "", f"if {g.truth(1)}: "]) + f"sum {r.choice(['+=', '+=', '+=', '-=' if s[0] == 'i' else '+=', '+%=', '^=', '|='])} {g.value(s, deep)}")
            elif how < 0.85:
                v = f"v{len(body)}"
                u = r.choice([g.t, s, "u32"])
                body.append(f"let {v}: {u} = {g.value(u, deep)}")
                g.names += [(v, u)] * 2
            else:
                body.append(f"if {g.truth(deep)}: {r.choice(['continue', 'break', 'return u32(i)', 'sum = 1', 'sum = ' + g.value(s, 1)])}" if r.random() < 0.8 else f"assert {g.truth(1)}")
        body += ["out[i] = " + g.leaf(o)] * (not re.search(r"out|sum", str(body)))
        body += ["sum += 1 if x[i] > 3 else 0"] * (not re.search(r"[xy]\[i|out\[i", str(body)))
        yield case(f"tree {n}", body, x=g.t, y=g.u, k=g.k, out=o, end=s, lo=r.choice(["0", "0", "0", "1", f"{g.c}(min(m, {(1 << BITS[g.c]) - 1}))" if g.c != "u32" else "m"]), hi=length(g.c), before=[f"var sum: {s} = {r.choice(['0', '0', '1', '100'])}"], after=["end[0] = sum"], near=[int(z) for z in re.findall(r"\b\d+\b", str(body))][:8])


WAYS = ("plain", "let", "helper", "inner", "each", "inline", "fits")      # `fits` ends with the shortest array, so most of its loops can't stop, and those are written in another way
KNOWN = {*BITS, *REALS, "if", "else", "and", "or", "not", "true", "false", "inf", "nan", *"min max rotl high abs ones leading trailing reverse_bits reverse_bytes floor ceil trunc nearest sqrt min_number max_number fused bits of_bits whole rounded is_nan is_finite".split()}


def written(c, n, way):
    """The text of loop `n`, in one of the ways to write it."""
    body, more = list(c.body), []
    if not body:                                            # its loop stands somewhere else
        body, way = ["pass"], "plain"
    first = body[0] if len(body) == 1 else ""
    m = re.match(r"(\w+(?:\[[^=]*\])?) (\+=|-=|\+%=|\^=|=) (.*)$", first)
    if way == "let" and m and (m[1] == "sum" or m[1].startswith("out[") and m[1].endswith("]") and ")." not in m[1] and "]." not in m[1]):
        kind = c.end if m[1] == "sum" else c.out
        body = [f"let v: {kind} = {m[3]}", f"{m[1]} {m[2]} v"]
    if way in ("helper", "inline") and m and m[1] in ("sum", "out[i]") and not re.search(r"sum|out|\blast\b", m[3]):
        kind = c.end if m[1] == "sum" else c.out
        given = [(v, u, x) for v, u, x in (("a", c.x, "x[i]"), ("b", c.y, "y[i]"), ("k", c.k, "k"), ("m", "u32", "m"), ("i", counter(c), "i")) if re.search(rf"(?<![\w.]){re.escape(x)}(?!\w)", m[3])]
        e = m[3].replace("x[i]", "a").replace("y[i]", "b")
        if given and all(w in KNOWN or w in [v for v, *_ in given] or "{" in w for w in re.findall(r"(?<![.\w])[a-zA-Z_][\w{}]*", e)):
            more = [f"{'inline ' * (way == 'inline')}fn turn{n}({', '.join(f'{v}: {u}' for v, u, _ in given)}) -> {kind}: return {e}"]
            body = [f"{m[1]} {m[2]} turn{n}({', '.join(x for *_, x in given)})"]
    head = f"for i in {c.lo}..<{'min(min(x.len, y.len), out.len)' if way == 'fits' and c.hi == 'x.len' else c.hi}:"
    if way == "each" and c.lo == "0" and c.hi == "x.len" and not re.search(r"\b[ce]\b", " ".join(body)):
        head, body = "for e, i in x:", [x.replace("x[i]", "e") for x in body]
    given = f"x: {c.x}[], y: {c.y}[], k: {c.k}, m: u32, edit out: {c.out}[], edit end: {c.end}[]"
    lines = [*c.before, head, *("\t" + x for x in body), *c.after, f"return {NONE}"]
    more, lines = [x.replace("{N}", str(n)) for x in more], [x.replace("{N}", str(n)) for x in lines]
    if way == "fast":                                       # its turns, some at once, are for the solver then, and `judged.py` writes the loop
        some = int(c.hi) if c.hi.isdigit() and int(c.hi) > 1 else (2, 4, 16, 64, 96)[n % 5]
        return "\n".join([*more, f"pub fn loop{n}({given}) -> u32:", *("\t" + x for x in lines), f"fast loop{n} {some}: pass"])
    if way == "inner":
        return "\n".join([*more, f"pub fn loop{n}({given}) -> u32: return in{n}(x, y, k, m, edit out, edit end)", f"fn in{n}({given}) -> u32:", *("\t" + x for x in lines)])
    return "\n".join([*more, f"pub fn loop{n}({given}) -> u32:", *("\t" + x for x in lines)])


def counter(c):
    """What the loop counts with."""
    m = re.match(r"(u8|u16|u64)\(", c.hi) or re.match(r"(u8|u16|u64)\(", c.lo)
    return m[1] if m else c.x if c.family == "counters" else "u32"


# What the arrays are filled with.
def edges(t, near=()):
    """The bits of the numbers of this type where something may go wrong."""
    if t == "bool":
        return [0, 1]
    if t in REALS:
        some = [0.0, -0.0, 1.0, -1.0, 0.5, 1.5, 2.5, -0.5, -2.5, 3.0, 7.0, 0.1, 100.0, 127.0, 128.0, 255.0, 256.0, -128.0, -129.0, 32767.0, 65535.0, 65536.0, 2.0 ** 24, 2.0 ** 24 + 2, 2.0 ** 31 - 128, 2.0 ** 31, -2.0 ** 31, 2.0 ** 32, 2.0 ** 53, 2.0 ** 63, -2.0 ** 63, 2.0 ** 64, 1e30, -1e-30, float("inf"), float("-inf"), float("nan")]
        some += [2.0 ** 31 - 1, 2.0 ** 32 - 1, 2.0 ** 53 - 1, 1e300, 5e-324] if t == "f64" else [1e-45, 3.4e38]
        return [struct.unpack("<Q" if t == "f64" else "<I", struct.pack("<d" if t == "f64" else "<f", x))[0] for x in some]
    lo, hi = ends(t)
    some = {0, 1, 2, 3, 4, 7, 10, hi, hi - 1, hi // 2, hi // 2 + 1, lo, lo + 1, -1, -2, -3, -128, -129, -32768, -32769, -(1 << 31), -(1 << 31) - 1, *(e + d for b in (4, 7, 8, 15, 16, 31, 32, 63) for e in [1 << b] for d in (-1, 0, 1)), *(n + d for n in near for d in (-1, 0, 1)), *(-n for n in near)}
    return [x & (1 << BITS[t]) - 1 for x in sorted(some, key=lambda x: (abs(x), x)) if lo <= x <= hi]


DRIVER = r"""
#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#ifndef __wasm__
#include <setjmp.h>
#include <signal.h>
#include <sys/mman.h>
#include <unistd.h>
#endif
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32; typedef uint64_t u64; typedef int8_t i8; typedef int16_t i16; typedef int32_t i32; typedef int64_t i64; typedef float f32; typedef double f64;
enum { MOST = 70000, WALL = 64, SOME = 96, LARGE = 24 };
static char said[200]; u64 done, undone, knew;
#ifdef __wasm__                                             // see in_node.py
u32 tried(void (*)(void));
_Noreturn void escape(void) { __builtin_trap(); }
#else
static jmp_buf back;
_Noreturn void escape(void) { _longjmp(back, 1); }
static u32 tried(void (*f)(void)) { if (_setjmp(back)) return 1; f(); return 0; }
static void struck(int s) { snprintf(said, sizeof said, "it touches memory that isn't its own (signal %d)", s); _longjmp(back, 1); }
#endif
int noted(FILE *to, const char *how, ...) { va_list a; va_start(a, how); size_t n = strlen(said); vsnprintf(said + n, sizeof said - n, how, a); va_end(a); return 0; }
static u64 seed;
static u64 any(void) { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; return seed * 0x2545f4914f6cdd1dull >> 7; }
typedef struct { u32 size, n; const u64 *some; bool real; } Field;
typedef struct { u32 size, fields; const Field *field; } Kind;
typedef struct { u8 *from, *p; u32 n; } Array;             // `from` has a page before it and one behind `ROOM` that nobody may touch
typedef struct { void (*a)(void), (*b)(void); Kind x, y, out, end; Field k; bool late, fast; } Loop;
static Array X, Y, OUT; static u64 K, END[2], R; static u32 M; static size_t ROOM;
static u8 *walled(void) {
#ifdef __wasm__
    return malloc(ROOM = MOST * 8);
#else
    size_t page = getpagesize(); ROOM = (MOST * 8 + page - 1) / page * page;
    u8 *p = mmap(0, ROOM + 2 * page, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, -1, 0);
    if (p == MAP_FAILED || mprotect(p, page, PROT_NONE) || mprotect(p + page + ROOM, page, PROT_NONE)) exit(4);
    return p + page;
#endif
}
static u64 one_of(const Field *f, bool calm) {
    if (f->size == 0) return 0;
    u64 how = any() % 16;
    if (calm && how < 10) return f->some[any() % (f->n < 6 ? f->n : 6)];
    if (how < 15) return f->some[any() % f->n];
    return f->some[1] <= 1 && f->n == 2 ? any() & 1 : any() >> any() % 57 ^ any() << 50;
}
static void element(u8 *to, const Kind *k, bool calm) { for (u32 i = 0; i < k->fields; i++) { u64 x = one_of(&k->field[i], calm); memcpy(to, &x, k->field[i].size); to += k->field[i].size; } }
static u8 some[SOME][3][LARGE]; static u32 calm_ones[SOME], calms;
static void put(Array *a, const Kind *k, u32 i, const u8 *from) { switch (k->size) { case 1: a->p[i] = *from; break; case 2: memcpy(a->p + i * 2, from, 2); break; case 4: memcpy(a->p + i * 4, from, 4); break; case 8: memcpy(a->p + i * 8, from, 8); break; default: memcpy(a->p + (size_t)i * k->size, from, k->size); } }
static void lay(Array *a, const Kind *k, u32 n, bool end) { a->n = n; a->p = end ? a->from + ROOM - (size_t)n * k->size : a->from; }
static u8 *first, *was; static u64 calls, stopped, wrong;
static bool one(const Loop *l, bool b, u32 *end) { said[0] = 0; R = 0; *end = tried(b ? l->b : l->a); if (*end > 1) noted(0, "it touches memory that isn't its own"); return !*end && R == 0xffffffffu; }
static void wall(Array *a, const Kind *k) {                // what lies before and behind, as far as it is ours
    size_t n = (size_t)a->n * k->size; u8 *e = a->p + n;
    if (a->p - a->from >= WALL) memset(a->p - WALL, 0xa5, WALL);
    if (a->from + ROOM - e >= WALL) memset(e, 0xa5, WALL);
}
static bool nan_(const u8 *p, u32 size) { u64 x = 0; memcpy(&x, p, size); return size == 4 ? (x & 0x7fffffff) > 0x7f800000 : (x & ~0ull >> 1) > 0x7ffull << 52; }
static bool alike(const u8 *a, const u8 *b, u32 n, const Kind *k) {       // there is one NaN, whatever its bits are
    if (!memcmp(a, b, (size_t)n * k->size)) return true;
    for (u32 i = 0; i < n; i++) for (u32 j = 0; j < k->fields; j++) {
        u32 size = k->field[j].size;
        if (memcmp(a, b, size) && !(k->field[j].real && nan_(a, size) && nan_(b, size))) return false;
        a += size, b += size;
    }
    return true;
}
static bool walls(Array *a, const Kind *k) {
    static u8 same[WALL]; if (!same[0]) memset(same, 0xa5, WALL);
    size_t n = (size_t)a->n * k->size; u8 *e = a->p + n;
    return (a->p - a->from < WALL || !memcmp(a->p - WALL, same, WALL)) && (a->from + ROOM - e < WALL || !memcmp(e, same, WALL));
}
static bool told(const Loop *l, const char *a, const char *b) {      // of two things that go wrong in a statement, `fast` may tell of the other one
    return !strcmp(a, b) || l->fast && *a && *b && strrchr(a, ',') && strrchr(b, ',') && !strcmp(strrchr(a, ','), strrchr(b, ','));
}
static void both(const Loop *l, int number) {               // the same for one and for the other
    size_t n = (size_t)OUT.n * l->out.size; u32 ea, eb; char sa[200]; u64 e0[2] = {END[0], END[1]}, ea2[2];
    wall(&OUT, &l->out); memcpy(first, OUT.p, n);
    one(l, false, &ea); u64 ra = R; memcpy(sa, said, sizeof sa); memcpy(was, OUT.p, n); memcpy(OUT.p, first, n); memcpy(ea2, END, 16); memcpy(END, e0, 16); bool wa = walls(&OUT, &l->out);
    one(l, true, &eb); u64 rb = R;
    calls++; stopped += ea;
    bool same = alike(was, OUT.p, OUT.n, &l->out), carried = alike((u8 *)ea2, (u8 *)END, 2, &l->end);
    if (ea == eb && (ea || ra == rb) && told(l, sa, said) && same && carried && wa && walls(&OUT, &l->out)) return;
    if (wrong++ < 3) {
        printf("loop%d differs with %u, %u and %u elements, k %llu, m %u: %llu %s, and one by one %llu %s", number, X.n, Y.n, OUT.n, (unsigned long long)K, M, (unsigned long long)rb, said, (unsigned long long)ra, sa);
        for (size_t i = 0; i < n && !same; i++) if (was[i] != OUT.p[i]) { printf(", out[%zu] has %02x and not %02x", i / l->out.size, OUT.p[i], was[i]); break; }
        if (!carried) printf(", what is carried is %llx %llx and not %llx %llx", (unsigned long long)END[0], (unsigned long long)END[1], (unsigned long long)ea2[0], (unsigned long long)ea2[1]);
        printf("\n");
    }
}
static const u32 lengths[] = {0, 1, 2, 15, 16, 17, 18, 19, 31, 32, 33, 34, 47, 48, 49, 63, 64, 65, 66, 67, 79, 80, 81, 82, 95, 96, 97, 127, 128, 129, 130, 143, 144, 145, 146, 160, 192, 193, 200}, longer[] = {254, 255, 256, 257, 258, 271, 272, 273, 300, 319, 320, 321, 511, 512, 513, 600, 1000};
static void fill(const Loop *l, u32 n, int how, bool end) {
    u32 x = any() % 12 ? n : n + any() % 4, y = any() % 12 ? n : n + any() % 4, o = any() % 12 ? n : n + any() % 4;
    lay(&X, &l->x, x, end); lay(&Y, &l->y, y, end); lay(&OUT, &l->out, o, any() & 1);
    u32 most = x > y ? x : y, few = 1 + any() % 3, pick[3]; if (o > most) most = o;
    for (u32 i = 0; i < 3; i++) pick[i] = calms ? calm_ones[any() % calms] : any() % SOME;
    for (u32 i = 0; i < most; i++) {
        u32 c = how == 3 ? any() % SOME : how == 2 ? (calms ? calm_ones[any() % calms] : any() % SOME) : pick[any() % few];
        if (i < x) put(&X, &l->x, i, some[c][0]);
        if (i < y) put(&Y, &l->y, i, some[c][1]);
        if (i < o) put(&OUT, &l->out, i, some[c][2]);
    }
    for (int j = 0; j < how && how < 3 && n; j++) {         // one or two that may be anything
        u32 i = any() % n; u8 z[LARGE];
        element(z, &l->x, false); if (i < x) put(&X, &l->x, i, z);
        element(z, &l->y, false); if (i < y) put(&Y, &l->y, i, z);
        element(z, &l->out, false); if (i < o) put(&OUT, &l->out, i, z);
    }
}
static void try(const Loop *l, int number, int rounds) {
    u64 c0 = calls, s0 = stopped, w0 = wrong, d0 = done, u0 = undone, k0 = knew; wrong = 0;
    u32 widest = l->x.size > l->y.size ? l->x.size : l->y.size; if (l->out.size > widest) widest = l->out.size;
    for (int k = 0; k < 8; k++) {
        K = 0; { u64 x = k < 2 ? l->k.some[k] : one_of(&l->k, k & 1); memcpy(&K, &x, l->k.size); }
        calms = 0;
        for (u32 c = 0; c < SOME; c++) {
            element(some[c][0], &l->x, c < 64); element(some[c][1], &l->y, c < 64); element(some[c][2], &l->out, c < 64);
            lay(&X, &l->x, 20, true); lay(&Y, &l->y, 20, true); lay(&OUT, &l->out, 20, true); M = 0; END[0] = END[1] = 0;
            for (u32 i = 0; i < 20; i++) put(&X, &l->x, i, some[c][0]), put(&Y, &l->y, i, some[c][1]), put(&OUT, &l->out, i, some[c][2]);
            u32 e; if (one(l, false, &e) || (l->late && !e)) calm_ones[calms++] = c;
        }
        for (int r = 0; r < rounds + 12; r++) {
            u32 n = r < rounds ? any() % 5 ? lengths[any() % (sizeof lengths / 4)] : any() % 200 : r < rounds + 10 ? longer[any() % (sizeof longer / 4)] : k < 3 ? 65500 + any() % 200 : 300;
            if ((size_t)(n + 4) * widest > ROOM) n = ROOM / widest - 4;
            fill(l, n, r >= rounds + 10 ? any() % 2 : (int)(any() % 5) % 4, any() & 1);
            u64 at[] = {0, 0, 0, 1, 2, 3, 15, 16, 17, n, n - 1, n / 2, n + 1, any() % (n + 1), n > 64 ? n - 64 : 3, n > 80 ? n - 80 : 5, n > 300 ? 250 + any() % 10 : 4, any() % 4 ? 5 : 0x7fffffff, any() % 4 ? 7 : 0xffffffff - any() % 70};
            M = at[any() % (sizeof at / 8)]; END[0] = END[1] = 0;
            both(l, number);
        }
    }
    printf("=%d %llu %llu %llu %llu %llu %llu\n", number, (unsigned long long)(calls - c0), (unsigned long long)(stopped - s0), (unsigned long long)(done - d0), (unsigned long long)(undone - u0), (unsigned long long)(knew - k0), (unsigned long long)wrong); fflush(stdout);
    wrong += w0;
}
"""


def driver(cases, numbers, fast):
    """C that gives each loop, built one way and the other, the same arrays. `fast` are the ones where that word wrote the loop."""
    out, tables = [DRIVER], {}

    def field(t, near=()):
        got = tuple(edges(t, near))
        if got not in tables:
            tables[got] = f"e{len(tables)}"
            out.append(f"static const u64 {tables[got]}[] = {{{', '.join(f'{x}ull' for x in got)}}};")
        return f"{{{ {'bool': 8, **BITS, **REALS}[t] // 8}, {len(got)}, {tables[got]}, {int(t in REALS)}}}"

    def kind(t, near, name):
        fields = fields_of(t)
        out.append(f"static const Field {name}[] = {{{', '.join(field(u, near) for u in fields)}}};")
        return f"{{{sum({'bool': 8, **BITS, **REALS}[u] // 8 for u in fields)}, {len(fields)}, {name}}}"
    c = lambda t: t if t in BITS or t in REALS or t == "bool" else "u8"
    for n, x in zip(numbers, cases):
        sign = f"const {c(x.x)} *, size_t, const {c(x.y)} *, size_t, {x.k}, u32, {c(x.out)} *, size_t, {c(x.end)} *, size_t"
        for how in "ab":
            out.append(f"extern u32 {how}_loop{n}({sign}); static void {how}{n}(void) {{ {x.k} k; memcpy(&k, &K, sizeof k); R = {how}_loop{n}((const {c(x.x)} *)X.p, X.n, (const {c(x.y)} *)Y.p, Y.n, k, M, ({c(x.out)} *)OUT.p, OUT.n, ({c(x.end)} *)END, 2); }}")
        kinds = [kind(t, x.near, f"f{n}_{i}") for i, t in enumerate((x.x, x.y, x.out, x.end))]
        out.append(f"static const Loop loop{n} = {{a{n}, b{n}, {', '.join(kinds)}, {field(x.k, x.near)}, {int('return' in str(x.body) or 'break' in str(x.body))}, {int(n in fast)}}};")
    out.append(f"static const Loop *const all[] = {{{', '.join(f'&loop{n}' for n in numbers)}}}; static const int number[] = {{{', '.join(map(str, numbers))}}};")
    out.append("""int whole(u32 with, int rounds) {
    seed = with * 0x9e3779b97f4a7c15ull | 1; X.from = walled(), Y.from = walled(), OUT.from = walled(); first = malloc(ROOM), was = malloc(ROOM);
    for (u32 i = 0; i < sizeof number / 4; i++) try(all[i], number[i], rounds);
    return wrong > 0;
}
#ifndef __wasm__
int main(int n, char **v) {
    struct sigaction s = {.sa_handler = struck, .sa_flags = SA_NODEFER}; sigaction(SIGSEGV, &s, 0); sigaction(SIGBUS, &s, 0);
    return whole(strtoul(v[1], 0, 10), atoi(v[2]));
}
#endif""")
    return "\n".join(out)


@family
def last():
    """The last value that a condition held for, where the values are a row: one that rises, falls or goes round. Clang makes a least or a largest number of such a row, and has done that wrongly."""
    for t in WORDS:
        n, (lo, hi), i = BITS[t], ends(t), "i" if t == "u32" else f"{t}(i)"
        some = (1 << n) // 64                               # 64 turns with this step go through all numbers of the type
        cut = lambda v: number(v - (1 << n) if v > hi else v)
        rows = {f"{i}": "", f"{i} + 1": "", f"{number(lo)} + {i} * {some}": 64, f"{hi - some + 1} - {i} * {some}": 64, f"{hi} - {i}": 100, f"{hi - 1} - {i} * 2": 60, f"k - {i}": 100, f"~{i}": "", f"~({i} <<% 1)": "", f"0 -% {i} *% 4": "", f"k -% {i}": "", f"k +% {i}": "",
                f"{hi - 15} +% {i}": "", f"{i} *% k": "", f"k -% {i} *% {some}": "", **{f"{i} <<% {b}": "" for b in (n - 1, n - 2, n // 2, 1)}, **{f"{i} *% {cut(c)}": "" for c in ((1 << n) - 2, (1 << n) - 4, 9 << n - 4, 12 << n - 4, 7 << n - 4, 0x9E3779B97F4A7C15 >> 64 - n, 0x9E3779B97F4A7C15 >> 64 - n & -4)},
                "y[i]": "", f"y[i] -% {i}": "", f"{cut((1 << n - 1) + 32)}{f' -% {i}' * 4}": "", f"y[0] -% {i} *% 4": "", "3": "", "k": "", "row -= 1": 100, f"row -= {some}": 60, "row -%= 4": "", f"row +%= {cut(9 << n - 4)}": "", "row -%= k": "", "row = row *% 3": ""}
        for v, turns in rows.items():
            step = [v] * v.startswith("row")
            v, free = "row" if step else v, not step and not re.search(r"[xy]\[", v)
            given, wide = f"i: u32, k: {t}", t[0] + "64"
            put, best = f"fn put{{N}}(edit v: {t}, {given}): v = {v}", f"record Best{{N}}:\n\tat: {t}\n\tn: u32"
            for x in ("u8", "u32"):
                few = f"x[i] < 5 + {'u8(j)' if x == 'u8' else 'j'}"
                forms = {
                    "if": [f"if x[i] < 5: last = {v}"], "either": [f"last = {v} if x[i] < 5 else last"], "let": [f"let v: {t} = {v}", "if x[i] < 5: last = v"], "in C": [f"if x[i] < 5: end[0] = {v}"], "else": [f"if x[i] < 5: last = {v}", "else: sum += 1"],
                    "two": [f"if x[i] < 5: last = {v}", f"if x[i] == 3: other = {i}"], "both": [f"if x[i] < 5 and y[i] > 3: last = {v}"], "match": ["match x[i]:", f"\t0..<5: last = {v}", "\t_: pass"], "break": [f"if x[i] < 5: last = {v}", "if x[i] == 77: break"], "first": ["if x[i] < 5:", f"\tlast = {v}", "\tbreak"], "gives it": [f"if x[i] < 5:", f"\tend[0] = {v}", f"\treturn {NONE}"], "once": ["for once in 0..<1:", f"\tif x[i] < 5: last = {v}", "\tif once == 0: break", f"\treturn {NONE}"],
                    "in it": ["if x[i] > 2:", f"\tif x[i] < 5: last = {v}"], "best": ["if x[i] > most:", "\tmost = x[i]", f"\tlast = {v}"], "was": ["let was = last", f"last = {v} if x[i] < 5 else was"], "now": [f"let now = {v} if x[i] < 5 else last", "last = now"],
                    "less": [f"if x[i] < 5: last +%= ({v}) -% last"], "wiped": [f"if x[i] < 5: last = last *% 0 +% ({v})"], "twice": [f"if x[i] < 5: last ^= last ^ ({v})"], "wide": [f"if x[i] < 5: last = {wide}({v})"],
                    "inner": ["for j in 0..<2:", f"\tif {few}: last = {v}"], "part": [f"if x[i] < 5: best.at = {v}"], "make": [f"if x[i] < 5: best = Best{{N}}(at: {v}, n: 3)"], "name": ["edit to = best.at", f"if x[i] < 5: to = {v}"],
                    "around": [f"last = around{{N}}(x[i] < 5, {v}, last)"], **({} if step else {"continue": ["if x[i] >= 5: continue", f"last = {v}"]}),
                    **({"put": ["if x[i] < 5: put{N}(edit last, i, k)"], "deep": ["if x[i] < 5: deep{N}(edit last, i, k)"], "deeper": ["if x[i] < 5: deeper{N}(edit last, i, k)"], "gives": ["if x[i] < 5: last = gives{N}(i, k)"]} if free else {})}
                more = {"put": put, "deep": f"{put}\nfn deep{{N}}(edit v: {t}, {given}): put{{N}}(edit v, i, k)", "deeper": f"{put}\nfn deep{{N}}(edit v: {t}, {given}): put{{N}}(edit v, i, k)\nfn deeper{{N}}(edit v: {t}, {given}): deep{{N}}(edit v, i, k)",
                        "gives": f"fn gives{{N}}({given}) -> {t}: return {v}", "around": f"fn around{{N}}(c: bool, a: {t}, b: {t}) -> {t}: return a if c else b", "part": best, "make": best, "name": best}
                for form, body in forms.items():
                    text, end = str(body), wide if form == "wide" else t
                    out = [] if form == "in C" else ["end[0] = best.at"] if form in ("part", "make", "name") else ["end[0] = last"]
                    before = [*([f"var last: {end} = 1"] if out == ["end[0] = last"] else ["var best: Best{N}"] * bool(out)), *[f"var row: {t} = {hi - some + 1 if turns == 60 else hi}"] * bool(step), *["var sum: u32"] * ("sum" in text), *[f"var other: {t}"] * ("other" in text), *[f"var most: {x}"] * ("most" in text)]
                    after = [*out, *[f"end[1] = {t}(sum & 63)"] * ("sum" in text), *["end[1] = other"] * ("other" in text)]
                    name = f"{t}, {x}: {(step or [v])[0]}, {form}"
                    yield case(name, body + step, x=x, y=t, k=t, end=end, lo="0", hi=f"min(x.len, {turns})" if turns else "x.len", more=more.get(form, ""), before=before, after=after)
                    if form in ("if", "was", "part"):       # and a loop that counts for itself
                        turn = lambda text: re.sub(r"\bi\b", "j", text)
                        yield case(f"{name}, while", [], x=x, y=t, k=t, end=end, more=more.get(form, ""), after=after, before=[*before, "var j: u32 = 0", f"while j < {f'min(x.len, {turns})' if turns else 'x.len'}:", *("\t" + turn(y) for y in body + step), "\tj += 1"])
                    if form in ("if", "was"):               # what another part of the compiler writes: the turns of a loop that adds to a list are there twice, and an arm goes on by itself
                        yield case(f"{name}, adds", [*body, "more.add(i)", *step], x=x, y=t, k=t, end=end, lo="0", hi=f"min(x.len, {turns})" if turns else "x.len", before=[*before, "var more: u32[+] = []"], after=[*after, f"end[1] = {t}(more.len & 63)"])
                        arms = [["\t0:", f"\t\tif j >= {f'min(x.len, {turns})' if turns else 'x.len'}: break", *("\t\t" + turn(y) for y in body + step), "\t\tj += 1", "\t\tstate = 0", "\t\tcontinue"], ["\t1:", "\t\tj += 2", "\t\tstate = 0", "\t\tcontinue"], ["\t2:", "\t\tstate = 1", "\t\tcontinue"], ["\t_: break"]]
                        yield case(f"{name}, arms", [], x=x, y=t, k=t, end=end, after=after, before=[*before, "var j: u32 = 0", "var state: u8 = 0", "while true:", "\tmatch state:", *("\t" + y for arm in arms for y in arm)])
            if not step:                                    # loops that only Clang makes
                n, all_ = f"min(x.len, {turns})" if turns else "x.len", f"x: {'{X}'}[], y: {t}[], i, n: u32, k: {t}"
                own = {"again": f"fn again{{N}}({all_}, last: {t}) -> {t}:\n\tif i >= n: return last\n\treturn again{{N}}(x, y, i + 1, n, k, {v} if x[i] < 5 else last)",
                       "ping": f"fn ping{{N}}({all_}, last: {t}) -> {t}:\n\tif i >= n: return last\n\treturn pong{{N}}(x, y, i, n, k, {v} if x[i] < 5 else last)\nfn pong{{N}}({all_}, last: {t}) -> {t}: return ping{{N}}(x, y, i + 1, n, k, last)",
                       "go": f"fn go{{N}}({all_}, edit last: {t}):\n\tif i >= n: return\n\tif x[i] < 5: last = {v}\n\tgo{{N}}(x, y, i + 1, n, k, edit last)"}
                for form, text in own.items():
                    for x in ("u8", "u32"):
                        call = f"go{{N}}(x, y, 0, {n}, k, edit last)" if form == "go" else f"last = {form}{{N}}(x, y, 0, {n}, k, last)"
                        yield case(f"{t}, {x}: {v}, {form}", [], x=x, y=t, k=t, end=t, more=text.replace("{X}", x), before=[f"var last: {t} = 1", call], after=["end[0] = last"])


@family
def kept():
    """The same row, kept in ways that somebody thought of who wanted to get by the repair: put back, by another name, where a condition or the turn says, by a function, and as something that isn't this word."""
    for t in WORDS:
        n, (lo, hi), i = BITS[t], ends(t), "i" if t == "u32" else f"{t}(i)"
        some, top, few, few_after = (1 << n) // 64, 1 << n - 1, [f"var few: {t}[4] = [1, 1, 1, 1]"], ["end[0] = few[1]"]
        own, back, list_ = [f"var last: {t} = 1"], ["end[0] = last"], [f"var l: {t}[+]", "l.add(1)"]
        float_, lanes = {"u32": "f32", "u64": "f64"}.get(t), {"u8": 16, "u16": 8, "u32": 4, "u64": 2, "f32": 4}.get(t)
        best, may = f"record Best{{N}}:\n\tat: {t}\n\tn: u32", f"sum May{{N}}: None{{N}}, Some{{N}}(at: {t})"
        rows = {f"{hi - some + 1} - {i} * {some}": 64, f"{hi} - {i}": 64, f"k -% {i} *% {some}": 0, i: 64, f"{i} <<% {n - 1}": 0, "row": 60, f"y[i]": 0}
        forms = {                                           # what stands before the loop, in it and after it, and what functions there are
            "back": (own, ["let old = last", "last = V", "if x[i] >= 5: last = old"], back, ""), "by var": (own, ["var v = V", "if x[i] < 5: last = v"], back, ""), "taken away": (own, ["if x[i] < 5:", "\tlast -%= last", "\tlast +%= V"], back, ""), "read name": ([*own, "read p = last"], ["last = V if x[i] < 5 else p"], back, ""),
            "edit name": ([*own, "edit p = last"], ["if x[i] < 5:", "\tp = 0", "\tlast +%= V"], back, ""), "one of two": (few, ["few[u32(x[i] < 5)] = V"], few_after, ""), "no move": (few, ["if x[i] < 5: few[1 +% i +% (0 -% i)] = V"], few_after, ""),
            "two moves": ([f"var many: {t}[64]"], ["if i < 64 and x[i] < 5: many[i..<64][63 - i] = V"], ["end[0] = many[63]"], ""), "piece": ([*few, "edit q = few[1..<3]"], ["if x[i] < 5: q[0] = V"], few_after, ""), "whole": (few, ["var other = few", "other[1] = V", "if x[i] < 5: few = other"], few_after, ""),
            "masks": (own, [f"let c = 0 -% {t}(x[i] < 5)", "last = last & ~c | (V) & c"], back, ""), "times": (own, [f"let c = {t}(x[i] < 5)", "last = last *% (1 - c) +% (V) *% c"], back, ""), "min": ([f"var last: {t} = {hi}"], [f"last = min(last, V if x[i] < 5 else {hi})"], back, ""),
            "puts": (own, ["if x[i] < 5: put{N}(edit last, V)"], back, f"fn put{{N}}(edit a: {t}, v: {t}): a = v"), "swaps": (own, ["let old = swap{N}(edit last, V)", "if x[i] >= 5: last = old"], back, f"fn swap{{N}}(edit a: {t}, v: {t}) -> {t}:\n\tlet was = a\n\ta = v\n\treturn was"),
            "early": (own, ["last = early{N}(x[i] < 5, V, last)"], back, f"fn early{{N}}(c: bool, a, b: {t}) -> {t}:\n\tif c: return a\n\treturn b"), "may": (own, ["last = may{N}(x[i] < 5, V) else: last"], back, f"sum Not{{N}}: Now\nfn may{{N}}(c: bool, v: {t}) -> {t} or Not{{N}}:\n\tif c: return v\n\treturn Not{{N}}.Now"),
            "after a call": ([*few, "var at: u32", "var odd: u32"], ["at +%= 1", "count{N}(edit odd, at)", "if x[i] < 5: few[at] = V", "at -%= 1"], few_after, "fn count{N}(edit n: u32, v: u32): n +%= v & 1"), "record": (["var r: Best{N}"], ["r = Best{N}(at: V if x[i] < 5 else r.at, n: r.n)"], ["end[0] = r.at"], best),
            "sum type": (["var o = May{N}.None{N}"], ["if x[i] < 5: o = May{N}.Some{N}(at: V)"], ["match o:", "\tSome{N}(at): end[0] = at", "\tNone{N}: end[0] = 1"], may), "top of a list": (list_, ["if x[i] < 5: l[l.len - 1] = V"], ["end[0] = l[l.len - 1]"], ""), "list": (list_, ["if x[i] < 5: l.add(V)"], ["end[0] = l[l.len - 1]"], ""),
            "pops": (list_, ["if x[i] < 5:", "\tlet _ = l.pop()", "\tl.add(V)"], ["end[0] = l[l.len - 1]"], ""), "two": ([*own, f"var before: {t}"], ["last = V if x[i] < 5 else last", "before = last"], [*back, "end[1] = before"], ""), "sums": ([*own, f"var all: {t}"], ["if x[i] < 5: last = V", "all +%= last"], [*back, "end[1] = all"], ""),
            "for edit": (few, ["if x[i] < 5:", "\tfor edit z in few[1..<2]: z = V"], few_after, ""), "while once": (own, ["while x[i] < 5:", "\tlast = V", "\tbreak"], back, ""), "forward": (["if out.len > 0: out[0] = 1"], ["if i + 1 < out.len: out[i + 1] = V if x[i] < 5 else out[i]"], ["end[0] = out[out.len - 1] if out.len > 0 else 0"], ""),
            **{f"set, {k}": (few, [f"if x[i] < 5: set{{N}}(edit few, {at}, V)"], few_after, f"{'inline ' * (k in ('named', 'by let'))}fn set{{N}}(edit xs: {t}[], at: u32, v: {t}):\n\t{lines}") for k, at, lines in (       # by a function that somebody looks into
                ("plain", "1", "xs[at] = v"), ("named", "1", "edit w = xs[at]\n\tw = v"), ("by let", "i", "let to = (at +% 1) -% at\n\txs[to] = v"), ("no way", "(1 +% i) -% i", "xs[at] = v"), ("piece", "1", "edit w = xs[at..<4]\n\tw[0] = v"),
                ("early", "1", "if v == 77: return\n\txs[at] = v"), ("two arms", "i", "if v == 77: xs[at & 3] = v\n\telse: xs[1] = v"), ("round", "i *% 2147483648", "xs[(at *% 2) +% 1] = v"), ("by none", "i", "xs[at * NONE + 1] = v\nconst NONE = 0"), ("low bits", "i", "xs[(at & 0) + 1] = v"))},
            "set through two": (few, ["if x[i] < 5: outer{N}(edit few, i, V)"], few_after, f"fn set{{N}}(edit xs: {t}[], at: u32, v: {t}): xs[at] = v\nfn outer{{N}}(edit xs: {t}[], at: u32, v: {t}): set{{N}}(edit xs, at -% at +% 1, v)"),
            "put back by a call": (own, ["back{N}(edit last, x[i] < 5, V)"], back, f"fn back{{N}}(edit a: {t}, c: bool, v: {t}):\n\tlet was = a\n\ta = v\n\tif not c: a = was"), "add, of its own": (few, ["if x[i] < 5: few.add{N}(V)"], few_after, f"fn add{{N}}(edit xs: {t}[], v: {t}): xs[1] = v"),
            "steps back": ([*few, "var at: u32"], ["at +%= 1", "if x[i] < 5: few[at] = V", "at -%= 1"], few_after, ""), "steps by none": ([*few, "var at: u32 = 1"], ["if x[i] < 5: few[at] = V", "at +%= NIL{N}"], few_after, "const NIL{N}: u32 = 0"),
            "steps by another name": ([*few, "var at: u32 = 1", "edit too = at"], ["at +%= 1", "too -%= 1", "if x[i] < 5: few[at] = V"], few_after, ""), "steps in a call": ([*few, "var at: u32 = 0"], ["at +%= 1", "if x[i] < 5: few[at] = V", "less{N}(edit at)"], few_after, "fn less{N}(edit n: u32): n -%= 1"),
            "steps at times": ([*few, "var at: u32 = 1"], ["if x[i] == 77 and i > 65000: at +%= 1", "if x[i] < 5: few[at & 3] = V"], few_after, ""), "steps round": ([*few, "var at: u8 = 1"], ["if x[i] < 5: few[u32(at)] = V", "at +%= 128", "at +%= 128"], few_after, ""),
            "steps plus and less": ([*few, "var at: u32 = 1"], ["at = at +% 3 -% 3", "if x[i] < 5: few[at] = V"], few_after, ""), "steps and is set": ([*few, "var at: u32 = 0"], ["at +%= 1", "if x[i] < 5: few[at] = V", "at = 0"], few_after, ""),
            "let way": (few, ["let at = i -% i +% 1", "if x[i] < 5: few[at] = V"], few_after, ""), "let ways": (few, ["let at = (i *% 2147483648) *% 2", "if x[i] < 5: few[at + 1] = V"], few_after, ""), "narrow way": (few, ["let at = u8(i & 127)", "if x[i] < 5: few[u32(at *% 128 *% 2) + 1] = V"], few_after, ""),
            "eight at once": ([f"var many: u8[80]"], [f"if x[i] < 5: many[(i & 7) * 8 -% (i & 7) * 8..+8] as {t}[{64 // n}] = [{', '.join(['V'] * (64 // n))}]"], [f"end[0] = (many[0..+8] as {t}[{64 // n}])[0]"], ""),
            "some of it again": ([f"var many: {t}[72]"], ["if i < 64 and x[i] < 5: many[i..+2] = [V, V]"], ["for z, w in many: end[0] = end[0] *% 3 +% z +% {0}(w)".replace("{0}", t if n > 8 else "u8") if t[0] == "u" else "for z in many: end[0] = end[0] ^ z"], ""),
            **{f"hides, {k}": ([*few, *before], body, few_after, "const FAR{N}: u32 = 1") for k, before, body in (       # a name that a constant has, too, and what stands in the same place then
                ("from before", ["let FAR{N} = x.len & 0"], ["if x[i] < 5: few[i * FAR{N} + 1] = V"]), ("in the turn", [], ["let FAR{N} = x.len & 0", "if x[i] < 5: few[i * FAR{N} + 1] = V"]),
                ("later", ["var odd: u32"], ["if x[i] < 5: few[FAR{N}] = V", "let FAR{N} = i", "odd ^= FAR{N}"]), ("a step", ["let FAR{N} = x.len & 0", "var at: u32 = 1"], ["if x[i] < 5: few[at] = V", "at +%= FAR{N}"]),
                ("itself", ["var odd: u32"], ["let FAR{N} = (FAR{N} +% i) -% i", "if x[i] < 5: few[FAR{N}] = V"]))},
            "hides, in a function": ([*few, "var odd: u32"], ["let REAL{N} = i", "odd ^= REAL{N}", "if x[i] < 5: set{N}(edit few, V)"], [*few_after, f"end[1] = {t}(odd & 63)"], f"const REAL{{N}}: f64 = 1.0\nfn set{{N}}(edit xs: {t}[], v: {t}): xs[u32(REAL{{N}})] = v"),
            "twice round": (few, ["if x[i] < 5: few[(i *% 65536) *% 65536 + 1] = V"], few_after, ""), "twice round, by names": (few, ["let a = i *% 2048", "let b = a *% 2048", "if x[i] < 5: few[b *% 1024 + 1] = V"], few_after, ""),
            "steps far": ([*few, "var at: u32 = 0"], ["if x[i] < 5: few[at *% 65536 + 1] = V", "at +%= 65536"], few_after, ""), "a let in two arms": (few, ["if i < 100000:", "\tlet at = 1", "\tif x[i] < 5: few[at] = V", "else:", "\tlet at = i", "\tif at < 4: few[at] = V"], few_after, ""),
            "a let or else": ([*few], ["let at = u32(u8(i + 300)) else: 1", "if x[i] < 5: few[at] = V"], few_after, ""), "a piece in two arms": (few, ["if x[i] >= 5:", "\tedit p = few[(i & 1) + 2]", "\tp = 0", "else:", "\tedit p = few[1]", "\tp = V"], few_after, ""),
            "steps in an arm": ([*few, "var at: u32 = 1"], ["if x[i] < 5: few[at] = V", "if i > 100000: at +%= 1"], few_after, ""), "steps, or goes on": ([*few, "var at: u32 = 1"], ["if x[i] < 5: few[at] = V", "if i < 100000: continue", "at +%= 1"], few_after, ""),
            "as long as a list": ([*own, "var l: u32[+]"], [f"if x[i] < 5 and l.len < {min(63, (1 << n) // max(some, 1) - 1)}: last = {hi} -% {t}(l.len) *% {some}" if t != "u32" else f"if x[i] < 5 and l.len < 63: last = {hi} -% l.len *% {some}", "l.add(0)"], back, ""),
            "swept": (own, ["if x[i] < 5:", "\tlast &= 0", "\tlast |= V"], back, ""), "a record emptied": (["var r: Best{N}"], ["if x[i] < 5:", "\tr = Best{N}(at: 0, n: 0)", "\tr.at +%= V"], ["end[0] = r.at"], best),
            "set, by match": (few, ["if x[i] < 5: set{N}(edit few, i, V)"], few_after, f"fn set{{N}}(edit xs: {t}[], at: u32, v: {t}):\n\tmatch at & 0:\n\t\t0: xs[1] = v\n\t\t_: pass"), "set, by the way there": (few, ["if x[i] < 5: set{N}(edit few, V)"], few_after, f"fn way{{N}}(edit xs: {t}[], v: {t}) -> u32:\n\txs[1] = v\n\treturn 2\nfn set{{N}}(edit xs: {t}[], v: {t}):\n\tlet at = way{{N}}(edit xs, v)\n\txs[at] = 0"),
            "set, or else": (few, ["if x[i] < 5: set{N}(edit few, i, V)"], few_after, f"fn set{{N}}(edit xs: {t}[], at: u32, v: {t}):\n\tif at == 100000: xs[at] = v\n\telse: xs[1] = v"), "set, from what is there": ([*few, f"var w: {t}"], ["if x[i] < 5:", "\tw = V", "\tset{N}(edit few, edit w)"], few_after, f"fn set{{N}}(edit xs: {t}[], edit w: {t}):\n\tlet z = w\n\txs[1] = z\n\tw = 0"),
            "set, on the way": ([*few, "var odd: u32[8]"], ["if x[i] < 5: set{N}(edit few, edit odd, i, V)"], few_after, f"fn way{{N}}(edit xs: {t}[], v: {t}) -> u32:\n\txs[1] = v\n\treturn 2\nfn set{{N}}(edit xs: {t}[], edit odd: u32[], i: u32, v: {t}):\n\tedit w = odd[way{{N}}(edit xs, v)]"),
            "set, where it begins": (few, ["if x[i] < 5: set{N}(edit few, V)"], few_after, f"fn two{{N}}(edit xs: {t}[], v: {t}) -> u32[2]:\n\txs[1] = v\n\treturn [1, 2]\nfn set{{N}}(edit xs: {t}[], v: {t}):\n\tread w = two{{N}}(edit xs, v)[1]"),
            "set, by one it is given": (few, ["if x[i] < 5: with{N}(edit few, puts{N}, V)"], few_after, f"fn puts{{N}}(edit a: {t}, v: {t}): a = v\ninline fn with{{N}}(edit xs: {t}[], clear: fn(edit {t}, {t}), v: {t}): clear(edit xs[1], v)"),
            **{f"all, {k}": (few, [f"if x[i] < 5: {line}"], few_after, f"fn all{{N}}(edit xs: {t}[], v: {t}):\n\tfor edit y in xs[0..<2]: y = v") for k, line in (("by name", "all{N}(edit few, V)"), ("by dot", "few.all{N}(V)"))},
            "instead": (own, ["if x[i] < 5:", "\tlast = y[x.len] else: V"], back, ""), "in a case": ([f"var l: {t}[+]", "l.add_many(2, 1)", "var o = Many{N}.Some{N}(l: take(edit l))"], ["if x[i] < 5:", "\tmatch o:", "\t\tSome{N}(z): z[1] = V", "\t\tNone{N}: pass"], ["match o:", "\tSome{N}(z): end[0] = z[1]", "\tNone{N}: pass"], f"sum Many{{N}}: None{{N}}, Some{{N}}(l: {t}[+])"),
            "each before": ([*own, "var c: u32", "let four: u8[4] = [0, 0, 0, 0]"], ["if x[i] < 5: last = V", "assert each _ in four: more{N}(edit c)"], [*back, f"end[1] = {t}(c & 63)"], "fn more{N}(edit c: u32) -> bool:\n\tc +%= 1\n\treturn true"),
            **({"float": ([f"var last: {float_}"], ["if x[i] < 5: last = of_bits(V)"], [f"end[0] = last as {t}"], "")} if float_ else {}), **({"lane": ([f"var last = {t}x{lanes}(1)"], [f"if x[i] < 5: last = {t}x{lanes}(V)"], [f"var o: {t}[{lanes}]", f"o[0..+{lanes}] = last", "end[0] = o[1]"], "")} if lanes else {}),
            **({"as lanes": (["var last = u8x8(1)"], ["if x[i] < 5:", "\tlet w: u64[1] = [V]", "\tread b = w as u8[8]", "\tlast = u8x8(b[0..+8])"], ["var o: u8[8]", "o[0..+8] = last", "end[0] = (o as u64[1])[0]"], "")} if t == "u64" else {})}
        for x, (v, turns), (form, (before, body, after, more)) in itertools.product(("u8", "u32"), rows.items(), forms.items()):
            step, hi_ = [f"row -= {some}"] * (v == "row"), f"min(x.len, {turns})" if turns else "x.len"
            before, body = [*before, *[f"var row: {t} = {hi - some + 1}"] * bool(step)], [*(re.sub(r"\bV\b", v, z) for z in body), *step]
            name, about = f"{t}, {x}: {v}, {form}", dict(x=x, y=t, k=t, end=t, out=t, more=more, after=after)
            yield case(name, body, before=before, hi=hi_, **about)
            if form == "steps, or goes on":                 # it would go on for ever
                continue
            yield case(f"{name}, while", [], before=[*before, "var j: u32 = 0", f"while j < {hi_}:", *("\t" + re.sub(r"\bi\b", "j", z) for z in body), "\tj += 1"], **about)
        # What is a row only for Clang, or for a function that somebody calls.
        down, six = (1 << n) - some if t[0] == "u" else -some, [(1 << j, 1 << n - 6 + j if t[0] == "u" or j < 5 else -top) for j in range(6)]
        alone = {
            "bits": ("", [], [*(f"let b{j}: {t} = 0 if (i & {a}) != 0 else {b}" for j, (a, b) in enumerate(six)), f"if x[i] < 5: last = {' +% '.join(f'b{j}' for j in range(6))}"], back),
            "bits by if": ("", [], [z for j, (a, b) in enumerate(six) for z in (f"var b{j}: {t} = {b}", f"if (i & {a}) != 0: b{j} = 0")] + [f"if x[i] < 5: last = {' +% '.join(f'b{j}' for j in range(6))}"], back),
            "two numbers": ("", [], [f"if x[i] < 5: last = {top if t[0] == 'u' else lo} if i & 1 == 0 else 0"], back), "three numbers": ("", [], ["if x[i] < 5:", "\tmatch i % 3:", f"\t\t0: last = {hi - 1}", f"\t\t1: last = {hi // 2 + 2}", "\t\t_: last = 2"], back),
            "flag": ("", ["var f = false"], ["if x[i] < 5: f = i & 1 == 0"], ["end[0] = 1 if f else 0"]), "flag, not": ("", ["var f = true"], ["if x[i] < 5: f = i & 1 != 0"], ["end[0] = 1 if f else 0"]),
            "inner while": ("fn step{N}(edit j, c: u32) -> bool:\n\tj += 1\n\tc +%= 1\n\treturn j < 4", ["var c: u32"], ["var j: u32 = 0", "while step{N}(edit j, edit c): pass", f"if x[i] < 5: last = {top // 2} -% {t}(c & 63) *% {some // 4 or 1}"], back),
            "inner while, later": (f"fn step{{N}}(edit j: u32, edit r: {t}) -> bool:\n\tj += 1\n\tr -%= {max(some // 4, 1)}\n\treturn j < 4", [f"var r: {t} = {hi}"], ["if x[i] < 5: last = r", "var j: u32 = 0", "while step{N}(edit j, edit r): pass"], back),
            "each between": (f"fn less{{N}}(edit r: {t}) -> bool:\n\tr -%= {max(some // 4, 1)}\n\treturn true", [f"var r: {t} = {hi}", "let four: u8[4] = [0, 0, 0, 0]"], ["if x[i] < 5: last = r", "assert each _ in four: less{N}(edit r)"], back),
        }
        if t[0] == "u" and n > 8:                           # a row of another width
            alone["narrow"] = "", ["var r: u8 = 252"], [f"if x[i] < 5: last = {top >> 1} +% {t}(r) *% {1 << n - 9}", "r +%= 252"], back
        if t in ("u8", "u16", "u32"):
            alone["lower part"] = "", ["var w: u64 = 1"], [f"if x[i] < 5: w = u64(i) *% {down}"], [f"end[0] = {t}(w & {hi})"]
            alone["upper part"] = "", ["var w: u64 = 1"], ["if x[i] < 5: w = 0xfc00000000000000 -% u64(i) *% 0x400000000000000"], [f"end[0] = {t}(w >> {64 - n})"]
        for (form, (more, before, body, after)), x in itertools.product(alone.items(), ("u8", "u32")):
            if form == "flag":                              # how long a list is that gets shorter is a row, too
                yield case(f"{t}, {x}: a list that ends", [], x=x, y=t, k=t, end=t, before=[*own, "var l: u32[+]", "l.add_many(64, 0)", "for j in 0..<min(x.len, 64):", f"\tif x[j] < 5: last = {t}(l.len) *% {some}", "\tlet _ = l.pop()"], after=back)
            yield case(f"{t}, {x}: {form}", body, x=x, y=t, k=t, end=t, more=more, before=[*own, *before], after=after)
        for x, (v, turns) in itertools.product(("u8", "u32"), rows.items()):      # loops that aren't written as one
            if "row" not in v and "y[" not in v:
                hi_ = f"min(x.len, {turns})" if turns else "x.len"
                yield case(f"{t}, {x}: {v}, by each", [], x=x, y=t, k=t, end=t, more=f"fn puts{{N}}(edit last: {t}, v: {x}, i: u32, k: {t}) -> bool:\n\tif v < 5: last = {v}\n\treturn true", before=[*own, f"assert each e, i in x[0..<{hi_}]: puts{{N}}(edit last, e, i, k)", *back])
                yield case(f"{t}, {x}: {v}, judged", [], x=x, y=t, k=t, end=t, before=[f"end[0] = judged{{N}}(x[0..<{hi_}], k)"], more=f"fn judged{{N}}(x: {x}[], k: {t}) -> {t}:\n\tvar last: {t} = 1\n\tfor i in 0..<x.len:\n\t\tif x[i] < 5: last = {v}\n\treturn last\n"
                           + (f"fast judged{{N}} 16:\n\tlet v = u8x16(x[i..+16])\n\tassert not v.lt(u8x16(5)).any()" if x == "u8" else f"fast judged{{N}} 8:\n\tlet a = u32x4(x[i..+4])\n\tlet b = u32x4(x[i + 4..+4])\n\tassert not (a.lt(u32x4(5)) | b.lt(u32x4(5))).any()"))


@family
def twofold():
    """Two operations with the number that is kept, over that number, a row and a constant, and a second one: all there are. Some only add something to what is there, and more only look like that."""
    row, ops = "(4227858432 -% i *% 67108864)", ["+%", "-%", "*%", "&", "|", "^", "min", "max"]
    some = ["last", row, "3"]
    once = [*some, *(said(p, a, b) for p in ops for a in some for b in some)]
    ways = {f"last = {e}": [f"if x[i] < 5: last = {e}"] for p, q, a, b, c in itertools.product(ops, ops, some, some, some) for e in (said(q, said(p, a, b), c), said(p, a, said(q, b, c))) if row in e}
    ways.update({f"last {p}= {e}": [f"if x[i] < 5: last {p}= {e}"] for p in ops[:6] for e in once[3:] if row in e})
    ways.update({f"{a} or {b}": [f"last = {a} if x[i] < 5 else {b}"] for a in once for b in once if row in a or row in b})
    steps = [f"{a} {p}= {b}" for a in ("last", "was") for p in ("", *ops[:6]) for b in ("last", "was", row, "3") if (a, p) != (b, "")]
    for a, b in itertools.product(steps, steps):
        if row in a + b:
            ways.update({f"if: {a}; {b}": ["if x[i] < 5:", f"\t{a}", f"\t{b}"], f"{a}; if: {b}": [a, f"if x[i] < 5: {b}"], f"if: {a}; {b} too": [f"if x[i] < 5: {a}", b]})
    for x, (name, body) in itertools.product(("u8", "u32"), ways.items()):
        yield case(f"{x}: {name.replace(row, 'V')}", body, x=x, y="u32", k="u32", end="u32", before=["var last: u32 = 1", *["var was: u32 = 2"] * ("was" in name)], after=["end[0] = last", *["end[1] = was"] * ("was" in name)])


@family
def swallowed():
    """The same for floats, where one operation can lose what is there and the next one puts a number of the row in its place: with NaN, with infinity, with zero and with a number that is far too large."""
    ops = ["+", "-", "*", "/", "min", "max", "min_number", "max_number"]
    for t, w, row in (("f32", "u32", "(x.len / 3 -% i) *% 67108864"), ("f64", "u64", "(u64(x.len / 3) -% u64(i)) *% 288230376151711744")):
        for p, q, z in itertools.product(ops, ops, ("nan", "inf", "-inf", "0", "-0.0", "1", "1e30")):
            ways = [e for first in (said(p, "last", "z"), said(p, "z", "last")) for e in (said(q, first, "V"), said(q, "V", first))] + [e for first in (said(p, "last", "V"), said(p, "V", "last")) for e in (said(q, first, "z"), said(q, "z", first))]
            for e in ways:
                lines = f"var last: {t} = 0", f"let z: {t} = {z}", "for i in 0..<x.len:", f"\tif x[i] < 5: last = {e.replace('V', f'of_bits({row})')}", "return bits(last)"      # what is given back as a word is one in the loop, too
                yield case(f"{t}: {e}, z = {z}", [], x="u8", y="u32", k="u32", end=w, after=["end[0] = kept{N}(x)"], more="\n\t".join((f"fn kept{{N}}(x: u8[]) -> {w}:", *lines)))


@family
def beside():
    """A sum, a maximum or the like, alone and beside a number that Clang makes no vectors of. Then it writes out several turns instead, and joins what they have in the end. It has done that wrongly where something is
    taken away, which can come in many ways, and also where a small number counts down."""
    for t in WORDS:
        least = "-1" if t[0] == "i" else str(ends(t)[1])
        for x in [u for u in WORDS if holds(t, u)]:
            v = "x[i]" if x == t else f"{t}(x[i])"
            minus = {"less": f"last -%= {v}", "plus a minus": f"last +%= 0 -% {v}", "times": f"last +%= {v} *% {least}", "other bits": f"last +%= ~{v} +% 1", "by a function": f"last +%= under{{N}}({v})", "some": f"last +%= 0 -% {v} if x[i] < 5 else 0",
                     "one or the other": f"last +%= {v} if x[i] < 5 else 0 -% {v}", "down": f"last +%= {least}", "some down": f"if x[i] < 5: last +%= {least}", "some less": "if x[i] < 5: last -%= 1", "difference": f"last +%= k -% {v}"}
            other = {"plus": f"last +%= {v}", "up": "if x[i] < 5: last +%= 1", "times it": f"last *%= {v} | 1", "and": f"last &= {v} | 3", "or": f"last |= {v}", "xor": f"last ^= {v}", "min": f"last = min(last, {v})", "max": f"last = max(last, {v})", "min of a minus": f"last = min(last, 0 -% {v})"}
            by = {"alone": ([], [], []), "floats": (["var f: f32"], ["f += y[i]"], [f"end[1] = {t}(whole(f) & 63)"]), "least of some": ([f"var best: {x} = {ends(x)[1]}"], ["if x[i] & 1 == 0: best = min(best, x[i])"], [f"end[1] = {t}(best)"])}
            for (n, does), (m, (before, more, after)) in itertools.product({**minus, **other}.items(), by.items()):
                yield case(f"{t}, {x}: {n}, {m}", [does, *more], x=x, y="f32", k=t, end=t, hi="min(x.len, y.len)" if m == "floats" else "x.len", before=[f"var last: {t} = 1", *before], after=["end[0] = last", *after],
                           more=f"fn under{{N}}(x: {t}) -> {t}: return 0 -% x" if n == "by a function" else "")


@family
def neighbours():
    """A number that is another one in each turn, and all that this turn or the next one does with it. Only one of them keeps it, so there may be vectors of the others."""
    for t in (*WORDS, *REALS):
        if t in REALS:
            plus, minus, low = "+", "-", ("u32(4227858432 -% i *% 67108864)", "of_bits(4227858432 -% i *% 67108864)")[t == "f32"]
            rows = {"y[i]": "", "k": "", low if t == "f32" else f"f64({low})": "", "y[i] if x[i] < 5 else k": ""}
        else:
            plus, minus, i, some, hi = "+%", "-%", "i" if t == "u32" else f"{t}(i)", (1 << BITS[t]) // 64, ends(t)[1]
            rows = {"y[i]": "", "k": "", f"{hi - some + 1} - {i} * {some}": 64, f"{hi - some + 1} - {i} * {some} if x[i] < 5 else k": 64, i: 100, "y[i] if x[i] < 5 else k": ""}
        uses = {"other": "if y[i] != was: many += 1", "rises": "if y[i] > was: many += 1", "some rise": "if x[i] < 5 and was < y[i]: many += 1", "steps": f"sum {plus}= y[i] {minus} was", "sum": f"sum {plus}= was", "some": f"if x[i] < 5: sum {plus}= was",
                "most": "sum = max(sum, was)", "least": "sum = min(sum, was)", "largest step": f"sum = max(sum, y[i] {minus} was)", "store": "out[i] = was", "stores": f"out[i] = y[i] {minus} was", "kept": "if x[i] < 5: sum = was", "older": "sum = was", "nothing": "pass"}
        for x, (v, turns), (use, line), late in itertools.product(("u8", "u32"), rows.items(), uses.items(), (False, True)):
            step = f"was = {v}"
            yield case(f"{t}, {x}: {v}, {use}{', late' * late}", [step, line] if late else [line, step], x=x, y=t, k=t, out=t, end=t, hi=f"min(min(x.len, y.len), {turns or 'out.len'})",
                       before=[f"var was: {t} = 1", f"var sum: {t} = 1", "var many: u32"], after=["end[0] = was", "end[1] = sum", "if many > m & 63: end[1] = 2"])


@family
def halved():
    """A number that is the same in each turn, and of which Clang knows that something above its lower half is cut off. Up to 22, and in Apple's 21, it loses all of that half where vectors multiply with it. That also happens
    where only sums are written, as it takes away three times the number after it has written out some turns."""
    cuts = {"62": "k & 0x3fffffffffffffff", "48": "k & 0xffffffffffff", "33": "k & 0x1ffffffff", "middle": "k & 0xffff0000ffffffff", "shifts": "(k <<% 16) >> 16", "rest": "k % 0x1000000000000", "half": "k & 0xffffffff", "more": "k & 0xffffffffffff | 1",
            "one bit": "k & 0xffffffefffffffff", "one of two": "k & 0xffffffffffff if k & 1 == 0 else k >> 20",
            "always so": "(k & 0xffffffffffff if i < 200 else 0)", "for a while": "(k & 0xffffffffffff if i < 60 else k)", "never more": "min(k & 0xffffffffffff, u64(0xffffffffffffff) +% u64(i))", "nothing in it": "(k & 0xffffffffffff | u64(x[i]) *% 0)",
            "taken off": "(k -% (k >> 48 <<% 48))", "the turn's": "(k & u64(0xffffffffffff) +% (u64(i) <<% 60 >> 63))"}
    does = {"less": ["sum -%= m"], "minus": ["sum +%= e -% m"], "plus": ["sum +%= e +% m"], "times": ["sum +%= e *% m"], "of turn": ["sum +%= u64(i) *% m"], "xor": ["sum ^= e *% m"], "store": ["out[i] = e *% m"], "store sum": ["out[i] = e -% m"], "some": ["if x[i] & 1 == 0: sum -%= m"],
            "twice": ["sum +%= e -% m -% m"], "checked": ["sum += (e & 0xffff) + (m >> 8)"], "minus beside": ["sum +%= e -% m", "if y[i] > 5: out[i] = 1"], "minus float": ["sum +%= e -% m", "f += rounded(x[i])"]}
    for (c, cut), (n, lines), x, many, inside in itertools.product(cuts.items(), does.items(), ("u8", "u32", "u64"), ("8", "16", "24", "48", "64", "96", "x.len"), (False, True)):
        if n == "minus float" and x == "u64" or not inside and re.search(r"\bi\b", cut):
            continue
        e, few = "x[i]" if x == "u64" else "u64(x[i])", many != "x.len"
        body = [re.sub(r"\bm\b", f"({cut})" if inside else "cut", re.sub(r"\be\b", e, line)) for line in lines]
        before = ["var sum: u64", *["var f: f64"] * (n == "minus float"), *[f"let cut: u64 = {cut}"] * (not inside), *[f"if x.len < {many} or y.len < {many} or out.len < {many}: return 1"] * few]
        yield case(f"{x}: {n}, {c}, {many}{', inside' * inside}", body, x=x, y=x, k="u64", out="u64", end="u64", hi=many if few else "min(min(x.len, y.len), out.len)", before=before, after=["end[0] = sum", *["end[1] = bits(f)"] * (n == "minus float")], near=[(1 << 48) - 1, 1 << 40, 1 << 33])


@family
def factors():
    """A product with a number that is known by the turn, in a loop whose few turns are written out. Where it is 0, Clang up to 21 said that nobody needs the other factor, and then that nobody needs the product: it was anything."""
    by = {"half": "i / 2", "fourth": "i / 4", "eighth": "i >> 3", "bit": "i & 4", "bits": "i & 12", "rest": "i % 4", "both": "i % 8 / 4", "late": "(3 if i > 3 else 0)", "early": "(3 if i < 8 else 0)", "one": "(5 if i == 5 else 0)", "down": "(7 -% i & 7)"}
    does = {"store": ["out[i] = p"], "sum": ["sum +%= p"], "and one": ["out[i] = p +% 1"], "two": ["out[i] = p", "sum +%= p *% p"], "most": ["sum = max(sum, p)"], "some": ["if x[i] & 1 == 1: out[i] = p"], "again": ["out[i] = p *% f"],
            "less": ["out[i] = y[i] -% p"], "pair": ["out[i] = TWO(a: p, b: y[i])"], "other pair": ["out[i] = TWO(a: y[i] +% p, b: p)"], "bits": ["out[i] = p ^ y[i] *% f"]}
    for (b, f), (d, lines), (x, t), n in itertools.product(by.items(), does.items(), (("u8", "u16"), ("u8", "u32"), ("u8", "u64"), ("u16", "u32"), ("u16", "u16"), ("u32", "u32"), ("u32", "u64"), ("i8", "i32"), ("i16", "i64")), (4, 8, 16, 32)):
        if (len(b) + len(d) + n // 4 + BITS[t]) % 3 and d not in ("store", "pair"):      # a third of them, but all of those two
            continue
        wide = lambda e: e if x == t else f"{t}({e})"
        lines = [re.sub(r"\bf\b", f"{t}({f})", re.sub(r"\by\[i\]", wide("y[i]"), z)).replace("TWO", f"Two_{t}") for z in lines]
        near = " and ".join(f"{w}.len >= {n}" for w in ("x", "y", "out"))
        yield case(f"{x} to {t}: {d}, {b}, {n}", [f"let p = {wide('x[i]')} *% {t}({f})", *lines], x=x, out=f"Two_{t}" if "pair" in d else t, end=t, hi=str(n), before=[f"if not ({near}): return 1", f"var sum: {t}"], after=["end[0] = sum"],
                   more=f"record Two_{t}:\n\ta: {t}\n\tb: {t}\n" * ("pair" in d))


@family
def sideways():
    """Bits that go to the right, in each turn by another number, of a word from which something was cut off. Clang takes the smallest lanes that do for that, and for WebAssembly those get back what was cut off. It also makes such a shift itself."""
    does = {"store": ["out[i] = v"], "sum": ["sum += u64(v & 3)"], "count": ["sum += 1 if v & 3 == 1 else 0"], "byte": ["sum += u64(v & 255)"], "find": ["if v & 63 == 37: return i"], "most": ["sum = max(sum, u64(v & 127))"]}
    of = "X", "(X & 255)", "(X & 65535)", "(X +% 3)", "(X *% 3 & 255)", "(X <<% 4)"
    by = "y[i] & 3", "y[i] & 7", "y[i] & 15", "(1 if y[i] > 3 else 0)", "(4 if y[i] & 1 == 1 else 2)", "k & 7", "i & 7"
    made = ("X >> 1 if y[i] > 3 else X", "(X & 255) >> 1 if y[i] & 1 == 1 else (X & 255) >> 3", "X / (8 if y[i] > 3 else 4)", "X % (8 if y[i] > 3 else 4)", "(X *% (8 if y[i] > 3 else 4)) >> 2", "9 if T(1) << u32(x[i] & 6) <= X else 4",
            "9 if X & T(1) << u32(y[i] & 6) != 0 else 4", "X / (T(1) << u32(y[i] & 6))", "((X >> 1) & (T(0) -% T(y[i] & 1))) | (X & ~(T(0) -% T(y[i] & 1)))", "(X *% 2 & (T(0) -% T(y[i] & 1))) | (X & ~(T(0) -% T(y[i] & 1)))",
            "high(X, 128) if y[i] & 1 == 1 else X", "high(X *% (16 if y[i] & 1 == 0 else 2), 16) if y[i] & 2 == 0 else X *% (16 if y[i] & 1 == 0 else 2)")
    for x, t in ("u8", "u8"), ("u8", "u32"), ("u16", "u16"), ("u16", "u32"), ("u16", "u64"), ("u32", "u32"), ("u32", "u64"), ("u64", "u64"), ("i16", "i32"), ("i32", "i32"), ("i32", "i64"), ("i64", "i64"):
        for v in (*(f"{a} >> u32({b})" for a in of if not (t == "u8" and "65535" in a) for b in by if not (t == "u8" and "15" in b)), *(m for m in made if t[0] == "u" or "high" not in m)):
            for d, lines in does.items():
                yield case(f"{x} to {t}: {v}: {d}", [f"let v: {t} = {v}".replace("T", t).replace("X", "x[i]" if x == t else f"{t}(x[i])"), *lines], x=x, k="u32", out=t, before=["var sum: u64"] * (d not in ("store", "find")), after=["end[0] = sum"] * (d not in ("store", "find")),
                           near=[8, 37])


@family
def again():
    """One name for two things in blocks beside each other. In one of them it says which turn this is, and in the other one it is the same in each turn."""
    row = "4227858432 -% i *% 67108864"
    one, two = "record One{N}: a, b: u32", "record Two{N}:\n\tin: One{N}\n\tc: u32"
    names = {                                               # the name is `at`, and it is i or 1
        "let": lambda n: ([f"let at = {n}"], ""), "var": lambda n: ([f"var at: u32 = {n}"], ""), "for": lambda n: ([f"for at in {n}..<{n} + 1:"], "\t"), "read": lambda n: ([f"read at = {'ups[i]' if n == 'i' else 'ones[1]'}"], ""),
        "for in": lambda n: ([f"for at in {'ups[i..+1]' if n == 'i' else 'ones[1..+1]'}:"], "\t"), "case": lambda n: ([f"match may{{N}}({n}):", "\tNone{N}: pass", "\tSome{N}(at):"], "\t\t"), "open": lambda n: ([f"let May{{N}}.Some{{N}}(at) = may{{N}}({n}) else: continue"], "")}
    more = "sum May{N}: None{N}, Some{N}(at: u32)\nfn may{N}(at: u32) -> May{N}: return May{N}.Some{N}(at: at)"
    for x, (a, first), (b, second), late in itertools.product(("u8", "u32"), names.items(), names.items(), (False, True)):
        (up, deep), (still, deeper) = first("i"), second("1")
        ups, ones = ["if x[i] < 7:", *("\t" + z for z in [*up, f"{deep}odd +%= at"])], ["if x[i] < 5:", *("\t" + z for z in [*still, f"{deeper}few[at] = {row}"])]
        body = [*ones, *ups] if late else [*ups, *ones]
        text = " ".join(body)
        yield case(f"{x}: {a}, {b}{', the other way round' * late}", body, x=x, y="u32", k="u32", end="u32", before=["var few: u32[4] = [1, 1, 1, 1]", "var odd: u32", *["let ones: u32[2] = [1, 1]"] * ("ones[" in text), *["var ups: u32[+]", "for z in 0..<x.len: ups.add(z)"] * ("ups[" in text)],
                   after=["end[0] = few[1]", "end[1] = odd"], more=more * ("may{N}" in text))
        if not {a, b} & {"case", "open"}:                   # and for blocks: the name has another type, too
            small = ("var", "let").count(b)
            here, there = [*up, f"{deep}odd +%= at"], [*(z.replace("u32 = 1", "u8 = 200").replace("let at = 1", "let at: u8 = 200") for z in still), f"{deeper}out[i] = {x}({'at +% 100' if small else 'at + 5'}) ^ x[i]"]
            first_, then = (there, here) if late else (here, there)
            for form, body in {"in two arms": ["if x[i] < 7:", *("\t" + z for z in first_), "else:", *("\t" + z for z in then)], "one by one": ["if x[i] < 7:", *("\t" + z for z in first_), "if x[i] > 3:", *("\t" + z for z in then)]}.items():
                yield case(f"{x}: {a}, {b}, {form}{', the other way round' * late}", ["out[i] = x[i]", *body], x=x, k="u32", end="u32", before=["var odd: u32", *["let ones: u32[2] = [1, 1]"] * ("ones[" in str(body)), *["var ups: u32[+]", "for z in 0..<x.len: ups.add(z)"] * ("ups[" in str(body))], after=["end[0] = odd"])
    for x, (form, body) in itertools.product(("u8", "u32"), {
            "two types": ["\tif x[i] < 6:", "\t\tedit w = two", "\t\tw.in = One{N}(a: 1, b: 0)", "\tif x[i] < 7:", "\t\tedit w = two.in", f"\t\tw.b +%= {row}"], "two types, for": ["\tfor edit w in all: w.in = One{N}(a: 1, b: 0)", "\tfor edit w in few:", f"\t\tw.b +%= {row}"],
            "a part of a part": ["\ttwo.in = One{N}(a: 1, b: 0)", f"\ttwo.in.b +%= {row}"], "the whole": ["\ttwo = Two{N}(in: One{N}(a: 1, b: 0), c: 0)", f"\ttwo.in.b +%= {row}"]}.items()):
        if form == "two types":                             # and one name for two places, of which only one is another one in each turn
            yield case(f"{x}: two places", ["if x[i] < 7:", "\tread p = ups[i]", "\todd +%= p", "if x[i] < 5:", "\tedit p = few[1]", f"\tp = {row}"], x=x, y="u32", k="u32", end="u32", before=["var few: u32[4]", "var odd: u32", "var ups: u32[+]", "for z in 0..<x.len: ups.add(z)"], after=["end[0] = few[1]", "end[1] = odd"])
        yield case(f"{x}: {form}", ["if x[i] < 5:", *body], x=x, y="u32", k="u32", end="u32", more=f"{one}\n{two}", before=["var two: Two{N}", *["var all: Two{N}[1]", "var few: One{N}[1]"] * ("for" in form)], after=["end[0] = few[0].b" if "for" in form else "end[0] = two.in.b"])


@family
def told():
    """What tells Clang that a number is one of a row, though no line says so: a question that is only true if they are equal, how long a piece is, a table, another turn, and what is done with a number later."""
    for t, x in itertools.product(("u8", "u32", "u64", "i32", "i64"), ("u8", "u32")):
        n, i = BITS[t], "i" if t == "u32" else f"{t}(i & 127)" if t == "u8" else f"{t}(i)"
        top, some = (1 << n) - 1 if t[0] == "u" else (1 << n - 1) - 1, 1 << n - (4 if n == 8 else 6)
        first = top - 6 * some + 1                          # so that the row doesn't pass the edge where a vector begins
        V = f"{first} -% w *% {some}"
        there, rows = (["if out.len != x.len: return 0", f"for edit z, i in out: z = {e} if i *% 2654435769 >> 29 == 3 else 9"] for e in (i, f"{first} -% {i} *% {some}"))      # C has to see that each place in there is one, or it makes no vectors
        questions = {                                       # each has the same answer in all turns but a few, and behind it `w` and `N` are one number
            "same": (["if w == N:"], ""), "same, turned": (["if N == w:"], ""), "not": (["if w != N: continue", "if x.len > 0:"], ""), "not not": (["if not (N != w):"], ""), "less": (["if w -% N == 0:"], ""), "bits": (["if N ^ w == 0:"], ""), "between": (["if w <= N and N <= w:"], ""),
            "outside": (["if w < N: continue", "if w > N: continue", "if x.len > 0:"], ""), "by a name": (["let same = N == w", "if same:"], ""), "matched": (["match w -% N:", "\t0:"], ""), "sure": (["assert N == w", "if x.len > 0:"], ""), "by a call": (["if same{N}(w, N):"], f"fn same{{N}}(a, b: {t}) -> bool: return a == b"),
            "both less": (["let _ = w - N else: continue", "let _ = N - w else: continue", "if x.len > 0:"], ""), "least": (["if min(w, N) == max(N, w):"], ""), "records": (["if One{N}(a: N) == One{N}(a: w):"], f"record One{{N}}: a: {t}"), "lists": (["if [N, 1] == [w, 1]:"], ""), "a set": (["let one = One{N}(a: w -% N)", "if one.a == 0:"], f"record One{{N}}: a: {t}"),
            "said": (["said{N}(w, N)", "if x.len > 0:"], f"fn said{{N}}(a, b: {t}): assert b == a"), "each": (["let one = [w, w]", "assert each z in one: z == N", "if x.len > 0:"], ""), **({"by pieces": (["let _ = x[0..<N + 1][w] else: continue", "let _ = x[0..<w + 1][N] else: continue", "if x.len > 0:"], "")} if t in ("u32", "u64") else {})}
        puts = {"at once": [f"\tlast = {V}"], "asks again": [f"\tif x[{'w' if t[0] == 'u' and n > 8 else 'u32(w)'}] < 5: last = {V}"], "looks it up": [f"\tlet _ = x[{'w' if t[0] == 'u' and n > 8 else 'u32(w)'}]", f"\tlast = {V}"], "that one, looks": ["\tlet _ = x[(i + 1) - 1]", "\tlast = w"], "that one": ["\tif x[i] < 5: last = w"], "that one, later": ["\tcount +%= 1", "\tif a < 5: last = w"], "later": ["\tcount +%= 1", f"\tif a < 5: last = {V}"]}
        for (q, (ask, more)), (p, put), (what, before) in itertools.product(questions.items(), puts.items(), (("number", there), ("row", rows))):
            if ("that one" in p) != (what == "row"):
                continue
            N, r = (i, []) if what == "number" else ("r", [f"let r = {first} -% {i} *% {some}"])      # what is older stays, so the row has to be there first
            deeper = "\t" * (q == "matched")
            body = [*r, "let a = x[i]", "let w = out[i]", "sum +%= u32(a)", *(re.sub(r"(?<!\{)\bN\b(?!\})", N, z) for z in ask), *(deeper + z for z in put), *["\t_: pass"] * (q == "matched")]
            if q in ("sure", "said", "each"):
                before = [z.replace(" if i *% 2654435769 >> 29 == 3 else 9", "") for z in before]
            if q == "by pieces" and what == "row":
                continue
            yield case(f"{t}, {x}: {q}, {p}", body, x=x, y=t, k=t, out=t, end=t, more=more, before=[*before, f"var last: {t} = 1", "var sum: u32", "var count: u32"], after=["end[0] = last", f"end[1] = {t}((sum +% count) & 63)"])
        down = lambda e: f"{first} -% {e if t == 'u32' else f'{t}({e} & 127)' if t == 'u8' else f'{t}({e})'} *% {some}"
        lengths = {
            "begins": ([], down("x[0..<i].len"), ""), "ends": ([], down("x[i..<x.len].len"), ""), "named": (["read p = x[0..<i]"], down("p.len"), ""), "let": (["let l = x[0..<i].len"], down("l"), ""), "called": ([], down("long{N}(x[0..<i])"), f"fn long{{N}}(x: {x}[]) -> u32: return x.len"),
            "as others": ([], down(f"((x[0..<i] as u8[]).len / {BITS[x] // 8})"), ""), "of a piece": ([], down("x[0..<i][0..<i].len"), ""), "by its end": (["read p = x[i..<x.len]"], down("(x.len - p.len)"), ""), "cut again": (["read p = x[0..<i]"], down("p[0..<p.len].len"), ""), "plus": ([], down("x[0..+i].len"), ""),
            "counted": (["var l: u32 = 0", "for z in x[0..<i & 7]: l += 1"], down("l"), "")}
        for form, (body, v, more) in lengths.items():
            yield case(f"{t}, {x}: how long, {form}", [*body, f"if x[i] < 5: last = {v}"], x=x, y=t, k=t, end=t, more=more, before=[f"var last: {t} = 1"], after=["end[0] = last"])
        many = 16 if n == 8 else 64
        table = f"[{', '.join(number((first - z * some) % (1 << n) - ((1 << n) if t[0] == 'i' and (first - z * some) % (1 << n) >> n - 1 else 0)) for z in range(many))}]"
        few = ["if x[i] < 5:", *(f"\t{'else ' * (z > 0)}if T[i & {many - 1}] == {number((first - z * some) % (1 << n) - ((1 << n) if t[0] == 'i' and (first - z * some) % (1 << n) >> n - 1 else 0))}: last = {number((first - z * some * 2) % (1 << n) - ((1 << n) if t[0] == 'i' and (first - z * some * 2) % (1 << n) >> n - 1 else 0))}" for z in range(8))]
        for (form, (outside, more)), (how, body) in itertools.product({"const": ([], f"const T: {t}[{many}] = {table}"), "let": ([f"let T: {t}[{many}] = {table}"], ""), "var": ([f"var T: {t}[{many}]", f"for z in 0..<{many}: T[z] = {down('z')}"], "")}.items(),
                                                                      {"taken": [f"if x[i] < 5: last = T[i & {many - 1}]"], "asked": few, "asked in turn": [f"if T[i & {many - 1}] == {first}: last = 3", "if x[i] < 5: last = T[i]"]}.items()):
            text = lambda z: re.sub(r"\bT\b", "T{N}", z) if form == "const" else z
            yield case(f"{t}, {x}: a table, {form}, {how}", [text(z) for z in body], x=x, y=t, k=t, end=t, hi=f"min(x.len, {many})", more=text(more), before=[*outside, f"var last: {t} = 1"], after=["end[0] = last"])
        steps = {f"last = {i}": "", f"last = {first} -% {i}": "", "last = last +% last": "", "last +%= last": "", f"last *%= {some}": "", f"last = {some} *% last": "", f"last <<%= {n - 6}": "", "was = last": "", "last = was +% was": "", "last = 0 -% last": "", "last = last +% was +% last +% was": "", "last ^= was": ""}
        for a, b, c in itertools.product(list(steps)[:2], steps, steps):
            for form in (["if x[i] < 5:", f"\t{a}", f"\t{b}", f"\t{c}"], [f"if x[i] < 5: {a}", b, c]):
                yield case(f"{t}, {x}: {'; '.join(z.strip() for z in form)}", form, x=x, y=t, k=t, end=t, before=[f"var last: {t} = 1", f"var was: {t} = 2"], after=["end[0] = last", "end[1] = was"])
        V = f"{first} -% {i} *% {some}"
        others = {                                          # through another turn, another place, and with names that hide something: what two agents found who looked for more
            "through elements": (["var few: T[258]", "var j: u32 = 0"], None, ["while j < min(x.len, 256):", f"\tif x[j] < 5: few[j + 2] = {V.replace('(i', '(j') if t != 'u32' else V.replace(' i ', ' j ')}", "\telse: few[j + 2] = few[j]", "\tj += 2"], ["end[0] = few[j]"], ""),
            "a piece steps back": (["var few: T[128]"], [f"if x[i] < 5: few[63 +% i *% 4294967295..+64][i | 0] = {V}"], [], ["end[0] = few[63]"], ""), "steps back": (["var few: T[128]", "var j: u32 = 63"], [f"if x[i] < 5: few[j..+64][i | 0] = {V}", "j +%= 4294967295"], [], ["end[0] = few[63]"], ""),
            "bits": (["var last: T = 1"], ["if x[i] < 5:", "\tlast = 0", *(f"\tif i & {1 << b} == 0: last |= {some << b}" for b in range(4))], [], ["end[0] = last"], ""), "or, and": (["var last: T = 1"], ["if x[i] < 5:", f"\tlast |= {some * 4}", f"\tlast &= {some * 4}", "\tif i & 1 != 0: last &= 3"], [], ["end[0] = last"], ""),
            "changed in the place": (["var few: T[2] = [0, 1]", "var j: u32 = 1"], [f"if x[i] < 5: few[flip{{N}}(edit j)] = few[flip{{N}}(edit j)] +% ({V})"], [], ["end[0] = few[1]"], "fn flip{N}(edit j: u32) -> u32:\n\tj ^= 1\n\treturn j"),
            "hides a constant": (["var few: T[64]", "var odd: u32"], [f"if x[i] < 5: few[u32(FAR{{N}})] = {V}", "let FAR{N} = i", "odd ^= FAR{N}"], [], ["end[0] = few[0]"], "const FAR{N}: f64 = 0.0"),
            "each hides the number": (["var few: T[64]", "let one: u8[1] = [0]"], [f"let v = {V}", "assert each _, i in one: put{N}(edit few[i], v)"], [], ["end[0] = few[0]"], "fn put{N}(edit a: T, v: T) -> bool:\n\ta = v\n\treturn true"),
            "each, and the turn": (["var few: T[64]", "let one: u8[1] = [0]"], ["let v = out[i]", "assert each _, i in one: put{N}(edit few[i], v)"], [], ["end[0] = few[0]"], "fn put{N}(edit a: T, v: T) -> bool:\n\ta = v\n\treturn true"),
            "a place that is counted twice": (["var few: T[2]"], [f"if x[i] < 5: few[(i *% 65536) *% 65536] = {V}"], [], ["end[0] = few[0]"], ""), "by doubling": (["var last: T = 1"], ["if x[i] < 5:", f"\tlast = {i}", *["\tlast = last +% last"] * (n - 6)], [], ["end[0] = last"], "")}
        for form, (before, body, loop, after, more) in others.items():
            before, more = [re.sub(r"\bT\b", t, z) for z in (*before, *loop)], re.sub(r"\bT\b", t, more)
            yield case(f"{t}, {x}: {form}", body or [], x=x, y=t, k=t, out=t, end=t, more=more, hi="min(x.len, 64)", before=[*(there if "out" in str(body) else ()), *before], after=after)


@family
def behind():
    """A row behind an `else` for a check that a block settles before its first turn. Its steps don't say what stands there, but the loop does it if the check fails, as it runs as it was written then."""
    for t, x in itertools.product(WORDS, ("u8", "u32")):
        n, (_, hi), i = BITS[t], ends(t), "i" if t == "u32" else f"{t}(i & 127)" if BITS[t] == 8 else f"{t}(i)"
        some = (1 << n) // 64
        rows = [f"{hi - some + 1} -% {i} *% {some}", f"k -% {i} *% {some}", f"{i} *% {some}", f"{hi} -% {i}"]
        checks = {                                          # each one fails in all turns, or in all but the first
            "an element": ("y[far]", "y.len"), "after the last": ("y[i + far]", "y.len"), "one of four": ("few[far]", "4 + (y.len & 3)"), "in a grid": ("grid[far][i & 127]", "2"), "another grid": ("grid[far][i]", "2 + (y.len & 1)"),
            "before the first": ("y[i - far]", "70000"), **({"too large": ("i + far", "4294967295"), "too small": ("i - far", "x.len")} if t == "u32" else {})}
        forms = {
            "let": ["let a = C else: V", "if x[i] < 5: last = a"], "set": [f"var a: {t}", "a = C else: V", "if x[i] < 5: last = a"], "if": ["if x[i] < 5:", "\tlast = C else: V"], "left": ["if x[i] < 5:", "\tlet a = C else:", "\t\tlast = V", "\t\tcontinue", "\tlast = a"],
            "asked": ["let _ = C else:", "\tif x[i] < 5: last = V", "\tcontinue"], "in it": ["let a = (C) / 2 else: V", "if x[i] < 5: last = a"], "two": ["let a = C else: V", "let b = C else: 3", "if x[i] < 5: last = a", "if x[i] == 3: other = b"]}
        for v, (check, (c, far)), (form, body) in itertools.product(rows, checks.items(), forms.items()):
            put = lambda z: re.sub(r"\bV\b", lambda _: v, re.sub(r"\bC\b", lambda _: c, z))
            yield case(f"{t}, {x}: {v}, {check}, {form}", [put(z) for z in body], x=x, y=t, k=t, end=t, hi="min(x.len, 256)" if check == "another grid" else "x.len", after=["end[0] = last", *["end[1] = other"] * (form == "two")],
                       before=[f"let far: u32 = {far}", f"var last: {t} = 1", *[f"var other: {t}"] * (form == "two"), *[f"let few: {t}[4]"] * ("few" in c), *[f"let grid: {t}[256][2]"] * ("grid" in c)])


@family
def typed():
    """Numbers that have a type where they are declared, in each place where a number can stand: there it isn't what is next to it that says which type this is. And what is counted from one to the other."""
    for t, u in itertools.product(WORDS, WORDS):
        if not (holds(t, u) or holds(u, t)):
            continue
        for c in dict.fromkeys((0, 1, 3, ends(u)[1])):
            name, more, wide = f"C{c}_{u}", f"const C{c}_{u}: {u} = {c}", t if holds(t, u) else u
            for line in ("out[i] = x[i] +% C", "out[i] = C -% x[i]", "out[i] = C", "out[i] = C -% 1", "out[i] = x[i] *% (C +% 1)", "out[i] = x[i] if y[i] > 3 else C", "out[i] = C if y[i] > 3 else x[i]", "out[i] = C if y[i] > 3 else 7", "out[i] = min(C, x[i])", "out[i] = max(x[i], C)",
                         "out[i] = ~C", "out[i] = x[i] ^ ~C", "out[i] = x[i] <<% C", "out[i] = x[i] >> C", "out[i] = C <<% (x[i] & 7)", "out[i] = rotl(x[i], C)", "sum += 1 if x[i] == C else 0", "sum += 1 if C -% 1 > x[i] else 0", "sum += 1 if x[i] -% 1 < C else 0", "let v = C -% 1; out[i] = v",
                         "let v = C; out[i] = v -% 1", "out[i] = same{N}(C -% 1)", "out[i] = C *% C +% x[i]", "if x[i] == C: return i", "sum +%= C", "sum +%= C -% 1", "out[i] = x[i] / (C | 1)", "out[i] = x[i + C]", "match x[i]:; \tC: out[i] = 1; \t_: out[i] = 2"):
                body = re.sub(r"\bC\b", name, line).split("; ")
                yield case(f"{t} and {u}: {re.sub('C', str(c), line)}", body, x=t, out=wide, k=t, more=more + (f"\nfn same{{N}}(v: {wide}) -> {wide}: return v" if "same" in line else ""), before=["var sum: u64"] * ("sum" in line), after=["end[0] = sum"] * ("sum" in line))
    for t in WORDS:
        more = f"const NO_{t}: {t} = 0\nconst TWO_{t}: {t} = 2\nconst FOUR_{t}: {t} = 4\nconst ALL_{t}: {t} = {ends(t)[1]}\nconst SOME_{t} = 4"
        for lo, hi, line in itertools.product(("0", f"NO_{t}", f"TWO_{t}", f"{t}(1)", f"TWO_{t} - 1"), ("4", f"FOUR_{t}", f"SOME_{t}", f"{t}(4)", f"FOUR_{t} + 1", f"(TWO_{t} + 1)"), ("sum +%= u64(j -% 1 & 255)", "sum +%= u64((j -% 3 >> 1) & 255)", f"out[i] = j -% 1", "if x[i] == j: sum += 1", f"if x[i] == j -% 1: sum += 1", "sum +%= u64(~j & 127)",
                                                                                                              f"if x[i] == 3: break; sum += u64(j)", f"if x[i] == j: continue; sum += u64(j)", f"out[i] = out[i] +% x[i] *% {t}(j)", "sum += u64(min(j, 3))")):
            yield case(f"{t}: for j in {lo}..<{hi}: {line}", [f"for j in {lo}..<{hi}:", *("\t" + z for z in line.split("; "))], x=t, more=more, before=["var sum: u64"] * ("sum" in line), after=["end[0] = sum"] * ("sum" in line), near=[3, 4])


@family
def arms():
    """`match` with more than one case in an arm, over what may have failed, over a sum and over numbers, and sums that are carried, kept and seen as numbers."""
    for t in WORDS:
        more = (f"sum Odd{t}: One{t}, Two{t}, Three{t}\nfn maybe_{t}(a: {t}) -> {t} or Odd{t}:\n\tif a == 7: return Odd{t}.One{t}\n\tif a > 100: return Odd{t}.Two{t}\n\treturn a\nfn right_{t}(a: {t}) or Odd{t}:\n\tif a == 7: return Odd{t}.One{t}\n\tif a > 100: return Odd{t}.Three{t}\n"
                f"sum Hue{t}: Red{t} = 10, Green{t} = 20, Blue{t} = 200, Gray{t} = 3\nfn hue_{t}(a: {t}) -> Hue{t}:\n\tif a == 7: return Hue{t}.Red{t}\n\tif a > 100: return Hue{t}.Green{t}\n\tif a == 0: return Hue{t}.Blue{t}\n\treturn Hue{t}.Gray{t}")
        a, b = f"maybe_{t}(x[i])", f"right_{t}(x[i])"
        R, G, B_, Y = (z + t for z in ("Red", "Green", "Blue", "Gray"))
        bodies = [*([f"match {e}:", *("\t" + z for z in arm)] for e, some in (
            (a, (["Fine, Failed: v = 1"], ["Failed, Fine: v = 1"], ["Fine: v = 1", "Failed: v = 2"], ["Failed: v = 2", "Fine: v = 1"], ["Fine: v = 1", "_: v = 2"], ["Failed: v = 2", "_: v = 1"], ["_: v = 3"], ["Fine(z): v = 1 if z == 3 else 4", "_: v = 2"], [f"Failed(z): v = 1 if z == Odd{t}.One{t} else 4", "_: v = 2"],
                 ["Fine(z):", "\tif z == 3: continue", "\tv = 1", "Failed: break"], ["Failed(z):", f"\tif z == Odd{t}.Two{t}: return i", "\tv = 5", "Fine: pass"])),
            (b, (["Fine, Failed: v = 1"], ["Failed, Fine: v = 1"], ["Fine: v = 1", "Failed: v = 2"], ["Failed: v = 2", "_: v = 1"], [f"Failed(z): v = 1 if z == Odd{t}.Three{t} else 4", "Fine: v = 2"])),
            (f"hue_{t}(x[i])", ([f"{R}, {G}: v = 1", f"{B_}, {Y}: v = 2"], [f"{R}: v = 1", f"{G}, {B_}: v = 2", "_: v = 3"], [f"{Y}, {R}: v = 1", "_: v = 3"], ["_: v = 9"], [f"{R}, {G}, {B_}, {Y}: v = 1"], [f"{B_}: continue", f"{Y}: break", "_: v = 1"])),
            ("x[i]", (["0, 2..<5, 7: v = 1", "_: v = 2"], ["3: v = 1", "0..<3, 4..<8: v = 2", "_: v = 3"], ["0..<100: v = 1", "100, 101: v = 4", "_: v = 2"], ["1, 2, 3: v = 1", "_: pass"])),
            ("x[i] & 3", (["0, 1: v = 1", "2, 3: v = 2", "_: v = 3"], ["0..<2, 3: v = 1", "_: v = 2"]))) for arm in some)]
        ends_ = (["sum += v"], ["out[i] = " + (f"{t}(v)")])
        for body, end in itertools.product(bodies, ends_):
            yield case(f"{t}: {'; '.join(z.strip() for z in body)}; {end[0]}", ["var v: u8 = 0", *body, *end], x=t, more=more, before=["var sum: u32"] * ("sum" in end[0]), after=["end[0] = sum"] * ("sum" in end[0]), near=[100, 101, 7, 3])
        H = f"Hue{t}"
        for body in ([f"if x[i] == 3: hue = {H}.{G}"], [f"hue = {H}.{G} if x[i] == 3 else hue"], [f"hue = hue_{t}(x[i])"], [f"let was = hue", f"hue = hue_{t}(x[i])", "sum += 1 if hue == was else 0"], [f"if hue == {H}.{R} and x[i] == 3: hue = {H}.{B_}", "sum += u32(hue)"],
                     [f"let c = {H}.{R} if x[i] < 5 else {H}.{G}", "sum += u32(c)"], [f"let c = {H}.{R} if x[i] < 5 else {H}.{G}", "sum += u64(c)"], [f"sum += u8(hue_{t}(x[i]))"], [f"let c = {H}.{B_}", "sum += u32(c) if x[i] == 3 else 1"], [f"seen = seen or hue_{t}(x[i]) == {H}.{B_}", "sum += 1 if seen else 0"],
                     [f"match hue:", f"\t{R}: hue = {H}.{G}", f"\t{G}, {B_}: hue = hue_{t}(x[i])", "\t_: sum += 1"], [f"if x[i] == 3: box.hue = {H}.{G}", "sum += u32(box.hue)"], [f"if x[i] == 3: hues[1] = {H}.{G}"]):
            text = str(body)
            yield case(f"{t}, a sum: {'; '.join(z.strip() for z in body)}", body, x=t, more=more + f"\nrecord Box{{N}}:\n\thue: {H}\n\tn: u32" * ("box" in text), before=[*[f"var hue = {H}.{R}"] * bool(re.search(r"\bhue\b", text)), *["var seen = false"] * ("seen" in text), *["var sum: u64"] * ("sum" in text), *[f"var box = Box{{N}}(hue: {H}.{Y}, n: 1)"] * ("box" in text), *[f"var hues: {H}[2] = [{H}.{R}, {H}.{R}]"] * ("hues" in text)],
                       after=[*["end[0] = sum"] * ("sum" in text), *["end[1] = u64(hue)"] * bool(re.search(r"\bhue\b", text)), *["end[1] = u64(box.hue)"] * ("box" in text), *["end[1] = u64(hues[1])"] * ("hues" in text)], near=[100, 101, 7, 3])
        for e in ("(i + (k +% m +% k +% m +% k +% m +% k +% m +% k +% m +% k +% m) & 3)", "i + (m & 3) + (m & 1) + (m & 7)", "(i + m) - m", "(i + 3) - 2", "(i + m +% m) - m", "i + k / 3 + k / 5 + k / 7 + k / 9 + k / 11 + k / 13"):      # places that take long to say
            for line in (f"out[i] = x[{e}]", f"sum += 1 if x[{e}] == 3 else 0", f"out[{e}] = x[i]"):
                yield case(f"{t}: {line}", line, x=t, k="u32", before=["var sum: u64"] * ("sum" in line), after=["end[0] = sum"] * ("sum" in line))


@family
def largest():
    """The largest or the smallest of some numbers: a condition says which. A block has a number for the others too, one that no number of the type is less than, or greater."""
    for t, (f, g) in itertools.product([*WORDS, *REALS], (("max", "min"), ("min", "max"))):
        lo, hi = ends(t) if t in BITS else ("-inf", "inf")
        asks = ("x[i] < y[i]", "i & 3 == 0", "x[i] == y[i]", "y[i] != k", "m > 2 or x[i] > 5")
        for ask, v in itertools.product(asks, ("x[i]", "y[i]", "k", f"{turns_of(t, 'u32')}", number(hi) if t in BITS else hi, "7")):
            best = f"{f}(best, {v})"
            forms = {"if": [f"if {ask}: best = {best}"], "turned": [f"if {ask}: best = {f}({v}, best)"], "either": [f"best = {best} if {ask} else best"], "else": [f"best = best if {ask} else {best}"],
                     "other": [f"if {ask}: sum += 1", f"else: best = {best}"], "not the others": [f"if not ({ask}): continue", f"best = {best}"], "in it": [f"if x[i] > 2:", f"\tif {ask}: best = {best}"],
                     "both": [f"best = {best} if {ask} else {g}(best, {v})"], "two": [f"if {ask}: best = {best}", f"if x[i] > 3: best = {f}(best, y[i])"], "and other": [f"if {ask}: best = {best}", f"if x[i] > 3: other = {g}(other, y[i])"],
                     "and stays": [f"if {ask}: best = {best}", f"else: best = {g}(best, {number(lo) if t in BITS else lo})"], "in place": [f"if {ask}: out[i] = {f}(out[i], {v})"], "of two": [f"out[i] = {f}(x[i], {v}) if {ask} else x[i]"]}
            for form, body in forms.items():
                text = str(body)
                yield case(f"{t}: {f} of {v} where {ask}, {form}", body, x=t, end=t if "sum" not in text else "u64", before=[*["var best = k"] * ("best" in text), *["var other = k"] * ("other" in text), *["var sum: u64"] * ("sum" in text)],
                           after=[*["end[0] = best"] * ("best" in text and "sum" not in text), *["out[0] = best", "end[0] = sum"] * ("sum" in text), *["end[1] = other"] * ("other" in text)])


@family
def few():
    """The same loops with a small number of turns that is known. Clang writes all of them out, also where a `JUMP` keeps it from making vectors of the loop, and then it makes vectors of what stands beside each other."""
    name_of = {"x": "few_x", "y": "few_y", "out": "few_out"}
    new = lambda line: re.sub(r"\b(x|y|out)\[", lambda m: name_of[m[1]] + "[", line)
    for f, some in (ops, 1), (mixed, 4), (compares, 4), (carried, 2), (casts, 4), (single, 2), (last, 4), (beside, 1), (neighbours, 4), (again, 8):
        for k, c in enumerate(z for z in f() if z[7:9] == ("0", "x.len") and not re.search(r"\bx\b|\by\b|\bout\b", " ".join([*z[6], z[11]]))):
            if k % some == 0 and "x.len" not in str(c[9:11]):
                n = (2, 4, 8, 12, 16, 20, 33, 64, 100, 256)[k // some % 10]
                pieces = [f"if x.len < {n} or y.len < {n} or out.len < {n}: return 1", *(f"{'edit' if v == 'out' else 'read'} {w} = {v}[0..<{n}]" for v, w in name_of.items())]
                yield (f"{f.__name__}, {n} turns: {c[0]}", *c[1:6], (*pieces, *c[6]), "0", str(n), tuple(map(new, c[9])), tuple(map(new, c[10])), *c[11:])


RECORD = {}


def fields_of(t):
    return [t] if t not in RECORD else [u for x in RECORD[t].values() for _, u in parts(x)]


def everything(names=()):
    """All cases of these families, each with its number."""
    for name, f in FAMILIES.items():
        if not names or name in names:
            for c in f():
                yield Case(name, *c)


Found = namedtuple("Found", "case text what")


def types(job):
    """Do this, and say of which expressions a block finds another type than the loop as it is written: that is wrong even if no number here shows it."""
    import body
    import own
    seen, was = ({}, {}), (body.Body.expr, own.Turn.expr)

    def watch(k):
        def expr(self, e, want=None):
            t, x = was[k](self, e, want)
            seen[k].setdefault(id(e), (e, set()))[1].add(str(t))
            return t, x
        return expr
    body.Body.expr, own.Turn.expr = watch(0), watch(1)
    try:
        return job(), [(e, got, seen[0][k][1]) for k, (e, got) in seen[1].items() if k in seen[0] and not got <= seen[0][k][1]]
    finally:
        body.Body.expr, own.Turn.expr = was


def built(folder, flags, wasm):
    """What Clang doesn't like about a.c, b.c and the driver of both, or nothing, and how to run them."""
    ways = {"a": ["-O1"], "b": flags, "main": ["-O1", "-w"]}
    if wasm:
        import in_node
        ways = {f"{folder}/{n}.c": [*how, "-Dabort=escape", "-Dfprintf=noted"] for n, how in ways.items()}
        dislikes = in_node.linked(folder, ways, f"{folder}/main.wasm") or ", ".join(f"{f} moves small lanes one by one" for f in in_node.moved(folder, f"{folder}/b.c", ways[f"{folder}/b.c"]))
        return dislikes, in_node.whole(f"{folder}/main.wasm")
    for name, how in ways.items():
        done = sp.run(["clang", "-fno-strict-aliasing", "-ffp-contract=off", *NO_SLP, "-Dabort=escape", "-Dfprintf=noted", *how, "-c", f"{folder}/{name}.c", "-o", f"{folder}/{name}.o"], capture_output=True, text=True)      # with no `-w`, as rt.h has some warnings that are mistakes
        if done.returncode:
            return f"{name}.c: " + "\n".join(x for x in done.stderr.split("\n") if "error:" in x)[:600], ()
    done = sp.run(["clang", *flags[1:2], *(f"{folder}/{n}.o" for n in ways), "-o", f"{folder}/main"], capture_output=True, text=True)
    return done.stderr[:1500] if done.returncode else "", [f"{folder}/main"]


def program(numbered, seed, rounds, mode=None, way=None, plain_too=False):
    """Build these loops both ways and run them. Gives what went wrong, what ran, and why some loops have no blocks. With `plain_too` the other way is the loop as it is written, as it ships where there are no blocks."""
    from anything import anything, counted
    import own
    from judge import proved
    from laws import library
    from program import Program
    from syntax import Wrong
    anything()
    pays = PAYS.setdefault("worth", own.worth)
    own.worth = lambda turn, *a: "it is to stay as it is" if plain_too else None if turn.cells else pays(turn, *a)      # what a turn does has to be right too where blocks don't pay
    for k, r in enumerate(RECORDS):
        RECORD[f"R{k}"] = r
    RECORD.update({f"Two_{t}": {"a": t, "b": t} for t in BITS if t != "bool"})
    chance = random.Random(seed)
    ways = {n: way or chance.choice(WAYS) for n, _ in numbered}
    texts = {n: written(c, n, ways[n]) for n, c in numbered}
    cases, refused, proofs = dict(numbered), [], Counter()
    flags = MODES[mode or None]
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder, "turns.lsr")
        for _ in range(40):
            top = list(dict.fromkeys(part for n, c in cases.items() for part in re.split(r"\n(?=\w)", c.more.replace("{N}", str(n)).strip("\n")) if part))
            text = "\n".join([*top, *(texts[n] for n in cases)]) + "\n"
            path.write_text(text)
            try:
                g = Program(path)
                proofs = Counter(re.sub(r"\b(loop|turn|in)\d+", r"\1N", proved(g, name, blocks) or PROOF) for name, blocks in g.turned.items())      # whether there is a block or not: both are right
                (quick, other), errors = types(lambda: library(g, quick=True)), g.errors
            except Wrong as e:
                errors = [e]
            if not errors:
                break
            lines, at = text.count("\n", 0, len("\n".join(top)) + bool(top)) + 1, []
            for n in cases:
                at.append((lines, n))
                lines += texts[n].count("\n") + 1
            gone = {max(((a, n) for a, n in at if a <= (e.at & 0xffff)), default=(0, None))[1]: e for e in errors}
            if None in gone:
                return [Found(None, text, f"the program is wrong: {gone[None].what}")], [], Counter(), refused
            refused += [(cases[n], texts[n], e.what) for n, e in gone.items()]
            for n in gone:
                del cases[n]
            if not cases:
                return [], [], Counter(), refused
        else:
            return [Found(None, text, "the program is still wrong")], [], Counter(), refused
        lines, line = text.split("\n"), lambda e: int(g.where(e[1]).rsplit(":", 1)[1])
        found = [Found(None, "\n".join(lines[max(line(e) - 3, 0):line(e)]), f"{e[0]} {e[2]} is {got} in the block, and {had} in the loop") for e, got, had in other]
        found, slow = found + [Found(None, "", f"the checker refuses {x}") for x in g.refused], Counter(re.sub(r"\b(loop|turn|in)\d+", r"\1N", str(x)) for x in g.slow.values()) + proofs
        plain = library(Program(path), quick=False, jumps=False)
        for how, text in (("a", plain), ("b", quick)):
            text = re.sub(r'CALLED\("(loop\d+)"\)', rf'CALLED("{how}_\1")', re.sub(r"DOOR\((loop\d+)\)", rf"DOOR({how}_\1)", text))
            if how == "b":
                text = counted(text)
            Path(folder, how + ".c").write_text(text)
        Path(folder, "main.c").write_text(driver(cases.values(), cases, [n for n in cases if ways[n] == "fast"]))
        dislikes, runs = built(folder, flags, mode == "wasm")
        if dislikes[:7] == "main.c:":
            return [Found(None, "", f"the driver doesn't build: {dislikes}")], [], slow, refused
        if dislikes:                                        # which one is it?
            if len(cases) == 1:
                return [Found(*next(zip(cases.values(), texts.values())), "the C doesn't build: " + dislikes)], [], slow, refused
            half = list(cases.items())
            parts = [program(half[k::2], seed, rounds, mode, way, plain_too) for k in (0, 1)]
            return [x for p in parts for x in p[0]], [x for p in parts for x in p[1]], sum((p[2] for p in parts), Counter()), refused
        try:
            ran = sp.run([*runs, str(seed + 1), str(rounds)], capture_output=True, text=True, errors="replace", timeout=LONG)
        except sp.TimeoutExpired as e:
            ran = sp.CompletedProcess((), "no end", (e.stdout or b"").decode(errors="replace"), "")
        got = [tuple(map(int, x.split())) for x in re.findall(r"^=(.*)", ran.stdout, re.M)]
        for n, *_, bad in got:
            if bad:
                found.append(Found(cases[n], texts[n], "\n".join(re.findall(rf"^loop{n} .*", ran.stdout, re.M))))
        if len(got) < len(cases):                           # one that dies says nothing at all
            n = list(cases)[len(got)]
            found.append(Found(cases[n], texts[n], f"it ended with {ran.returncode}: {ran.stderr[-1500:]}"))
            rest = [(n, cases[n]) for n in list(cases)[len(got) + 1:]]
            if rest:
                more = program(rest, seed, rounds, mode, way, plain_too)
                return found + more[0], [(cases[n], *x) for n, *x in got] + more[1], slow, refused
        return found, [(cases[n], *x) for n, *x in got], slow, refused


PAYS, PROOF = {}, "a proof"


def job(what):
    try:
        return program(*what)
    except Exception as e:                                  # a mistake in here, or one in the compiler
        import traceback
        return [Found(None, "\n".join(c.name for _, c in what[0][:3]), traceback.format_exc()[-1500:])], [], Counter(), []


def many(names=(), part=(0, 1), workers=4, rounds=60, mode=None, way=None, plain_too=False, tell=lambda *x: None):
    cases = [(n, c) for n, c in enumerate(everything(names)) if mode != "wasm" or "fused(" not in str(c)]      # WebAssembly has none
    random.Random(1).shuffle(cases)                         # so that a part has something of everything
    some = [cases[k:k + MANY] for k in range(0, len(cases), MANY)][part[0]::part[1]]
    found, ran, slow, refused = [], [], Counter(), []
    with ProcessPoolExecutor(workers) as pool:
        for k, (a, b, c, d) in enumerate(pool.map(job, [(x, part[0] + j * part[1], rounds, mode, way, plain_too) for j, x in enumerate(some)])):
            found += a; ran += b; slow += c; refused += d
            tell(k + 1, len(some), found, ran)
    return found, ran, slow, refused


def main(args):
    __import__("checker").there()
    if "--wasm" in args and not __import__("in_node").there():
        return False
    value = lambda name, or_: args[args.index(name) + 1] if name in args else or_
    part = tuple(map(int, value("--part", "0/1").split("/")))
    names = [x for x in args if x in FAMILIES]
    start, last = time.time(), [0]

    def tell(k, n, found, ran):
        for f in found[last[0]:last[0] + 40]:
            print(f"--- {f.case.family if f.case else ''}: {f.case.name if f.case else ''}\n{f.text}\n{f.what}", flush=True)
        last[0] = len(found)
        if k % 10 == 0 or k == n:
            print(f"{k} of {n} programs, {len(ran):,} loops, {len(found)} wrong, {time.time() - start:.0f} s", file=sys.stderr, flush=True)
    found, ran, slow, refused = many(names, part, int(value("--workers", "4")), int(value("--rounds", "60")), next((x for x in MODES if x and "--" + x in args), None), value("--way", None), "--as-written" in args, tell)
    print(f"{len(ran):,} loops, {sum(d > 0 for _, _, _, d, *_ in ran):,} of them in blocks, {sum(k > 0 for *_, k, _ in ran):,} where C knew how many turns there are, {slow.pop(PROOF, 0):,} with a proof, {sum(c for _, c, *_ in ran):,} calls, {sum(s for _, _, s, *_ in ran):,} stopped, {sum(d for _, _, _, d, *_ in ran):,} blocks, {sum(u for *_, u, _, _ in ran):,} never happened. "
          f"{len(refused):,} loops were refused. {len(found)} wrong, {time.time() - start:.0f} s")
    if "--why" in args:
        for why, n in slow.most_common(30):
            print(f"  {n:6,} without blocks: {why}")
        for why, n in Counter(re.sub(r"\d+", "N", w) for *_, w in refused).most_common(20):
            print(f"  {n:6,} refused: {why}")
        for f, n in Counter(c.family for c, *_ in refused).most_common():
            print(f"  {n:6,} refused in {f}, like {next(c.name for c, *_ in refused if c.family == f)}")
        for f, n in Counter(c.family for c, _, _, d, *_ in ran if not d).most_common():
            print(f"  {n:6,} without a block that ran, in {f}")
    many_ = 4 * len(refused) > len(ran)
    if many_:
        print("so many were refused that this has looked at too little. `--why` says what the compiler has against them")
    return bool(found) or many_


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
