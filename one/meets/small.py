"""Small programs in many ways of writing: does a cut question ever say something else than the whole one?

    python3 -B one/meets/small.py SEED MANY PROCESSES [--cut OTHER_CUT.py] [--show]

Each is one function: up to three steps on records, sums, arrays and lists, and then a comparison of whole values. Everything that is named in it is the same everywhere, so two values can
differ only in `size` or `side`, which nobody names. If the whole question refutes the comparison and the cut one shows it, the cut has thrown away something that is read."""
import importlib.util
import os
import random
import sys
import tempfile
import zlib
from collections import Counter
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

os.environ.setdefault("LASER_CACHE", tempfile.mkdtemp())    # no answer that is known already
HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[1] / "r")]
HEAD = """record Item: kind, size: u32
record Three: kind, size, more: u32
sum Kind: New(side: u32), Now(item: Item), Off
record Box:
	item: Item
	kind: Kind
	two: Item[2]
	kinds: Kind[2]
	n: u32
record Shelf:
	list: Item[+]
	kinds: Kind[+]
	box: Box
	last: Item
	three: Three
	n: u32
fn is_new(k: Kind) -> bool:
	match k:
		New(_): return true
		_: return false
fn stir(edit o: Item):
	gives o.kind == old(o.kind)
	for i in 0..<3: o.size = i
fn stir_kind(edit o: Kind):
	gives is_new(o)
	for i in 0..<3: o = Kind.New(side: i)
	if not is_new(o): o = Kind.New(side: 1)
fn stir_all(edit xs: Item[]):
	gives each x, i in xs: x.kind == old(xs)[i].kind
	for i in 0..<xs.len: xs[i].size = 5
fn made(n: u32) -> Item:
	gives result.kind == 7
	var o = Item(kind: 7, size: 0)
	for i in 0..<n % 9: o.size = i
	return o
fn price(item: Item) -> u32:
	var n: u32 = 0
	for i in 0..<item.size % 100: n +%= i
	return n
fn put(edit o: Item, x: Item): o = x
fn put_kind(edit o: Kind, x: Kind): o = x
fn alike_items(a, b: Item) -> bool: return a == b
fn same_any(a, b: T) -> bool: return a == b
fn first(xs: Item[]) -> Item:
	needs xs.len > 0
	return xs[0]
"""
FACTS = """	needs xs.len > 1 and s.list.len > 1 and s.list.len < 1000 and s.kinds.len > 1 and i < 2
	needs a.kind == 7 and b.kind == 7 and s.last.kind == 7 and s.box.item.kind == 7 and c.item.kind == 7 and c.n == s.box.n
	needs s.box.two[0].kind == 7 and s.box.two[1].kind == 7 and c.two[0].kind == 7 and c.two[1].kind == 7
	needs is_new(k) and is_new(m) and is_new(s.box.kind) and is_new(c.kind) and is_new(s.kinds[0]) and is_new(s.kinds[1])
	needs s.three.kind == t.kind and s.three.more == t.more
	needs each x in xs: x.kind == 7
	needs each x in s.list: x.kind == 7
"""
ITEMS = ["a", "s.last", "s.box.item", "xs[0]", "xs[1]", "xs[i]", "s.list[0]", "s.list[i]", "s.box.two[0]", "s.box.two[i]"]
KINDS = ["k", "s.box.kind", "s.kinds[0]", "s.kinds[i]"]


