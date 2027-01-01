"""Do two operations, one on what the other gives, still do what each of them says? python3 -B tests/two_ops.py [lanes | numbers] [--part K/N] [--workers W] [--each E] [--only WORD] [--seed S] [--deep D] [--known]

`lanes.py` tries each operation alone, on numbers that nobody knows. But Clang joins what stands beside each other, above all where it knows some of it. Of two look-ups in 32 bytes it made one in 64, which found something where there
is nothing, and of `-fused(a, b, c)` one instruction that gives 0 for -0. So here each operation gets what each other one gives: the same one for all that it takes, or different ones, or one that got something from a third. What
goes into those is loaded, or known now, or one number for all lanes, or some of each, or a piece that is too short.

It is built as it ships, and a second time without optimizing, with loops in the place of all instructions, and each operation in a `let` of its own, so that nothing meets there. With --wasm it is built for
WebAssembly, and Node runs it. LASER_AT=folder asks the compiler in there. `test.py` takes a small part, as all of them take 20 minutes with 16 workers."""
import collections, importlib.util, os, random, re, resource, struct, subprocess as sp, sys, tempfile, time
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [os.environ.get("LASER_AT") or str(HERE.parent), str(HERE)]
from laws import library
from program import BITS, REALS, Program
from special import BLOCKS

spec = importlib.util.spec_from_file_location("lanes_test", HERE / "lanes.py")      # `lanes` is the compiler's own
ops = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ops)
any_number, SMALL = ops.number, {w: [struct.unpack(i, struct.pack(f, x))[0] for x in (0.0, -0.0, 1.0, -1.0, 2.0, 0.5)] for w, f, i in (("f32", "<f", "<I"), ("f64", "<d", "<Q"))}
# Every second number is one of a few, or nothing would ever be exactly 0 or meet another one.
ops.number = lambda r, w: any_number(r, w) if r.random() < .5 else r.choice(SMALL[w]) if w in SMALL else r.choice([0, 1, 2, 3, 7, 8, (1 << BITS[w]) - 1]) if w in BITS else any_number(r, w)
MANY, CALLS = 250, 40                                       # functions in one program, and calls of each
WAYS = ("loaded", "loaded", "loaded", "known", "known", "one", "one known", "one known", "some known", "in turn", "short")
KNOWN = ("in turn", "in turn", "in turn", "some known", "loaded")      # with --known
WORDS = [w for w in BITS if w != "bool"]


