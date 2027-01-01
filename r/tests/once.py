"""Random programs with `at once`, many of them against its rules: python3 -B tests/once.py [SEED] [FILES], or --plant for mistakes in the rules. What the compiler
lets through has to do the same as without these two words, with any number of threads and also with the turns the other way round: the same words, and the same stop."""
import os, random, re, subprocess as sp, sys, tempfile
from concurrent.futures import ProcessPoolExecutor, as_completed
from pathlib import Path
from unittest.mock import patch
HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent), str(HERE)]
import body
import laws
import once
from joins import NO_SLP
from program import Program

HEAD = """record Pair:
	a: u32
	b: u32[4]
	l: u32[+]
record Two: a, b: u32
sum Fault: Low = 1, High
fn two(a, b: u32) -> Two: return Two(a: a, b: b)
fn grown(edit xs: u32[], by_: u32) -> u32:
	var n: u32 = 0
	for edit x, i in xs:
		x = x *% 3 +% by_ +% i
		n +%= x
	return n
fn mixed(edit xs: u32[], ys: u32[], k: u32):
	for edit x, i in xs: x = x +% (ys[i % ys.len] ^ k) if ys.len > 0 else k
fn last(xs: u32[], k: u32) -> u32:
	return xs[k % xs.len] if xs.len > 0 else k
fn total(xs: u32[]) -> u32:
	var n: u32 = 7
	for x in xs: n = n *% 31 +% x
	return n
fn bump(edit n: u32) -> u32:
	n +%= 5
	return n *% 3
fn many(n: u32, v: u32) -> u32[+]:
	var l: u32[+]
	for i in 0..<n % 6: l.add(v +% i)
	return l
fn tight(edit l: u32[+], v: u32) -> bool:
	let _ = l.add(v) else: return false
	return true
extern fn tick(n: u32) -> u32
fn noisy(n: u32) -> u32:
	note n
	return tick(n) if n % 2 == 0 else n
fn via(x: u32, f: fn(u32) -> u32) -> u32: return f(x)
fn plus(x: u32) -> u32: return x +% 1
fn halves(edit xs: u32[], k: u32):
	if xs.len < 3:
		for edit x in xs: x +%= k
		return
	let h = xs.len / 2
	at once:
		halves(edit xs[0..<h], k)
		halves(edit xs[h..<xs.len], k + 1)
"""


def by_dot(r, lines):
    """The same with some calls the other way round, `x.f(a)` for `f(edit x, a)`: every rule has to know both."""
    way = lambda m: f"{m[2]}.{m[1]}(" if r.random() < 0.4 else m[0]
    return [re.sub(r"\b(grown|mixed|halves|last|total|bump|tight|step|bins|bins_up|bins_or|bins_read|part_of)\((?:edit )?([a-z]\w*(?:\.[a-z]\w*|\[\w+\])*)(?:, (?=\S)|(?=\)))", way, x) for x in lines]


