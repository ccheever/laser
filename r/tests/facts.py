"""Is every fact about the elements of a list looked at wherever it can be broken? python3 -B tests/facts.py [SEED FILES] [--plant [WORD]]

Random programs change records with facts in all the ways there are: in place, by names, in pieces, through functions, a word or a length beside the list.
There are two judges. After each statement a plain loop looks at every element, and must never find one that is not as its record says, because the program
should have stopped before. And each check that failed in a run has to be on the list that `stops` gives, which believes those facts. With `--plant`, one of
these looks is left out, or a proof believes too much, and this has to notice."""
import contextlib, io, re, sys
from pathlib import Path

import grows
import proves
from body import Body
from each import Each, EachShown
from grows import changed, off
from lists import Lists
from laser import CBMC
from stops import Proof, stops

HERE = Path(__file__).resolve().parent

HEAD = """const NONE = 0xffffffff
record Node: a, b: u32
record Tree:
	text: u8[+]
	limit: u32
	nodes: Node[+]
	marks: u32[+]
	each n, i in nodes: n.a == NONE or n.a < i
	each n in nodes: n.b <= text.len
	each m in marks: m < nodes.len or m == limit
record Wood:
	most: u32
	best: Tree
	two: Tree[2]
	trees: Tree[+]
	each t, i in trees: t.nodes.len <= most or i > most
fn sound(t: Tree) -> bool:
	for i in 0..<t.nodes.len:
		let n = t.nodes[i]
		if n.a != NONE and n.a >= i or n.b > t.text.len: return false
	for i in 0..<t.marks.len:
		if t.marks[i] >= t.nodes.len and t.marks[i] != t.limit: return false
	return true
fn all_sound(w: Wood) -> bool:
	for i in 0..<w.trees.len:
		if not sound(w.trees[i]) or w.trees[i].nodes.len > w.most and i <= w.most: return false
	return sound(w.best) and sound(w.two[0]) and sound(w.two[1])
fn link(edit n: Node, x: u32): n.a = x
fn low(edit n: Node, x: u32):
	gives n.b == 0
	n.b = 0
	if x == 3: n.a = NONE
fn fill(edit nodes: Node[], x: u32):
	for i in 0..<nodes.len: nodes[i].b = x
fn longer(edit nodes: Node[+], x: u32): nodes.add(Node(a: x, b: 0))
fn put(edit x: u32, y: u32): x = y
fn give(edit x: u32) -> u32:
	x +%= 1
	return 0
fn puts(edit x: u32, edit y: u32, z: u32):
	x = z
	y = z / 2
fn both(edit nodes: Node[+], edit text: u8[+], x: u32):
	text.add(1)
	if x % 2 == 0: nodes.cut(0)
fn swap(edit nodes: Node[+], edit text: u8[+], x: u32):
	if text.len > 0: text.cut(text.len - 1)
fn grow(edit t: Tree):
	t.text.add(1)
	t.nodes.add(Node(a: NONE, b: t.text.len))
fn lead(marks: u32[], len, limit: u32) -> bool:
	needs each m in marks: m < len or m == limit
	return marks.len == 0 or marks[0] < len or marks[0] == limit
fn small(nodes: Node[]) -> bool:
	needs each n, i in nodes: n.a == NONE or n.a < i
	return true
fn less(edit nodes: Node[]):
	gives each n, i in nodes: n.a == NONE or n.a <= old(nodes)[i].a
	gives each n, i in nodes: n.b <= old(nodes)[i].b
	for edit n in nodes: n.b /= 2
fn made(n: u32) -> Tree:
	var t = Tree(limit: n)
	for i in 0..<n % 4: t.nodes.add(Node(a: 0 if i > 0 else NONE, b: 0))
	return t
"""


