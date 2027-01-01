"""Does each operation on lanes do what its plain loop says? python3 -B tests/lanes.py [SEED] [--plant] [ONLY]

Every operation for every type is built twice, once as it ships and once from the loop that says what it means, which is what the prover sees. Both get
the same random numbers, the odd ones among them. With `--plant`, small mistakes in the fast form have to be noticed. The single instructions for words and
blocks are here too. ONLY is what an operation has to begin with, and then it gets a hundred times as many turns."""
import ctypes, os, random, re, struct, subprocess as sp, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [os.environ.get("LASER_AT") or str(HERE.parent), str(HERE)]
import lanes
from joins import NO_SLP
from lanes import ASKS, COMPARE, LANEWISE, MIX, NARROW, ONCE, WIDER, fits, mask, wide
from laws import library
from program import BITS, REALS, Program, say

TURNS = 300
SIZE = {**BITS, **REALS}


def programs():
    """Each operation as a function: its name, what goes in and what comes out as types of elements with a number, and the expression."""
    for w in SIZE:
        for bits in (64, 128, 256, 512):
            n = bits // SIZE[w]
            if not fits(w, n):
                continue
            t, m, real, sign = f"{w}x{n}", "u" + str(SIZE[w]), w in REALS, w[0] == "i"
            v = ("vec", w, n)
            two = lambda e, out=(w, n): (e, [(w, n), (w, n)], out)
            one = lambda e, out=(w, n): (e, [(w, n)], out)
            for x in COMPARE:
                yield two(f"x.{x}(y)", mask(v)[1:])
            for op in ("+", "-", "*", "/") if real else ("+%", "-%", "*%", "&", "|", "^"):
                yield two(f"x {op} y")
            for x in (*MIX, "join"):
                if x != "join" or fits(w, 2 * n):
                    yield two(f"x.{x}(y)", (w, n * 2 if x == "join" else n))
            yield two("min(x, y)")
            yield two("max(x, y)")
            yield one("x.sum()", (w, 0))
            yield one("x.least()", (w, 0))
            yield one("x.most()", (w, 0))
            if fits(w, n // 2):
                yield one("x.low()", (w, n // 2))
                yield one("x.high()", (w, n // 2))
            r = random.Random(f"{w}{n}")
            yield one(f"x.order({', '.join(str(r.randrange(n)) for _ in range(n))})")
            yield f"{t}(x[0..<k], 0)", [(w, n), "k"], (w, n)
            if w in WIDER and fits(WIDER[w], n):
                yield one(f"{WIDER[w]}x{n}(x)", (WIDER[w], n))
            if w in NARROW and fits(NARROW[w], n):
                yield one("x.narrow()", (NARROW[w], n))
            if real:
                for x in ONCE:
                    yield one(f"{x}(x)")
                yield "fused(x, y, z)", [(w, n)] * 3, (w, n)
                yield one("x.whole()", ("i" + w[1:], n))
                yield one("-x")
                continue
            for x in ("add_sat", "sub_sat", *["avg"] * (not sign)):
                yield two(f"x.{x}(y)")
            yield one("~x")
            if sign:
                yield one("abs(x)")
                yield one("-x")
            for x in ASKS:
                yield one(f"x.{x}()", ({"any": "bool", "all": "bool", "first": "u32", "last": "u32", "bits": "u64"}[x], 0))
            if SIZE[w] < 64:
                yield one("x.total()", (w[0] + "64", 0))
            else:
                yield one("x.rounded()", ("f64", n))
            if SIZE[w] == 32:
                yield one("x.rounded()", ("f32", n))
            for a in ("<<%", ">>"):
                yield two(f"x {a} y")
                yield one(f"x {a} {SIZE[w] // 3}")
            yield "x.pick(y, z)", [(w, n), (m, n), (m, n)], (m, n)
            if m in ("u32", "u64"):
                yield "x.pick(y, z)", [(w, n), ("f" + m[1:], n), ("f" + m[1:], n)], ("f" + m[1:], n)
            if SIZE[w] == 8:
                yield two("x.dot(y)", (w[0] + "32", n // 4)) if fits(w[0] + "32", n // 4) else two("x +% y")
            if w == "u8" and n >= 16:
                for k in (8, 16, 32, 64):
                    yield "x.look(y)", [(w, n), (w, k)], (w, k)


def special():
    """What a processor has one instruction for."""
    for w in ("u8", "u16", "u32", "u64"):
        n, up = 128 // SIZE[w], [(w, 128 // SIZE[w]), ("u32", 4)]
        for x in ("ones", "leading", "trailing"):
            yield f"{x}(x[0])", up[:1], ("u32", 0)
        for x in ("reverse_bits", "reverse_bytes"):
            yield f"{x}(x[0])", up[:1], (w, 0)
        for x in ("crc32", "crc32c"):
            yield f"{x}(y[0], x[0])", up, ("u32", 0)
        yield "high(x[0], y[1])", up[:1] * 2, (w, 0)
        for k in [k for k in (n // 2, n, n * 2, n * 4) if fits(w, k)]:
            for x in ("ones", "reverse_bits", "reverse_bytes"):
                yield f"{x}(x)", [(w, k)], (w, k)
    for i, j in (0, 0), (1, 1), (0, 1):
        yield f"carryless(x[{i}], y[{j}])", [("u64", 2)] * 2, ("u64", 2)
    yield "js_i32(x[0])", [("f64", 2)], ("i32", 0)
    yield "bits16(x[0])", [("f32", 4)], ("u16", 0)
    yield "of_bits16(x[0])", [("u16", 8)], ("f32", 0)
    for n in (4, 8, 16):
        yield "bits16(x)", [("f32", n)], ("u16", n)
        yield "of_bits16(x)", [("u16", n)], ("f32", n)
    yield "sha256_next(x, y, z, x ^ z)", [("u32", 4)] * 3, ("u32", 4)
    yield "sha256_abcd(x, y, z)", [("u32", 4)] * 3, ("u32", 4)
    yield "sha256_efgh(x, y, z)", [("u32", 4)] * 3, ("u32", 4)
    yield "aes_back_key(x)", [("u8", 16)], ("u8", 16)
    for x in ("aes", "aes_last", "aes_back", "aes_back_last"):
        yield f"{x}(x, y)", [("u8", 16)] * 2, ("u8", 16)


def text(rows):
    out = []
    for i, (e, given, (w, n)) in enumerate(rows):
        names = "xyz"[:len(given)]
        params = [f"{a}: {g[0]}[{g[1]}]" if g != "k" else "k: u32" for a, g in zip("xyz" if "k" not in given else "xk", given)]
        size = 1 if n == 0 else n
        lines = [f"pub fn op{i}({', '.join(params)}, edit out: {w}[{size}]):"]
        if "k" not in given:
            lines = [lines[0].replace(f"{a}: ", f"{a}_: ") if 0 else lines[0] for a in "x"]
            for a, (gw, gn) in zip(names, given):
                lines[0] = lines[0].replace(f"{a}: {gw}[{gn}]", f"{a}s: {gw}[{gn}]", 1)
                lines.append(f"\tlet {a} = {gw}x{gn}({a}s)")
        lines.append(f"\tout[0] = {e}" if n == 0 else f"\tout[0..+{n}] = {e}")
        out.append("\n".join(lines))
    return "\n".join(out) + "\n"


def number(r, w):
    """The bits of one element, odd ones often."""
    k = SIZE[w]
    if w in REALS:
        x = r.choice([0.0, 1.0, 0.5, 1.5, 2.5, -0.5, 0.1, 3e9, 2.0 ** 31, -2.0 ** 31, 2.0 ** 63, 1e30, 5e-324, float("inf"), float("nan"), r.uniform(-9, 9), r.randrange(-99, 99), r.uniform(1, 2) * 2.0 ** r.randrange(30, 90), r.randrange(4096) * 2.0 ** r.randrange(-26, 6)])
        x = -x if r.random() < 0.3 else x
        return int.from_bytes(struct.pack("<f" if k == 32 else "<d", x), "little") if r.random() < 0.9 else r.getrandbits(k)
    return r.choice([0, 0, 1, 2, r.randrange(70), (1 << k) - 1, (1 << k - 1) - 1, 1 << k - 1, 3 * r.randrange(1 << k - 2), r.getrandbits(k), r.getrandbits(k)]) & (1 << k) - 1


def canon(data, w):
    """All NaNs are one."""
    if w not in REALS:
        return bytes(data)
    f, size = ("<f", 4) if w == "f32" else ("<d", 8)
    return b"".join(b"nan" if (x := struct.unpack(f, data[i:i + size])[0]) != x else data[i:i + size] for i in range(0, len(data), size))


def built(d, name, c, flags=()):
    at, lib = Path(d, name + ".c"), Path(d, name + ".dylib")
    at.write_text(c)
    done = sp.run(["clang", "-w", "-O3", "-fno-strict-aliasing", "-ffp-contract=off", *NO_SLP, *flags, "-shared", "-fPIC", "-I", str(HERE.parent), "-o", str(lib), str(at)], capture_output=True, text=True)
    if done.returncode:
        raise SystemExit(done.stderr[:3000])
    return ctypes.CDLL(str(lib))


PAGE = 16384


def room():
    """A page, and after it one that nobody may read."""
    libc = ctypes.CDLL(None, use_errno=True)
    libc.mmap.restype = ctypes.c_void_p
    at = libc.mmap(None, ctypes.c_size_t(2 * PAGE), 3, 0x1002 if sys.platform == "darwin" else 0x22, -1, ctypes.c_long(0))
    if at in (None, ctypes.c_void_p(-1).value) or libc.mprotect(ctypes.c_void_p(at + PAGE), ctypes.c_size_t(PAGE), 0):
        raise SystemExit("no memory for the test")
    return at


def differ(rows, a, b, seed, turns, stop=False):
    r, wrong = random.Random(seed), []
    base = room()
    for i, (e, given, (w, n)) in enumerate(rows):
        f, g = getattr(a, f"op{i}"), getattr(b, f"op{i}")
        size = SIZE.get(w, 8) // 8 * max(n, 1)
        for turn in range(max(4, turns)):
            args, k = [], r.randrange(given[0][1] + 1)
            for j, x in enumerate(given):
                if x == "k":
                    args.append(ctypes.c_uint32(k))
                    continue
                data = b"".join(number(r, x[0]).to_bytes(SIZE[x[0]] // 8, "little") for _ in range(x[1]))
                at = base + 64 * j
                if "k" in given:                            # what is there ends where the memory ends, or a little before
                    data = data[:k * SIZE[x[0]] // 8]
                    at = base + PAGE - len(data) - r.choice([0, 0, 1, 8, 64, r.randrange(80)])
                ctypes.memmove(at, data, len(data))
                args.append(ctypes.c_void_p(at))
            outs = []
            for h in (f, g):
                out = ctypes.create_string_buffer(size)
                h(*args, out)
                outs.append(canon(out.raw, w))
            if outs[0] != outs[1]:
                wrong.append(f"{given[0][0]}x{given[0][1]}: {e} gives {outs[0].hex()} and not {outs[1].hex()}")
                break
    return wrong


PLANTS = [("reduce_max(x) != 0", "reduce_max(x) > 1"), (" / 16 : 4;", " / 8 : 4;"), ("elementwise_minimum", "elementwise_minnum"), ("(x | y) - ((x ^ y) >> 1)", "(x & y) + ((x ^ y) >> 1)"), ("elementwise_sub_sat", "elementwise_max"),
          ("(V4_u32)(s < 32)", "(V4_u32)(s < 33)"), ("r = (V16_u8)((V16_u8)r & ", "r = (V16_u8)((V16_u8)r | "), ("fcvtzs", "fcvtns"), ("elementwise_rint", "elementwise_round"), ("udot", "sdot"), ("return h4[0] + h4[1]", "return h4[0] - h4[1]"),
          (" & 0xffffffff", ""), ("elementwise_fma(x, y, z)", "elementwise_fma(x, z, y)"), ("s & 31", "s & 15"), ("16, 32, 64, 128", "16, 32, 128, 64"),
          ("sha256h2 ", "sha256h "), ("aesmc", "aesimc"), ("aesd ", "aese "), ("__builtin_clzll(x) - 56", "__builtin_clzll(x) - 55"), ("arm_crc32cw", "arm_crc32w"), ("arm_jcvt(x)", "arm_jcvt(x) & 0x7fffffff"), ("bswap32", "bitreverse32"),
          ("sha256su1 %0.4s, %2.4s, %3.4s", "sha256su1 %0.4s, %3.4s, %2.4s"), ("vmull_p64(x, y)", "vmull_p64(x, x)"),
          ("return x == x ? r : 0x7e00;", "return r;"), ("__fp16 h = (__fp16)x;", "__fp16 h = (__fp16)(x * 1.0001f);"), ("| (0x7e00 & ~", "| (0x7e01 & ~")]


def main():
    seed = next((int(a) for a in sys.argv[1:] if a.isdigit()), 1)
    only = next((a for a in sys.argv[1:] if not a.isdigit() and a[:2] != "--"), None)
    rows = [x for x in (*programs(), *special()) if x[0].startswith(only or "")]
    turns = TURNS * (100 if only else 1)
    with tempfile.TemporaryDirectory() as d:
        at = Path(d, "ops.lsr")
        at.write_text(text(rows))
        g = Program(at)
        c = library(g)
        if g.errors:
            raise SystemExit("\n".join(f"{at.name}:{e.at & 65535}: {e.what}: {at.read_text().splitlines()[(e.at & 65535) - 1]}" for e in g.errors[:20]))
        plain = built(d, "plain", "#define PLAIN 1\n" + c)
        if "--plant" in sys.argv:
            missed = 0
            for k, (a, b) in enumerate(PLANTS):
                if a not in c:
                    print("GONE  ", a)
                    missed += 1
                    continue
                got = differ(rows, built(d, f"wrong{k}", c.replace(a, b)), plain, seed, TURNS)
                missed += not got
                print("found " if got else "MISSED", a, "->", b, f"({len(got)}) {got[0][:100]}" if got else "")
            return missed > 0
        got = differ(rows, built(d, "fast", c), plain, seed, turns)
        print("\n".join(got[:30]), f"{len(rows)} operations, {len(got)} differ")
        return len(got) > 0


if __name__ == "__main__":
    sys.exit(main())
