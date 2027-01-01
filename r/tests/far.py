"""Elements, arrays and lanes, and reads 2 or 4 GB further: python3 -B tests/far.py [SEED [PROGRAMS [WORKERS]]]

Clang reads the wrong one if it puts an element from memory into a lane and also sees what stands 4 GB of elements further, or a little more: see SPREAD_ in rt.h. It makes lanes of more than a program says, for instance of an array
that some function keeps for itself. So this writes functions of random steps with elements, arrays, copies and lanes, over 8 GB of which nearly all stays empty: one long array, or a piece of large elements, or the far end lies in another
part of the record, or both ends lie in one list, and then they are 2 GB apart. Each is built as it ships, and once more without optimization, and both have to leave the same behind.

And in what Clang has made of them, no lane may come from a word of which it sees that it was just loaded. That tells more than what comes out: which order its parts work in decides if one of them makes the mistake."""
import ctypes
import mmap
import os
import random
import re
import struct
import subprocess as sp
import sys
import tempfile
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

HERE, LIB = Path(__file__).resolve().parent, "dylib" if sys.platform == "darwin" else "so"
sys.path.insert(0, str(HERE.parent))
import laser

SIZE = {"u8": 1, "u16": 2, "u32": 4, "u64": 8, "i8": 1, "i32": 4, "f32": 4, "f64": 8}
C = {"u8": ctypes.c_uint8, "u16": ctypes.c_uint16, "u32": ctypes.c_uint32, "u64": ctypes.c_uint64, "i8": ctypes.c_int8, "i32": ctypes.c_int32, "f32": ctypes.c_float, "f64": ctypes.c_double}
MANY, END, FAR, MEGA = 40, 256, 1 << 32, 1 << 20            # functions in a program, elements that each may leave behind, the distance, and what makes an element a large one: `BYTES_` in rt.h
KINDS = {"long": "edit m: Heap_{w}", "parts": "edit m: Parts_{w}", "large": "edit m: Large_{w}[]", "list": "edit m: {w}[]"}      # where the places are that a function looks at
STEPS = "word word array set set set copy load load from from spread list op op op lay lay store put fill record lent lent gives gives one one turns choice whole given given short again again many many".split()


