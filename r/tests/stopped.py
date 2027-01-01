"""What JavaScript finds in a typed array after a stop: all that was written before it, and nothing else. python3 -B tests/stopped.py [SEED PROGRAMS WORKERS]

Each program has 24 loops, in different ways of writing, with blocks and without. Each is called with arrays that make it stop in some turn, or in none, and a plain model in Python says what is there then.
A loop with blocks once forgot a sum that lay in the caller's array. Nobody sees that in a program that ends with its first stop, but JavaScript goes on."""
import json
import random
import subprocess as sp
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
JS = {"u8": "Uint8Array", "u16": "Uint16Array", "u32": "Uint32Array", "u64": "BigUint64Array", "i32": "Int32Array", "i64": "BigInt64Array"}
EACH, CALLS = 24, 30
ASK = """import * as M from './m.mjs'
import fs from 'node:fs'
const T = { Uint8Array, Uint16Array, Uint32Array, Int32Array, BigUint64Array, BigInt64Array }, out = []
for (const [i, t, xs, os] of JSON.parse(fs.readFileSync('calls.json'))) {
  const as = t.startsWith('Big') ? BigInt : Number, a = T[t].from(xs, as), o = T[t].from(os, as)
  let stops = false
  try { M['f' + i](a, o) } catch (e) { if (!/^stopped/.test(e.message)) throw e; stops = true }
  out.push([stops, Array.from(o, String), Array.from(a, String).join() === xs.join()])
}
fs.writeFileSync('said.json', JSON.stringify(out))
"""


class Stop(Exception):
    pass


def low(t): return -(1 << int(t[1:]) - 1) if t[0] == "i" else 0


def top(t): return (1 << int(t[1:]) - (t[0] == "i")) - 1


def fit(t, x):
    if not low(t) <= x <= top(t):
        raise Stop
    return x


def cut(t, x): return (x - low(t)) % (1 << int(t[1:])) + low(t)


class Array(list):
    def __getitem__(self, i):
        if isinstance(i, int) and i >= len(self):
            raise Stop
        return super().__getitem__(i)

    def __setitem__(self, i, v):
        if i >= len(self):
            raise Stop
        super().__setitem__(i, v)


# The step of a loop, and the same in Python: `o` is the array that changes, `x` is `xs[i]`, `k` a fixed place and `t` the type of all of them.
def less(o, xs, i, x, k, t):
    if x > 9:
        o[k] = fit(t, o[k] + 1)


def sure(o, xs, i, x, k, t):
    o[i] = x
    if x == 77:
        raise Stop


STEPS = {
    "out[K] += x": lambda o, xs, i, x, k, t: o.__setitem__(k, fit(t, o[k] + x)),
    "out[K] +%= x": lambda o, xs, i, x, k, t: o.__setitem__(k, cut(t, o[k] + x)),
    "out[K] = max(out[K], x)": lambda o, xs, i, x, k, t: o.__setitem__(k, max(o[k], x)),
    "if x > 9: out[K] += 1": less,
    "out[i] = x + 7": lambda o, xs, i, x, k, t: o.__setitem__(i, fit(t, x + 7)),
    "out[i] = x * 3": lambda o, xs, i, x, k, t: o.__setitem__(i, fit(t, x * 3)),
    "out[i] += x": lambda o, xs, i, x, k, t: o.__setitem__(i, fit(t, o[i] + x)),
    "out[i] -= x": lambda o, xs, i, x, k, t: o.__setitem__(i, fit(t, o[i] - x)),
    "out[i] = xs[i + 3]": lambda o, xs, i, x, k, t: o.__setitem__(i, xs[i + 3]),
    "out[u32(x & 63)] += 1": lambda o, xs, i, x, k, t: o.__setitem__(x & 63, fit(t, o[x & 63] + 1)),
    "out[i * 2] = x\nout[i * 2 + 1] = x ^ 1": lambda o, xs, i, x, k, t: (o.__setitem__(i * 2, x), o.__setitem__(i * 2 + 1, x ^ 1)),
    "out[i] = x\nout[K] = x ^ 1": lambda o, xs, i, x, k, t: (o.__setitem__(i, x), o.__setitem__(k, x ^ 1)),
    "out[i] = x\nassert x != 77": sure,
}