class Writer:
    def __init__(self, r, k):
        self.r, self.k, self.n, self.names, self.ours = r, k, 0, [], False     # `ours`: now only what this function may change

    def number(self, *more):
        r = self.r
        if self.ours:
            return r.choice(["3", "1", "g", "h2", "t.a", "t.b[1]", *more, *more])
        return r.choice(["n", "m", "h", "3", "0", "1", "t.a", "xs.len", "ys.len", "zs[n % 4]", "t.b[1]", "g", *self.names, *more, *more])

    def list(self):
        return self.r.choice(["xs", "xs", "ys", "t.b", "t.l", "ts[0].b"]) if self.ours else self.r.choice(["xs", "xs", "ys", "xs[0..<h]", "xs[h..<xs.len]", "xs[h..<xs.len]", "ys[0..<ys.len / 2]", "t.b", "t.l", "ts[0].b", "ts[0].l", "p", "q", "zs"])

    def read(self, *more):
        a, b = self.number(*more), self.number(*more)
        l = self.list()
        return self.r.choice([a, f"last({l}, {a})", f"last({l}, {a})", f"({a} +% {b})", f"({a} ^ {b})", f"total({l})", f"(xs[{a} % xs.len] if xs.len > 0 else {b})", f"(zs[{a}] if {a} < zs.len else {b})", f"zs[{a}]" if self.r.random() < 0.1 else a, self.made(a, b)])

    def made(self, a, b):
        """A number out of something that begins with no name: one of two lists, a piece, or what was just made."""
        l, l2, c = self.list(), self.list(), f"{self.number()} % 3 == 1"
        return self.r.choice([f"({l} if {c} else {l2}).len", f"(t.l if {c} else {l}).len", f"(t.b if {c} else ts[0].b)[1]", f"total(({l} if {c} else {l2})[0..<0])", f"[{a}, {b}][1]", f"[7, {a}][0..<1].len", f"many({a}, {b}).len", f"two({a}, {b}).b", f"Two(a: {a}, b: {b}).a", "copy(t.l).len", "(t.b as Two[2])[1].b"])

    def loop(self):
        r, self.ours = self.r, self.r.random() < 0.15
        whole = self.list()
        by = r.choice(["", "", "", " by 3", " by 1 + n % 5", " by n"])
        records = not by and r.random() < 0.25
        if records:
            whole, x = r.choice(["ts", "ts", "ts[0..<ts.len / 2]"]), ["x.a", "x.b[i % 4]", "x.a"]
        else:
            x = ["x[0]", "x[x.len - 1]", "x.len"] if by else ["x"]
        out = []
        for _ in range(r.choice([1, 1, 2, 3])):
            self.n += 1
            to, e = r.choice([y for y in x if ".len" not in y or y[-3:] == "1]"]), self.read(*x, "i", "i")
            out.append(r.choice([[f"{to} = {e}"], [f"{to} +%= {e}"], [f"{to} +%= {e}"], [f"let v{self.n} = {e}", f"{to} ^= v{self.n}"], [f"if {e} % 3 == 1: {to} = {self.read(*x, 'i')}"],
                                 [f"for j in 0..<{r.choice(['3', 'n % 4', 'i % 3'])}:", f"\t{to} = {to} *% 5 +% {self.read(*x, 'i', 'j')}", *["\tif j == 1: break"] * (r.random() < 0.2)],
                                 r.choice([[f"g +%= {e}"], [f"ys[i % 4] = {e}"], [f"ys[i % 4] = {to}"], [f"t.b[i % 4] = {to}"], [f"xs[0] = {e}"], ["if i == 3: break"], ["if i == 2: return 5"], ["if i == 1: continue"], [f"{to} = noisy({e})"], [f"{to} = via({e}, noisy)"], [f"{to} = via({e}, plus)"], [f"{to} = bump(edit g)"], [f"{to} = 7 / (i % 5)"], [f"assert {e} % 7 != 3"], [f"p[0] = {e}"],
                                           *([["if not tight(edit x.l, i): x.a = 1"], ["x.l.add(i)"], ["x.l = many(i, n)"], ["x.l.add_all(zs)"]] * 2 if records else [])]) if r.random() < 0.6 else [f"{to} ^= i"]]))
        if x == ["x"] and r.random() < 0.15:                # the first turns take longest, and they stop for different reasons
            out = [["let s = i % 4", f"for j in 0..<(64 - i) * {r.choice(['9', '90', '900'])}: x = x *% 5 +% j", f"if s == {r.choice('0123')}: x = zs[99]", f"if s == {r.choice('0123')}: x = 7 / (s / 9)", f"if s == {r.choice('0123')} and i > 1: assert x == 3"], *([[r.choice(["if i == 3: break", "if i == 2: return 5"])]] * (r.random() < 0.3))]
        self.ours = False
        return [f"for edit x, i in {whole}{by} at once:", *("\t" + l for ls in out for l in ls)]

    def calls(self):
        r, out = self.r, []
        if r.random() < 0.25:                               # one changes a word, and another one is given something that was made of it
            self.n, x = self.n + 2, r.choice(["g", "h2", "t.a"])
            out = [f"let c{self.n - 1} = bump(edit {x})", f"let c{self.n} = last({self.list()}, {self.made(x, x)})"]
        for _ in range(r.choice([2, 2, 3, 4])):
            self.n += 1
            e, l, l2 = r.choice([self.read()] * 4 + [self.made(self.number(), self.number())] * 2 + [f"bump(edit {r.choice(['g', 't.a', 'xs[0]', 'ys[1]', 't.b[2]'])})", f"grown(edit {self.list()}, 3)"]), self.list(), self.list()
            out.append(r.choice([f"let c{self.n} = grown(edit {l}, {e})", f"mixed(edit {l}, {l2}, {e})", f"mixed(edit {l}, {l2}, {e})", f"halves(edit {l}, {e} % 100)", f"let c{self.n} = total({l})", f"let c{self.n} = bump(edit {r.choice(['g', 'h2', 't.a', 'xs[0]'])})", f"let c{self.n} = last({l}, {e})", f"let l{self.n} = many({e}, {self.number()})", f"let c{self.n} = noisy(n)" if r.random() < 0.2 else f"let c{self.n} = last({l}, 2)"]))
        self.found += [re.match(r"let (c\d+)", x)[1] for x in out if x[:5] == "let c"]
        return ["at once:", *("\t" + x for x in out)]

    def text(self):
        r, self.found = self.r, []
        out = ["var g: u32 = n ^ 9", "var h2: u32 = m", f"let h = {r.choice(['n % (xs.len + 1)', 'n % (xs.len + 1)', 'xs.len / 2', 'xs.len / 3'])}", f"{r.choice(['edit', 'read'])} p = {r.choice(['xs[0..<h]', 'xs[h..<xs.len]', 'xs[h / 2..<xs.len]', 'ys', 't.b', 't.l'])}",
               f"read q = {r.choice(['xs[0..<h]', 'xs[h..<xs.len]', 'ys', 'zs', 't.b', 'ts[0].l'])}"]
        for _ in range(r.choice([1, 1, 2])):
            into = []
            if r.random() < 0.3:                            # a name for a word, which the turns may change: once for all of them, or in a loop around
                self.n, word = self.n + 1, r.choice(["ys[1]", "ys[3]", "xs[0]", "t.a", "t.b[2]", "ts[0].a", "g", "h2", "zs[0]"])
                into = [r.choice([f"read w{self.n} = {word}", f"read w{self.n} = {word}", f"for w{self.n} in {r.choice(['xs', 'ys', 't.b', 'zs'])}[0..<2]:"])]
                self.names = [f"w{self.n}"] * 3
            part = self.loop() if r.random() < 0.6 or into and into[0][0] == "f" else self.calls()
            out += [*into, *("\t" * bool(into and into[0][0] == "f") + x for x in part)]
            self.names = []
        out.append(f"return total(xs) ^ total(ys) *% 3 ^ total(t.b) ^ g ^ h2 *% 5 ^ total(t.l) ^ t.a {''.join(f' ^ {c}' for c in self.found)}")
        return [f"fn f{self.k}(edit xs: u32[], edit ys: u32[], zs: u32[], edit t: Pair, edit ts: Pair[], n, m: u32) -> u32:", *("\t" + x for x in by_dot(r, out))]