def program(rnd):
    item, kind = lambda: rnd.choice(ITEMS), lambda: rnd.choice(KINDS)
    items, kinds = lambda: rnd.choice([*ITEMS, "b", "c.item", "c.two[i]", "made(i)", "first(xs)"]), lambda: rnd.choice([*KINDS, "m", "c.kind"])
    L, gives, names = [], "", iter(range(99))
    old, was = [], item()
    if rnd.random() < .4:
        old = [f"let was = {was}"]
    if rnd.random() < .2:
        old.append(f"let was_kind = {(was_kind := kind())}")
    step = {
        "copy": lambda: [f"{item()} = {items()}"], "named": lambda: [f"{item()}.kind = 7"], "wall": lambda: [f"stir(edit {item()})"], "into": lambda: [f"put(edit {item()}, {items()})"],
        "swap": lambda: [f"let t{(n := next(names))} = {(p := item())}", f"{p} = {(q := item())}", f"{q} = t{n}"], "add": lambda: [f"s.list.add({items()})"],
        "all": lambda: ["stir_all(edit xs)"], "each": lambda: [f"for edit x in xs: x = {rnd.choice(['b', 'c.item', 'made(1)'])}"], "each named": lambda: ["for edit x in xs: x.kind = 7"],
        "count": lambda: [f"for n in 0..<xs.len: xs[n] = {rnd.choice(['b', 'c.item'])}"], "loan": lambda: [f"edit p{(n := next(names))} = {item()}", f"p{n} = {rnd.choice(['b', 'c.item'])}"],
        "kind": lambda: [f"{kind()} = {kinds()}"], "kind wall": lambda: [f"stir_kind(edit {kind()})"], "kind into": lambda: [f"put_kind(edit {kind()}, {kinds()})"],
        "box": lambda: ["s.box = c"], "two": lambda: ["s.box.two = c.two"], "three": lambda: ["s.three = t"], "if": lambda: [f"if s.n > 5: {item()} = {items()}"],
        "while": lambda: ["var n: u32 = 0", "while n < xs.len:", f"\txs[n] = {rnd.choice(['b', 'c.item'])}", "\tn += 1"]}
    used = [rnd.choice(list(step)) for _ in range(rnd.randrange(4))]
    for x in used:
        L += step[x]()
    ends = {
        "==": lambda: [f"return {item()} == {items()}"], "kinds": lambda: [f"return {kind()} == {kinds()}"], "into": lambda: [f"return alike_items({item()}, {items()})"], "price": lambda: [f"return price({item()}) == price({items()})"],
        "any": lambda: [f"return same_any({item()}, {items()})"], "any kind": lambda: [f"return same_any({kind()}, {kinds()})"], "two": lambda: ["return s.box.two == c.two"], "box": lambda: ["return s.box == c"],
        "bytes": lambda: ["read x = s.three as u8[12]", "read y = t as u8[12]", f"return x[{rnd.randrange(12)}] == y[{rnd.randrange(4, 8)}]"], "words": lambda: ["read x = s.three as u32[3]", "read y = t as u32[3]", "return x[1] == y[1]"],
        "item bytes": lambda: [f"read x = {item()} as u8[8]", f"read y = {rnd.choice(['b', 'c.item'])} as u8[8]", "return x[5] == y[5]"], "three": lambda: ["return s.three == t"],
        "case": lambda: [f"match {rnd.choice(['c.kinds[0]', 'c.kinds[i]'])}:", "\tNow(x): return x.kind != 7 or x == b", "\t_: return true"], "lists": lambda: ["return xs[0..<2] == s.list[0..<2]"]}
    if any(x.startswith("let was =") for x in old):
        ends["was"] = lambda: [f"return {was} == was"]
    if any(x.startswith("let was_kind") for x in old):
        ends["was kind"] = lambda: [f"return {was_kind} == was_kind"]
    end = rnd.choice([*ends, *["was", "was kind"] * 2])
    if end not in ends:
        end = "=="
    if rnd.random() < .15:
        gives, end = rnd.choice(["\tgives each x, n in xs: x == old(xs)[n]\n", "\tgives s.last == old(s.last)\n", "\tgives s.box == old(s.box)\n", "\tgives xs[0] == old(xs)[0]\n", "\tgives k == old(k)\n", "\tgives s.list[0] == old(s.list)[0]\n"]), "fact"
        ends["fact"] = lambda: ["return true"]
    return HEAD + "fn asked(edit s: Shelf, edit xs: Item[], edit a: Item, b: Item, edit k: Kind, m: Kind, c: Box, t: Three, i: u32) -> bool:\n" + FACTS + (gives or "\tgives result\n") + "".join(f"\t{l}\n" for l in old + L + ends[end]()), (*used, end)


def one(job):
    seed, way = job
    import laser
    import stops
    from question import prelude
    from questions import questions
    spec = importlib.util.spec_from_file_location("tried", way)
    tried = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(tried)
    text, how = program(random.Random(seed))
    with tempfile.TemporaryDirectory() as d:
        (Path(d) / "small.lsr").write_text(text)
        try:
            t = zlib.decompress(questions(Path(d) / "small.lsr", 1)["asked"]).decode()
        except SystemExit as e:
            return seed, how, text, None, str(e)

    def ask(t):
        x = stops.answer(laser.CBMC, prelude() + t, 10)
        return (sorted(map(tuple, x["open"])), bool(x.get("late"))) if isinstance(x, dict) else (x, False)
    return seed, how, text, ask(t), ask(tried.cut(t))


if __name__ == "__main__":
    start, many = int(sys.argv[1]), int(sys.argv[2])
    way = sys.argv[sys.argv.index("--cut") + 1] if "--cut" in sys.argv else str(HERE / "cut.py")
    got, refused, bad, steps = Counter(), Counter(), [], Counter()
    with ProcessPoolExecutor(int(sys.argv[3])) as pool:
        for seed, how, text, whole, cut in pool.map(one, [(s, way) for s in range(start, start + many)], chunksize=4):
            if whole is None:
                refused[cut.split(": ", 1)[-1][:90]] += 1
                continue
            got["asked"] += 1
            got["the whole question refutes it"] += bool(whole[0])
            got["no answer in time"] += whole[0] is None and cut[0] is None
            steps.update(set(how))
            if whole[0] != cut[0]:
                late = whole[1] or cut[1] or not isinstance(whole[0], list) or cut[0] is None
                kind = "one ran out of time" if late else "the prover refused the cut one" if isinstance(cut[0], str) else "SHOWN ALTHOUGH IT IS WRONG" if set(whole[0]) - set(cut[0]) else "open only if cut"
                got[kind] += 1
                bad.append((seed, kind, how, whole, cut, text.split("\tgives ")[-1]))
    print(dict(got), "refused by the compiler", sum(refused.values()))
    for seed, kind, how, whole, cut, text in bad[:12 if "--show" in sys.argv else 4]:
        print(f"-- {seed} {kind} {how}\n   whole {whole}\n   cut {str(cut)[:200]}\n" + (text if "--show" in sys.argv else ""))
    if "--show" in sys.argv:
        print(refused.most_common(8), "\n", steps.most_common())
    sys.exit(any(k == "SHOWN ALTHOUGH IT IS WRONG" for _, k, *_ in bad))
