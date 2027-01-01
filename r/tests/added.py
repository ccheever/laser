"""Random programs whose turns add to shared things or lead out of their loop: python3 -B tests/added.py [SEED] [FILES], --races for ThreadSanitizer, --plant for mistakes in the
rules, --large for the loops of one/control/share with as many turns as wake the other cores. The sums are small words, so many of them don't fit, somewhere in the middle. What the compiler lets through has to do the same as the plain loop: the same words and the same stop."""
import importlib.util, random, re, sys
from pathlib import Path
HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent), str(HERE)]
from joins import NO_SLP
spec = importlib.util.spec_from_file_location("once_test", HERE / "once.py")
base = importlib.util.module_from_spec(spec)
sys.modules["once_test"] = base
spec.loader.exec_module(base)
import adds
import body

HEAD = """record All:
	n: u32
	small: u8
	mid: u16
	up: i16
	down: i8
	most: i32
	least: u32
	wide: u64
	far: i64
	any: bool
	all: bool
	mul: u32
	bits: u8
	f: f32
	g: f64
	bins: u16[8]
	h: u8[+]
	s: i16[+]
	r: f32[+]
sum Fault: Low = 1, High
fn total(xs: u32[]) -> u32:
	var n: u32 = 7
	for x in xs: n = n *% 31 +% x
	return n
fn step(edit k: u32) -> u32:
	k +%= 1
	return k
fn part_of(part: u32[], k: u32) -> u32:
	var n: u32 = 0
	for x in part: n +%= x ^ k
	return n
fn bins(edit to: u8[], part: u32[]):
	for x in part: to[x % 16] += 1
fn bins_up(edit to: u16[], x: u32):
	if to.len > 3: to[x % 8] = max(to[x % 8], u16(x % 999))
fn bins_all(edit to: u16[8], x: u32):
	if x % 3 == 0: bins_up(edit to, x)
	else: to[x % 8] = max(to[x % 8], 5)
fn bins_or(edit to: u8[], k: u32, deep: u32):
	if deep > 2: return
	to[k % 11] |= u8(k % 256)
	bins_or(edit to, k / 3, deep + 1)
fn bins_read(edit to: u8[], k: u32):
	to[k % 11] |= to[(k + 1) % 11]
fn first_of(xs: u32[], x: u32) -> u32:
	for y, k in xs at once:
		if y == x: return k
	return xs.len
fn low(x: u32) -> u32 or Fault:
	if x % 9 == 4: return Fault.Low
	return x / 3
fn made(n: u32) -> u32[+]:
	var l: u32[+]
	for i in 0..<n % 5: l.add(i *% n)
	return l
"""
SCALARS = {"small": "u8", "mid": "u16", "up": "i16", "down": "i8", "most": "i32", "least": "u32", "wide": "u64", "far": "i64", "any": "bool", "all": "bool", "mul": "u32", "bits": "u8", "f": "f32", "g": "f64", "n": "u32"}


