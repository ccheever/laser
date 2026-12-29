"""What Clang makes of the C behind two functions, read back and run on numbers that are not known: for `same.py`.

This is the code before it becomes instructions, with most of what can be said about a program already worked out of it. So
nothing here has to know what Laser R means. What is not in the list below is not guessed at, it is `Beyond`."""
import re

from terms import KIND, PARTS, Beyond, Facts, add, as_bit, bit, both, either, eq, le, mul, no, num, one, part, pick, times

TOKEN = re.compile(r'"[^"]*"|[%@][\w.$-]+|[%@]"[^"]*"|-?\d+|\.\.\.|[a-zA-Z_][\w.]*|[^\s\w]')
SKIP = {"nuw", "nsw", "exact", "inbounds", "disjoint", "nneg", "samesign", "tail", "notail", "musttail", "fastcc", "noundef", "volatile", "nusw", "zeroext", "signext"}
DEPTH = 4000                                                # blocks that one run may go through


class Function:
    def __init__(self, name, head, lines, types):
        self.name, self.types, self.blocks, now = name, types, {}, None
        self.params = [(t, n) for t, n in re.findall(r"(ptr|i\d+)[^,()]*(?:\([^)]*\)[^,()]*)*(%[\w.]+)(?=[,)])", head)]
        for line in re.sub(r"\[\n(.*?)\n\s*\]", lambda m: "[" + m[1].replace("\n", " ") + " ]", "\n".join(lines), flags=re.S).split("\n"):
            m = re.match(r'([\w.$-]+|"[^"]+"):', line)
            if m:
                now = self.blocks[m[1].strip('"')] = []
            elif line.strip() and now is None:
                now = self.blocks["entry"] = [self.read(line)]
            elif line.strip():
                now.append(self.read(line))
        self.first = next(iter(self.blocks))
        self.next = {b: list(dict.fromkeys(self.goes(code[-1]))) for b, code in self.blocks.items()}
        self.heads, self.after = self.loops(), {}
        self.numbers = sorted({int(x) for line in lines for x in re.findall(r"i8 (\d+)", line)})

    def read(self, line):
        line = re.sub(r"(, !\w[\w.]* !\d+)+$", "", re.sub(r"#\d+", "", line.split(" ; ")[0])).strip()
        m = re.match(r'(%[\w.$-]+) = (.*)', line)
        t = [x for x in TOKEN.findall(m[2] if m else line)]
        flags = {x for x in t[1:5] if x in ("nuw", "disjoint", "exact")}
        return m[1] if m else None, [x for x in t if x not in SKIP], flags

    def goes(self, code):
        t = code[1]
        return [t[i + 1][1:] for i, x in enumerate(t) if x == "label"] if t[0] in ("br", "switch") else []

    def loops(self):
        """The blocks that something later goes back to."""
        heads, state, todo = [], {}, [(self.first, iter(self.next[self.first]))]
        state[self.first] = 1
        while todo:
            b, more = todo[-1]
            n = next(more, None)
            if n is None:
                state[b] = 2
                todo.pop()
            elif state.get(n) == 1:
                heads.append(n)
            elif n not in state:
                state[n] = 1
                todo.append((n, iter(self.next[n])))
        return set(heads)

    def meeting(self, block):
        """The first block that all ways from here go through, if none of them leaves or turns before."""
        if block not in self.after:
            ways, found = [], None
            for n in self.next[block]:
                seen, todo = [], [n]
                while todo:
                    b = todo.pop(0)
                    if b not in seen:
                        seen.append(b)
                        if b not in self.heads:
                            todo += self.next[b]
                ways.append(seen)
            for b in ways[0]:
                if all(b in w for w in ways) and all(self.through(n, b) for n in self.next[block]):
                    found = b
                    break
            self.after[block] = found
        return self.after[block]

    def through(self, start, goal):
        seen, todo = set(), [start]
        while todo:
            b = todo.pop()
            if b == goal or b in seen:
                continue
            seen.add(b)
            if b in self.heads or not self.next[b] and self.blocks[b][-1][1][0] != "unreachable":
                return False
            todo += self.next[b]
        return True

    def phis(self, block):
        out = []
        for name, t, _ in self.blocks[block]:
            if t[0] != "phi":
                break
            out.append((name, typed(t, 1, self.types)[0]))
        return out