class Facts:
    head, never, many = HEAD, "assert sound(t)", 20

    def __init__(self, r, k):
        self.r, self.n, self.names = r, 0, {"Tree": [], "Node": [], "Node[+]": [], "Node[]": [], "u32": [], "u32[]": []}
        lines = self.block(r.choice([3, 5, 7]), 1)
        self.lines = [f"fn f{k}(edit t: Tree, edit s: Tree, edit w: Wood, n, m: u32, c: bool) -> u32:", *lines, "\treturn 0"]
        self.law = [f"law r{k}(edit t: Tree, edit s: Tree, edit w: Wood, n, m: u32, c: bool):", f"\tlet x = f{k}(edit t, edit s, edit w, n, m, c)"]

    def block(self, many, deep):
        keep, out = {t: list(x) for t, x in self.names.items()}, []
        for _ in range(many):
            out += self.statement("\t" * deep, deep)
            if self.r.random() < 0.6:
                out.append("\t" * deep + "assert sound(t) and sound(s) and all_sound(w)")
        self.names = keep
        return out

    def tree(self):
        r = self.r
        mine = self.names["Tree"]
        return r.choice(mine) if mine and r.random() < 0.4 else r.choice(["t", "t", "s", "w.best", "w.two[0]", "w.two[n % 2]", "w.trees[0]", "w.trees[m % 3]"])

    def number(self, x=None):
        x = x or self.tree()
        return self.r.choice(["n % 4", "m % 3", "NONE", "NONE", "0", "0", "1", f"{x}.nodes.len", f"{x}.text.len", f"{x}.limit", f"{x}.marks.len", "n", *self.names["u32"]])

    def at(self):
        return self.r.choice(["0", "0", "1", "n % 3", "m % 3", "2"])

    def fresh(self, t):
        self.n += 1
        self.names[t].append(f"x{self.n}")
        return f"x{self.n}"

    def new(self):
        self.n += 1
        return f"y{self.n}"

    def one(self, t):
        """A place that may change."""
        r, x = self.r, self.tree()
        if self.names[t] and r.random() < 0.45:
            return r.choice(self.names[t])
        return {"Tree": lambda: x, "Node": lambda: r.choice([f"{x}.nodes[{self.at()}]", f"{x}.nodes[0..<2][{self.at()}]"]), "Node[+]": lambda: f"{x}.nodes", "Node[]": lambda: f"{x}.nodes[{r.choice(['0..<1', '1..+1', '0..<n % 3', f'0..<{x}.nodes.len'])}]",
                "u32": lambda: r.choice([f"{self.one('Node')}.a", f"{self.one('Node')}.a", f"{self.one('Node')}.b", f"{x}.limit", f"{x}.marks[{self.at()}]", "w.most"]), "u32[]": lambda: r.choice([f"({x}.nodes[{self.at()}] as u32[])", f"{x}.marks[0..<1]", f"({x}.nodes[0..<1] as u32[])"])}[t]()

    def node(self, x=None):
        return f"Node(a: {self.number(x)}, b: {self.number(x)})"

    def statement(self, tab, deep):
        r, x, y = self.r, self.tree(), self.tree()
        v = self.number(x)
        kind = r.choice(["set"] * 6 + ["list"] * 6 + ["piece"] * 6 + ["side"] * 6 + ["call"] * 6 + ["name"] * 4 + ["whole"] * 3 + ["wood"] * 2 + ["rely"] * 7 + ["block"] * 2 * (deep < 3))
        if kind == "block":
            head = r.choice(["if c:", f"if {v} < 3:", "for i in 0..<n % 3:", f"if {x}.nodes.len > 1:"]).replace(" i ", f" i{self.n} ")
            self.n += 1
            return [tab + head, *self.block(r.choice([1, 2, 3]), deep + 1)]
        if kind == "name":
            t = r.choice(["Tree", "Tree", "Node", "Node", "Node[+]", "Node[]", "u32", "u32[]"])
            p = self.one(t)
            return [f"{tab}edit {self.fresh(t)} = {p}"]
        if kind == "set":
            u, p = self.one("u32"), self.one("Node")
            return [tab + r.choice([f"{u} = {self.number()}", f"{u} = {v}", f"{u} +%= 1", f"{p} = {self.node(x)}", f"{self.one('u32[]')}[0] = {v}", f"{self.one('Node[]')} = {self.one('Node[]')}", f"{p}.b = 0", f"{p}.a = NONE"])]
        if kind == "piece":                                     # copied within a list, from one to another, or handed to somebody who relies on it
            a, b, k = r.choice(["0", "1", "2", "n % 3"]), r.choice(["0", "1", "2", "m % 3"]), r.choice(["1", "2", "2"])
            some = lambda x, a: r.choice([f"{x}.nodes[{a}..+{k}]", f"{x}.nodes[{a}..<{x}.nodes.len][0..+{k}]"])
            fits = f"if {x}.nodes.len >= {a} + {k} and {y}.nodes.len >= {b} + {k}: "
            return [tab + r.choice([f"{fits}{some(x, a)} = {some(y, b)}", f"{fits}{some(x, a)} = {some(x, b)}".replace(f"{y}.nodes.len", f"{x}.nodes.len"), f"{x}.nodes.add_all({x}.nodes[{a}..<{x}.nodes.len])", f"{x}.marks.add_all({x}.marks[{a}..<{x}.marks.len])",
                                    f"if {x}.marks.len > 2: {x}.marks[{a}..+1] = {r.choice([x, y])}.marks[{b}..+1]", f"{x}.marks.add_all(({y}.nodes[0..<{y}.nodes.len] as u32[]))", f"less(edit {self.one('Node[]')})", f"less(edit {x}.nodes)",
                                    f"let {self.new()} = lead({x}.marks[{a}..<{x}.marks.len], {r.choice([x, y])}.nodes.len, {x}.limit)", f"let {self.new()} = lead({x}.marks, {x}.nodes.len, {r.choice([x, y])}.limit)", f"let {self.new()} = small({r.choice([f'{x}.nodes', some(x, a)])})"])]
        if kind == "list":
            l = r.choice([f"{x}.nodes", self.one("Node[+]")])
            return [tab + r.choice([f"{l}.add({self.node(x)})", f"{l}.add(Node(a: NONE, b: 0))", f"{l}.add_all({y}.nodes[0..<{self.at()}])", f"{l}.cut({l}.len / 2)", f"let _ = {l}.pop() else: return 0", f"clear(edit {l})", f"{l} = [{self.node(x)}]", f"{l} = copy({y}.nodes)",
                                    f"let {self.new()} = take(edit {l})", f"clear(edit {self.one('Node[]')})"])]
        if kind == "side":
            return [tab + r.choice([f"{x}.text.cut({x}.text.len / 2)", f"{x}.text.add(1)", f"clear(edit {x}.text)", f"{x}.text = \"ab\"", f"{x}.limit = {v}", f"{x}.marks.add({v})", f"{x}.marks.add({x}.limit)", f"{x}.marks[{self.at()}] = {v}", f"{x}.marks = [{v}]", f"{x}.text.cut(0)",
                                    f"let _ = {x}.text.pop() else: return 0", f"{x}.marks.add_all({y}.marks)", f"{x}.text = copy({y}.text)", f"{x}.marks.cut(0)"]).replace(" = \"ab\"", ".add_all(\"ab\")")]
        if kind == "call":
            u, p = self.one("u32"), self.one("Node")
            return [tab + r.choice([f"link(edit {p}, {v})", f"low(edit {p}, {v})", f"fill(edit {self.one('Node[]')}, {v})", f"fill(edit {x}.nodes, {v})", f"longer(edit {self.one('Node[+]')}, {v})", f"put(edit {u}, {v})", f"puts(edit {u}, edit {self.one('u32')}, {v})",
                                    f"puts(edit {x}.nodes[{self.at()}].b, edit {x}.limit, {v})", f"both(edit {x}.nodes, edit {x}.text, n)", f"swap(edit {x}.nodes, edit {x}.text, n)", f"grow(edit {self.tree()})", f"{x}.nodes[give(edit {x}.limit)].b = {v}", f"puts(edit {p}.a, edit {p}.b, {v})"])]
        if kind == "whole":
            return [tab + r.choice([f"{x} = copy({y})", f"{x} = made(n)", f"clear(edit {x})", f"{x} = Tree(text: \"abc\", limit: {v}, nodes: [{self.node(x)}], marks: [{self.number(x)}])".replace('"abc"', "[1, 2, 3]"), f"{x} = Tree(limit: 3, nodes: copy({y}.nodes))",
                                    f"{x} = Tree(limit: 3, marks: take(edit {y}.marks))", f"let {self.new()} = take(edit {x})"])]
        if kind == "wood":
            return [tab + r.choice([f"w.most = {v}", f"w.trees.add(copy({x}))", "w.trees.add(made(n))", "let _ = w.trees.pop() else: return 0", "w.trees = [made(n), made(m)]", "w.trees.cut(w.trees.len / 2)", f"w = Wood(most: {v}, best: made(n), two: [made(1), made(2)], trees: [made(m)])",
                                    f"w.trees[{self.at()}] = made(n)", "w.most +%= 1"])]
        z, i = f"z{self.n}", self.at()
        self.n += 1
        no = r.choice(["", "", "", "not "])
        return [tab + s for s in r.choice([
            [f"let {z} = {x}.nodes[{i}].a", f"if {z} != NONE: assert {no}({x}.nodes[{z}].b <= {x}.text.len)"], [f"let {z} = {x}.marks[{i}]", f"assert {no}({z} < {x}.nodes.len or {z} == {x}.limit)"],
            [f"assert {no}({x}.nodes[{i}].b <= {x}.text.len)"], [f"read {z} = {x}.nodes[{i}]", f"assert {no}({z}.a == NONE or {z}.a < {i})", f"read {z}b = {x}.text[0..<{z}.b]"], [f"assert {no}(w.trees[{i}].nodes.len <= w.most or {i} > w.most)"],
            [f"let {z} = {x}.marks.pop() else: return 0", f"assert {no}({z} < {x}.nodes.len or {z} == {x}.limit)"], [f"let {z} = {x}.nodes.pop() else: return 0", f"assert {no}({z}.a == NONE or {z}.a < {x}.nodes.len)", f"assert {z}.b <= {x}.text.len"],
            [f"read {z} = {x}.nodes[0..<2]", f"assert {no}({z}[1].a == NONE or {z}[1].a < 1)"]])]