def numbers():
    """Each operation on single numbers as lanes.py has those on lanes: the text, what goes in, and what comes out, all with 0 lanes. Where one could stop, `else` says what it is then."""
    b, u32 = ("bool", 0), ("u32", 0)
    yield from ((e, [b] * n, b) for e, n in (("x and y", 2), ("x or y", 2), ("not x", 1), ("x == y", 2)))
    for w in WORDS:
        t, k, sign, top = (w, 0), BITS[w], w[0] == "i", (1 << BITS[w] - (w[0] == "i")) - 1
        for e in (*(f"x {op} y" for op in ("+%", "-%", "*%", "&", "|", "^")), *(f"x {op} y else: 7" for op in "+-*/%"), "min(x, y)", "max(x, y)", f"x / (y & {min(top, 1023)} | 1)", f"x % (y & {min(top, 1023)} | 1)"):
            yield e, [t, t], t
        for e in (f"x <<% (y & {k - 1})", f"x >> (y & {k - 1})", f"rotl(x, y & {k - 1})", f"x << (y & {k - 1}) else: 7"):
            yield e, [t, u32], t
        yield from ((e, [t], t) for e in ("~x", "abs(x | 1)" if sign else "reverse_bits(x)", "-x else: 7" if sign else "reverse_bytes(x)"))
        yield from ((e, [t, t], b) for e in ("x < y", "x <= y", "x == y"))
        yield "x if z else y", [t, t, b], t
        yield "x.min(y)" if False else "x if y else 3", [t, b], t
        if not sign:
            yield from ((f"{e}(x)", [t], u32) for e in ("ones", "leading", "trailing"))
            yield "high(x, y)", [t, t], t
            yield from ((f"{e}(y, x)", [t, u32], u32) for e in ("crc32", "crc32c"))
        for v in WORDS:
            if v != w:
                least = min(top, (1 << BITS[v] - (v[0] == "i")) - 1)
                yield f"{v}(x & {least})", [t], (v, 0)
                if BITS[v] > k and v[0] == w[0] or BITS[v] > k and not sign:
                    yield f"{v}(x)", [t], (v, 0)
                else:
                    yield f"{v}(x) else: 7", [t], (v, 0)
        for r in REALS:
            yield "rounded(x)", [t], (r, 0)
        yield f"{w}(x)", [b], t
    for r in REALS:
        t, u, i, other = (r, 0), "u" + r[1:], "i" + r[1:], "f32" if r == "f64" else "f64"
        for e in (*(f"x {op} y" for op in "+-*/%"), *(f"{f}(x, y)" for f in ("min", "max", "min_number", "max_number"))):
            yield e, [t, t], t
        yield from ((e, [t], t) for e in ("-x", *(f"{f}(x)" for f in ("floor", "ceil", "trunc", "nearest", "sqrt", "abs"))))
        yield "fused(x, y, z)", [t, t, t], t
        yield from ((e, [t, t], b) for e in ("x < y", "x <= y", "x == y", "x != y"))
        yield from ((f"{f}(x)", [t], b) for f in ("is_nan", "is_finite"))
        yield "x if z else y", [t, t, b], t
        yield "bits(x)", [t], (u, 0)
        yield "of_bits(x)", [(u, 0)], t
        yield "whole(x)", [t], (i, 0)
        yield f"{other}(x)", [t], (other, 0)
        yield from ((f"{w}(x) else: 7", [t], (w, 0)) for w in WORDS)
    yield "bits16(x)", [("f32", 0)], ("u16", 0)
    yield "of_bits16(x)", [("u16", 0)], ("f32", 0)


def special():
    """What one machine has an instruction for."""
    for name, (w, n, many) in BLOCKS.items():
        yield f"{name}({', '.join('xyzu'[:many])})", [(w, n)] * many, (w, n)
    yield "carryless(x, y)", [("u64", 0)] * 2, ("u64", 2)