class Writer:
    def __init__(self, r, k):
        self.r, self.k, self.n, self.own = r, k, 0, False

    def number(self, *more):
        return self.r.choice(["n", "m", "3", "1", "7", "xs.len", "q", *more, *more, *more, *["step(edit w)"] * bool(self.own and more)])

    def of(self, t, *more):
        """A value of this type."""
        r = self.r
        a = f"({self.number(*more)} {r.choice(['+%', '^', '*%'])} {self.number(*more)})"
        if t == "bool":
            return f"{a} % {r.choice(['2', '7', '97'])} == 1" if r.random() < 0.8 else f"{r.randrange(9)} / ({a} % 9) == 1"
        if t in ("f32", "f64"):
            return r.choice([f"rounded_{t}({a})", f"-rounded_{t}({a} % 5)", "0", "-0.0", f"(nan if {a} % 31 == 3 else 1)"])
        k = r.choice(["2", "3", "9", "40", "120", "128" if t != "i8" else "100"])
        if t[0] == "i":
            return r.choice([f"{t}({a} % {k}) - {r.choice('013')}", f"{t}({a} % {k})", "1", "-2", f"{t}({a} % {k}) - {t}({a} % {k})"])
        return r.choice([f"{t}({a} % {k})", "1", "1", f"(1 if {a} % 3 == 0 else 0)", f"{t}({a} & 7)", *([a] if t in ("u32", "u64") else [])])

    def add(self, x, i, deep=0):
        """One statement that adds, or nearly."""
        r, more = self.r, [x, x, i]
        kind = r.random()
        if kind < 0.45:
            n = r.choice(list(SCALARS))
            t = SCALARS[n]
            to = f"a.{n}" if n not in self.plain else n
            e = self.of(t, *more)
            if t == "bool":
                word = r.choice(["or", "and"]) if n not in self.how else self.how[n]
                self.how[n] = word
                return [r.choice([f"{to} = {to} {word} {e}", f"{to} = {e} {word} {to}"])]
            hows = ["min", "max"] if t[0] == "f" else ["+=", "+=", "+=", "-=", "+%=", "|=", "&=", "^=", "min", "max", "*%="]
            how = self.how.setdefault(n, r.choice(hows)) if r.random() < 0.97 else r.choice(hows)
            if how == "+=" and r.random() < 0.15:
                how = "-="
            return [f"{to} = {how}({to}, {e})" if r.random() < 0.5 else f"{to} = {how}({e}, {to})"] if how in ("min", "max") else [f"{to} = {to} {how[:-1]} {e}"] if r.random() < 0.1 else [f"{to} {how} {e}"]
        if kind < 0.75:
            to, t = r.choice([("cs", "u32"), ("cs", "u32"), ("a.bins", "u16"), ("a.h", "u8"), ("a.s", "i16"), ("a.r", "f32"), ("part_", "u32")])
            hows = ["min", "max"] if t[0] == "f" else ["+=", "+=", "+=", "-=", "+%=", "|=", "^=", "&=", "max", "min", "*%="]
            how = self.how.setdefault(to, r.choice(hows)) if r.random() < 0.97 else r.choice(hows)
            k = r.choice([f"{self.number(*more)} % 8", f"{x} % 8", f"{x} % {to}.len", f"{i} % 16", "3", f"{x} % 40"])
            e = self.of(t, *more)
            if t == "u32" and r.random() < 0.15:            # two checks of one line may fail, and everybody has to ask in the same order
                k, e = f"({x} +% 9) % {r.choice(['7', '40', '40'])}", f"{r.randrange(9)} / ({x} % {r.choice(['2', '4', '9'])})"
            return [f"{to}[{k}] = {how}({to}[{k}], {e})"] if how in ("min", "max") else [f"{to}[{k}] {how} {e}"]
        if kind < 0.83:
            return [r.choice([f"bins_or(edit a.h, {x}, 0)", f"bins_up(edit a.bins, {x})", f"bins_all(edit a.bins, {x})", f"bins_read(edit a.h, {x})", f"bins(edit a.h, xs[0..<{i} % (xs.len + 1)])", f"bins(edit a.h, zs)"])]
        if kind < 0.9 and not deep:
            inner = self.add("j", i, 1)
            return [f"for j in 0..<{r.choice(['3', f'{x} % 5', 'zs.len', '4'])}{r.choice(['', '', ' at once'])}:", *("\t" + y for y in inner)]
        if kind < 0.96 and not deep:
            return [f"if {self.of('bool', *more)}:", *("\t" + y for y in self.add(x, i, 1)), *(["else:", *("\t" + y for y in self.add(x, i, 1))] if r.random() < 0.4 else [])]
        return [r.choice([f"assert {x} % 13 != 5", f"q +%= {x}", f"xs[0] = {x}", f"let k{self.fresh()} = zs[{x} % 9]", f"let l{self.fresh()} = made({x})", f"let w{self.fresh()} = first_of(zs, {x} % 9)", f"let z{self.fresh()} = cs[{x} % cs.len]", f"let y{self.fresh()} = a.mid"])]

    def fresh(self):
        self.n += 1
        return self.n

    def loop(self):
        r = self.r
        kind = r.choice(["list", "list", "by", "range", "range", "edit", "edit", "edit by"])
        x, i, out = f"x{self.fresh()}", f"i{self.n}", []
        whole = r.choice(["xs", "xs", "xs", "zs", "xs[0..<xs.len / 2]", "a.l", "xs[n % (xs.len + 1)..<xs.len]"]).replace("a.l", "cs" if r.random() < 0.3 else "ys")
        if "edit" in kind and whole == "zs":
            whole = "ys"
        y = f"{x}[0]" if "by" in kind else x
        self.own = r.random() < 0.2                         # a word of the turn itself, that is changed on the way
        for _ in range(r.choice([0, 1, 1, 2, 3])):
            out += self.add(y, i)
        if "edit" in kind:
            out.insert(r.randrange(len(out) + 1) if not any(l[:1] == "\t" or l[:4] == "else" for l in out) else 0, r.choice([f"{y} = {y} *% 5 +% {i}", f"{y} ^= {self.number(y, i)}"]))
        if r.random() < (0.45 if "edit" not in kind else 0.05):
            c = r.choice([f"{y} % {r.choice(['7', '50', '300'])} == 1", f"{i} == {r.choice(['0', '9', 'n % 60', 'xs.len / 2'])}"])
            way = r.choice(["return u64(q) + 5", "return u64(q) + 5", "break", "break", "TRY"])
            if way == "TRY" and "edit" in kind:
                way = "break"
            out.insert(0 if r.random() < 0.7 or any(l[:1] == "\t" or l[:4] == "else" for l in out) else len(out), f"let t{self.fresh()} = try low({y} / {r.choice(['1', '40', '900'])})" if way == "TRY" else f"if {c}: {way}")
            self.fails = self.fails or way == "TRY"
        if any("a.f" in l or "a.g" in l or " f =" in l for l in out) and r.random() < 0.1:
            out.append("a.f += 1")
        if self.own:
            out = [f"var w = {y}", *out, *(["a.wide +%= u64(w)"] if "wide" not in self.plain and self.how.setdefault("wide", "+%=") == "+%=" else ["assert w != 99"])]
        self.own = False
        out = out or [f"assert {y} != 77"]
        if kind == "range":
            head = f"for {i} in {r.choice(['0', '0', 'n % 9', '3'])}..<{r.choice(['xs.len', 'xs.len', 'm', '41', 'xs.len / 2'])} at once:"
            out = [l.replace(x, f"xs[{i}]") if r.random() < 0.6 else l.replace(x, i) for l in out]
        else:
            by = f" by {r.choice(['3', '1 + n % 5', 'xs.len', '7'])}" if "by" in kind else ""
            head = f"for {'edit ' if 'edit' in kind else ''}{x}, {i} in {whole}{by} at once:"
        return [head, *("\t" + l for l in out)]

    def text(self):
        r = self.r
        self.how, self.fails = {}, False
        self.plain = r.sample(list(SCALARS), r.randrange(len(SCALARS)))
        out = [f"var {n} = a.{n}" for n in self.plain if n != "n"]
        self.plain = [n for n in self.plain if n != "n"]
        out += ["var q: u32 = n % 11", f"{r.choice(['edit', 'edit', 'read'])} part_ = {r.choice(['ys[0..<ys.len / 2]', 'ys', 'cs', 'xs[0..<3]'])}"]
        for _ in range(r.choice([1, 1, 2])):
            out += self.loop()
        out += [f"a.{n} = {n}" for n in self.plain] + ["return u64(q)"]
        return [f"fn g{self.k}(edit xs: u32[], edit ys: u32[], zs: u32[], edit cs: u32[], edit a: All, n, m: u32) -> u64 or Fault:", *("\t" + x for x in base.by_dot(r, out)),
                f"fn f{self.k}(edit xs: u32[], edit ys: u32[], zs: u32[], edit cs: u32[], edit a: All, n, m: u32) -> u64:", f"\tlet v = g{self.k}(edit xs, edit ys, zs, edit cs, edit a, n, m) else: return 99", "\treturn v"]