def wide(w, *sizes, most=99):
    """How many elements lanes of these sizes have."""
    return [b // SIZE[w] for b in sizes if 2 <= b // SIZE[w] <= most]


def head(w):
    """The types for `w`, and functions that borrow an array."""
    n, L = 16 // SIZE[w], [f"record Heap_{w}: w: {w}[{(2 * FAR + 512) // SIZE[w]}]", f"record Parts_{w}: a: {w}[{FAR // SIZE[w]}], b: {w}[{(FAR + 512) // SIZE[w]}]", f"record Large_{w}: w: {w}[{MEGA // SIZE[w]}]", f"record Out_{w}: a: {w}[{END}]", f"record Both_{w}: a, b: {w}[{16 // SIZE[w]}]", f"record Two_{w}: a, b: {w}", f"record Three_{w}: a, b, c: {w}"]
    for k in wide(w, 8, 16, 32, most=16):
        L += [f"fn lanes{k}_{w}(xs: {w}[], at: u32) -> {w}x{k}:", f"\tneeds at + {k} <= xs.len", f"\treturn {w}x{k}(xs[at..+{k}])", f"fn lay{k}_{w}(edit xs: {w}[], at: u32, v: {w}x{k}):", f"\tneeds at + {k} <= xs.len", f"\txs[at..+{k}] = v"]
    return "\n".join([*L, f"fn set_{w}(edit xs: {w}[], at: u32, x: {w}):", "\tneeds at < xs.len", "\txs[at] = x", f"fn both_{w}(a: {w}[{n}], x: {w}) -> Both_{w}:", f"\tvar r: Both_{w}", "\tr.a = a", "\tr.b = a", f"\tr.b[{n - 1}] = x", "\treturn r", ""])


class Function:
    """`words`, `arrays` and `lanes` are the names that it has so far, with how many elements each has."""
    def __init__(self, n, r):
        self.n, self.r, self.w, self.count, self.words, self.arrays, self.lanes = n, r, r.choice(list(SIZE)), 0, ["x"], {}, {}
        self.kind = r.choice(("long", "long", "long", *KINDS))
        self.far = FAR if self.kind != "list" else FAR // 2 - 2048 * (SIZE[self.w] == 1)      # so many bytes are between the two ends. A list has fewer than 2 ** 31 elements
        self.lines = [f"pub fn f{n}({KINDS[self.kind].format(w=self.w)}, edit out: Out_{self.w}, j: u16, x: {self.w}):", "let k = u64(j)", *["let b = u32(j) >> 8"] * (self.kind == "large")]
        for _ in range(r.choice((5, 7, 9, 12))):
            self.step(r.choice(STEPS))
        for _ in range(2):
            self.word(self.at())
        put, at = [(1, x) for x in self.words[1:]] + [(k, f"{a}[0..+{k}]") for a, k in self.arrays.items()] + [(k, v) for v, k in self.lanes.items()], 0
        r.shuffle(put)
        for k, what in put:
            if at + k <= END:
                self.lines.append(f"out.a[{at}] = {what}" if k == 1 else f"out.a[{at}..+{k}] = {what}")
                at += k
        self.text = "\n\t".join(self.lines)

    def name(self, k):
        self.count += 1
        return f"{k}{self.count}"

    def at(self, more=""):
        """A place near k, or at the far end, where all depends on how many bytes more it is. Or a piece that begins there."""
        r, few = self.r, wide(self.w, 8, 16, 32, 48, 64)
        far = r.random() > .5
        a = r.choice((0, 0, 1, 1, 2, 3, 4, *few)) + r.choice((0, 0, 0, 1)) if far else r.choice((0, 0, 0, 1, 2, 3))
        a += self.far // SIZE[self.w] * (far and self.kind in ("long", "list"))
        where = {"long": "m.w", "list": "m", "parts": f"m.{'ab'[far]}", "large": f"m[b{f' + {FAR // MEGA}' * far}].w"}[self.kind]
        return f"{where}[k{f' + {a}' * (a > 0)}{more}]"

    def some(self):
        """An element."""
        p = self.r.random()
        return self.at() if p < .45 else self.r.choice(self.words) if p > .6 else "1.5" if self.w[0] == "f" else "7"

    def word(self, text):
        self.words.append(self.name("s"))
        self.lines.append(f"let {self.words[-1]}: {self.w} = {text}")

    def lane(self, n, text):
        v = self.name("v")
        self.lines.append(f"let {v} = {text}")
        self.lanes[v] = n

    def step(self, what):
        r, w, put = self.r, self.w, self.lines.append
        a = r.choice(list(self.arrays)) if self.arrays else None
        size, v = self.arrays.get(a), r.choice(list(self.lanes)) if self.lanes else None
        n, near = self.lanes.get(v), r.choice(wide(w, 8, 16, 16, 16, 32))
        fits = [k for k in wide(w, 8, 16, 16, 16, 32) if size and k <= size]
        if what == "word":
            self.word(self.at())
        elif what == "choice":
            self.word(f"{self.some()} if j & {r.choice((1, 2, 4))} == 0 else {self.at()}")
        elif what == "put":
            put(f"{self.at()} = {self.some()}")
        elif what == "load":
            self.lane(near, f"{w}x{near}({self.at(f'..+{near}')})")
        elif what == "short":
            n = r.choice(wide(w, 8, 16))
            self.lane(n, f"{w}x{n}({self.at(f'..+{r.randrange(1, n)}')}, 0)")
        elif what == "spread":
            self.word(self.some())
            self.lane(near, f"{w}x{near}({self.words[-1]})")
        elif v and what == "again":                         # one lane of others, by itself or beside elements
            one = lambda: f"{v}[{r.randrange(n)}]"
            if r.random() < .2:
                self.word(one())
            many = r.choice(wide(w, 8, 16, 16, 32, most=16))
            self.lane(*r.choice(((near, f"{w}x{near}({one()})"), (many, f"{w}x{many}([{', '.join(r.choice((one, one, self.some))() for _ in range(many))}])"))))
        elif what == "list":
            n = r.choice(wide(w, 8, 16, 16, 32, most=16))
            self.lane(n, f"{w}x{n}([{', '.join(self.some() for _ in range(n))}])")
        elif what == "array":
            a, size = self.name("a"), r.choice(wide(w, 8, 16, 16, 32, 64))
            self.arrays[a] = size
            put(f"var {a}: {w}[{size}]")
            for i in r.sample(range(size), min(size, r.choice((1, 2, 4, size)))):
                put(f"{a}[{i}] = {self.some()}")
        elif v and what == "op":
            b = r.choice([x for x, k in self.lanes.items() if k == n])
            order = lambda pick: ", ".join(str(pick(i)) for i in range(n))
            one = r.randrange(n)
            self.lane(n, r.choice((f"{v}.evens({b})", f"{v}.odds({b})", f"{v}.order({order(lambda i: r.choice((0, i, n - 1 - i, i ^ 1)))})", f"{v}.order({order(lambda i: one)})",
                                   f"{v} + {b}" if w[0] == "f" else f"{v} ^ {b}", f"{v} * {b}" if w[0] == "f" else f"{v} +% {b}")))
        elif v and what == "store":
            put(f"{self.at(f'..+{n}')} = {v}")
        elif a and v and what in ("lay", "gives") and n <= size and (n <= 16 or what == "lay"):
            at = r.randrange(size - n + 1)
            put(f"{a}[{at}..+{n}] = {v}" if what == "lay" else f"lay{n}_{w}(edit {a}[0..+{size}], {at}, {v})")
        elif a and fits and what in ("from", "lent"):
            n = r.choice(fits)
            at = r.randrange(size - n + 1)
            self.lane(n, f"lanes{n}_{w}({a}[0..+{size}], {at})" if what == "lent" and n <= 16 else f"{w}x{n}({a}[{at}..+{n}])")
        elif a and what == "set":
            put(f"{a}[{r.randrange(size)}] = {self.some()}")
        elif a and what == "one":
            put(f"set_{w}(edit {a}[0..+{size}], {r.randrange(size)}, {self.some()})")
        elif a and what == "fill":
            self.word(self.some())
            put(f"for i in 0..<{size}: {a}[i] = {self.words[-1]}")
        elif what == "many":                                # a list of one element, or of records with it, many times
            self.word(self.some())
            l, s, n = self.name("l"), self.words[-1], r.choice(("u32(j) + 4", "u32(j) + 4", "7", "40"))
            t, one = r.choice(((w, s), (w, s), (f"Two_{w}", f"Two_{w}(a: {s}, b: {self.some()})"), (f"Three_{w}", f"Three_{w}(a: {s}, b: {s}, c: {self.some()})")))
            self.lines += [f"var {l}: {t}[+]", f"let one{l} = {one}", r.choice((f"for _ in 0..<{n}: {l}.add(one{l})", f"{l}.add_many({n}, one{l})"))]
            self.words += [f"{l}[{l}.len - {r.choice((1, 4))}]{x}" for x in ("" if t == w else ".a", *[".b"] * (t != w))]
        elif a and what == "turns":
            put(f"for i in 0..<{size}: {a}[i] = {self.at(' + i' + r.choice(('', '', ' * 2')))}")
        elif a and what in ("copy", "whole"):
            new, other = self.name("a"), r.choice([x for x, k in self.arrays.items() if k == size])
            put(f"var {new} = {a}")
            if what == "whole":
                put(f"if j & 1 == 0: {new} = {other}")
            self.arrays[new] = size
        elif a and what in ("record", "given") and size * SIZE[w] == 16:
            new = self.name("r")
            self.lines += [f"var {new} = both_{w}({a}, {self.some()})"] if what == "given" else [f"var {new}: Both_{w}", f"{new}.a = {a}", f"{new}.b[{r.randrange(size)}] = {self.some()}"]
            self.arrays[new + ".a"] = self.arrays[new + ".b"] = size


def loaded_lanes(ll):
    """Lanes that Clang has made of a word, and it sees that this word was just loaded, and not from what the function has for itself. Where it was loaded from is what Clang forgets a half of, so SPREAD_ and READ_ stand between the two."""
    out = []
    for f in re.split(r"(?m)^(?=define )", ll)[1:]:
        from_, own, lines = {}, set(), [x.strip().split(", !")[0] for x in f.split("\n")]
        for x in lines * 2:                                 # twice, as what is above in a loop may be made of what is below
            name, _, what = x.partition(" = ")
            op, of = what.split(" ")[0], [from_[y] for y in re.findall(r"%[\w.]+", what) if y in from_]
            where = "".join(re.findall(r"ptr (%[\w.]+)", what)[:1])
            if op == "alloca" or op == "getelementptr" and where in own:
                own.add(name)
            elif op == "insertelement":
                out += [f"{x}, where {from_[y]}" for y in re.findall(r"> [^,]+, \w+ (%[\w.]+), ", what) if y in from_]
            elif op == "load" and not re.match(r"load (?:volatile )?<", what) and where not in own or of and op in ("bitcast", "trunc", "zext", "sext", "select", "phi", "freeze", "extractelement"):
                from_.setdefault(name, x)
    return list(dict.fromkeys(out))


def program(seed):
    """How many functions this program has, and what is wrong with them."""
    r = random.Random(seed)
    fs, text = [Function(i, r) for i in range(MANY)], "".join(map(head, SIZE))
    with tempfile.TemporaryDirectory() as d:
        Path(d, "far.lsr").write_text(text + "\n".join(f.text for f in fs) + "\n")
        for out, more in ("ships", []), ("plain", ["--flags=-O0"]):
            done = sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", "far.lsr", "-o", f"{out}.{LIB}", *more], cwd=d, env={**os.environ, "LASER_CACHE": f"{d}/cache"}, capture_output=True, text=True)
            if done.returncode:
                return MANY, [f"program {seed} doesn't build: {(done.stderr + done.stdout)[:600]}"]
        sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", "far.lsr", "-o", "far.c"], cwd=d, env={**os.environ, "LASER_CACHE": f"{d}/cache"}, check=True)
        ll = sp.run([*laser.CLANG, *laser.SHIPPED, "-w", "-S", "-emit-llvm", "-o", "-", f"{d}/far.c"], capture_output=True, text=True, check=True).stdout
        assert "insertelement" in ll
        seen = [f"a lane that was just loaded, in program {seed}: {x}" for x in loaded_lanes(ll)]
        libs, m, wrong = [ctypes.CDLL(f"{d}/{x}.{LIB}") for x in ("ships", "plain")], mmap.mmap(-1, 2 * FAR + 4096), seen
        whole = (ctypes.c_uint8 * len(m)).from_buffer(m)
        for f in fs:
            size, t = SIZE[f.w], C[f.w]
            for x in 1, 3, 1, 3:                            # floats are small whole numbers, so none of them is a NaN, which may have any bits
                n, j, got = 1024 // size, r.choice((0, 1, 5, 16, 33)), []
                fill = [struct.pack(f"<{n}{'f' if size == 4 else 'd'}", *(float(r.randrange(-9, 10)) for _ in range(n))) if f.w[0] == "f" else r.getrandbits(8192).to_bytes(1024, "little") for _ in "ab"]
                for lib in libs:
                    m[0:1024], m[f.far:f.far + 1024] = fill
                    out, many = (t * END)(), {"large": FAR // MEGA + 1, "list": f.far // size + 512}.get(f.kind)
                    getattr(lib, f"f{f.n}")(whole, *([ctypes.c_size_t(many)] if many else []), out, ctypes.c_uint16(j), t(x))
                    got.append((bytes(out), m[0:1024], m[f.far:f.far + 1024]))
                if got[0] != got[1]:
                    where = [f"{what}[{i // size}]" for what, a, b in zip(("out", "near", "far"), *got) for i in range(0, len(a), size) if a[i:i + size] != b[i:i + size]]
                    wrong.append(f"{f.text}\n--- with j = {j} and x = {x}, not as without optimization: {', '.join(where[:12])}")
                    break
        del whole
        return MANY, wrong


def main(args):
    seed, many, workers = [*map(int, args), *(random.randrange(1 << 30), 2, 1)[len(args):]]
    with ProcessPoolExecutor(workers) as pool:
        done = list(pool.map(program, range(seed, seed + many)))
    wrong = [x for _, bad in done for x in bad]
    print("\n\n".join(re.sub(r"(?m)^", "  ", x) for x in wrong[:6]))
    print(f"{sum(n for n, _ in done):,} functions from seed {seed} on, and {len(wrong)} are wrong")
    return bool(wrong)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
