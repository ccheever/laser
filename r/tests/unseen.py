"""Random functions that say something about what other functions give. What the prover shows must never fail in a run: unseen.py SEED FUNCTIONS [TOOL]

The prover first asks without looking into what is called (unseen.py), so here most asserts are about calls with arguments that are the same, or nearly."""
import os, random, re, subprocess as sp, sys, tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
HEAD = """record Pair:
	x, y: u16
	on, off: bool
	_: u16
sum Way: Up, Down, Left
fn total(v: u8[]) -> u32:
	var s = 0
	for x in v: s +%= u32(x)
	return s
fn first(v: u8[]) -> u32: return u32(v[0]) if v.len > 0 else 256
fn last_of(v: u8[], k: u32) -> u32: return u32(v[k]) if k < v.len else 256
fn many(v: u8[]) -> u32: return v.len
fn mixed(r: Pair, k: u8) -> u32: return u32(r.x) *% 31 +% u32(k) if r.on else u32(r.y)
fn turned(r: Pair) -> Pair: return Pair(x: r.y, y: r.x, on: r.off, off: r.on)
fn both(v, w: u8[]) -> bool: return v.len == w.len and first(v) == first(w)
fn way(k: u8) -> Way: return Way.Up if k < 9 else Way.Down if k & 1 == 0 else Way.Left
fn steps(w: Way, k: u8) -> u32: return u32(k) if w == Way.Up else 7
fn set_first(edit v: u8[], k: u8):
	gives v.len == 0 or v[0] == k
	gives each x, i in v: i == 0 or x == old(v)[i]
	if v.len > 0: v[0] = k
fn fill(edit v, edit w: u8[], k: u8):
	needs v.len == w.len
	gives v == w
	for x, i in v:
		keep each y, m in v[0..<i]: y == k and w[m] == k
		v[i] = k
		w[i] = k
"""


def function(r, name):
    arrays, words, pairs = ["v", "w", "u"], ["a", "b", "7"], ["p", "q"]
    piece = lambda: r.choice(arrays) + r.choice(["", "", "", "", "[0..<2]", "[1..<3]"])
    way = lambda: f"way({r.choice(words)})"

    def call(like=None):
        """A call, or the same one with perhaps one other argument."""
        f, args = like or r.choice([("total", "A"), ("first", "A"), ("last_of", "AI"), ("many", "A"), ("mixed", "PW"), ("turned", "P"), ("both", "AA"), ("way", "W"), ("steps", "YW")]), None
        make = {"A": piece, "I": lambda: r.choice(["0", "1", "u32(a)"]), "P": lambda: r.choice([*pairs, *pairs, "turned(p)", "turned(q)"]), "W": lambda: r.choice(words), "Y": way}
        if isinstance(f[1], list):
            args = [x if r.random() < 0.6 else make[k](*()) for x, k in zip(f[1], f[2])]
            return f[0], args, f[2]
        return f[0], [make[k]() for k in f[1]], f[1]
    say = lambda c: f"{c[0]}({', '.join(c[1])})"
    needs = r.sample(["v == w", "w == u", "p == q", "a == b", "v[0..<2] == w[0..<2]", "total(v) == total(w)", "each x, i in v: x == w[i]", "p.x == q.x and p.on == q.on", "both(v, u)"], r.randrange(1, 4))
    L = [f"fn {name}(edit v, edit w: u8[], u: u8[], a, b: u8, p, q: Pair):", "	needs v.len == 4 and w.len == 4 and u.len == 4", *(f"	needs {x}" for x in needs)]
    held = []
    if r.random() < 0.3:                                    # a loop with a few turns: what comes later in it is seen by what stands before
        x, k = r.choice(["v", "w"]), r.randrange(1, 4)
        L += [f"	var c = {r.choice([0, 0, 1])}", f"	for i in 0..<{r.randrange(2, 5)}:", f"		assert c < {k + 1} or first({x}) == last_of({x}, {r.randrange(2)})",
              f"		c += {r.choice([0, 1, 1])}", f"		{x}[{r.randrange(4)}] = {r.choice(['a', 'b', f'{x}[1]'])}"]
    for i in range(r.randrange(1, 5)):
        kind = r.randrange(7)
        if kind == 0:
            L.append(f"	set_first(edit {r.choice('vw')}, {r.choice(words)})")
        elif kind == 1:
            L.append(f"	fill(edit v, edit w, {r.choice(words)})")
        elif kind == 2:
            L.append(f"	{r.choice('vw')}[{r.randrange(4)}] = {r.choice(['a', 'b', 'v[1]', 'w[1]'])}")
        elif kind == 3:
            c = call()
            held.append((f"k{i}", c))
            L.append(f"	let k{i} = {say(c)}")
        else:
            c = call()
            c2 = call(c) if not held or r.random() < 0.5 else None
            if c2 is None:
                n, c = r.choice(held)
                L.append(f"	assert {n} == {say(call(c) if r.random() < 0.5 else c)}")
            else:
                L.append(f"	assert {say(c)} == {say(c2)}" if r.random() < 0.8 else f"	if {say(c)} == {say(c2)}: assert {say(c2)} == {say(call(c2))}")
    law = f"""law l_{name}(v0, w0, u0: u8[4], a, b0: u8, p, q0: Pair, how: u32):
	var v = v0
	var w = v0 if how & 1 == 0 else w0
	var u = v0 if how & 2 == 0 else u0
	if how & 1 == 0 and how & 32 != 0: w[how >> 8 & 3] = w0[0]
	if how & 2 == 0 and how & 64 != 0: u[how >> 10 & 3] = u0[0]
	let b = a if how & 4 == 0 else b0
	var q = p if how & 8 == 0 else q0
	if how & 24 == 16: q.y = q0.y
	if not ({' and '.join(f'({x})' for x in needs if not x.startswith('each')) or 'true'}): return
	{'if v != w: return' if any(x.startswith('each') for x in needs) else 'pass'}
	{name}(edit v, edit w, u, a, b, p, q)"""
    return "\n".join(L), law


