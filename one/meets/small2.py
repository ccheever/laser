"""Small programs once more, with other shapes. Opus 5.6 wrote this one when it attacked the cutter on 31 December 2026.

    python3 -B one/meets/small2.py SEED SECONDS THREADS [--cut OTHER_CUT.py] [--show]

`small.py` has steps on records, sums, arrays and lists. This one adds writes through a view, `change` blocks, functions that are given whole records, recursion, results that may fail, folds,
generics, lists that lose elements, a match that names one part, facts of a record, and arrays in arrays. Now one field is named in it and now another."""
import importlib.util
import os
import random
import re
import sys
import tempfile
import time
import zlib
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

os.environ.setdefault("LASER_CACHE", tempfile.mkdtemp())    # no answer that is known already
HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[1] / "r")]
sys.setrecursionlimit(20000)
import laser  # noqa: E402
import stops  # noqa: E402
from guess import with_  # noqa: E402
from question import prelude  # noqa: E402
from questions import questions  # noqa: E402

HEAD = """record Item: kind, size, tag: u32
record Pair[T]: one, two: T
record Node:
	item: Item
	next: u32
sum Kind: New(side: u32), Now(item: Item), Both(a: Item, b: Item), Off
sum No: Full, Empty
record Doc:
	nodes: Node[+]
	last: Item
	most: u32
	each x, i in nodes: x.next <= i
record World:
	doc: Doc
	other: Doc
	list: Item[+]
	kind: Kind
	pair: Pair[Item]
	grid: Item[2][2]
	turn, seen: u32
fn is_now(k: Kind) -> bool:
	match k:
		Now(_): return true
		_: return false
fn stir(edit o: Item):
	gives o.kind == old(o.kind)
	for i in 0..<3: o.size = i
fn stir_tag(edit o: Item):
	gives o.kind == old(o.kind) and o.size == old(o.size)
	for i in 0..<3: o.tag = i
fn stir_world(edit w: World):
	gives w.turn == old(w.turn)
	for i in 0..<3: w.pair.one.size = i
fn stir_world_kind(edit w: World):
	gives w.turn == old(w.turn) and w.pair == old(w.pair)
	for i in 0..<3: w.kind = Kind.New(side: i)
fn stir_doc(edit d: Doc):
	gives d.nodes.len == old(d.nodes.len) and d.last.kind == old(d.last.kind)
	for i in 0..<3: d.last.tag = i
fn stir_nodes(edit d: Doc):
	gives d.nodes.len == old(d.nodes.len)
	for edit x in d.nodes: x.item.size = 4
fn deep(edit o: Item, left: u32):
	needs left <= 1000
	gives o.kind == old(o.kind)
	if left > 0:
		o.tag = left
		deep(edit o, left - 1)
fn pick(a: Item, n: u32) -> Item or No:
	if n > 5: return No.Full
	return a
fn swapped(p: Pair[T]) -> Pair[T]: return Pair(one: p.two, two: p.one)
fn put_any(edit o: T, x: T): o = x
fn same_any(a, b: T) -> bool: return a == b
fn size_of(a: Item) -> u32: return a.size
fn tag_of(a: Item) -> u32: return a.tag
fn sizes(xs: Item[]) -> u32:
	var n: u32 = 0
	for x in xs: n +%= x.size
	return n
fn tags(xs: Node[]) -> u32:
	var n: u32 = 0
	for x in xs: n ^= x.item.tag
	return n
fn price(a: Item, k: u32) -> u32:
	var n: u32 = k
	for i in 0..<a.tag % 100: n +%= i
	return n
fn made(n: u32) -> Item:
	gives result.kind == 7
	var o = Item(kind: 7, size: 0, tag: 0)
	for i in 0..<n % 9: o.size = i
	return o
"""
FACTS = """	needs xs.len > 1 and w.list.len > 1 and w.list.len < 100 and w.doc.nodes.len > 1 and w.doc.nodes.len < 100 and w.other.nodes.len > 1 and i < 2 and j < 2
	needs a.kind == 7 and b.kind == 7 and p.one.kind == 7 and p.two.kind == 7 and w.pair.one.kind == 7 and w.pair.two.kind == 7 and w.doc.last.kind == 7 and w.other.last.kind == 7
	needs is_now(k) and is_now(w.kind)
"""
MORE = ["	needs a.size == b.size and p.one.size == b.size and w.pair.one.size == b.size\n", "	needs w.doc.last.size == a.size and w.doc.last.tag == a.tag\n", "	needs each x in xs: x.kind == 7\n", "	needs each x in w.list: x.kind == 7 and x.size == a.size\n",
        "	needs w.grid[0][0].kind == 7 and w.grid[i][j].kind == 7\n", "	needs w.doc.nodes[0].item.kind == 7 and w.doc.nodes[1].item.kind == 7 and w.doc.nodes[0].next == w.doc.nodes[1].next\n", "	needs tag_of(a) == tag_of(b)\n"]