DOOR = """fn rounded_f32(x: u32) -> f32: return rounded(x)
fn rounded_f64(x: u32) -> f64: return rounded(x)
fn mixed(h: u64, x: u64) -> u64: return (h ^ x) *% 0x100000001b3 +% (h >> 31)
pub fn one(which: u32, edit xs: u32[], edit ys: u32[], zs: u32[], n, m: u32) -> u64:
	var a = All()
	a.small = u8(n % 250)
	a.mid = u16(65535 - n % 300)
	a.up = i16(m) * 600
	a.down = i8(n % 100)
	a.most = i32(m) - 25
	a.least = n
	a.wide = 0xffffffffffffffff - u64(n % 5000)
	a.far = 0x7fffffffffffffff - i64(n % 900)
	a.n = 0xfffffff0 if m > 40 else 0
	a.all = m % 2 == 0
	a.any = m % 7 == 0
	a.mul = 1
	a.h.add_many(16 if m % 5 > 0 else 9, u8(m * 5))
	a.s.add_many(m % 12 + 3, i16(m) * 600)
	a.r.add_many(8, 2)
	var cs: u32[+]
	cs.add_many(8 + m % 9, 0xfffffff8 if m % 6 == 1 else n % 50)
	var got: u64 = 0
CALLS
	for x in ([u64(a.small), u64(a.mid), u64(bits32(a.up)), u64(bits32(a.down)), u64(bits32(a.most)), u64(a.least), a.wide, far(a.far), u64(a.n), u64(a.any), u64(a.all), u64(a.mul), u64(a.bits), u64(bits(a.f)), bits(a.g)]): got = mixed(got, x)
	for x in a.bins: got = mixed(got, u64(x))
	for x in a.h: got = mixed(got, u64(x))
	for x in a.s: got = mixed(got, u64(bits32(x)))
	for x in a.r: got = mixed(got, u64(bits(x)))
	for x in cs: got = mixed(got, u64(x))
	return got
fn bits32(x: i32) -> u32:
	read y = x as u8[4]
	var n: u32 = 0
	for b in y: n = (n <<% 8) | b
	return n
fn far(x: i64) -> u64:
	read y = x as u8[8]
	var n: u64 = 0
	for b in y: n = (n <<% 8) | b
	return n
""".replace("	for x in ([", "	let all: u64[15] = [").replace("bits(a.g)]): got", "bits(a.g)]\n	for x in all: got")
base.HEAD, base.DOOR, base.Writer = HEAD, DOOR, Writer
base.CALL = "	if which == {i}: got = f{k}(edit xs, edit ys, zs, edit cs, edit a, n, m)"
base.HANDS = (1, 2, 7, 36, -1)
base.PREFIX = base.PREFIX
base.DRIVER = base.DRIVER.replace("u32 got = one(", "u64 got = one(")