def known(r, w):
    """A number of this type that is worth a look, as it is written."""
    if w == "bool":
        return r.choice(["true", "false"])
    if w in REALS:
        return r.choice(["0.0", "0.0", "-0.0", "1.0", "-1.0", "-1.0", "-1.5", "0.5", "2.0", "3e9", "-2147483648.0", "1e30", "inf", "-inf", "1e-40" if w == "f32" else "5e-324", str(r.randrange(-99, 99) / 4)])
    n, sign = BITS[w], w[0] == "i"
    lo, hi = (-1 << n - 1, (1 << n - 1) - 1) if sign else (0, (1 << n) - 1)
    h, some = n // 2, r.randrange(1 << n // 2 - sign)
    return str(r.choice([r.choice([0, 0, 1, 2, r.randrange(16), r.randrange(70)]), r.choice([hi, hi - r.randrange(min(40, hi)), lo, hi // 2, hi // 2 + 1]), r.choice([1 << r.randrange(n - 1), (1 << r.randrange(1, n - 1)) - 1]),
                         r.choice([(1 << h) - 1, some << h, some << h | (1 << h) - 1, (1 << r.randrange(1, h)) - 1 << h | (1 << h) - 1]), r.randint(lo, hi)]))      # Clang looks at halves


def in_turn(r, w, own, n):
    """Lanes of which each second one, or fourth, is the same: nothing, all bits, or unknown. So Clang knows the same part of each register, and drops what nobody needs then."""
    every = r.choice([k for k in (1, 2, 4, 8, 16, 32) if k <= n])
    nothing, all_ = ("false", "true") if w == "bool" else ("0.0", "-0.0") if w in REALS else ("0", "-1" if w[0] == "i" else str((1 << BITS[w]) - 1))
    ways = [r.choice(["", "", "", nothing, all_, all_, known(r, w)]) for _ in range(every)]
    return f"[{', '.join(ways[i % every] or f'{own}[{i}]' for i in range(n))}]"


class Function:
    def __init__(self, n, r, ways=WAYS):
        self.n, self.r, self.ways, self.given, self.lines, self.said = n, r, ways, [], [], []

    def leaf(self, w, n):
        """Something from outside, and its name."""
        r, k = self.r, len(self.given)
        own = f"p{k}"
        self.given.append((w, n))
        if n == 0:
            text = known(r, w) if r.random() < .4 else f"{own}[0]" + " != 0" * (w == "bool")
        else:
            text = {"loaded": lambda: own, "known": lambda: f"[{', '.join(known(r, w) for _ in range(n))}]", "one": lambda: f"{own}[0]", "one known": lambda: known(r, w), "short": lambda: f"{own}[0..<{r.randrange(n + 1)}], 0",
                    "some known": lambda: f"[{', '.join(f'{own}[{i}]' if r.random() < .5 else known(r, w) for i in range(n))}]", "in turn": lambda: in_turn(r, w, own, n)}[r.choice(self.ways)]()
            text = f"{w}x{n}({text})"
        self.lines.append(f"let v{k}: {w + f'x{n}' * (n > 0)} = {text}")
        return f"v{k}"

    def turned(self, op, xs):
        """Now and then a shift counts from the top, and moves a 1. Of `1 <<% (7 -% y)` Clang makes `128 >> y`."""
        e, given, _ = op
        if not re.search(r"(<<%|>>) \(?y", e) or self.r.random() < .6:
            return xs
        (w, n), (v, m), top = given[0], given[1], BITS[given[0][0]] - 1
        said = lambda t, k, x: f"{t}{f'x{k}' * (k > 0)}({x})"
        new = [(xs[0], w, n, said(w, n, 1)) if "<<" in e and self.r.random() < .5 else None, (xs[1], v, m, self.r.choice([f"~{xs[1]}", f"{said(v, m, top)} -% ({xs[1]} & {said(v, m, top)})"]))]
        for k, way in enumerate(new):
            if way:
                self.lines.append(f"let {'mn'[k]}{len(self.said)}: {way[1]}{f'x{way[2]}' * (way[2] > 0)} = {way[3]}")
        return [f"m{len(self.said)}" if new[0] else xs[0], f"n{len(self.said)}", *xs[2:]]

    def put(self, op, xs):
        """This operation on these, and a name for what it gives."""
        (e, given, (w, n)), xs = op, self.turned(op, xs)
        if ".pick(" in e and given[1][0][0] == "f":         # half a mask would show the sign of a NaN, and that one isn't fixed
            e = f"(x).ne({given[0][0]}x{given[0][1]}(0)){e[1:]}"
        name = f"t{len(self.said)}"
        self.said.append(e)
        self.lines.append(f"let {name}: {w + f'x{n}' * (n > 0)} = " + re.sub(r"\b[xyzu]\b", lambda m: xs["xyzu".index(m[0])], e))
        return name

    def made(self, tree, t):
        return self.leaf(*t) if tree is None else self.put(tree[0], [self.made(x, u) for x, u in zip(tree[1], tree[0][1])])

    def text(self, tree):
        w, n = out = tree[0][2]
        got = self.made(tree, out)
        given = [f"p{k}: {'u8' if gw == 'bool' else gw}[{max(gn, 1)}]" for k, (gw, gn) in enumerate(self.given)]
        return "\n\t".join([f"pub fn op{self.n}({', '.join(given)}, edit out: {w}[{max(n, 1)}]):", *self.lines, f"{'out[0]' if n == 0 else f'out[0..+{n}]'} = {got}"]) + "\n"


def shipped(d, at):
    """The same as WebAssembly."""
    from in_node import Module
    out = Path(d, "ops.wasm")
    few = lambda: resource.setrlimit(resource.RLIMIT_CPU, (240, 240))        # some of these keep Clang busy for ever. Then it is ended after so many seconds, and laser.py asks it more calmly
    done = sp.run([sys.executable, "-B", str(Path(sys.path[0], "laser.py")), "build", str(at), "--target", "wasm32", "-o", str(out)], capture_output=True, text=True, preexec_fn=few)
    if done.returncode:
        raise SystemExit(done.stderr[-3000:])
    return Module(out)


def cases(each, what=None, only=None, seed=0, deep=.15):
    """All pairs, as trees: an operation, and for each thing that it takes a tree or None: a tree in `deep` of all cases, and half as often one level deeper. And a number for what comes from outside."""
    for kind, rows in (("numbers", numbers), ("lanes", lambda: (*ops.programs(), *special()))):
        if what in (None, kind):
            all_, by = [x for x in rows() if "k" not in x[1]], collections.defaultdict(list)
            for x in all_:
                by[x[2]].append(x)
            for k, outer in enumerate(all_):
                r, takes = random.Random(f"{kind}{k}{seed}"), outer[1]
                there = lambda x, much=deep: (x, [some(u, much, much / 2) for u in x[1]])
                some = lambda t, much, more=deep: there(r.choice(by[t]), more) if by[t] and r.random() < much else None
                for at, t in enumerate(takes):
                    for inner in by[t]:
                        for z in range(each):               # the same one everywhere, or something else beside it
                            tree = outer, [there(inner) if n == at or u == t and z % 2 == 0 else some(u, .5) for n, u in enumerate(takes)]
                            if not only or only in str(tree):
                                yield tree, r.getrandbits(40)


def job(what):
    some, seed, wasm, ways = what
    rows, texts = [], []
    for n, (tree, k) in enumerate(some):
        f = Function(n, random.Random(k), ways)
        texts.append(f.text(tree))
        rows.append((f"op{n}: {'; '.join(f.said)}", [("u8" if w == "bool" else w, max(m, 1)) for w, m in f.given], tree[0][2]))
    with tempfile.TemporaryDirectory() as d:
        at = Path(d, "ops.lsr")
        at.write_text("".join(texts))
        g = Program(at)
        c = library(g)
        if g.errors:
            return [("the program is wrong", "\n".join(f"{e.what}: {at.read_text().splitlines()[(e.at & 65535) - 1]}" for e in g.errors[:3]))], len(rows)
        try:
            plain = ops.built(d, "plain", "#define PLAIN 1\n" + c, ["-O0"])
            fast = {"wasm": shipped(d, at)} if wasm else {"fast": ops.built(d, "fast", c)}
        except SystemExit as e:
            return [("the C doesn't build", str(e)[:600])], len(rows)
        try:
            return [(f"{name}: {why[:400]}", texts[int(re.search(r": op(\d+): ", why)[1])]) for name, lib in fast.items() for why in ops.differ(rows, lib, plain, seed, CALLS)], len(rows)
        finally:
            if wasm:
                fast["wasm"].close()


def main(args):
    if "--wasm" in args and not __import__("in_node").there():
        return False
    value = lambda name, or_: args[args.index(name) + 1] if name in args else or_
    k, n = map(int, value("--part", "0/1").split("/"))
    all_ = list(cases(int(value("--each", "4")), next((x for x in args if x in ("lanes", "numbers")), None), value("--only", None), value("--seed", 0), float(value("--deep", ".15"))))
    all_ = [x for x in all_ if "fused" not in str(x[0])] if "--wasm" in args else all_       # WebAssembly has none
    random.Random(1).shuffle(all_)                          # so that a part has something of everything
    some = [all_[z:z + MANY] for z in range(0, len(all_), MANY)][k::n]
    start, ran, wrong = time.time(), 0, 0
    with ProcessPoolExecutor(int(value("--workers", "4"))) as pool:
        for z, (bad, many) in enumerate(pool.map(job, [(x, k + j * n, "--wasm" in args, KNOWN if "--known" in args else WAYS) for j, x in enumerate(some)])):
            ran, wrong = ran + many, wrong + len(bad)
            for why, text in bad[:20]:
                print(f"--- {why}\n{text}", flush=True)
            if (z + 1) % 20 == 0 or z + 1 == len(some):
                print(f"{z + 1} of {len(some)} programs, {ran:,} functions, {wrong} wrong, {time.time() - start:.0f} s", file=sys.stderr, flush=True)
    print(f"{ran:,} functions, {wrong} wrong, {time.time() - start:.0f} s")
    return bool(wrong)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
