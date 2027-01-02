"""What `build` writes for Rust and C, with random programs: python3 -B tests/bindings.py [SEED COUNT] [--address] [--plant].

Each program has random records, sums and signatures. S, Rust and C make the same values from the same seeds, hand them over in both directions, also through `extern fn`, and say what they see as one number.
What a type looks like here is written down in this file for each language, and nothing of it comes from bind.py. No Rust in here says `unsafe`.

--address: under AddressSanitizer, and nothing may be left over. --plant: small mistakes in bind.py, and each has to be found."""
import os
import random
import re
import shutil
import signal
import subprocess as sp
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.append(str(HERE.parent))
from joins import NO_SLP  # noqa: E402
R = HERE.parent
WORDS = "u8 u16 u32 u64 i8 i16 i32 i64 f32 f64".split()
BITS = {w: int(w[1:]) for w in WORDS}
CT = {**{w: f"{'u' * (w[0] == 'u')}int{w[1:]}_t" for w in WORDS[:8]}, "f32": "float", "f64": "double", "bool": "bool"}
RUST = set("type impl mod ref move loop where struct static crate super self".split())
C_ = set("struct static int signed class this new delete template union double register unix".split())
ODD = sorted(RUST | C_ | {"self_", "int_", "int__", "type_"})
rs = lambda n: f"{n}_" if n.rstrip("_") in ("self", "super", "crate") else f"r#{n}" if n in RUST else n
cs = lambda n: f"{n}_" if n.rstrip("_") in C_ else n