DOOR = """pub fn one(which: u32, edit xs: u32[], edit ys: u32[], zs: u32[], n, m: u32) -> u32:
	var t = Pair()
	t.a = n
	t.l.add_many(m % 5, n)
	for edit b, i in t.b: b = m +% i
	var ts: Pair[+]
	for i in 0..<1 + m % 7:
		var u = Pair()
		u.a = i *% n
		u.l.add_many(i % 3, m)
		ts.add(take(edit u))
	var got: u32 = 0
CALLS
	for u in ts: got = got *% 7 +% u.a +% total(u.b) *% 3 +% total(u.l)
	return got
"""
PREFIX = """#include <setjmp.h>
#include <stdlib.h>
static jmp_buf out_; static int why_; static _Atomic unsigned ticks_;
unsigned tick(unsigned n) { return n + 1000 * ticks_++; }
#define STOPPED(code) (why_ = (code), _longjmp(out_, 1))
"""
DRIVER = """
int main(void) {
    #define one DOOR(one)
    static u32 xs[64], ys[64], zs[8]; u64 s = 88172645463325252u;
    for (u32 f = 0; f < COUNT; f++) for (u32 k = 0; k < 12; k++) {
        #define NEXT (s ^= s << 13, s ^= s >> 7, s ^= s << 17, (u32)(s >> 20))
        u32 a = NEXT % (k < 4 ? 6 : 60), b = 4 + NEXT % 20, n = k == 2 ? 0 : NEXT % (k & 1 ? 12 : ~0u), m = NEXT % 50;
        for (u32 i = 0; i < 64; i++) xs[i] = NEXT % (k & 2 ? 5 : ~0u), ys[i] = NEXT % 100;
        for (u32 i = 0; i < 8; i++) zs[i] = NEXT % 9;
        why_ = 0; ticks_ = 0;
        if (_setjmp(out_)) { printf("%u stop %d\\n", f, why_); continue; }
        u32 got = one(f, xs, a, ys, b, zs, 4 + k % 5, n, m); u64 h = got;
        for (u32 i = 0; i < 64; i++) h = h * 31 + xs[i] * 7ull + ys[i];
        printf("%u %llx\\n", f, (unsigned long long)h);
    }
}
"""