looks = lambda name, text, where=Body: changed(where, name, (text, "pass"))
PLANTS = {
    "nobody looks after a write": looks("s_set", 'self.after(p, "set", was and was[0])'),
    "nobody looks after a write to a piece": changed(Body, "s_set", ('return self.after(p, "content", was and was[0], src=src)', "return")),
    "nobody looks after a call": looks("call", "self.after(p, how, was and was[k], c)"),
    "nobody looks after add": looks("list_call", 'self.after(p, "add", was and was[0], first="LIST.len - 1")', Lists),
    "nobody looks after add_all": looks("list_call", 'self.after(p, "add", was and was[0], first=f"LIST.len - {v}.len", src=src)', Lists),
    "nobody looks after pop or cut": looks("list_call", 'self.after(p, "less", was and was[0])', Lists),
    "nobody looks after take": looks("take", 'self.after(p, "set", was and was[0])', Lists),
    "nobody looks at a new record": off(Each, "made_record", lambda *a: None),
    "a name forgets what it leads into": changed(Body, "call_it", ("self.path[-1].names[name].into = p.into", "pass")),
    "what stands beside a list doesn't count": changed(Each, "after", ('x.field in f.words or here and how != "content" and x.field in f.lens', "False")),
    "a length beside a list doesn't count": changed(Each, "after", (" or here and how != \"content\" and x.field in f.lens", "")),
    "a change of many is a change of none": changed(Each, "after", ('or how in ("set", "content")', 'or how == "set"')),
    "only the innermost record counts": changed(Each, "after", ("reversed(list(enumerate(p.into)))", "list(enumerate(p.into))[-1:]")),
    "a proof thinks that a call changes one place": changed(EachShown, "before", ("len(places) == 1", "True")),
    "a proof keeps what a call may have changed": changed(EachShown, "all_of_them", ('if alone and (how != "content" or f.list != x.field) else', "if alone else")),
    "what is copied is as if it came from the same list": changed(EachShown, "as_source", (""" && {self.g.on('like', t)}({v}.v, {c}.{cid(name)}.v)""", "")),
    "what is copied has the number of where it goes": changed(EachShown, "as_source", ('f"(u32)({v}.off + ({k}))"', "k")),
    "somebody is told of elements that aren't there": changed(EachShown, "tell", ('if (P_{n}[k] < {r}.{at}.len) {{ {said} }}', '{{ {said} }}')),
    "a proof knows of elements that were never there": changed(EachShown, "look_at", ('self.put(f"if ({k} < {old}.{name}.len) {{")', 'self.put("{")')),
    "a proof doesn't see that a word has changed": changed(EachShown, "all_of_them", ('self.put(f"{r}.{cid(x.field)} = {self.now_at(p, now)};")', "pass")),
    "a proof doesn't see that an element has changed": changed(EachShown, "one", ("self.changed(inner, e, rest, self.now_at(p, now))", "True")),
    "a proof takes what a piece shows for what was written": changed(EachShown, "now_at", ("if now or p.exact or self.shown(p):", "if True:")),
    "a proof forgets that a list in an element has changed": changed(EachShown, "one", ("self.deeper(inner, e, rest)", "pass")),
}


def one(job):
    """First what each.lsrr says of itself, line by line, because some mistakes need a program that nobody writes by chance."""
    if job[1] and job[0] == 1:
        PLANTS[job[1]]()
        grows.DONE.add(job[1])
        if bad := marked("each.lsrr"):
            return job[0], ["each.lsrr: " + bad], (0,) * 6
    return proves.one(job, Facts, PLANTS)


def marked(name):
    """The first line of this file where the prover says something else than the mark."""
    path, said = HERE / name, io.StringIO()
    want = {i for i, x in enumerate(path.read_text().split("\n"), 1) if "//!" in x}
    with contextlib.redirect_stdout(said):
        stops(CBMC, path, (), [], 20)
    got = {int(n) for n in re.findall(rf"^    {name}:(\d+): ", said.getvalue(), re.M)}
    return "".join(f"line {n} is {'listed' if n in got else 'not listed'}" for n in sorted(want ^ got)[:1])


if __name__ == "__main__":
    if bad := marked("each.lsrr"):
        sys.exit("each.lsrr: " + bad)
    sys.exit(proves.main(PLANTS, one))