def main():
    seed, n = int(sys.argv[1]), int(sys.argv[2])
    tool = sys.argv[3] if len(sys.argv) > 3 else HERE.parent / "laser.py"
    r = random.Random(seed)
    parts = [function(r, f"t{i}") for i in range(n)]
    with tempfile.TemporaryDirectory() as d:
        Path(d, "f.lsrr").write_text(HEAD + "\n".join(x for x, _ in parts) + "\n")
        Path(d, "g.lsrr").write_text("use f\n" + "\n".join(x for _, x in parts) + "\n")
        env = {**os.environ, "LASER_CACHE": str(Path(d, "kept"))}
        run = lambda *a: sp.run([sys.executable, "-B", str(tool), *a], cwd=d, capture_output=True, text=True, env=env)
        p, a = run("stops", "f.lsrr", "--seconds", "10"), run("ask", "g.lsrr", "--seconds", "0.4")
        out, ran = p.stdout + p.stderr, a.stdout + a.stderr
        may = set(re.findall(r"^f\.lsrr:\d+ (t\d+): ", out, re.M))
        broken = {m[1]: m[2] for m in re.finditer(r"^l_(t\d+): (?!not found|always)(.*)", ran, re.M)}
        if "functions fail no" not in out or not broken and n > 20 or "mistake in the tool" in out:
            print("it doesn't run:", out[-1500:], ran[-1500:])
            return 1
        false = sorted(set(broken) - may)
        for x in false:
            print(f"SHOWN, BUT IT FAILS: {x}: {broken[x]}\n{dict((f't{i}', y) for i, (y, _) in enumerate(parts))[x]}")
        print(f"{n} functions: {n - len([x for x in may if x[0] == 't'])} shown, {len(broken)} fail in a run, {len(may - set(broken))} neither, {len(false)} shown and wrong")
        return bool(false)


if __name__ == "__main__":
    sys.exit(main())