PLACES = ["a", "w.pair.one", "w.pair.two", "w.doc.last", "w.other.last", "xs[0]", "xs[i]", "w.list[0]", "w.list[i]", "w.grid[0][1]", "w.grid[i][j]", "w.doc.nodes[0].item", "w.doc.nodes[i].item", "w.other.nodes[i].item"]
EXACT = ["a", "w.pair.one", "w.pair.two", "w.doc.last", "w.other.last", "w.grid[0][1]", "w.grid[i][j]"]


def program(rnd):
    place, exact = lambda: rnd.choice(PLACES), lambda: rnd.choice(EXACT)
    value = lambda: rnd.choice([*PLACES, "b", "b", "p.one", "p.two", "made(i)", "swapped(p).one"])
    fresh = iter(range(99))
    field = lambda: rnd.choice(["kind", "size", "tag"])

    def view():
        n, t = next(fresh), rnd.choice([("u32[3]", rnd.randrange(3)), ("u8[12]", rnd.randrange(12)), ("Item", None)])
        x, y = rnd.choice([place, exact])(), value().replace("made(i)", "b").replace("swapped(p).one", "b")
        if t[1] is None: return [f"edit v{n} = {x} as u32[3]", f"v{n}[{rnd.randrange(3)}] = i"]
        return [f"edit v{n} = {x} as {t[0]}", f"read q{n} = {rnd.choice(['b', 'p.one', 'p'])} as {t[0]}".replace("= p as u32[3]", "= p as u32[6]").replace("= p as u8[12]", "= p as u8[24]"), f"v{n}[{t[1]}] = q{n}[{t[1]}]"]

    def torn():
        d = rnd.choice(["w.doc", "w.other"])
        return [f"edit d{(n := next(fresh))} = {d}", f"change d{n}:", f"\td{n}.nodes[i].item = {rnd.choice(['b', 'p.one', 'p.two'])}", rnd.choice([f"\td{n}.nodes[i].next = 0", f"\td{n}.last = b", "\tpass"])]
    step = {
        "copy": lambda: [f"{place()} = {value()}"], "field": lambda: [f"{place()}.{field()} = 7"], "field from": lambda: [f"{place()}.{(f := field())} = {rnd.choice(['b', 'p.one'])}.{f}"],
        "wall": lambda: [f"{rnd.choice(['stir', 'stir_tag'])}(edit {place()})"], "world": lambda: [f"{rnd.choice(['stir_world', 'stir_world_kind'])}(edit w)"], "doc": lambda: [f"{rnd.choice(['stir_doc', 'stir_nodes'])}(edit w.{rnd.choice(['doc', 'other'])})"],
        "deep": lambda: [f"deep(edit {place()}, {rnd.choice(['i', '3'])})"], "view": view, "torn": torn, "any": lambda: [f"put_any(edit {place()}, {value()})"], "pair": lambda: ["w.pair = " + rnd.choice(["p", "swapped(p)", "swapped(w.pair)"])],
        "pick": lambda: [f"let y{(n := next(fresh))} = pick({value()}, w.turn) else: return true", f"{place()} = y{n}"], "pop": lambda: [f"let z{(n := next(fresh))} = w.list.pop()", f"{exact()} = z{n}"], "add": lambda: [f"w.list.add({value()})"],
        "remove": lambda: ["let _ = w.list.remove(0)"], "cut": lambda: ["w.list.cut(1)"], "all": lambda: ["w.list.add_all(xs[0..<1])"], "row": lambda: ["w.grid[0] = w.grid[1]"], "grid": lambda: ["w.grid[i][j] = w.grid[j][i]"],
        "kind": lambda: [f"w.kind = {rnd.choice(['k', 'Kind.Now(item: b)', 'Kind.New(side: i)', 'Kind.Both(a: a, b: b)'])}"], "match": lambda: ["match w.kind:", f"\tNow(x): {place()} = x", "\t_: pass"], "take": lambda: ["var gone = take(edit w.doc)", "w.doc = take(edit w.other)", "w.other = take(edit gone)"],
        "loop": lambda: [f"for n in 0..<i: {place()} = {rnd.choice(['b', 'p.one'])}"], "loop field": lambda: [f"for n in 0..<w.turn: {place()}.{field()} = n"], "each": lambda: [f"for edit x in {rnd.choice(['xs', 'w.list'])}: x{rnd.choice(['', '.tag', '.size'])} = b"], "if": lambda: [f"if w.seen > 5: {place()} = {value()}"],
        "node": lambda: ["w.doc.nodes.add(Node(item: b, next: 0))"], "clear": lambda: [f"clear(edit {exact()})"], "named": lambda: ["w.turn +%= 1"], "swap": lambda: [f"let t{(n := next(fresh))} = {(x := place())}", f"{x} = {(y := place())}", f"{y} = t{n}"]}
    used = [rnd.choice(list(step)) for _ in range(rnd.randrange(1, 5))]
    x, y = place(), value()
    old = [f"let was = {x}", "let pair = w.pair", "let grid = w.grid", "let kind = w.kind", "let n1 = sizes(w.list)", "let n2 = tags(w.doc.nodes)"]
    ends = {
        "was": [f"return {x} == was"], "was one": [f"return {x}.{(f := field())} == was.{f}"], "eq": [f"return {x} == {y}"], "eq one": [f"return {x}.{(g := field())} == {y}.{g}" if "(" not in y else f"return {x} == {y}"], "pair": ["return w.pair == pair"], "pair p": ["return w.pair == p"],
        "grid": ["return w.grid == grid"], "row": ["return w.grid[i] == grid[i]"], "kind": ["return w.kind == kind"], "kind k": ["return w.kind == k"], "sizes": ["return sizes(w.list) == n1"], "tags": ["return tags(w.doc.nodes) == n2"], "price": [f"return price({x}, 1) == price(was, 1)"],
        "small": [f"return {rnd.choice(['size_of', 'tag_of'])}({x}) == {rnd.choice(['size_of', 'tag_of'])}(was)"], "any": [f"return same_any({x}, was)"], "pick": [f"return pick({x}, i) == pick(was, i)"], "swapped": ["return swapped(w.pair).one == pair.two"],
        "bytes": [f"read e = {x} as u8[12]", "read f = was as u8[12]", f"return e[{(n := rnd.randrange(12))}] == f[{n}]"], "words": ["read e = w.grid as u32[12]", "read f = grid as u32[12]", f"return e[{(m := rnd.randrange(12))}] == f[{m}]"], "pair words": ["read e = w.pair as u32[6]", "read f = pair as Item[2]", f"return e[{rnd.randrange(3)}] == f[0].{field()}"],
        "in case": ["match w.kind:", "\tNow(x):", "\t\tmatch kind:", f"\t\t\tNow(y): return {rnd.choice(['x == y', 'x.tag == y.tag', 'x.size == y.size'])}", "\t\t\t_: return true", "\t_: return true"], "nodes": ["return w.doc.nodes[i] == w.doc.nodes[0]"], "docs": ["return w.doc.last == w.other.last"], "lists": ["return xs[0..<1] == w.list[0..<1]"]}
    end, gives = rnd.choice(list(ends)), "\tgives result\n"
    text = ends[end]
    if rnd.random() < .2:
        end, gives, text = "fact", rnd.choice(["w.pair == old(w.pair)", "w.doc.last == old(w.doc.last)", "each x, n in xs: x == old(xs)[n]", "w.grid == old(w.grid)", "a.tag == old(a.tag)", "w.kind == old(w.kind)", "sizes(xs) == sizes(old(xs))", "w.list[0] == old(w.list)[0]"]), ["return true"]
        gives = f"\tgives {gives}\n"
    body = [l for u in used for l in step[u]()]
    said = "\n".join(text)
    names = {"was": "was", "pair": "= pair|== pair|\\(pair| pair as|= pair\\.", "grid": "== grid|= grid|grid as", "kind": "== kind|match kind", "n1": "n1", "n2": "n2"}
    old = [o for o, (n, how) in zip(old, names.items()) if re.search(how, said)]
    return HEAD + "fn asked(edit w: World, edit xs: Item[], edit a: Item, b: Item, p: Pair[Item], k: Kind, i, j: u32) -> bool:\n" + FACTS + "".join(m for m in MORE if rnd.random() < .5) + gives + "".join(f"\t{l}\n" for l in old + body + text), (*used, end)