def but(where, name, new):
    return [(where, name, new)]


def forget(old, new=""):
    return "adds.h", old, new


base.PLANTS = {
    "a turn may read what it adds to": but(adds.Sites, "check", lambda self: None),
    "all turns may add in different ways": but(adds.Sites, "target", (lambda f: lambda self, b, at, how, l: next((t for t in self.targets.values() if adds.same(t.base, b) and "+" not in (t.how, how)), None) or f(self, b, at, how, l))(adds.Sites.target)),
    "nobody asks if a sum fits": [(adds.Adds, "bounds", lambda *_: []), (adds, "ends_of", lambda w: ("-((__int128)1 << 100)", "((__int128)1 << 100)"))],
    "nobody asks if the elements fit": but(adds.Adds, "join", (lambda f: lambda self, x, check: f(self, x, False))(adds.Adds.join)),
    "what comes after the turn that led out counts": forget("if (!was || !(u32)got) return", "return"),
    "the turn that led out is lost": forget("return (u32)(got >> 32);\n", "return (u32)(got >> 32) + ((u32)got != 0);\n"),
    "a part keeps no copy of its own": forget("if (!c->one) adds_lock_(&c->lock);\n    if (x) x->all", "if (x) c->one = 1; if (!c->one) adds_lock_(&c->lock);\n    if (x) x->all"),
    "a copy starts with anything": forget("calloc(1, bytes)", "memset(malloc(bytes), 1, bytes)"),
    "what stands behind `or` is always worked out": but(adds.Sites, "edits", property(lambda self: False, lambda self, v: None)),
}