CALL = "	if which == {i}: got = f{k}(edit xs, edit ys, zs, edit t, edit ts, n, m)"


def how(seed):
    """Each turn goes to anybody, or the first ones are tried in the plain order. And one copy for all threads, or one for each."""
    return [f"-DEAGER={1 + seed % 2}", f"-DSMALL_COPY={0 if seed % 3 else 1 << 20}"]


def parsed(text, plain, d):
    """The C of this program, or the lines that something is wrong with."""
    p = Path(d, "x.lsr")
    p.write_text(text)
    with patch.object(once.Once, "s_once", (lambda self, s: None) if plain else once.Once.s_once):
        g = Program(p)
        c = laws.library(g)
        return c, [(e.at & 65535, str(e.what)) for e in g.errors]


def ran(c, name, count, d, flags, hands):
    src, exe = Path(d, name + ".c"), Path(d, name)
    src.write_text(PREFIX + c + DRIVER.replace("COUNT", str(count)))
    said = sp.run(["clang", "-w", "-O1", *NO_SLP, *flags, "-o", exe, src], capture_output=True, text=True)
    if said.returncode:
        raise Exception(f"clang: {said.stderr[:1500]}")
    return [sp.run([exe], env={**os.environ, "LASER_HANDS": str(k)}, capture_output=True, text=True, timeout=300) for k in hands]


def one(job):
    seed, plant, flags = job
    what = PLANTS[plant] if plant else ()
    for target, name, new in what if isinstance(what, list) else ():
        setattr(target, name, new)
    r, fns, why = random.Random(seed), [], {}
    for k in range(60):
        fns.append(Writer(r, k).text())
    total, wrong = len(fns), []
    with tempfile.TemporaryDirectory() as d:
        keep = list(range(len(fns)))
        for turn in range(9):
            text, starts = HEAD, []
            for k in keep:
                starts.append((text.count("\n") + 1, k))
                text += "\n".join(fns[k]) + "\n"
            text += DOOR.replace("CALLS", "\n".join(CALL.format(i=i, k=k) for i, k in enumerate(keep)))
            plain = parsed(text, True, d)
            c, bad = (None, plain[1]) if plain[1] else parsed(text, False, d)
            if not bad:
                break
            gone = {max((s, k) for s, k in starts if s <= at)[1]: what for at, what in bad if at >= starts[0][0]}
            if not gone:
                raise Exception(f"seed {seed}: {bad[:3]}")
            if not plain[1]:
                why.update(gone)
            keep = [k for k in keep if k not in gone]
        if not keep:
            return seed, [], (total, len(why), 0, 0), why
        good = ran(plain[0], "plain", len(keep), d, [], [1])[0]
        if what and isinstance(what, (str, tuple)):                # one in the C that hands out the turns
            file, old, new = what if isinstance(what, tuple) else ("once.h", what, "atomic_store(&w->first, mine);" if "first" in what else "")
            for name in "once.h", "adds.h", "tasks.h":
                t = (HERE.parent / name).read_text()
                assert name != file or t.count(old) == 1, old
                Path(d, name).write_text(t.replace(old, new) if name == file else t)
            c = c.replace(f"{HERE.parent}/once.h", f"{d}/once.h")
        for hands, got in zip(HANDS, ran(c, "once", len(keep), d, [*flags, *how(seed)], HANDS)):
            back = hands < 0
            a, b = good.stdout.split("\n"), got.stdout.split("\n")
            if got.returncode or good.returncode or len(a) != len(b) or "WARNING" in got.stderr:
                wrong.append(f"seed {seed}, {hands} threads: ends with {got.returncode} and {good.returncode}\n{got.stderr[:1500]}")
            for x, y in zip(a, b):
                if x != y and not (back and "stop" in x):
                    wrong.append(f"seed {seed}, {hands} threads: {x} without, and {y}\n" + "\n".join(fns[keep[int(x.split()[0])]]))
        stops = sum("stop" in x for x in good.stdout.split("\n"))
        return seed, wrong, (total, len(why), len(keep), stops), why