def typed(t, i, types):
    """The type at place i, and where it ends: ("i", 32), "ptr", ("vec", n, type), ("struct", …)"""
    x = t[i]
    if x == "ptr" or x == "void":
        return x, i + 1
    if x[0] == "i" and x[1:].isdigit():
        return ("i", int(x[1:])), i + 1
    if x == "<" and t[i + 1] != "{":
        inner, j = typed(t, i + 3, types)
        return ("vec", int(t[i + 1]), inner), j + 1
    if x == "[":
        inner, j = typed(t, i + 3, types)
        return ("array", int(t[i + 1]), inner), j + 1
    if x in ("{", "<"):
        parts, tight = [], x == "<"
        i += 1 + tight
        while t[i] != "}":
            p, i = typed(t, i, types)
            parts.append(p)
            i += t[i] == ","
        return ("struct", tight, tuple(parts)), i + 1 + tight
    if x[0] == "%" and x in types:
        return types[x], i + 1
    raise Beyond(f"the type {x}")


def size(t):
    if t[0] == "i":
        return (t[1] + 7) // 8
    if t == "ptr":
        return 8
    if t[0] in ("vec", "array"):
        return t[1] * size(t[2])
    return places(t)[-1]


def places(t):
    """Where the parts of a record are, and then how long it is."""
    _, tight, parts = t
    at, out, wide = 0, [], 1
    even = lambda p: 1 if tight else even(p[2]) if p[0] == "array" else max(map(even, p[2])) if p[0] == "struct" else size(p)
    for p in parts:
        at += -at % even(p)
        wide = max(wide, even(p))
        out.append(at)
        at += size(p)
    return [*out, at + -at % wide]


def module(text):
    types, out = {}, {}
    for name, body in re.findall(r"^(%[\w.]+) = type (.*)$", text, re.M):
        types[name] = typed(TOKEN.findall(body), 0, types)[0]
    for m in re.finditer(r"^define [^\n]*@([\w.$]+)\(([^\n]*)\{\n(.*?)^\}", text, re.M | re.S):
        out[m[1]] = m[2], m[3].split("\n"), types
    return lambda name: Function(name, *out[name])


class State:
    def __init__(self, other=None):
        self.env = dict(other.env) if other else {}
        self.wrote = {k: list(v) for k, v in other.wrote.items()} if other else {}     # for each piece of memory: where, how many bytes, what
        self.facts = Facts(other.facts) if other else Facts()
        self.block, self.back = (other.block, other.back) if other else (None, None)