class Program:
    """Types are "u32", ("flat", name, cases with numbers), ("rec", name, fields), ("sum", name, cases with fields), ("arr", type, n)."""

    def __init__(self, seed):
        self.r = r = random.Random(seed)
        self.named, self.taken = [], set()
        self.S, self.Rust, self.C, self.C_top = [], [], [], []       # declarations and functions, then what each side does
        self.main_rs, self.main_c, self.n = [], [], 0
        for _ in range(r.randint(1, 2)):
            self.flat()
        for _ in range(r.randint(3, 6)):
            r.choice([self.rec, self.rec, self.sum, self.flat])()
        for t in self.named:
            self.through(t)
        for _ in range(2):
            self.shared()
        for _ in range(r.randint(1, 2)):
            self.owner()
        for k in range(4):
            self.signature(k, k % 2 == 0)

    def name(self, start):
        self.n += 1
        return f"{start}{self.n}"

    def parts(self, n, gap=False):
        """Names for parts. Some are words of other languages."""
        out = self.r.sample(ODD, min(n, 3)) + [f"x{i}" for i in range(n)]
        out = [self.r.choice([out[i % 3], f"x{i}"]) if i < 3 else f"x{i}" for i in range(n)]
        return ["_" if gap and self.r.random() < 0.15 else x for x in out]

    def any(self, deep=2, words=False):
        r = self.r
        k = r.random()
        if k < 0.15 and deep:
            return "arr", self.any(deep - 1, words), r.randint(1, 5)
        if k < 0.5 and self.named and not words:
            return r.choice(self.named)
        return r.choice(WORDS + ["u8", "u8"] + ["bool", "bool"] * (not words))

    # Declarations.
    def flat(self):
        r, n = self.r, self.name("F")
        cases = [f"C{i}" for i in range(r.randint(1, 5))]
        cases[0] = r.choice([cases[0], "new"])
        numbers = r.sample([0, 1, 2, 3, 7, 9, 255, 256, 70000, 0x7fffffff, 0x80000000, 0xffffffff], len(cases)) if r.random() < 0.6 else list(range(len(cases)))
        t = "flat", n, tuple(zip(cases, numbers))
        self.S.append(f"sum {n}: " + ", ".join(f"{c} = {k}" for c, k in t[2]))
        self.named.append(t)

    def rec(self):
        words = self.r.random() < 0.6
        k = self.r.randint(1, 6)
        t = "rec", self.name("R"), tuple((f, self.any(words=words) if f != "_" else ("arr", "u8", self.r.randint(1, 7))) for f in self.parts(k, True))
        self.S.append(f"record {t[1]}:\n" + "\n".join(f"\t{f}: {self.s(x)}" for f, x in t[2]))
        self.named.append(t)

    def sum(self):
        cases = tuple((f"C{i}", tuple((f, self.any()) for f in self.parts(self.r.randint(0, 3)))) for i in range(self.r.randint(1, 4)))
        if not any(fs for _, fs in cases):
            cases = (*cases, ("Z", (("x0", self.any()),)))
        t = "sum", self.name("S"), cases
        self.S.append(f"sum {t[1]}: " + ", ".join(c + (f"({', '.join(f'{f}: {self.s(x)}' for f, x in fs)})" if fs else "") for c, fs in cases))
        self.named.append(t)

    # How a type is called.
    def s(self, t):
        return t if isinstance(t, str) else f"{self.s(t[1])}[{t[2]}]" if t[0] == "arr" else t[1]

    def odd(self, t):
        return t[0] == "flat" and [k for _, k in t[2]] != list(range(len(t[2])))

    def rust(self, t, place=True):
        return t if isinstance(t, str) else f"[{self.rust(t[1])}; {t[2]}]" if t[0] == "arr" else t[1] + "At" * (place and self.odd(t))

    def c(self, t, name, place=True):
        return self.c(t[1], f"{name}[{t[2]}]") if t[0] == "arr" and not isinstance(t, str) else f"{CT[t] if isinstance(t, str) else self.rust(t, place)} {name}"

    def fields(self, t):
        """The names that a record has in Rust and C: what is called `_` has a number there."""
        return [(f if f != "_" else f"_{i}", x, f == "_") for i, (f, x) in enumerate(t[2])]

    # What a value looks like, as one number, and how it is made from one. For S as lines of code.
    def see(self, t, x, tab="\t"):
        if isinstance(t, str):
            return [f"{tab}h = mix(h, {'(1 if ' + x + ' else 0)' if t == 'bool' else f'u64(bits({x}))' if t[0] == 'f' else f'zig(i64({x}))' if t[0] == 'i' else f'u64({x})'})"]
        if t[0] == "flat":
            return [f"{tab}h = mix(h, u64(u32({x})))"]
        if t[0] == "arr":
            i = self.name("i")
            return [f"{tab}for {i} in 0..<{t[2]}:", *self.see(t[1], f"{x}[{i}]", tab + "\t")]
        return [f"{tab}h = see_{t[1]}({x}, h)"]

    def make(self, t, x, tab="\t"):
        if isinstance(t, str):
            to = {"bool": "s & 1 == 1", "f32": "f32(u16(s & 0xffff))", "f64": "f64(u32(s & 0xffffffff))", "u64": "s", "i64": "i64(s >> 1) - 0x3fffffffffffffff"}.get(t)
            return [f"{tab}s = next(s)", f"{tab}{x} = {to or (f'{t}(s & {hex((1 << BITS[t]) - 1)})' if t[0] == 'u' else f'{t}(i64(s & {hex((1 << BITS[t]) - 1)}) - {1 << BITS[t] - 1})')}"]
        if t[0] == "flat":
            return [f"{tab}s = next(s)", *(f"{tab}if s % {len(t[2])} == {i}: {x} = {t[1]}.{c}" for i, (c, _) in enumerate(t[2]))]
        if t[0] == "arr":
            i = self.name("i")
            return [f"{tab}for {i} in 0..<{t[2]}:", *self.make(t[1], f"{x}[{i}]", tab + "\t")]
        return [f"{tab}s = make_{t[1]}(edit {x}, s)"]

    # For Rust, as expressions that change `h` or `s`.
    def see_rs(self, t, x):
        if isinstance(t, str):
            return f"h = mix(h, {f'{x}.to_bits() as u64' if t[0] == 'f' else f'zig({x} as i64)' if t[0] == 'i' else f'{x} as u64'});"
        if t[0] == "flat":
            return f"h = mix(h, {t[1]}::from({x}) as u32 as u64);"
        if t[0] == "arr":
            return f"for y in {x} {{ {self.see_rs(t[1], 'y')} }}"
        return f"h = see_{t[1]}(&{x}, h);"

    def make_rs(self, t, place=True):
        if isinstance(t, str):
            to = {"bool": "next(s) & 1 == 1", "f32": "next(s) as u16 as f32", "f64": "next(s) as u32 as f64", "u64": "next(s)", "i64": "(next(s) >> 1) as i64 - 0x3fffffffffffffff"}.get(t)
            return to or (f"next(s) as {t}" if t[0] == "u" else f"((next(s) & {(1 << BITS[t]) - 1}) as i64 - {1 << BITS[t] - 1}) as {t}")
        if t[0] == "flat":
            return f"[{', '.join(f'{self.rust(t, place)}::{c}' for c, _ in t[2])}][(next(s) % {len(t[2])}) as usize]"
        if t[0] == "arr":
            return f"std::array::from_fn(|_| {self.make_rs(t[1])})"
        return f"make_{t[1]}(s)"

    # And for C.
    def see_c(self, t, x, place=True):
        if isinstance(t, str):
            return f"h = mix(h, {f'bits_{t}({x})' if t[0] == 'f' else f'zig({x})' if t[0] == 'i' else x});"
        if t[0] == "flat":
            return f"h = mix(h, {f'NUMBERS_{t[1]}[{x}.at]' if place and self.odd(t) else x});"
        if t[0] == "arr":
            i = self.name("i")
            return f"for (int {i} = 0; {i} < {t[2]}; {i}++) {{ {self.see_c(t[1], f'{x}[{i}]')} }}"
        y = self.name("y")
        return f"{{ {t[1]} {y} = {x}; h = see_{t[1]}(&{y}, h); }}"

    def make_c(self, t, x, place=True):
        if isinstance(t, str):
            to = {"bool": "next(s) & 1", "f32": "(uint16_t)next(s)", "f64": "(uint32_t)next(s)", "u64": "next(s)", "i64": "(int64_t)(next(s) >> 1) - 0x3fffffffffffffff"}.get(t)
            return f"{x} = {to or (f'({CT[t]})next(s)' if t[0] == 'u' else f'({CT[t]})((int64_t)(next(s) & {(1 << BITS[t]) - 1}u) - {1 << BITS[t] - 1}ll)')};"
        if t[0] == "flat":
            n = self.rust(t, place)
            return f"switch (next(s) % {len(t[2])}) {{ {' '.join(f'case {i}: {x} = {n}_{c}; break;' for i, (c, _) in enumerate(t[2]))} }}"
        if t[0] == "arr":
            i = self.name("i")
            return f"for (int {i} = 0; {i} < {t[2]}; {i}++) {{ {self.make_c(t[1], f'{x}[{i}]')} }}"
        y = self.name("y")
        return f"{{ {t[1]} {y} = make_{t[1]}(s); {x} = {y}; }}"

    def through(self, t):
        """A value of this type goes through in both directions, alone, in a list and in an array."""
        n, z = t[1], self.r.getrandbits(63)
        if t[0] == "rec":
            see = [y for f, x in t[2] if f != "_" for y in self.see(x, f"x.{f}")]
            make = [y for f, x in t[2] if f != "_" for y in self.make(x, f"x.{f}")]
            look = " ".join(f"{{ let y = x.{rs(f)}; {self.see_rs(x, 'y')} }}" for f, x, gap in self.fields(t) if not gap)
            made = f"{n} {{ {', '.join(f'{rs(f)}: ' + (self.make_rs(x) if not gap else '[0; %d]' % x[2]) for f, x, gap in self.fields(t))} }}"
            look_c = " ".join(self.see_c(x, f"x->{cs(f)}") for f, x, gap in self.fields(t) if not gap)
            made_c = " ".join(self.make_c(x, f"x.{cs(f)}") for f, x, gap in self.fields(t) if not gap)
        elif t[0] == "sum":
            see, make, some, look_c, made_c = ["\tmatch x:"], ["\ts = next(s)", f"\tlet which = s % {len(t[2])}"], [], "", ""
            for i, (c, fs) in enumerate(t[2]):
                names = [self.name("p") for _ in fs]
                see += [f"\t\t{c}{'(' + ', '.join(names) + ')' if fs else ''}:", f"\t\t\th = mix(h, {i})", *(y for p, (_, x) in zip(names, fs) for y in self.see(x, p, "\t\t\t"))]
                make += [f"\tif which == {i}:", *(f"\t\tvar {p}: {self.s(x)}" for p, (_, x) in zip(names, fs)), *(y for p, (_, x) in zip(names, fs) for y in self.make(x, p, "\t\t")),
                         f"\t\tx = {n}.{c}" + (f"({', '.join(f'{f}: {p}' for p, (f, _) in zip(names, fs))})" if fs else "")]
                some.append((f"{n}::{c} {{ {', '.join(f'{rs(f)}: {p}' for p, (f, _) in zip(names, fs))} }} => {{ h = mix(h, {i}); {' '.join(self.see_rs(x, f'(*{p})') for p, (_, x) in zip(names, fs))} }}",
                             f"{i} => {n}::{c} {{ {', '.join(f'{rs(f)}: {self.make_rs(x)}' for f, x in fs)} }},"))
                look_c += f"case {n}_{c}: h = mix(h, {i}); {' '.join(self.see_c(x, f'x->as.{c}.{cs(f)}') for f, x in fs)} break; "
                made_c += f"case {i}: x.is = {n}_{c}; {' '.join(self.make_c(x, f'x.as.{c}.{cs(f)}') for f, x in fs)} break; "
            look = f"match x {{ {' '.join(a for a, _ in some)} }}"
            made = f"match next(s) % {len(t[2])} {{ {' '.join(b for _, b in some)} _ => unreachable!() }}"
            look_c, made_c = f"switch (x->is) {{ {look_c}}}", f"switch (next(s) % {len(t[2])}) {{ {made_c}}}"
        else:
            see, make = self.see(t, "x"), self.make(t, "x")
            look, made = self.see_rs(t, "(*x)"), self.make_rs(t)
            look_c, made_c = self.see_c(t, "(*x)"), self.make_c(t, "x")
            self.C.append(f"static const uint32_t NUMBERS_{n}[] = {{{', '.join(f'{k}u' for _, k in t[2])}}};")
        ty = self.rust(t)
        self.S += [f"fn see_{n}(x: {n}, was: u64) -> u64:", "\tvar h = was", *see, "\treturn h", f"fn make_{n}(edit x: {n}, seed: u64) -> u64:", "\tvar s = seed", *make, "\treturn s",
                   f"pub fn look_{n}(x: {n}) -> u64: return see_{n}(x, 1)", f"pub fn fill_{n}(edit x: {n}, seed: u64) -> u64: return make_{n}(edit x, seed)",
                   f"pub fn nth_{n}(xs: {n}[], i: u32) -> u64: return see_{n}(xs[i], xs.len)", f"pub fn fill_nth_{n}(edit xs: {n}[], i: u32, seed: u64) -> u64: return make_{n}(edit xs[i], seed)",
                   f"pub fn three_{n}(xs: {n}[3], edit ys: {n}[3]):", "\tfor i in 0..<3: ys[2 - i] = xs[i]"]
        self.Rust += [f"fn see_{n}(x: &{ty}, mut h: u64) -> u64 {{ {look} h }}", f"fn make_{n}(s: &mut u64) -> {ty} {{ {made} }}"]
        self.C += [f"static uint64_t see_{n}(const {ty} *x, uint64_t h) {{ {look_c} return h; }}", f"static {ty} make_{n}(uint64_t *s) {{ {ty} x; memset(&x, 0, sizeof x); {made_c} return x; }}"]
        one = t[0] == "flat"                                # handed over by its number
        self.main_rs.append(f"""{{ let mut s = {z}u64; let x = Box::new(make_{n}(&mut s)); same("look_{n}", look_{n}({'(*x).into()' if one else '&x'}), see_{n}(&x, 1));
    let mut y: Box<{ty}> = Default::default(); let mut s = {z}u64; make_{n}(&mut s); same("fill_{n}", fill_{n}(&mut y, {z}), s); same("filled_{n}", see_{n}(&y, 1), see_{n}(&x, 1));
    let mut s = {z ^ 5}u64; let mut xs: Vec<{ty}> = (0..4).map(|_| make_{n}(&mut s)).collect(); for i in 0..4 {{ same("nth_{n}", nth_{n}(&xs, i), see_{n}(&xs[i as usize], 4)); }}
    let was = see_{n}(&xs[1], 1); fill_nth_{n}(&mut xs, 2, {z}); same("fill_nth_{n}", see_{n}(&xs[2], 1), see_{n}(&x, 1)); same("beside_{n}", see_{n}(&xs[1], 1), was);
    let three: Box<[{ty}; 3]> = Box::new([xs[0], xs[1], xs[2]]); let mut turned = three.clone(); three_{n}(&three, &mut turned); for i in 0..3 {{ same("three_{n}", see_{n}(&turned[i], 1), see_{n}(&three[2 - i], 1)); }} }}""")
        self.main_c.append(f"""{{ uint64_t s = {z}u; {ty} *x = malloc(sizeof *x), *y = calloc(1, sizeof *y), *xs = malloc(4 * sizeof *xs), *to = calloc(3, sizeof *to); *x = make_{n}(&s); same("look_{n}", look_{n}({(f'NUMBERS_{n}[x->at]' if self.odd(t) else '*x') if one else 'x'}), see_{n}(x, 1));
    same("fill_{n}", fill_{n}(y, {z}u), s); same("filled_{n}", see_{n}(y, 1), see_{n}(x, 1)); s = {z ^ 5}u; for (int i = 0; i < 4; i++) xs[i] = make_{n}(&s); for (int i = 0; i < 4; i++) same("nth_{n}", nth_{n}(xs, 4, i), see_{n}(&xs[i], 4));
    uint64_t was = see_{n}(&xs[1], 1); fill_nth_{n}(xs, 4, 2, {z}u); same("fill_nth_{n}", see_{n}(&xs[2], 1), see_{n}(x, 1)); same("beside_{n}", see_{n}(&xs[1], 1), was);
    three_{n}(xs, to); for (int i = 0; i < 3; i++) same("three_{n}", see_{n}(&to[i], 1), see_{n}(&xs[2 - i], 1)); free(x), free(y), free(xs), free(to); }}""")

    def shared(self):
        """Words in a record that threads share, the larger ones first."""
        n, r, z = self.name("H"), self.r, self.r.getrandbits(63)
        words = sorted((r.choice(WORDS[:8]) for _ in range(r.randint(1, 5))), key=lambda w: -BITS[w])
        fs = [(f"x{i}", w if r.random() < 0.6 else ("arr", w, r.randint(1, 4))) for i, w in enumerate(words)]
        much = sum(BITS[w if isinstance(w, str) else w[1]] // 8 * (1 if isinstance(w, str) else w[2]) for _, w in fs)
        if -much % (BITS[words[0]] // 8):
            fs.append(("_", ("arr", "u8", -much % (BITS[words[0]] // 8))))
        self.S += [f"record {n}:\n" + "\n".join(f"\t{f}: {self.s(x)}" for f, x in fs), f"pub fn share_{n}(shared x: {n}, seed: u64, i: u32) -> u64:", "\tvar s = seed", "\tvar h: u64 = 1"]
        here, there, stores, loads = [], [], [], []
        for f, w in fs:
            if f != "_":
                one, all_ = (w, [f"x.{f}"]) if isinstance(w, str) else (w[1], [f"x.{f}[{i}]" for i in range(w[2])])
                for p in all_:
                    v = self.name("v")
                    self.S += [*self.see(one, f"{p}.load()"), f"\tvar {v}: {one}", *self.make(one, v), f"\t{p}.store({v}, relaxed)"]
                    here.append(self.see_rs(one, f"{p}.load(Relaxed)")), there.append(self.see_c(one, p.replace("x.", "x->", 1)))
                    stores.append(f"{p}.store({self.make_rs(one)}, Relaxed);"), loads.append(self.make_c(one, p.replace("x.", "x->", 1)))
        self.S += ["\treturn h"] + [f"pub fn plain_{n}(edit x: {n}): x.x0 = x.x0"] * (r.random() < 0.5)
        self.Rust += [f"fn see_{n}(x: &Shared{n}) -> u64 {{ let mut h = 1u64; {' '.join(here)} h }}", f"fn put_{n}(x: &Shared{n}, s: &mut u64) {{ {' '.join(stores)} }}", f"static ONE_{n}: Shared{n} = Shared{n}::new();"]
        self.C += [f"static uint64_t see_{n}(const {n} *x) {{ uint64_t h = 1; {' '.join(there)} return h; }}", f"static void put_{n}({n} *x, uint64_t *s) {{ {' '.join(loads)} }}"]
        self.main_rs.append(f"""{{ let mut s = {z}u64; put_{n}(&ONE_{n}, &mut s); let was = see_{n}(&ONE_{n}); same("share_{n}", std::thread::spawn(|| share_{n}(&ONE_{n}, {z ^ 9}, 0)).join().unwrap(), was);
    let two = Box::new(Shared{n}::new()); let mut s = {z ^ 9}u64; put_{n}(&two, &mut s); same("shared_{n}", see_{n}(&ONE_{n}), see_{n}(&two)); }}""")
        self.main_c.append(f"""{{ uint64_t s = {z}u; {n} *x = calloc(1, sizeof *x), *y = calloc(1, sizeof *y); put_{n}(x, &s); uint64_t was = see_{n}(x); same("share_{n}", share_{n}(x, {z ^ 9}u, 0), was);
    s = {z ^ 9}u; put_{n}(y, &s); same("shared_{n}", see_{n}(x), see_{n}(y)); free(x), free(y); }}""")

    def owner(self):
        """What has lists in it: a record, a sum, and a list by itself."""
        n, t, e = self.name("O"), self.r.choice(self.named), self.name("E")
        ty, z = self.rust(t), self.r.getrandbits(62)
        self.S += [f"record {n}:\n\tmany: u32\n\titems: {t[1]}[+]\n\ttext: u8[+]", f"sum {e}: Nothing, Text(xs: u8[+]), Two(a: u8, o: {n})",
                   f"pub fn grow_{n}(edit o: {n}, x: {t[1]}, text: u8[]) -> u32:", "\to.items.add(x)", "\to.text.add_all(text)", "\to.many += 1", "\treturn o.many",
                   f"pub fn look_{n}(o: {n}) -> u64:", "\tvar h: u64 = o.text.len", f"\tfor x in o.items: h = see_{t[1]}(x, h)", "\tfor c in o.text: h = mix(h, u64(c))", "\treturn h",
                   f"pub fn all_{n}(edit os: {n}[], edit two: {n}[2], x: {t[1]}):", *(f"\tfor edit {o} in {xs}: grow_{n}(edit {o}, x, \"ab\")" for o, xs in (("o", "os"), ("p", "two"))),
                   f"pub fn wrap_{n}(edit e: {e}, edit o: {n}): e = {e}.Two(a: 3, o: take(edit o))", f"pub fn text_{n}(edit e: {e}, text: u8[], edit list: u8[+]) -> u32:", "\tlist.add_all(text)", f"\te = {e}.Text(xs: copy(text))", "\treturn list.len",
                   f"pub fn see_{e}(e: {e}) -> u64:", "\tmatch e:", "\t\tNothing: return 0", "\t\tText(xs): return xs.len", f"\t\tTwo(a, o): return look_{n}(o) +% a"]
        one = t[0] == "flat"
        self.main_rs.append(f"""{{ let mut s = {z}u64; let mut o = {n}::default(); let mut h = 3 * 5u64; for i in 0..5 {{ let x = make_{t[1]}(&mut s); h = see_{t[1]}(&x, h); same("grow_{n}", grow_{n}(&mut o, {'x.into()' if one else '&x'}, b"xyz") as u64, i + 1); }}
    for _ in 0..5 {{ for c in b"xyz" {{ h = mix(h, *c as u64); }} }} same("look_{n}", look_{n}(&o), h); let x = make_{t[1]}(&mut s); let mut h = see_{t[1]}(&x, 2); h = mix(mix(h, 97), 98);
    let (mut os, mut two): (Vec<{n}>, Box<[{n}; 2]>) = ((0..3).map(|_| {n}::new()).collect(), Default::default()); all_{n}(&mut os, &mut two, {'x.into()' if one else '&x'}); os.swap(0, 2); for o in os.iter().chain(two.iter()) {{ same("all_{n}", look_{n}(o), h); }}
    let mut e = Box::new({e}::new()); same("nothing_{e}", see_{e}(&e), 0); let was = look_{n}(&o); wrap_{n}(&mut e, &mut o); same("wrap_{n}", see_{e}(&e), was.wrapping_add(3)); same("taken_{n}", look_{n}(&o), 0);
    let mut list = Box::new(list_u8::new()); same("list_{n}", text_{n}(&mut e, b"abcd", &mut list) as u64, 4); same("text_{n}", see_{e}(&e), 4); let e = std::thread::spawn(move || {{ let e = e; see_{e}(&e) }}).join().unwrap(); assert!(e == 4); }}""")
        put = f"NUMBERS_{t[1]}[x.at]" if self.odd(t) else "x" if one else "&x"
        self.main_c.append(f"""{{ uint64_t s = {z}u, h = 15; {n} *o = calloc(1, sizeof *o); for (int i = 0; i < 5; i++) {{ {ty} x = make_{t[1]}(&s); h = see_{t[1]}(&x, h); same("grow_{n}", grow_{n}(o, {put}, (const uint8_t *)"xyz", 3), i + 1); }}
    for (int i = 0; i < 15; i++) h = mix(h, "xyz"[i % 3]); same("look_{n}", look_{n}(o), h); {ty} x = make_{t[1]}(&s); h = mix(mix(see_{t[1]}(&x, 2), 97), 98);
    {n} *os = calloc(3, sizeof *os), *two = calloc(2, sizeof *two); all_{n}(os, 3, two, {put}); for (int i = 0; i < 5; i++) {{ {n} *p = i < 3 ? os + i : two + i - 3; same("all_{n}", look_{n}(p), h); end_{n}(p); }}
    {e} *e = calloc(1, sizeof *e); same("nothing_{e}", see_{e}(e), 0); uint64_t was = look_{n}(o); wrap_{n}(e, o); same("wrap_{n}", see_{e}(e), was + 3); same("taken_{n}", look_{n}(o), 0);
    list_u8 *list = calloc(1, sizeof *list); same("list_{n}", text_{n}(e, (const uint8_t *)"abcd", 4, list), 4); same("text_{n}", see_{e}(e), 4); end_{e}(e), end_list_u8(list), end_{n}(o), free(o), free(os), free(two), free(e), free(list); }}""")

    def signature(self, k, asks):
        """Many parameters in any order. S says what it sees of each and writes new values into those that it may change. With `asks` it only hands everything on to an `extern fn`, and that one does this."""
        r, z = self.r, self.r.getrandbits(62)
        easy = lambda t: self.s(t)
        ps = []
        for i in range(r.randint(1, 9)):
            t = self.any()
            ps.append((r.choice(["read", "read", "edit"]), r.choice([f"a{i}", ODD[(i + k * 5) % len(ODD)]]), t, r.random() < 0.3))
        names = [n for _, n, *_ in ps]
        ps = [(m, n if names.count(n) == 1 else f"b{i}", t, many) for i, (m, n, t, many) in enumerate(ps)]
        gives = r.choice([*WORDS, "bool", *[t for t in self.named if t[0] == "flat"], *([t for t in self.named if t[0] == "rec"] if asks else [])])
        big = not isinstance(gives, str) and gives[0] != "flat"      # only an `extern fn` can give that
        f, n = f"sign{k}", len(ps)
        head = ", ".join(f"{'edit ' * (m == 'edit')}{p}: {easy(t)}{'[]' * many}" for m, p, t, many in ps)
        where = lambda many, p: f"{p}[1]" if many else p
        see = [y for i, (m, p, t, many) in enumerate(ps) for y in ["\th = 1", *self.see(t, where(many, p)), f"\tlog_[{i}] = h"]]
        make = [y for m, p, t, many in ps if m == "edit" for y in self.make(t, where(many, p))]
        by = lambda m, t, many: m == "read" and not many and (isinstance(t, str) or t[0] == "flat")
        to_rs = lambda m, t, many: self.rust(t, False) if by(m, t, many) else ("&mut " if m == "edit" else "&") + (f"[{self.rust(t)}]" if many else self.rust(t))
        body_rs = [f"{{ let mut h = 1u64; let y{i} = {'*' * (not many and not by(m, t, many))}{where(many, rs(p))}; {self.see_rs(t, f'y{i}')} log[{i}] = h; }}" for i, (m, p, t, many) in enumerate(ps)]
        change = [f"{'*' * (not many)}{where(many, rs(p))} = {self.make_rs(t)};" for m, p, t, many in ps if m == "edit"]

        def to_c(m, p, t, many, extern):
            if many:
                return f"{'const ' * (m == 'read')}{self.c(t, f'(*{cs(p)})' if t[0] == 'arr' and not isinstance(t, str) else f'*{cs(p)}')}, {'uint32_t' if extern else 'size_t'} n_{cs(p)}"
            return self.c(t, cs(p), False) if by(m, t, many) else "const " * (m == "read") + self.c(t, cs(p) if t[0] == "arr" and not isinstance(t, str) else f"*{cs(p)}")
        at_c = lambda m, p, t, many: f"{cs(p)}[1]" if many else cs(p) if by(m, t, many) or t[0] == "arr" and not isinstance(t, str) else f"(*{cs(p)})"
        body_c = [f"{{ uint64_t h = 1; {self.see_c(t, at_c(m, p, t, many), not by(m, t, many))} log_[{i}] = h; }}" for i, (m, p, t, many) in enumerate(ps)]
        change_c = [self.make_c(t, at_c(m, p, t, many)) for m, p, t, many in ps if m == "edit"]
        give_c = self.c(gives, "", False).strip()
        if asks:
            self.S += [f"extern fn ask{k}({head}) -> {self.s(gives)}", f"pub fn {f}({head}{', ' * bool(ps)}{f'edit to: {self.s(gives)}' if big else 'pad: u8'}){'' if big else f' -> {self.s(gives)}'}:",
                       f"\t{'to =' if big else 'return'} ask{k}({', '.join('edit ' * (m == 'edit') + p for m, p, _, _ in ps)})"]
            self.Rust += [f"fn ask{k}({', '.join(f'{rs(p)}: {to_rs(m, t, many)}' for m, p, t, many in ps)}) -> {self.rust(gives, False)} {{ let mut log = [0u64; 16]; {' '.join(body_rs)} LOG.set(log); let s = &mut {z ^ 77}u64; {' '.join(change)} {self.make_rs(gives, False)} }}"]
            self.C += [f"{give_c} ask{k}({', '.join(to_c(m, p, t, many, True) for m, p, t, many in ps) or 'void'}) {{ {' '.join(body_c)} uint64_t s_ = {z ^ 77}u, *s = &s_; {' '.join(change_c)} {self.c(gives, 'out_', False)}; memset(&out_, 0, sizeof out_); {self.make_c(gives, 'out_', False)} return out_; }}"]
        else:
            self.S += [f"pub fn {f}({head}{', ' * bool(ps)}edit log_: u64[16], seed: u64) -> {self.s(gives)}:", "\tvar s = seed", "\tvar h: u64 = 0", *see, *make, f"\tvar out_: {self.s(gives)}", *self.make(gives, "out_"), "\treturn out_"]
        # The caller makes all of it, and knows what has to come back.
        make_rs = [f"let {'mut ' * (m == 'edit')}v{i}: {f'Vec<{self.rust(t)}>' if many else f'Box<{self.rust(t, not by(m, t, many))}>'} = {f'(0..3).map(|_| {self.make_rs(t)}).collect()' if many else f'Box::new({self.make_rs(t, not by(m, t, many))})'};" for i, (m, p, t, many) in enumerate(ps)]
        want_rs = [f"{{ let mut h = 1u64; let y = v{i}{'[1]' * many}{'' if many else '.as_ref().clone()'}; {self.see_rs(t, 'y')} want[{i}] = h; }}" for i, (m, p, t, many) in enumerate(ps)]
        give_rs = [f"{'*' if by(m, t, many) else '&mut ' if m == 'edit' else '&'}v{i}" for i, (m, p, t, many) in enumerate(ps)]
        then_rs = [f"{{ let w: {self.rust(t)} = {self.make_rs(t)}; let mut h = 1u64; {self.see_rs(t, 'w')} let a = h; h = 1; let y = v{i}{'[1]' * many}{'' if many else '.as_ref().clone()'}; {self.see_rs(t, 'y')} same(\"{f} changes {p}\", h, a); }}" for i, (m, p, t, many) in enumerate(ps) if m == "edit"]
        got = f"let mut out: Box<{self.rust(gives)}> = Default::default(); {f}({', '.join([*give_rs, '&mut out'])}); let out = *out;" if big else f"let out = {f}({', '.join([*give_rs, '7' if asks else f'&mut log, {z ^ 77}'])});"
        self.main_rs.append(f"""{{ let s = &mut {z}u64; let (mut log, mut want) = ([0u64; 16], [0u64; 16]); {' '.join(make_rs)} {' '.join(want_rs)} {got} {'log = LOG.get();' * asks} for i in 0..{n} {{ same("{f} sees", log[i], want[i]); }}
    let s = &mut {z ^ 77}u64; {' '.join(then_rs)} let w: {self.rust(gives, False)} = {self.make_rs(gives, False)}; let mut h = 1u64; {self.see_rs(gives, 'w')} let a = h; h = 1; {self.see_rs(gives, 'out')} same("{f} gives", h, a); }}""")
        make_cs = [f"{self.c(t, f'v{i}[3]' if many else f'v{i}', not by(m, t, many))}; memset(&v{i}, 0, sizeof v{i}); " + (f"for (int j = 0; j < 3; j++) {{ {self.make_c(t, f'v{i}[j]')} }}" if many else self.make_c(t, f"v{i}", not by(m, t, many))) for i, (m, p, t, many) in enumerate(ps)]
        want_c = [f"{{ uint64_t h = 1; {self.see_c(t, f'v{i}' + '[1]' * many, not by(m, t, many))} want[{i}] = h; }}" for i, (m, p, t, many) in enumerate(ps)]
        give_cs = [f"v{i}, 3" if many else f"v{i}" if by(m, t, many) or t[0] == "arr" and not isinstance(t, str) else f"&v{i}" for i, (m, p, t, many) in enumerate(ps)]
        then_c = [f"{{ {self.c(t, 'w')}; memset(&w, 0, sizeof w); {self.make_c(t, 'w')} uint64_t h = 1; {self.see_c(t, 'w')} uint64_t a = h; h = 1; {self.see_c(t, f'v{i}' + '[1]' * many)} same(\"{f} changes {p}\", h, a); }}" for i, (m, p, t, many) in enumerate(ps) if m == "edit"]
        got = f"{give_c} out; memset(&out, 0, sizeof out); {f}({', '.join([*give_cs, '&out'])});" if big else f"{give_c} out = {f}({', '.join([*give_cs, '7' if asks else f'log_, {z ^ 77}u'])});"
        self.main_c.append(f"""{{ uint64_t s_ = {z}u, *s = &s_, want[16] = {{0}}; (void)s; memset(log_, 0, sizeof log_); {' '.join(make_cs)} {' '.join(want_c)} {got} for (int i = 0; i < {n}; i++) same("{f} sees", log_[i], want[i]);
    s_ = {z ^ 77}u; {' '.join(then_c)} {self.c(gives, 'w', False)}; memset(&w, 0, sizeof w); {self.make_c(gives, 'w', False)} uint64_t h = 1; {self.see_c(gives, 'w', False)} uint64_t a = h; h = 1; {self.see_c(gives, 'out', False)} same("{f} gives", h, a); }}""")

    def texts(self):
        s = "\n".join(["fn mix(h, x: u64) -> u64: return (h ^ x) *% 0x100000001b3 +% 11", "fn next(s: u64) -> u64: return (s ^ s >> 29) *% 0x9e3779b97f4a7c15 +% 77",
                       "fn zig(x: i64) -> u64: return u64(-1 - x) *% 2 +% 1 if x < 0 else u64(x) *% 2", *self.S]) + "\n"
        rust = "\n".join(["#![deny(unsafe_code, warnings)]", "#![allow(unused_mut, unused_variables, unused_assignments, unused_imports, unused_parens, dead_code, non_upper_case_globals, non_snake_case, bindings_with_variant_name, clippy::all)]", "mod it;", "use it::*;", "use std::sync::atomic::Ordering::Relaxed;",
                          "thread_local!(static LOG: std::cell::Cell<[u64; 16]> = const { std::cell::Cell::new([0; 16]) });",
                          "fn mix(h: u64, x: u64) -> u64 { (h ^ x).wrapping_mul(0x100000001b3).wrapping_add(11) }", "fn next(s: &mut u64) -> u64 { *s = (*s ^ *s >> 29).wrapping_mul(0x9e3779b97f4a7c15).wrapping_add(77); *s }",
                          "fn zig(x: i64) -> u64 { if x < 0 { ((-1 - x) as u64).wrapping_mul(2).wrapping_add(1) } else { (x as u64).wrapping_mul(2) } }",
                          "fn same(what: &str, a: u64, b: u64) { println!(\"{what} {a}\"); if a != b { println!(\"WRONG {what}: {a} and not {b}\"); std::process::exit(3) } }", *self.Rust, "fn main() {", *self.main_rs, "}"]) + "\n"
        c = "\n".join(['#include "it.h"', "#include <stdio.h>", "#include <stdlib.h>", "#include <string.h>", "static uint64_t log_[16];",
                       "static inline uint64_t mix(uint64_t h, uint64_t x) { return (h ^ x) * 0x100000001b3u + 11; }", "static inline uint64_t next(uint64_t *s) { return *s = (*s ^ *s >> 29) * 0x9e3779b97f4a7c15u + 77; }",
                       "static inline uint64_t zig(int64_t x) { return x < 0 ? (uint64_t)(-1 - x) * 2 + 1 : (uint64_t)x * 2; }", "static inline uint64_t bits_f32(float x) { uint32_t y; memcpy(&y, &x, 4); return y; }",
                       "static inline uint64_t bits_f64(double x) { uint64_t y; memcpy(&y, &x, 8); return y; }",
                       'static void same(const char *what, uint64_t a, uint64_t b) { printf("%s %llu\\n", what, (unsigned long long)a); if (a != b) printf("WRONG %s: %llu and not %llu\\n", what, (unsigned long long)a, (unsigned long long)b), exit(3); }', *self.C, "int main(void) {", *self.main_c, "return 0; }"]) + "\n"
        return s, rust, c


LATE, UNSEEN = "it doesn't end", "nobody looked"


def ran(args, d, seconds=300, **env):
    """What it says and how it ends. If it takes longer than that, it and all that it started are ended, and then that is what it says."""
    done = sp.Popen(list(map(str, args)), cwd=d, stdout=sp.PIPE, stderr=sp.PIPE, text=True, errors="replace", env={**os.environ, **env}, start_new_session=True)
    try:
        out, err = done.communicate(timeout=seconds)
    except sp.TimeoutExpired:
        os.killpg(done.pid, signal.SIGKILL)
        done.communicate()
        return -9, "", LATE
    return done.returncode, out, err


def one(seed, compiler=R, address=False, keep=None):
    """What is wrong with this program: nothing, or how it was noticed and by whom."""
    s, rust, c = Program(seed).texts()
    with tempfile.TemporaryDirectory() as d:
        d = keep or d
        Path(d, "it.lsr").write_text(s), Path(d, "main.rs").write_text(rust), Path(d, "main.c").write_text(c)
        for out in "it.rs", "it.h", "out.c":             # an it.c would be where its `extern fn`s are
            code, said, err = ran([sys.executable, "-B", HERE / "anything.py", "build", "it.lsr", "-o", out], d, LASER_AT=str(compiler))
            if code:
                return f"S does not build {out}: {err[-1500:]}"
        sure = ["-fsanitize=address", "-fno-omit-frame-pointer", "-g"] if address else []
        leaks = not address and seed % 3 == 0 and sys.platform == "darwin"
        for args in (["clang", "-w", "-O2", *NO_SLP, *["-DPLAIN_PIECES"] * leaks, *sure, f"-I{compiler}", "-c", "-o", "it.o", "out.c"], ["clang", "-std=c11", "-Wall", "-Wextra", "-Werror", "-Wno-unused", "-Wno-unused-parameter", "-O1", *sure, "-fsanitize=undefined", "-fno-sanitize-recover=all", "-o", "c", "main.c", "it.o"],
                     ["rustc", "--edition", "2021", "-O", "-C", "debug-assertions", *(["-C", "linker=clang", "-C", "default-linker-libraries=yes", "-C", "link-arg=-fsanitize=address"] if address else []), "-C", f"link-arg={Path(d).resolve()}/it.o", "-o", "rust", "main.rs"]):
            code, said, err = ran(args, d)
            if code:
                return f"{args[0]} refuses {args[-1]}: " + "\n".join(x for x in err.splitlines() if "error" in x or "it." in x)[:1500]
        said = []
        for exe in "rust", "c":
            code, out, err = ran([f"./{exe}"], d)
            if code:
                return f"{exe} ends with {code}: {(re.findall('WRONG.*', out) or out.splitlines() or [''])[-1]} {err[:1500]}"
            said.append(out)
            if leaks:
                code, out, err = ran(["leaks", "--atExit", "--", f"./{exe}"], d, 100)
                if err == LATE:                          # Apple's tools that look into other processes sometimes hang, for every program, until the Mac is started anew
                    return f"`leaks` doesn't end, so {UNSEEN} whether {exe} leaves something behind. All before that is fine"
                if code:
                    return f"{exe} leaves something behind: {' '.join(re.findall('.* leaks for .*', out))}"
        if said[0] != said[1]:
            return "Rust and C see other things"
        if len(said[0].splitlines()) < 40:
            return "this looks at nothing"


# What can't be written, and what is said about it: a program, a caller, how it is built or run, and what has to be in the answer.
COUNT = "record P: a: u8, b: u32\nrecord Q: ok: bool, n: u32\nsum Shade: Dark = 7, Light = 9\nextern fn ask(s: Shade, xs: u32[]) -> Shade\npub fn count(xs: u8[], p: P, q: Q) -> u32: return xs.len\n" \
        "pub fn both(edit a, b: u32[]) -> u32: return a.len + b.len\npub fn pick(s: Shade, bytes: u8[]) -> u32: return u32(ask(s, bytes as u32[]))\npub fn view(bytes: u8[]) -> u32: return pick(Shade.Dark, bytes[1..<5])\n"
RIGHT = "fn ask(s: Shade, xs: &[u32]) -> Shade { assert!(xs.len() < 9); s }\n"
SMALL = "sum What: Name, Call, Block\nsum Shade: Dark = 7, Light = 900\nrecord Node: what: What, shade: Shade, flags: u16, next: u32\nextern fn other(w: What) -> What\n" \
        "pub fn next(edit n: Node, w: What, s: Shade) -> What:\n\tn.what = other(w)\n\tn.shade = s\n\treturn n.what\npub fn blocks(xs: What[]) -> u32:\n\tvar n: u32\n\tfor x in xs: n += 1 if x == What.Block else 0\n\treturn n\n"
OTHER = "What other(What w) { return w == What_Call ? What_Block : What_Name; }\n"
ANSWER = "Shade ask(Shade s, const uint32_t *xs, uint32_t n_xs) { return s; }\n"
LEAST = "const NEG: i64 = -0x7fffffffffffffff - 1\nconst FAR = -5000000000\nconst HUGE = 0x10000000000000000\npub fn low(x: i64) -> i64: return (NEG +% x) +% FAR -% FAR\npub fn huge(x: u64) -> u64: return x + (HUGE >> 60)\n"
EDGES = [
    (COUNT, "rust", RIGHT + "fn main() { assert!(count(b\"abc\", &P::new(), &Q::new()) == 3 && pick(Shade::Light, &[]) == 9); println!(\"well\") }", "well"),
    (COUNT, "rust", RIGHT + "fn main() { let xs = vec![0u8; (1 << 32) + 3]; count(&xs, &P::new(), &Q::new()); }", "C handed over something wrong: a piece with more than 2147483647 elements or 4000000000 bytes"),
    (COUNT, "rust", RIGHT + "fn main() { let mut xs = [1, 2]; both(&mut xs, &mut xs); }", "cannot borrow `xs` as mutable more than once"),
    (SMALL, "rust", "fn other(w: What) -> What { if w == What::Call { What::Block } else { What::Name } }\nfn main() { let mut n = Node { what: What::Name, shade: ShadeAt::Dark, flags: 9, next: 5 }; "
     "assert!(size_of::<Node>() == 8 && next(&mut n, What::Call, Shade::Light) == What::Block && n.what == What::Block && n.shade == ShadeAt::Light && n.flags == 9 && blocks(&[What::Block; 200]) == 200); println!(\"well\") }", "well"),
    (SMALL, "c", OTHER + "int main(void) { Node n = {What_Name, ShadeAt_Dark, 9, 5}; What xs[200]; memset(xs, 2, 200); return !(sizeof n == 8 && next(&n, What_Call, Shade_Light) == What_Block && n.what == What_Block && n.shade.at == 1 "
     "&& n.flags == 9 && n.next == 5 && blocks(xs, 200) == 200 && puts(\"well\") >= 0); }", "well"),
    (SMALL, "c", OTHER + "int main(void) { Node n = {0}; next(&n, 3, Shade_Dark); }", "C handed over something wrong: a number that is no case of the sum"),
    (SMALL, "c", "What other(What w) { return 200; }\nint main(void) { Node n = {0}; next(&n, 1, Shade_Dark); }", "C handed over something wrong: a number that is no case of the sum"),
    (COUNT, "rust", RIGHT + "fn main() { pick(7, &[]); }", "expected `Shade`, found integer"),
    (COUNT, "rust", RIGHT + "fn main() { let p = P::new(); let _ = &p.b; }", "reference to field of packed"),
    (COUNT, "rust", RIGHT + "fn main() { view(&[0; 8]); view(&[0; 8][1..]); view(&[0; 8][2..]); view(&[0; 8][3..]); }", "what C or Rust is lent begins at no multiple of its size, and may not be read there"),
    (COUNT, "rust", "fn ask(s: Shade, xs: &[u8]) -> Shade { s }\nfn main() {}", "it.lsr:4 asks for this"),
    (COUNT, "rust", "fn ask(xs: &[u32], s: Shade) -> Shade { s }\nfn main() {}", "mismatched types"),
    (COUNT, "rust", "unsafe fn ask(s: Shade, xs: &[u32]) -> Shade { s }\nfn main() {}", "mismatched types"),
    (COUNT, "rust", "fn main() {}", "cannot find"),
    (COUNT, "c", ANSWER + "int main(void) { return !(count((const uint8_t *)\"abc\", 3, &(P){0}, &(Q){0}) == 3 && pick(Shade_Light, 0, 0) == 9 && puts(\"well\") >= 0); }", "well"),
    (COUNT, "c", ANSWER + "int main(void) { size_t n = (1ull << 32) + 3; return count(calloc(n, 1), n, &(P){0}, &(Q){0}); }", "C handed over something wrong: a piece with more than 2147483647 elements or 4000000000 bytes"),
    (COUNT, "c", ANSWER + "int main(void) { uint32_t xs[2] = {0}; return both(xs, 2, xs + 1, 1); }", "C handed over something wrong: two things that overlap, and one may change, it.lsr:6: `a` and `b` of both"),
    (COUNT, "c", ANSWER + "int main(void) { return count(0, 1, &(P){0}, &(Q){0}); }", "C handed over something wrong: a null, it.lsr:5: `xs` of count"),
    (COUNT, "c", ANSWER + "int main(void) { return pick(1, 0, 0); }", "C handed over something wrong: a number that is no case of the sum"),
    (COUNT, "c", "Shade ask(Shade s, const uint32_t *xs, uint32_t n_xs) { return 8; }\nint main(void) { return pick(Shade_Dark, 0, 0); }", "C handed over something wrong: a number that is no case of the sum"),
    (COUNT, "c", "Shade ask(Shade s, const uint8_t *xs, uint32_t n_xs) { return s; }\nint main(void) { return 0; }", "conflicting types for 'ask'"),
    (COUNT, "said", "", "it.lsr:1: P: its words don't lie where C and Rust would put them, so there it is packed, and Rust can't borrow its parts. Write `_: u8[3]` in front of b, or"),
    (COUNT, "said", "", "it.lsr:2: Q: it has gaps that nobody wrote, and what is in them is left to chance. Write `_: u8[3]` in front of n, or"),
    ("pub fn f(x: u32) -> u32[2]: return [x, x]\n", "said", "", "it.lsr:1: C and Rust are given only words, so lend it a place for the rest: `edit to: u32[2]`"),
    ("sum F: No\npub fn f(x: u32) -> u32 or F: return x\n", "said", "", "it.lsr:2: C and Rust get one u32 from this and no `or F`. Say at the sum what they get instead, `sum F for C u32(1): …`, or lend it a place for the rest: `edit to: u32`"),
    ("pub fn f(x: u8x16): pass\n", "said", "", "it.lsr:1: C and Rust are given words and pieces of memory, and no vectors. Write `x: u8[16]`"),
    ("record R: a: u64, b: u32\npub fn f(shared x: R): pass\n", "said", "", "it.lsr:1: R has 12 bytes, and where threads share it, others need it to end at a multiple of its largest word. Write `_: u8[4]` at its end"),
    ("record ShadeAt: x: u8\nsum Shade: Dark = 7, Light\npub fn f(edit s: Shade, r: ShadeAt): pass\n", "said", "", "it.lsr:1: in Rust and C, ShadeAt stands for Shade in memory, so this needs another name"),
    ("extern fn f() -> u8[4]\npub fn g() -> u32: return f()[0]\n", "said", "", "it.lsr:1: f can't be given u8[4] by C or Rust, so lend it a place for that: `edit to: u8[4]`"),
    ("record R: xs: u8[+]\nextern fn f(r: R)\npub fn g(r: R): pass\n", "said", "", "it.lsr:2: r is R, and what has a list in it stays here. Lend its lists one by one, as in `xs: u8[]`"),
    ("pub fn f(x: u32): wait\n", "said", "", "it.lsr:1: f waits, so nobody else can call it"),
    (LEAST, "c", "int main(void) { return !(NEG < 0 && NEG + 1 == -9223372036854775807ll && low(5) == NEG + 5 && FAR < 0 && puts(\"well\") >= 0); }", "well"),
    (LEAST, "rust", "fn main() { assert!(NEG == i64::MIN && low(5) == NEG + 5 && huge(1) == 17); println!(\"well\") }", "well"),
    ("record R: a: u32, b: u32\npub fn f(shared r: R) -> u32: return r.a.load()\npub fn g(edit r: R): r.b = 1\n", "rust", "fn main() { let mut r = R { a: 7, b: 0 }; g(&mut r); assert!(f(SharedR::of(&mut r)) == 7); println!(\"well\") }", "well"),
    ("sum S: A, B\npub fn S_A(s: S) -> u32: return u32(s) + 5\npub fn S_A_(x: u32) -> u32: return x\n", "c", "int main(void) { return !(S_A__(S_B) == 6 && S_A_(3) == 3 && puts(\"well\") >= 0); }", "well"),
    ("sum S: A, B\nrecord S_A: x: u32\npub fn f(s: S, x: S_A) -> u32: return x.x\n", "said", "", "it.lsr:1: in C, S_A is a case of S and something else too, so one of them needs another name"),
    ("record n_x: a: u32\npub fn f(x: u32[], y: n_x) -> u32: return x.len +% y.a\n", "c", "int main(void) { uint32_t xs[3] = {0}; n_x y = {4}; return !(f(xs, 3, &y) == 7 && puts(\"well\") >= 0); }", "well"),
    ("sum SharedFoo: A = 7, B\nrecord FooAt: v: u32\npub fn f(a: SharedFoo[], shared b: FooAt) -> u32: return b.v.load()\n", "said", "", "it.lsr:2: in Rust and C, SharedFooAt stands for SharedFoo in memory and for FooAt where threads share it, so one of them needs another name"),
    ("sum list_Foo: A = 7, B\nrecord FooAt: v: u32\npub fn f(a: list_Foo[], b: FooAt[+]) -> u32: return a.len\n", "said", "", "it.lsr:1: in Rust and C, list_FooAt stands for list_Foo in memory and for FooAt[+], so one of them needs another name"),
    ("record __c: x: u32\npub fn f(x: __c) -> u32: return x.x\n", "said", "", "it.lsr:1: names that begin with __ belong to C and to what this file needs itself, so __c needs another one"),
]


def edge(s, how, text, want, compiler=R):
    with tempfile.TemporaryDirectory() as d:
        Path(d, "it.lsr").write_text(s)
        said = "".join(ran([sys.executable, "-B", HERE / "anything.py", "build", "it.lsr", "-o", out], d, LASER_AT=str(compiler))[2] for out in (("it.rs", "it.h", "out.c") if how != "said" else ("it.h",) if "in C," in want else ("it.rs",)))
        if how != "said":
            code, said, err = ran(["clang", "-w", "-O2", *NO_SLP, f"-I{compiler}", "-c", "-o", "it.o", "out.c"], d)
            Path(d, "main.rs").write_text("#![deny(unsafe_code)]\nmod it;\nuse it::*;\n" + text), Path(d, "main.c").write_text('#include "it.h"\n#include <stdio.h>\n#include <stdlib.h>\n' + text)
            code, _, said = ran(["rustc", "--edition", "2021", "-A", "warnings", "-O", "-C", f"link-arg={Path(d).resolve()}/it.o", "-o", "it", "main.rs"] if how == "rust" else ["clang", "-w", "-O1", "-o", "it", "main.c", "it.o"], d)
            if not code:
                code, out, err = ran(["./it"], d)
                said = out + err
        return "" if want in said else f"  {how}: {text or s}\n  should say: {want}\n  and says: {said[:1500]}\n"


# A mistake: which file, what stands there, and what instead.
MISTAKES = [
    ("bind.py", "', packed' if packed", "', packed' if 0"),
    ("bind.py", "'__attribute__((packed)) ' * packed", "''"),
    ("bind.py", '"At" * (place and self.odd.get(t, False))', '""'),
    ("bind.py", "numbers = list(range(len(all_))) if place else self.g.numbers(t)", "numbers = list(range(len(all_)))"),
    ("bind.py", "numbers = list(range(len(all_))) if place else self.g.numbers(t)", "numbers = self.g.numbers(t)"),
    ("bind.py", "zip(self.names_of(t, n), self.g.numbers(t)))} }};", "zip(self.names_of(t, n), range(99)))} }};"),
    ("bind.py", 'bits = "u32" if self.odd[t] and not place else self.g.tag(t)', 'bits = "u32"'),
    ("bind.py", "typedef struct {n} {{ {word_} at; }}", "typedef struct {n} {{ uint32_t at; }}"),
    ("bind.py", "(({n}){{{i}u}})", "(({n}){{{i + 1}u}})"),
    ("bind.py", 'f"{n}.len()")]', 'f"{n}.len() + 1")]'),
    ("bind.py", "__c::{n}({', '.join(x for *_, x in raw)})", "__c::{n}({', '.join(x for *_, x in raw[::-1])})"),
    ("bind.py", "{there}({', '.join(give)})", "{there}({', '.join(give[::-1])})"),
    ("bind.py", "if end in self.g.finals:", "if 0:"),
    ("bind.py", "{{ own: [u{8 * to}; {many}] }}\",", "{{ own: [u{8 * to}; {many + 1}] }}\","),
    ("bind.py", "uint{8 * to}_t own[{many}]", "uint{8 * to}_t own[{many + 1}]"),
    ("bind.py", "return f\"[{self.name(t[1], shared, True)}", "return f\"[{self.name(t[1], shared, False)}"),
    ("bind.py", "return self.of(t[1], f\"{n}[{t[2]}]\",", "return self.of(t[1], f\"{n}[{t[2] + 1}]\","),
    ("bind.py", "{', '.join(self.names_of(t, n))}", "{', '.join(self.names_of(t, n)[::-1])}"),
    ("bind.py", "union {{ {' '.join(", "struct {{ {' '.join("),
    ("bind.py", 'ptr = self.name(t, mode == "shared", not by), "*mut "', 'ptr = self.name(t, mode == "shared", True), "*mut "'),
    ("js_types.py", "at = at if tight else even(at, to)", "at = at"),
    ("js_types.py", "start = even(4, most)", "start = 4"),
    ("program.py", "return 1 if at % most else most", "return most"),
    ("program.py", "            if at % self.even(x):\n                return 1\n", ""),
    ("program.py", "__attribute__((aligned({self.even(x)})))", "__attribute__((aligned(8)))"),
    ("program.py", "struct {{ {rows(fs)} }} {cid(case)};", "struct {{ {' '.join(f'{self.c(x)} {cid(n)};' for n, x in fs)} }} {cid(case)};"),
    ("program.py", 'while isinstance(t, tuple) and t[0] in ("loan", "array"):       # C ends', "while 0:       # C ends"),
    ("program.py", "if ({size} > {self.most(t[1])}u || ", "if ("),
    ("program.py", 'size_t {size}"]      #', 'u32 {size}"]      #'),
    ("share.py", "if to > 1:", "if to > 99:"),
    ("body.py", "texts[i] = f\"({g.hand(d, t)}){g.helper('number', t)}({texts[i]})\"", "pass"),
    ("body.py", "c = f\"({g.hand(d, gives)}){g.helper('case', gives)}({c})\" if told and g.flat(gives) else c", "pass"),
]


def planted(address):
    """Each of these has to be found by one of the first programs, or the attack looks at too little."""
    missed = 0
    for file, old, new in MISTAKES:
        with tempfile.TemporaryDirectory() as d:
            r = Path(d, "r")
            shutil.copytree(R, r, ignore=shutil.ignore_patterns("tests", "guide", "control", "examples"))
            os.symlink(HERE, r / "tests")
            text = (r / file).read_text()
            if text.count(old) != 1:
                print(f"{file} has no single place {old}")
                missed += 1
                continue
            (r / file).write_text(text.replace(old, new))
            for k in (1, 2, 3, *EDGES, *range(4, 13)):
                got, by = (edge(*k, r), f"edge {EDGES.index(k) + 1}") if isinstance(k, tuple) else (one(k, r, address), f"program {k}")
                if got and UNSEEN not in got:
                    break
                got = ""
        print(f"{'found by ' + by if got else 'NOT FOUND'}: {old[:70]!r} -> {new[:40]!r}: {(got or '').splitlines()[0][:110] if got else ''}", flush=True)
        missed += not got
    print(f"{len(MISTAKES) - missed} of {len(MISTAKES)} mistakes are found")
    return bool(missed)


def main():
    args = [x for x in sys.argv[1:] if x[:2] != "--"]
    seed, count = map(int, args) if args else (1, 6)
    if "--plant" in sys.argv:
        return planted("--address" in sys.argv)
    bad = 0
    for x in EDGES if not args else ():
        got = edge(*x)
        print(got, end="", flush=True)
        bad += bool(got)
    for k in range(seed, seed + count):
        got = one(k, address="--address" in sys.argv)
        if got:
            bad += 1
            print(f"program {k}: {got}", flush=True)
    print("something is wrong" if bad else f"{count} programs say the same in S, Rust and C")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main())