HANDS = (1, 2, 7, 36, -1)


def on_the_way(e):
    while e[0] in once.PLACES and e[0] != "name":
        yield e
        e = e[2]


def but(name, new):
    return [(once, name, new)]


PLANTS = {
    "whoever leaves a loop ends only its turn": but("leads_out", lambda *_: None),
    "nobody looks for an order": but("ordered", lambda *_: None),
    "pieces that may overlap run at once": [(once.Once, "hand_out", (lambda f: lambda self, name, calls, many, sure, overlap, plain=None: f(self, name, calls, many, sure, []))(once.Once.hand_out))],
    "nobody looks what a later call is told": [(once.Once, "sees", lambda *_: None)],
    "nobody looks what a way begins with if that is no name": [(once.Once, "sees_way", lambda self, e, edits: [self.sees(x, edits) for y in on_the_way(e) for x in y[3:] if isinstance(x, tuple)])],
    "nobody asks if a word with a name lies in what the turns change": [(once.Once, "by_value", lambda *_: None)],
    "two calls may change the same": [(once, "meet", lambda *_: "no")],
    "a turn may change what it is lent": but("LENT", "edit"),
    "the last stop is reported": "while (mine < least && !atomic_compare_exchange_weak(&w->first, &least, mine));",
    "nothing after a stop begins, and nothing before it is waited for": "    wait_(&w);\n",
}


def main():
    args = [a for a in sys.argv[1:] if a[:2] != "--"]
    seed, files = int(args[0]) if args else 1, int(args[1]) if len(args) > 1 else 20
    flags = ["-g", "-fsanitize=thread"] if "--races" in sys.argv else []
    if "--plant" in sys.argv:
        missed = 0
        for n in PLANTS:
            with ProcessPoolExecutor(6) as pool:
                got = [w for f in as_completed([pool.submit(tried, (s, n, [])) for s in range(files)]) for w in f.result()[1]]
            broke, seen = [[w for w in got if w.startswith("broke") == b] for b in (True, False)]
            print(f"{'BROKE  ' if broke else 'found  ' if seen else 'MISSED '}{n}: {len(seen)} in {files} files{': ' * bool(got)}{(broke + seen + [''])[0].split(chr(10))[0]}", flush=True)
            missed += bool(broke or not seen)
        return missed
    sums, bad, reasons = [0] * 4, 0, {}
    with ProcessPoolExecutor(6) as pool:
        for f in as_completed([pool.submit(one, (s, None, flags)) for s in range(seed, seed + files)]):
            _, wrong, counts, why = f.result()
            sums = [a + b for a, b in zip(sums, counts)]
            for w in why.values():
                w = re.sub(r"\b(\w+) of \w+ and \w+ of \w+", "…", re.sub(r"\d+", "", w))[:70]
                reasons[w] = reasons.get(w, 0) + 1
            for w in wrong[:2]:
                print(w)
            bad += len(wrong)
    print(f"{sums[0]} programs, {sums[1]} against the rules, {sums[2]} the same with {len(HANDS)} numbers of threads, on 12 inputs each, {sums[3]} of those runs stop. {bad} differ")
    if "-v" in sys.argv or "--why" in sys.argv:
        for w, n in sorted(reasons.items(), key=lambda x: -x[1]):
            print(f"  {n:5} {w}")
    return 1 if bad else 0


def tried(job):
    try:
        return one(job)
    except Exception as e:
        return job[0], [f"broke: {str(e)[:200]}"], (0,) * 4, {}


if __name__ == "__main__":
    sys.exit(main())