def written(r, name, step, t):
    k, size = r.choice((0, 0, 1, 5)), r.choice((8, 16, 32, 64))
    lines = lambda deep, text: "".join("\t" * deep + x + "\n" for x in text.replace("K", str(k)).split("\n"))
    head, fast = f"(xs: {t}[], edit out: {t}[]):\n", f"fast g{name} {size}: pass\n" * (r.random() < .6)
    ways = ["here", "here", "each", "while", "rows", "called", "called"] + ["lent"] * 6 * ("K" in step and "out[i" not in step)
    way = r.choice(ways)
    if way == "each":
        return k, False, f"pub fn {name}{head}\tvar i = 0\n\tfor x in xs:\n{lines(2, step)}\t\ti += 1\n"
    if way == "while":
        return k, False, f"pub fn {name}{head}\tvar i = 0\n\twhile i < xs.len:\n\t\tlet x = xs[i]\n{lines(2, step)}\t\ti += 1\n"
    if way == "rows":
        return k, False, f"pub fn {name}{head}\tfor row in 0..<xs.len / 5 + 1:\n\t\tfor col in 0..<5:\n\t\t\tlet i = row * 5 + col\n\t\t\tif i >= xs.len: return\n\t\t\tlet x = xs[i]\n{lines(3, step)}"
    if way == "lent":                                       # one element, which the loop has as a word
        return k, True, (f"fn g{name}(xs: {t}[], edit one: {t}):\n\tfor i in 0..<xs.len:\n\t\tlet x = xs[i]\n{lines(2, step.replace('out[K]', 'one'))}{fast}pub fn {name}{head}\tg{name}(xs, edit out[{k}])\n")
    loop = f"\tfor i in 0..<xs.len:\n\t\tlet x = xs[i]\n{lines(2, step)}"
    return k, False, f"fn g{name}{head}{loop}{fast}pub fn {name}{head}\tg{name}(xs, edit out)\n" if way == "called" else f"pub fn {name}{head}{loop}"


def arrays(r, t):
    n = r.choice((0, 1, 5, 17, 40, 70, 100, 200, r.randrange(300)))
    m = r.choice((n, n, n, n * 2, n * 2 + 6, max(0, n - 1), n // 2, 7, 64, r.randrange(300)))
    most = r.choice((60, 100))
    xs, out = [r.randrange(most) for _ in range(n)], [r.randrange(200 if t != "u8" else 90) for _ in range(m)]
    for _ in range(r.choice((0, 1, 1, 2)) if n else 0):     # here it stops, or goes round
        xs[r.randrange(n)] = r.choice((top(t), top(t) - 3, low(t), top(t) // 2, 77, 63, 100))
    if m and r.random() < .3:
        out[r.randrange(m)] = r.choice((top(t), low(t), 0))
    return xs, out


def program(seed):
    r, text, fns = random.Random(seed), "", []
    for i in range(EACH):
        t, step = r.choice(list(JS)), r.choice(list(STEPS))
        *how, body = written(r, f"f{i}", step, t)
        text += body
        fns.append((t, step, *how))
    with tempfile.TemporaryDirectory() as d:
        Path(d, "m.lsr").write_text(text)
        done = sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", "m.lsr", "--wasm", "."], cwd=d, capture_output=True, text=True)
        if done.returncode:
            return 0, [f"program {seed} isn't built: {(done.stdout + done.stderr).strip()[-600:]}"]
        calls, want = [], []
        for i, (t, step, k, lent) in enumerate(fns):
            for _ in range(CALLS):
                xs, out = arrays(r, t)
                calls.append([i, JS[t], [str(x) for x in xs], [str(x) for x in out]])
                xs, o, stops = Array(xs), Array(out), False
                try:
                    if lent:
                        o[k]                                # it has to be there before the first turn
                    for j, x in enumerate(xs):
                        STEPS[step](o, xs, j, x, k, t)
                except Stop:
                    stops = True
                want.append([stops, [str(x) for x in o], True])
        Path(d, "calls.json").write_text(json.dumps(calls))
        Path(d, "ask.mjs").write_text(ASK)
        done = sp.run(["node", "ask.mjs"], cwd=d, capture_output=True, text=True)
        if done.returncode:
            return 0, [f"program {seed}: {done.stderr[-600:]}"]
        got = json.loads(Path(d, "said.json").read_text())
    bad = {}
    for (i, *_), a, b in zip(calls, want, got):
        if a != b:
            where = [f"[{j}] is {y} and not {x}" for j, (x, y) in enumerate(zip(a[1], b[1])) if x != y]
            bad.setdefault(i, f"program {seed}, f{i} {fns[i][:3]}: it {'stops' if b[0] else 'ends'}, and {'should stop' if a[0] else 'should end'}. {', '.join(where[:3])}\n{text.split(f'f{i}(')[-1][:300]}")
    return sum(a[0] for a in want), list(bad.values())


def main():
    seed, count, workers = [int(x) for x in sys.argv[1:4]] + [1, 16, 4][len(sys.argv) - 1:]
    with ThreadPoolExecutor(workers) as pool:
        got = list(pool.map(program, range(seed, seed + count)))
    bad = [x for _, xs in got for x in xs]
    if bad and all("needs a clang" in x for x in bad):
        print("no Clang for WebAssembly")
        return 0
    print("\n".join(bad[:6]))
    print(f"{count * EACH:,} loops, {sum(n for n, _ in got):,} calls that stop, {len(bad)} complaints")
    return bool(bad) or not sum(n for n, _ in got)


if __name__ == "__main__":
    sys.exit(main())