plain_one = base.one


def one(job):
    return plain_one(job)


def tried(job):
    try:
        return one(job)
    except Exception as e:
        return job[0], [f"broke: {str(e)[:200]}"], (0,) * 4, {}


base.one, base.tried = one, tried


def large():
    """Each loop with 1 and with 8 threads against Python. And one sum that doesn't fit has to stop, just where the plain loop does."""
    import subprocess as sp, tempfile
    code = """
import array, ctypes, random, sys
lib, r, n = ctypes.CDLL(sys.argv[1]), random.Random(1), 3000000
C = lambda a: (a.buffer_info()[0], len(a))
call = lambda f, *a, back=ctypes.c_uint32: (setattr(getattr(lib, f), "restype", back), getattr(lib, f)(*(x for y in a for x in ([ctypes.c_void_p(y.buffer_info()[0]), ctypes.c_size_t(len(y))] if isinstance(y, array.array) else [y]))))[1]
data = array.array("B", r.randbytes(n) if hasattr(r, "randbytes") else r.getrandbits(8 * n).to_bytes(n, "little"))
raw = bytes(data)
words, wide = array.array("I", raw), array.array("Q", raw)
counts = array.array("I", range(256))
call("histogram", counts, data)
assert list(counts) == [k + raw.count(k) for k in range(256)]
assert call("sum", words, back=ctypes.c_uint64) == sum(words) and call("highest", words) == max(words)
few = array.array("Q", [x >> 20 for x in wide])
assert call("sum_words", few, back=ctypes.c_uint64) == sum(few)
for where in 0, 5, 70000, n // 2, n - 1, n:
    hay = array.array("B", bytes(x or 1 for x in raw))
    for k in where, where + 9, where + 200000:
        if k < n: hay[k] = 0
    assert call("find", hay, 0) == call("find_fast", hay, 0) == where, where
print("same", flush=True)
counts[7] = 0xffffffff
call("histogram", counts, data) if len(sys.argv) > 2 else call("sum_words", wide, back=ctypes.c_uint64)
print("no stop")
"""
    with tempfile.TemporaryDirectory() as d:
        sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", HERE.parent.parent / "one/control/share/share.lsr", "--cores", "-o", f"{d}/share.dylib"], check=True)
        for more in [], ["histogram"]:
            said = [sp.run([sys.executable, "-B", "-c", code, f"{d}/share.dylib", *more], env={**base.os.environ, "LASER_HANDS": k}, capture_output=True, text=True) for k in ("1", "8", "-1")]
            ends = {(s.stdout, s.returncode, s.stderr) for s in said}
            if len(ends) > 1 or "same" not in said[0].stdout or "no stop" in said[0].stdout or "does not fit" not in said[0].stderr:
                return print(ends) or 1
    print("large loops are the same with 1 and 8 threads, and they stop at the same place")
    return two_checks() | not_there()


def told_alike(what, text, code, jobs, title):
    """Is the same told with one core and with many? What is told, for each call."""
    import subprocess as sp, tempfile
    from concurrent.futures import ThreadPoolExecutor
    with tempfile.TemporaryDirectory() as d:
        Path(d, "two.lsr").write_text(text)
        for name, how in ("one", []), ("many", ["--cores"]):
            sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", f"{d}/two.lsr", *how, "-o", f"{d}/{name}.dylib"], check=True)

        def told(job):
            said = [sp.run([sys.executable, "-B", "-c", code, f"{d}/{name}.dylib", *map(str, job)], capture_output=True, text=True) for name in ("one", "many")]
            return [x.stderr.strip().split("\n")[0] or x.stdout.strip() for x in said]
        with ThreadPoolExecutor(8) as pool:
            said = list(pool.map(told, jobs))
    bad = [f"{title(j)}: {a} with one core, and {b} with many" for j, (a, b) in zip(jobs, said) if a != b]
    fine = sum(a.startswith("no stop") for a, _ in said)
    print(*bad[:5], f"{len(said)} calls in which {what}, {fine} without a stop: {len(bad)} told something else with many cores", sep="\n")
    return bool(bad) or not 0 < fine < len(said) * 0.8