if __name__ == "__main__":
    start, seconds, threads = int(sys.argv[1]), float(sys.argv[2]), int(sys.argv[3])
    spec = importlib.util.spec_from_file_location("tried", sys.argv[sys.argv.index("--cut") + 1] if "--cut" in sys.argv else HERE / "cut.py")
    tried = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(tried)
    end, first, got, whole_left, refused = time.time() + seconds, prelude(), Counter(), 0, Counter()

    def ask(t, all_of_it):
        """In one form, with what is known of elements and no guesses. Only if the two differ there, everything is tried that `stops` tries."""
        x = stops.answer(laser.CBMC, first + t, 4) if all_of_it else stops.asked(
            laser.CBMC, "#define CONTENT\n#define MORE_PLACES\n#define SAYS(k) 0\n#define ASKED(x) 1\n" + with_(first + t, ()), 4)
        return (sorted(map(tuple, x["open"])), bool(x.get("late"))) if isinstance(x, dict) else (x, False)

    def one(job):
        *what, t, s = job
        if time.time() > end:
            return None
        a, b = ask(t, False), ask(s, False)
        return (*what, ask(t, True), ask(s, True)) if a != b else (*what, a, b)

    def jobs():
        global whole_left
        seed = start
        while time.time() < end:
            text, how = program(random.Random(seed))
            with tempfile.TemporaryDirectory() as d:
                Path(d, "small.lsr").write_text(text)
                try:
                    t = zlib.decompress(questions(Path(d, "small.lsr"), 1)["asked"]).decode()
                    s = tried.cut(t)
                    whole_left += s == t
                    yield seed, how, text, t, s
                except SystemExit as e:
                    refused[str(e).split(": ", 1)[-1].split("\n")[0][:110]] += 1
            seed += 1

    def done(x):
        if x is None:
            return
        seed, how, text, (a, late), (b, late2) = x
        late = late or late2 or not isinstance(a, list)
        got["asked"] += 1
        got["the whole question refutes it"] += isinstance(a, list) and bool(a)
        got["no answer in time"] += late
        if a != b and not late:
            kind = "REFUSED BY THE PROVER" if isinstance(b, str) else "SHOWN ALTHOUGH IT IS WRONG" if set(a) - set(b) else "open only if cut"
            got[kind] += 1
            print("--", seed, kind, how, "whole", a, "cut", str(b)[:200], "\n" + text[len(HEAD):] if "--show" in sys.argv else "", flush=True)
    with ThreadPoolExecutor(threads) as pool:
        waiting = []
        for j in jobs():
            waiting.append(pool.submit(one, j))
            if len(waiting) > 2 * threads:
                done(waiting.pop(0).result())
        for x in waiting:
            done(x.result())
    print(dict(got), f"left whole {whole_left}, refused by the compiler {sum(refused.values())}")
    if "--show" in sys.argv:
        print(refused.most_common(8))
