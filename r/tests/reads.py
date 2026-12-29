"""Does `ir.py` read Clang's IR as the processor runs it? python3 -B tests/reads.py [FROM TO]

`same` stands on what `ir.py` makes of each instruction. So random loops, those of loops.py and others with lanes, are run
on the same numbers by `ir.py` and by the processor. The processor gets the C without any optimizing, so that Clang's own
steps on the way to the IR are looked at too. What `ir.py` does not know it has to refuse. FROM and TO number the programs,
and each has some 30 functions."""
import ctypes as c, os, pickle, random, re, select, signal, subprocess as sp, sys, tempfile, time
from collections import Counter
from concurrent.futures import ProcessPoolExecutor, as_completed
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from ir import Run, State, module
from loops import program as loops
from program import BITS, Program, cid, loan
from same import Pair, code, compiled
from syntax import Wrong
from terms import Beyond, Real, add, bit, eq, num, times, var

ROUNDS = 12


def lanes(r, k):
    """A function with vectors, that uses all that they can do."""
    size, w = r.choice([8, 16, 16, 32, 64]), r.choice(["u8", "u16", "u32", "u64"])
    n = size * 8 // BITS[w]
    if n < 2:
        w, n = "u8", 8
    kinds = [(x, size * 8 // BITS[x]) for x in ("u8", "u16", "u32", "u64") if size * 8 // BITS[x] > 1]
    vs, body = ["v0", "v1", "acc"], []

    def value(t, deep=2):
        x, m = t
        way = r.random()
        if deep == 0 or way < 0.15:
            v = r.choice(vs)
            return v if t == (w, n) else f"({v} as {x}x{m})"
        if way < 0.25:
            return f"{x}x{m}({r.choice([0, 1, 2, 15, 127, 128, 255, 2 ** (BITS[x] - 1), 2 ** BITS[x] - 1, 'k' if x == w else 3])})"
        if way < 0.4:
            t2 = r.choice(kinds)
            return f"({value(t2, deep - 1)} as {x}x{m})" if t2 != t else value(t, deep - 1)
        a = value(t, deep - 1)
        if way < 0.5:
            return f"({a} {r.choice(['>>', '<<%'])} {r.choice([0, 1, 4, 7, BITS[x] // 2, BITS[x] - 1])})"
        b = value(t, deep - 1)
        if way < 0.75:
            return f"({a} {r.choice(['+%', '-%', '*%', '&', '|', '^', '+%', '&', '|'])} {b})"
        return f"({a}).{r.choice(['eq', 'ne', 'lt', 'le', 'gt', 'ge', 'evens', 'odds', 'even_pairs', 'odd_pairs'])}({b})"

    for i in range(2, 2 + r.choice([1, 2, 3])):
        body.append(f"let v{i} = {value((w, n))}")
        vs.append(f"v{i}")
    for _ in range(r.choice([1, 2])):
        t = r.choice(kinds)
        what = r.choice(["any", "first", "sum"] + ["total"] * (t[0] != "u64"))
        body.append(f"s = s *% 31 +% u64(({value(t, 1)}).{what}())")
    body.append(f"acc = {value((w, n), 1)}")
    if r.random() < 0.6:
        body.append(f"out[at..+{n}] = {r.choice(vs)}")
    if r.random() < 0.3:
        body.append(f"if ({r.choice(vs)}).first() == {r.randrange(n + 1)}: return s")
    out = "sum" if w == "u64" else "total"
    return "\n".join([f"pub fn lanes{k}(a, b: {w}[], edit out: {w}[], k: {w}) -> u64:", "\tvar s: u64 = 0", "\tvar at: u32 = 0", f"\tvar acc = {w}x{n}({r.choice([0, 1, 'k'])})",
                      f"\tlet all = min(a.len, min(b.len, out.len))", f"\twhile all - at >= {n}:", f"\t\tlet v0 = {w}x{n}(a[at..+{n}])", f"\t\tlet v1 = {w}x{n}(b[at..+{n}])", *("\t\t" + x for x in body), f"\t\tat += {n}", f"\treturn s +% acc.{out}()"])


def natively(lib, name, params, env, memory, gives):
    """In a process of its own, because it may stop."""
    r, w = os.pipe()
    pid = os.fork()
    if not pid:
        try:
            os.close(r)
            os.dup2(os.open(os.devnull, os.O_WRONLY), 2)
            args, held = [], {}
            for _, p, t in params:
                key = "%p_" + p
                if key in memory:
                    held[key] = (c.c_char * (len(memory[key]) + 64)).from_buffer(bytearray(memory[key]) + bytearray(64))
                    args.append(c.cast(held[key], c.c_void_p))
                    if loan(t):
                        args.append(c.c_uint32(env["%n_" + p][0]))
                else:
                    args.append(c.c_bool(env[key]) if t == "bool" else c.c_uint64(env[key][0]))
            f = getattr(lib, name)
            f.restype = {None: None, "bool": c.c_bool}.get(gives) if gives in (None, "bool") else getattr(c, f"c_uint{BITS.get(gives, 32)}")
            v = f(*args)
            with os.fdopen(w, "wb") as out:
                pickle.dump(("gives", None if v is None else int(v), {k: bytes(x)[:len(memory[k])] for k, x in held.items()}), out)
        finally:
            os._exit(0)
    os.close(w)
    with os.fdopen(r, "rb") as f:
        said = f.read() if select.select([f], [], [], 2)[0] else None
    if said is None:
        os.kill(pid, signal.SIGKILL)
    os.waitpid(pid, 0)
    if said is None:
        return None
    return pickle.loads(said) if said else ("stops", None, None)


def functions(seed):
    r = random.Random(seed)
    top, _, texts = loops(seed)
    for k, text in enumerate(texts[:15]):
        yield f"loop{k}", "\n".join([*top, text]) + "\n"
    for k in range(15):
        yield f"lanes{k}", lanes(r, k) + "\n"


def too_long(*_):
    raise TimeoutError


def one(seed):
    bad, count = "", Counter()
    jobs = [(name, name, text) for name, text in functions(seed)] if seed >= 0 else [(n + x, n, (HERE / "fast.lsrr").read_text()) for n in ("find", "count", "blend", "total", "adds", "cells") for x in ("", "_fast")]
    signal.signal(signal.SIGALRM, too_long)
    for name, first, text in jobs:
        signal.setitimer(signal.ITIMER_REAL, 10)
        with tempfile.TemporaryDirectory() as d:
            path, lib = Path(d, "reads.lsrr"), Path(d, "lib.dylib")
            path.write_text(text)
            try:
                g = Program(path)
                if g.errors:
                    raise g.errors[0]
                program = code(g, [name])
                if g.errors:
                    raise g.errors[0]
            except (Wrong, Beyond) as e:
                count["not taken by R"] += 1
                if name.startswith("lanes"):
                    count[f"lanes: {getattr(e, 'what', e)}"[:120]] += 1
                continue
            try:
                f = module(compiled(program))("side_" + cid(name))
            except Beyond as e:
                count["refused"] += 1
                continue
            Path(d, "lib.c").write_text(program)
            sp.run(["clang", "-w", "-O0", "-shared", "-fno-strict-aliasing", "-I", str(HERE.parent), "-o", lib, Path(d, "lib.c")], check=True)
            native = c.CDLL(str(lib))
            p = Pair.__new__(Pair)
            p.g, p.luck, p.params, p.a, p.b = g, random.Random(seed), g.params(g.decls[name]), f, f
            gives = g.function(g.decls[name])["gives"]
            for _ in range(ROUNDS):
                try:
                    env, memory = p.input()
                except Beyond:
                    count["takes more than words"] += 1
                    break
                run, s = Run(f, {k: bytearray(v) for k, v in memory.items()}), State()
                s.env, s.block, how, turns = dict(env), f.first, "at", 0
                try:
                    while how == "at" and turns < 3000:
                        how, s, v = next(iter(run.go(s, f.heads)))
                        s.wrote, turns = {}, turns + 1
                except TimeoutError:
                    signal.setitimer(signal.ITIMER_REAL, 0)
                    count[f"  too slow: program {seed}, {name}"] += 1
                    break
                except Exception as e:                      # `same` takes every one of them for a no
                    count["refused on the way"] += 1
                    count["  " + type(e).__name__ * (not isinstance(e, Beyond)) + " " + re.sub(r"%\S+", "%", str(e))[:60]] += 1
                    break
                if how == "at":
                    count["too long"] += 1
                    continue
                want = natively(native, "side_" + cid(name), p.params, env, memory, gives)
                if want is None:                            # Clang has thrown out a long loop that does nothing
                    count[f"  long for the processor: program {seed}, {name}, {how}"] += 1
                    break
                got = how, None if v is None or how == "stops" else int(v) if isinstance(v, bool) else v[0], {k: bytes(x) for k, x in run.memory.items()} if how == "gives" else None
                count["runs"] += 1
                count["runs with lanes"] += name.startswith("lanes")
                count["stopped"] += how == "stops"
                if gives in ("i8", "i16", "i32", "i64") and how == "gives":
                    got = got[0], got[1] % (1 << BITS[gives]), got[2]
                if want != got:
                    where = "" if want[2] is None or got[2] is None else next((f" {k} at {i}" for k in want[2] for i in range(len(want[2][k])) if want[2][k][i] != got[2][k][i]), "")
                    bad += f"program {seed}, {name}: the processor {want[:2]}, ir.py {got[:2]}{where}, with { {k: x[0] for k, x in env.items() if isinstance(x, tuple) and isinstance(x[0], int)} }\n{text[text.index('pub fn ' + first):][:1500]}\n"
                    break
            count["functions"] += 1
    signal.setitimer(signal.ITIMER_REAL, 0)
    return bad, count


UNKNOWN = "any", "two halves", "0 or 1", "0 or the highest bit", "0 or all bits", "small"


def unknown(kind, n, w):
    """A number of this kind, and how to say what it is."""
    h, all_ = w // 2, (1 << w) - 1
    if kind == "any":
        return var(n, all_), lambda x: {n: x}
    if kind == "small":
        return var(n, 9), lambda x: {n: x % 10}
    if kind == "two halves":
        return add(var(n + "0", (1 << h) - 1), times(var(n + "1", (1 << h) - 1), 1 << h)), lambda x: {n + "0": x & (1 << h) - 1, n + "1": x >> h}
    k = {"0 or 1": 1, "0 or the highest bit": 1 << w - 1, "0 or all bits": all_}[kind]
    return times(bit(eq(var(n, 9))), k), lambda x: {n: x % 2}


def alone():
    """Each instruction by itself, on the numbers where something changes: 0, 1, the largest, the first with a sign ..."""
    ops, text, bad, count = [], [], "", Counter()
    for w in 8, 16, 32, 64:
        t, u = f"i{w}", 2 * w if w < 64 else 128
        ask = {**{f"icmp {how}": f"%c = icmp {how} {t} %a, %b\n  %x = zext i1 %c to {t}" for how in "eq ne ugt uge ult ule sgt sge slt sle".split()},
               **{op: f"%x = {op} {t} %a, %b" for op in "add sub mul and or xor".split()},
               **{f"{op} {k}": f"%x = {op} {t} %a, {k}" for op in ("shl", "lshr", "ashr") for k in (0, 1, 4, w // 2, w - 1)},
               **{f"{op} {k}": f"%x = {op} {t} %a, {k}" for op in ("udiv", "urem") for k in (1, 2, 16, 1 << w - 1)},
               **{op: f"%x = call {t} @llvm.{op}.{t}({t} %a, {t} %b)" for op in ("umin", "umax", "smin", "smax", "usub.sat", "uadd.sat")},
               **{f"{op} {part}": f"%p = call {{ {t}, i1 }} @llvm.{op}.with.overflow.{t}({t} %a, {t} %b)\n  %y = extractvalue {{ {t}, i1 }} %p, {k}\n  %x = {'zext i1' if k else 'add ' + t} %y{f' to {t}' if k else ', 0'}"
                  for op in ("uadd", "usub", "umul", "sadd", "ssub", "smul") for k, part in enumerate(("value", "over"))},
               **{f"{op} {f}": f"%x = call {t} @llvm.{op}.{t}({t} %a, i1 false)" for op in ("cttz", "ctlz") for f in ("",)}, "ctpop": f"%x = call {t} @llvm.ctpop.{t}({t} %a)",
               "select": f"%c = icmp ult {t} %a, %b\n  %x = select i1 %c, {t} %b, {t} %a",
               **{f"trunc {n}, {back}": f"%y = trunc {t} %a to i{n}\n  %x = {back} i{n} %y to {t}" for n in (1, 8, 16, 32) if n < w for back in ("zext", "sext")}}
        for name, body in ask.items():
            ops.append((name, w))
            text.append(f"define {t} @op{len(ops) - 1}({t} %a, {t} %b) {{\nentry:\n  {body}\n  ret {t} %x\n}}\n")
        text += [f"declare {t} @llvm.{op}.{t}({t}, {t})" for op in ("umin", "umax", "smin", "smax", "usub.sat", "uadd.sat")] + [f"declare {{ {t}, i1 }} @llvm.{op}.with.overflow.{t}({t}, {t})" for op in ("uadd", "usub", "umul", "sadd", "ssub", "smul")]
        text += [f"declare {t} @llvm.{op}.{t}({t}, i1)" for op in ("cttz", "ctlz")] + [f"declare {t} @llvm.ctpop.{t}({t})"]
    text = "\n".join(text)
    with tempfile.TemporaryDirectory() as d:
        Path(d, "ops.ll").write_text(text)
        sp.run(["clang", "-w", "-O0", "-shared", "-o", f"{d}/ops.dylib", f"{d}/ops.ll"], check=True)
        lib, get = c.CDLL(f"{d}/ops.dylib"), module(text)
        for k, (name, w) in enumerate(ops):
            try:
                f, native = get(f"op{k}"), getattr(lib, f"op{k}")
            except Beyond:
                count["instructions refused"] += 1
                continue
            native.restype, native.argtypes = getattr(c, f"c_uint{w}"), [getattr(c, f"c_uint{w}")] * 2
            edges = sorted({x % (1 << w) for x in (0, 1, 2, 3, 7, 8, 16, 100, -1, -2, -8, 1 << w - 1, (1 << w - 1) - 1, (1 << w - 1) + 1, 1 << w // 2, (1 << w // 2) - 1, -(1 << w // 2), 3 << w - 2, 0x5a5a5a5a5a5a5a5a)})
            refused = 0
            for a in edges:
                for b in edges:
                    s = State()
                    s.env, s.block = {"%a": num(a), "%b": num(b)}, f.first
                    try:
                        _, _, v = next(iter(Run(f, {}).go(s, f.heads)))
                    except Beyond:
                        refused += 1
                        continue
                    count["single instructions run"] += 1
                    if v != num(native(a, b)):
                        bad += f"{name} of {w} bits: {a}, {b} gives {native(a, b)}, and ir.py {v}\n"
            for kind in UNKNOWN:                            # the same with numbers that it does not know, and only then what they are
                (x, given), (y, given2) = unknown(kind, "a", w), unknown(kind, "b", w)
                s = State()
                s.env, s.block = {"%a": x, "%b": y}, f.first
                try:
                    _, _, v = next(iter(Run(f, {}).go(s, f.heads)))
                except Beyond:
                    count["instructions refused on unknown numbers"] += 1
                    continue
                for a in edges:
                    for b in edges:
                        real = Real({**given(a), **given2(b)}, {})
                        a2, b2 = real.number(x), real.number(y)
                        got, want = real.number(v), native(a2, b2)
                        count["single instructions run on unknown numbers"] += 1
                        if got != want:
                            bad += f"{name} of {w} bits, {kind}: {a2}, {b2} gives {want}, and ir.py {got}\n"
            count["instructions refused" if refused == len(edges) ** 2 else "instructions refused for some numbers" if refused else "instructions the same"] += 1
    return bad, count


def many(first, last, seconds=45, workers=8):
    """As many of them as there is time for."""
    count, bad, end = Counter(), "", time.time() + seconds
    with ProcessPoolExecutor(workers) as pool:
        asked = [pool.submit(one, k) for k in range(first, last)]
        for f in as_completed(asked):
            if time.time() > end:
                for g in asked:
                    g.cancel()
            if not f.cancelled():
                bad += f.result()[0]
                count += f.result()[1]
                count["programs"] += 1
    return bad, count


if __name__ == "__main__":
    args = [int(x) for x in sys.argv[1:]] or [-1, 7]
    bad, count = alone()
    more = many(*args)
    bad, count = bad + more[0], count + more[1]
    print(bad + "\n".join(f"{n:>8,} {what}" for what, n in count.most_common(30)))
    sys.exit(bool(bad))