def two_checks():
    """Two checks of one line fail in the same turn. What is told is the one that the plain loop asks first, also if many cores do the turns."""
    lines = [f"{place} {how} {value}" for place in ("counts[k]", "counts[k / z]", "counts[at(k)]") for value in ("10 / by", "half(by)", "5 - k") for how in ("+=", "|=", "+%=")]
    lines += ["counts[k] = max(counts[k], 10 / by)", "counts[k] = max(10 / by, counts[k])"]
    text = "fn half(x: u32) -> u32: return 10 / x\nfn at(k: u32) -> u32: return 100 / (k - 4) + k\n"
    text += "".join(f"pub fn f{i}(edit xs, edit counts: u32[], k, by, z: u32):\n\tfor edit x in xs at once:\n\t\tx = 1\n\t\t{line}\n" for i, line in enumerate(lines))
    code = """
import ctypes, sys
xs, counts = (ctypes.c_uint32 * 100000)(), (ctypes.c_uint32 * 4)(1, 2, 3, 4)
getattr(ctypes.CDLL(sys.argv[1]), sys.argv[2])(xs, ctypes.c_size_t(100000), counts, ctypes.c_size_t(4), *(ctypes.c_uint32(int(x)) for x in sys.argv[3:]))
print("no stop")
"""
    jobs = [(f"f{i}", *more) for i in range(len(lines)) for more in (("4", "0", "0"), ("9", "0", "1"), ("1", "1", "1"))]
    return told_alike("two checks may fail", text, code, jobs, lambda j: f"{lines[int(j[0][1:])]} with k, by, z = {', '.join(j[1:])}")


def not_there():
    """What the turns add to isn't there. Only a turn that gets to it stops, and it tells that if no check before it fails."""
    places = "ys[5]", "rows[5].a", "rows[5].xs[1]", "rows[5].xs[x % 3]", "rows[5].xs[x % 7]", "all[1].rows[5].a", "all[2].n", "ys[x % 99]"
    heads = ["if x > 100: {}", "if x > 100:\n\t\t\tassert x != 300\n\t\t\t{}", "if x > 200: assert x < 250\n\t\tif x > 100: {}", "if x > 200: return\n\t\tif x > 100: {}", "if x > 100:\n\t\t\tn += 1\n\t\t\t{}"]
    hows = ["{0} += x", "{0} = max({0}, x)", "{0} |= x"]
    text, lines = "record Row: a: u32, xs: u32[3]\nrecord All:\n\tn: u32\n\trows: Row[+]\n", []
    for i, (place, head) in enumerate((p, h) for p in places for h in heads):
        line = head.format(hows[i % 3].format(place))
        for edit in (False, True) if "return" not in head else (False,):
            lines.append(line.replace("\n\t\t", "; ").replace("\t", "") + " and the elements change" * edit)
            body = f"\tvar n: u32 = 0\n\tfor {'edit ' * edit}x in xs at once:\n\t\t{line}\n" + "\t\tx = 1\n" * edit + "\tys[0] +%= n\n"
            text += f"fn g{len(lines) - 1}(edit xs, edit ys: u32[], edit rows: Row[], edit all: All[]):\n{body}"
    text += """pub fn call(which: u32, edit xs, edit ys: u32[], edit rows: Row[], many: u32) -> u32:
	var all: All[+]
	for i in 0..<2:
		var one = All(n: i)
		one.rows.add_many(many, Row(a: i, xs: [1, 2, 3]))
		all.add(take(edit one))
CALLS
	var n: u32 = 0
	for a in all:
		for r in a.rows: n = n *% 31 +% r.a +% r.xs[0] +% r.xs[1] *% 3 +% r.xs[2] *% 7
	return n
""".replace("CALLS", "\n".join(f"\tif which == {i}: g{i}(edit xs, edit ys, edit rows, edit all)" for i in range(len(lines))))
    code = """
import ctypes as c, sys
which, many, *big = map(int, sys.argv[2:])
xs, ys, rows = (c.c_uint32 * 200000)(*[i % 90 for i in range(200000)]), (c.c_uint32 * 100)(), (c.c_uint32 * 400)()
for k in range(0, len(big), 2): xs[big[k]] = big[k + 1]
n = c.CDLL(sys.argv[1]).call(which, xs, c.c_size_t(200000), ys, c.c_size_t(many), rows, c.c_size_t(many), many)
print("no stop", n & 0xffffffff, list(ys)[:7], list(rows)[:32], sum(xs))
"""
    jobs = [(i, many, *big) for i in range(len(lines)) for many, big in ((1, ()), (1, (150000, 150)), (6, (9, 150, 150000, 160)), (3, (150000, 300)), (2, (150001, 220, 150000, 120)))]
    return told_alike("turns may add to what isn't there", text, code, jobs, lambda j: f"{lines[j[0]]}, {j[1]} elements, {j[2:]}")