class Run:
    """One of the two functions, as far as somebody lets it go."""

    def __init__(self, f, memory=None):
        self.f, self.memory, self.steps = f, memory, 0      # memory: bytes that are known, for a run on real numbers

    # Values.
    def value(self, s, t, i, want):
        """The operand at place i of a type, and where it ends."""
        x = t[i]
        if x[0] == "%":
            if x not in s.env:
                raise Beyond(f"{x} has no value here")
            return s.env[x], i + 1
        lanes = want[0] == "vec"
        if x in ("poison", "undef", "zeroinitializer", "null"):
            return ([self.of(want[2], 0)] * want[1] if lanes else ("null", num(0)) if want == "ptr" else self.of(want, 0)), i + 1
        if x == "splat":
            ty, j = typed(t, i + 2, self.f.types)
            v, j = self.value(s, t, j, ty)
            return [v] * want[1], j + 1
        if x == "<":
            out, i = [], i + 1
            while t[i] != ">":
                ty, i = typed(t, i, self.f.types)
                v, i = self.value(s, t, i, ty)
                out.append(v)
                i += t[i] == ","
            return out, i + 1
        if x in ("true", "false"):
            return x == "true", i + 1
        return self.of(want, int(x)), i + 1

    def of(self, t, n):
        return bool(n) if t == ("i", 1) else num(n % (1 << t[1]))

    def pairs(self, s, t, i):
        """`TYPE a, b`"""
        ty, i = typed(t, i, self.f.types)
        a, i = self.value(s, t, i, ty)
        b, i = self.value(s, t, i + 1, ty)
        return ty, a, b

    # Memory. A byte that nobody wrote is a part with a name of its own.
    def byte(self, base, off):
        if self.memory is not None:
            if off[1] or not 0 <= off[0] < len(self.memory[base]):
                raise Beyond("a run on real numbers read what is not there")
            return num(self.memory[base][off[0]])
        return one(part(("byte", base, off), 0, 255))

    def load(self, s, base, off, n):
        if base == "null":
            raise Beyond("a pointer that is null")
        off = s.facts.again(off)
        for at, m, v in reversed(s.wrote.get(base, ())):
            d = add(off, at, -1)
            if d == num(0) and n == m:
                return v
            if s.facts.least(d) >= m or s.facts.most(d) <= -n:
                continue
            if d[1]:
                raise Beyond("it reads where it may have written before")
            if n == 1:
                return s.facts.low(s.facts.high(v, 8 * d[0]), 8)
            return self.joined([self.load(s, base, add(off, num(i)), 1) for i in range(n)])
        return self.joined([self.byte(base, add(off, num(i))) for i in range(n)])

    def joined(self, bytes_):
        out = num(0)
        for i, b in enumerate(bytes_):
            out = add(out, b, 256 ** i)
        return out

    def store(self, s, base, off, n, v):
        if base == "null":
            raise Beyond("a pointer that is null")
        s.wrote.setdefault(base, []).append((s.facts.again(off), n, v))
        if self.memory is not None:
            for i in range(n):
                self.memory[base][off[0] + i] = v[0] >> 8 * i & 255

    # Instructions.
    def bits(self, x, t):
        """All lanes as one word, the first one lowest."""
        if t[0] != "vec":
            return bit(x) if t == ("i", 1) else x
        out = num(0)
        for i, v in enumerate(x):
            out = add(out, self.bits(v, t[2]), 1 << i * t[2][1])
        return out

    def unbits(self, s, x, t):
        if t[0] != "vec":
            return s.facts.sharp(no(eq(x))) if t == ("i", 1) else x
        w = t[2][1]
        return [self.unbits(s, s.facts.low(s.facts.high(x, i * w), w), t[2]) for i in range(t[1])]

    def each(self, ty, job, *xs):
        return [job(ty[2], *x) for x in zip(*xs)] if ty[0] == "vec" else job(ty, *xs)

    def compare(self, s, how, t, a, b):
        if t == "ptr":
            if a[0] != b[0]:
                raise Beyond("it compares pointers into different things")
            t, a, b = ("i", 64), a[1], b[1]
        f, w = s.facts, t[1]
        if w == 1:
            a, b = bit(a), bit(b)
        if how in ("eq", "ne"):
            for x, y in ((a, b), (b, a)):                   # k where something holds, or 0, against a number
                got = as_bit(x)
                if got and not y[1]:
                    c = got[0] if y[0] == got[1] else no(got[0]) if y[0] == 0 else False
                    return f.sharp(c if how == "eq" else no(c))
            c = f.sharp(eq(add(a, b, -1)))
            return c if how == "eq" else no(c)
        if how[0] == "s":                                   # with a sign: turn both around, so that the smallest is 0
            half = num(1 << w - 1)
            a, b = f.fit(add(a, half), w), f.fit(add(b, half), w)
        less = {"gt": lambda: f.below(b, a), "lt": lambda: f.below(a, b), "ge": lambda: no(f.below(a, b)), "le": lambda: no(f.below(b, a))}[how[1:]]()
        return f.sharp(less)

    def maths(self, s, op, t, a, b, flags):
        f, w = s.facts, t[1]
        if w == 1:
            if op in ("and", "or"):
                return f.sharp((both if op == "and" else either)([a, b]))
            if op in ("xor", "add", "sub"):
                return f.sharp(either([both([a, no(b)]), both([b, no(a)])]))
            raise Beyond(f"{op} of conditions")
        if op == "add" or op == "or" and "disjoint" in flags:
            x = add(a, b)
            return x if "nuw" in flags or "disjoint" in flags else f.fit(x, w)
        if op == "sub":
            return f.fit(add(a, b, -1), w)
        if op == "mul":
            return f.fit(mul(a, b), w)
        if op in ("and", "or", "xor"):
            return f.logic(op, a, b, w)
        if op in ("udiv", "urem") and not b[1] and b[0] and b[0] & b[0] - 1 == 0:
            k = b[0].bit_length() - 1
            return f.high(a, k) if op == "udiv" else f.low(a, k)
        if op in ("shl", "lshr", "ashr") and not b[1] and b[0] < w:
            if op == "shl":
                return f.fit(times(a, 1 << b[0]), w)
            if op == "ashr" and f.holds(le(add(a, num(1 - (1 << w - 1))))) is not True:
                got = as_bit(a)
                if got and got[1] == 1 << w - 1 and b[0] == w - 1:
                    return times(bit(got[0]), (1 << w) - 1)
                raise Beyond("a number with a sign is moved to the right")
            return f.high(a, b[0])
        raise Beyond(f"{op} by something that is not known")

    def larger(self, f, x, y, least=False):
        return pick(f.sharp(f.below(x, y)), *((x, y) if least else (y, x)))

    def ones(self, x):
        """How many of its bits are set."""
        out, top = num(bin(x[0]).count("1")), x[0].bit_length()
        for p, c in sorted(x[1], key=lambda pc: pc[1]):
            if PARTS[p][KIND][0] != "bit" or c < 0 or x[0] or (c & -c).bit_length() <= top:
                raise Beyond("it counts the bits of a word that is not made of conditions")
            out, top = add(out, one(p), bin(c).count("1")), c.bit_length()
        return out

    def zeros(self, s, x, w):
        """How many zeros there are below the first one."""
        if not x[1]:
            return num((x[0] & -x[0]).bit_length() - 1 if x[0] else w)
        cases = []
        rest = x
        for p, c in sorted(x[1], key=lambda pc: (abs(pc[1]) & -abs(pc[1]))):
            got = as_bit(one(p, c))
            if not got or c < 0 or x[0]:
                raise Beyond("it looks for the first one in a word that is not made of conditions")
            cases.append((got[0], (c & -c).bit_length() - 1))
        for (_, a), (p, c) in zip(cases[1:], sorted(x[1], key=lambda pc: pc[1])):
            if c.bit_length() > a:
                raise Beyond("it looks for the first one in a word whose parts overlap")
        return s.facts.first(cases, w)

    def call(self, s, name, t, i):
        args = []
        while t[i] != ")":
            i += t[i] in "(,"
            if t[i] == ")":
                break
            ty, i = typed(t, i, self.f.types)
            while t[i] in ("range", "align", "nonnull", "captures", "readonly", "writeonly", "immarg"):
                i += 1
                deep = 0
                while t[i] == "(" or deep:
                    deep += (t[i] == "(") - (t[i] == ")")
                    i += 1
            v, i = self.value(s, t, i, ty)
            args.append((ty, v))
        f = s.facts
        what = name[6:] if name.startswith("@llvm.") else name
        m = re.match(r"([us])(add|sub|mul)\.with\.overflow", what)
        if m and m[1] == "u":
            (ty, a), (_, b) = args
            w = ty[1]
            x = mul(a, b) if m[2] == "mul" else add(a, b, 1 if m[2] == "add" else -1)
            over = f.sharp(le(add(x, num(1))) if m[2] == "sub" else le(add(num(1 << w), x, -1)))
            return f.fit(x, w), over
        if what.startswith("vector.reduce."):
            (ty, xs), kind = args[0], what.split(".")[2]
            w = ty[2][1]
            if kind == "add":
                out = num(0)
                for x in xs:
                    out = add(out, x)
                return f.fit(out, w)
            if kind in ("or", "umax", "and", "umin"):
                if w == 1:
                    return f.sharp((either if kind in ("or", "umax") else both)(xs))
                got = [as_bit(x) if x[1] else (x[0] != 0, x[0]) for x in xs]
                k = {g[1] for g in got if g and g[1]}
                if all(got) and len(k) <= 1:                # each is k or 0
                    return times(bit((either if kind in ("or", "umax") else both)([c for c, _ in got])), k.pop() if k else 0)
                out = xs[0]
                for x in xs[1:]:
                    out = f.logic(kind, out, x, w) if kind in ("and", "or") else self.larger(f, out, x) if kind == "umax" else self.larger(f, out, x, 1)
                return out
        if what.startswith(("umin", "umax")):
            (ty, a), (_, b) = args
            return self.each(ty, lambda _, x, y: self.larger(f, x, y, what[3] == "n"), a, b)
        if what.startswith("ctpop"):
            return self.each(args[0][0], lambda u, x: self.ones(x), args[0][1])
        if what.startswith("cttz"):
            return self.zeros(s, args[0][1], args[0][0][1])
        if what.startswith(("lifetime", "assume", "experimental.noalias")):
            return None
        raise Beyond(f"a call of {name.strip('@')}")

    def do(self, s, code):
        """One instruction that neither jumps nor returns."""
        name, t, flags = code
        op, f, ty_ = t[0], s.facts, lambda i: typed(t, i, self.f.types)
        if op in ("add", "sub", "mul", "and", "or", "xor", "shl", "lshr", "ashr", "udiv", "urem"):
            ty, a, b = self.pairs(s, t, 1)
            v = self.each(ty, lambda u, x, y: self.maths(s, op, u, x, y, flags), a, b)
        elif op == "icmp":
            ty, a, b = self.pairs(s, t, 2)
            v = self.each(ty, lambda u, x, y: self.compare(s, t[1], u, x, y), a, b) if ty != "ptr" else self.compare(s, t[1], ty, a, b)
        elif op in ("zext", "sext", "trunc", "bitcast", "freeze"):
            ty, i = ty_(1)
            a, i = self.value(s, t, i, ty)
            to = ty_(i + 1)[0] if op != "freeze" else ty
            if op == "freeze":
                v = a
            elif op == "bitcast":
                v = self.unbits(s, self.bits(a, ty), to)
            else:
                def cast(u, x, z=to[2] if to[0] == "vec" else to):
                    if op == "trunc":
                        return f.sharp(no(eq(f.low(x, 1)))) if z[1] == 1 else f.fit(x, z[1])
                    if u[1] == 1:
                        return times(bit(x), 1 if op == "zext" else (1 << z[1]) - 1)
                    if op == "sext" and f.holds(le(add(x, num(1 - (1 << u[1] - 1))))) is not True:
                        neg = f.sharp(le(add(num(1 << u[1] - 1), x, -1)))
                        return add(x, bit(neg), (1 << z[1]) - (1 << u[1]))
                    return x
                v = self.each(ty, cast, a)
        elif op == "select":
            ct, i = ty_(1)
            c, i = self.value(s, t, i, ct)
            ty, i = ty_(i + 1)
            a, i = self.value(s, t, i, ty)
            ty, i = ty_(i + 1)
            b, i = self.value(s, t, i, ty)
            v = self.choose(s, c, a, b, ty) if ct[0] != "vec" else [self.choose(s, x, y, z, ty[2]) for x, y, z in zip(c, a, b)]
        elif op == "getelementptr":
            ty, i = ty_(1)
            (base, off), i = self.value(s, t, ty_(i + 1)[1], "ptr")
            deep = 0
            while i < len(t) and t[i] == ",":
                it, i = ty_(i + 1)
                k, i = self.value(s, t, i, it)
                if deep and ty[0] == "struct":
                    off, ty = add(off, num(places(ty)[k[0]])), ty[2][k[0]]
                    continue
                if deep:
                    ty = ty[2]
                if k[1] and it[1] == 64 and f.most(k) >= 1 << 63 or not k[1] and k[0] >= 1 << it[1] - 1:
                    if k[1]:
                        raise Beyond("a pointer moves by a number that may be below 0")
                    k = num(k[0] - (1 << it[1]))
                off, deep = add(off, k, size(ty)), 1
            v = base, off
        elif op == "load":
            ty, i = ty_(1)
            (base, off), i = self.value(s, t, ty_(i + 1)[1], "ptr")
            if ty == "ptr":
                raise Beyond("it loads a pointer")
            n = size(ty[2]) if ty[0] == "vec" else size(ty)
            got = [self.load(s, base, add(off, num(k * n)), n) for k in range(ty[1] if ty[0] == "vec" else 1)]
            v = got if ty[0] == "vec" else got[0] if ty != ("i", 1) else f.sharp(no(eq(got[0])))
        elif op == "store":
            ty, i = ty_(1)
            v, i = self.value(s, t, i, ty)
            (base, off), i = self.value(s, t, ty_(i + 1)[1], "ptr")
            n = size(ty[2]) if ty[0] == "vec" else size(ty)
            for k, x in enumerate(v if ty[0] == "vec" else [v]):
                self.store(s, base, add(off, num(k * n)), n, bit(x) if (ty[2] if ty[0] == "vec" else ty) == ("i", 1) else x)
            return
        elif op == "call":
            i = next((i for i, x in enumerate(t) if x[:1] == "@"), None)
            if i is None:
                raise Beyond("a call of something that is not known now")
            v = self.call(s, t[i], t, i + 1)
        elif op == "extractvalue":
            i = ty_(1)[1]
            v = s.env[t[i]][int(t[i + 2])]
        elif op == "extractelement":
            ty, i = ty_(1)
            a, i = self.value(s, t, i, ty)
            k = self.value(s, t, ty_(i + 1)[1], ("i", 64))[0]
            if k[1]:
                raise Beyond("a lane whose number is not known")
            v = a[k[0]]
        elif op == "insertelement":
            ty, i = ty_(1)
            a, i = self.value(s, t, i, ty)
            et, i = ty_(i + 1)
            x, i = self.value(s, t, i, et)
            k = self.value(s, t, ty_(i + 1)[1], ("i", 64))[0]
            if k[1]:
                raise Beyond("a lane whose number is not known")
            v = [x if j == k[0] else y for j, y in enumerate(a)]
        elif op == "shufflevector":
            ty, i = ty_(1)
            a, i = self.value(s, t, i, ty)
            ty, i = ty_(i + 1)
            b, i = self.value(s, t, i, ty)
            mt, i = ty_(i + 1)
            m = self.value(s, t, i, mt)[0]
            v = [(a + b)[k[0]] for k in m]
        else:
            raise Beyond(f"the instruction {op}")
        if name:
            s.env[name] = v

    def choose(self, s, c, a, b, t):
        c = s.facts.sharp(c)
        if c is True or c is False:
            return a if c else b
        if t[0] == "vec":
            return [self.choose(s, c, x, y, t[2]) for x, y in zip(a, b)]
        if t == "ptr":
            if a[0] != b[0]:
                raise Beyond("a pointer into one of two things")
            return a[0], pick(c, a[1], b[1])
        if t == ("i", 1):
            return s.facts.sharp(either([both([c, a]), both([no(c), b])]))
        return pick(c, a, b)

    # The way through the blocks.
    def enter(self, s, block):
        """Go to a block: all its phis take their values at once."""
        new = {}
        for name, t, _ in self.f.blocks[block]:
            if t[0] != "phi":
                break
            ty, i = typed(t, 1, self.f.types)
            while True:
                v, j = self.value_at(s, t, i + 1, ty, s.block)
                if v is not None:
                    break
                i = j + 1
            new[name] = v
        s.env.update(new)
        s.back, s.block = s.block, block

    def value_at(self, s, t, i, ty, come):
        """`[ value, %block ]`: the value if we come from there, and where this one ends."""
        j, deep = i, 0
        while t[j] != "," or deep:
            deep += (t[j] in "<([{") - (t[j] in ">)]}")
            j += 1
        return (self.value(s, t, i, ty)[0] if t[j + 1][1:] == come else None), j + 3

    def go(self, s, until=()):
        """Run from where `s` is. Gives each way that it can go as (what, state, value): `at` a block, `gives` or `stops`."""
        ready = False                                       # has this block been entered already?
        while True:
            self.steps += 1
            if self.steps > DEPTH and self.memory is None:
                raise Beyond("too many ways to go")
            code = self.f.blocks[s.block]
            for c in code[:-1]:
                if c[1][0] == "phi":
                    continue
                if c[1][0] == "call" and self.stops(c[1]):
                    yield "stops", s, None
                    return
                self.do(s, c)
            _, t, _ = code[-1]
            if t[0] == "ret":
                ty = typed(t, 1, self.f.types)[0]
                yield "gives", s, None if ty == "void" else self.value(s, t, typed(t, 1, self.f.types)[1], ty)[0]
                return
            if t[0] == "unreachable":
                yield "stops", s, None
                return
            if t[0] == "br" and t[1] == "label":
                ways = [(True, t[2][1:])]
            elif t[0] == "br":
                c, i = self.value(s, t, 2, ("i", 1))
                c = s.facts.sharp(c)
                ways = [(c, t[i + 2][1:]), (no(c), t[i + 5][1:])]
            elif t[0] == "switch":
                ty, i = typed(t, 1, self.f.types)
                x, i = self.value(s, t, i, ty)
                other, i, ways, left = t[i + 2][1:], i + 4, [], []
                while t[i] != "]":
                    _, i = typed(t, i, self.f.types)
                    k, i = self.value(s, t, i, ty)
                    c = self.compare(s, "eq", ty, x, k)
                    ways.append((c, t[i + 2][1:]))
                    left.append(no(c))
                    i += 3
                ways.append((s.facts.sharp(both(left)), other))
            else:
                raise Beyond(f"the end {t[0]}")
            ways = [(c, b) for c, b in ways if c is not False]
            if not ways:
                return
            sure = [w for w in ways if w[0] is True]
            if sure or len(ways) == 1:
                self.enter(s, (sure or ways)[0][1])
            else:
                into = self.f.meeting(s.block)
                both_ = self.merged(s, ways, into) if into else None
                if both_ is None:
                    for c, b in ways:
                        n = State(s)
                        n.facts.assume(c)
                        if n.facts.dead:
                            continue
                        self.enter(n, b)
                        if b in until:
                            yield "at", n, None
                        else:
                            yield from self.go(n, until)
                    return
                s = both_
            if s.block in until:
                yield "at", s, None
                return

    def stops(self, t):
        return any(x in ("@stops", "@abort") for x in t)        # code that Clang moved out of the way, as `.cold.`, may never end

    def merged(self, s, ways, into):
        """The state where all ways meet again, with each value picked by the condition that led there."""
        ends = []
        for c, b in ways:
            n = State(s)
            n.facts.keep = True
            n.facts.assume(c)
            if n.facts.dead:
                continue
            self.enter(n, b)
            got = [("at", n, None)] if b == into else list(self.go(n, (into,)))
            if len(got) != 1 or got[0][0] != "at":
                return None
            ends.append((c, got[0][1]))
        if not ends:
            return None
        out = State(ends[-1][1])
        out.facts = Facts(s.facts)
        for c, e in reversed(ends[:-1]):
            for name, ty in self.f.phis(into):
                out.env[name] = self.choose(out, c, e.env[name], out.env[name], ty)
            for base in {*e.wrote, *out.wrote}:
                a, b, start = e.wrote.get(base, []), out.wrote.get(base, []), len(s.wrote.get(base, []))
                if a[start:] or b[start:]:
                    if any(x[1:2] != y[1:2] or x[0] != y[0] for x, y in zip(a[start:], b[start:])) or len(a) != len(b):
                        return None
                    out.wrote[base] = b[:start] + [(x[0], x[1], pick(c, x[2], y[2])) for x, y in zip(a[start:], b[start:])]
        out.block, out.back = into, None
        return out