EMPTY = """pub fn least(xs: u32[], edit out: u32[]):
	for x in xs at once:
		if x == 99: out[0] = min(out[0], x)
pub fn most(xs: u32[], edit out: u64[]):
	for x in xs at once:
		if x == 99: out[0] = max(out[0], u64(x))
pub fn common(xs: u32[], edit out: u8[]):
	for x in xs at once:
		if x == 99: out[0] &= 3
pub fn sum(xs: u32[], edit out: u32[]):
	for x in xs at once:
		if x == 99: out[0] += x
pub fn row_of_row(edit xs: u32[], edit out: i32[]):
	for edit row in xs by 1000 at once:
		for k in 0..<row.len:
			for m in 0..<row.len: out[0] += 1000
"""
DRIVER = """#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
void least(const uint32_t *, uint32_t, uint32_t *, uint32_t); void most(const uint32_t *, uint32_t, uint64_t *, uint32_t);
void common(const uint32_t *, uint32_t, uint8_t *, uint32_t); void sum(const uint32_t *, uint32_t, uint32_t *, uint32_t);
void row_of_row(uint32_t *, uint32_t, int32_t *, uint32_t);
int main(void) {
    uint32_t n = 200000, *xs = calloc(n, 4); int32_t out[1] = {0};
    least(xs, n, 0, 0); most(xs, n, 0, 0); common(xs, n, 0, 0); sum(xs, n, 0, 0);
    puts("empty"); fflush(stdout);
    row_of_row(xs, 20000, out, 1);
    printf("no stop, %d\\n", out[0]);
}
"""


def empty():
    """Several cores add to a list without elements, and in loops over the same row, one inside the other, more than fits."""
    import subprocess as sp, tempfile
    with tempfile.TemporaryDirectory() as d:
        Path(d, "p.lsr").write_text(EMPTY)
        Path(d, "driver.c").write_text(DRIVER)
        sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", f"{d}/p.lsr", "--cores", "-o", f"{d}/p.c"], check=True, capture_output=True)
        sp.run(["clang", "-w", "-O1", "-g", *NO_SLP, "-fsanitize=address", "-o", f"{d}/t", f"{d}/p.c", f"{d}/driver.c", "-pthread"], check=True)
        for hands in "1", "8":
            done = sp.run([f"{d}/t"], env={**base.os.environ, "LASER_HANDS": hands}, capture_output=True, text=True)
            if done.stdout != "empty\n" or "does not fit" not in done.stderr:
                return print(f"with {hands} threads:\n{done.stdout}{done.stderr[:1500]}") or 1
    print("lists without elements stay so, and rows in rows are counted")


def main():
    return large() if "--large" in sys.argv else empty() if "--empty" in sys.argv else base.main()


if __name__ == "__main__":
    __import__("checker").there()
    sys.exit(main())
