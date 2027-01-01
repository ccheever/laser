"""Can a program that the compiler accepts reach memory that is no longer its own? python3 -B tests/grows.py [SEED FILES] [--plant [WORD]]

Random programs with lists that grow, in records, sums and other lists, and names for places in them. Most of them are wrong. The compiler
says which line is, the line goes, and so on until it accepts what is left, so what runs is as close to being wrong as it can be. It runs with
AddressSanitizer, and without optimization, or Clang leaves out what nobody uses. Every list moves whenever it grows, and what lies behind the end of a list may not be touched. Nothing may be left over
either. Each file has 40 programs. With `--plant`, one rule of the compiler at a time is switched off, and this has to notice."""
import random, re, subprocess as sp, sys, tempfile
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import body, lists
from laser import CLANG, Mistakes, check
from laws import source, whole
from program import Program

MANY, RUNS = 40, 400
HEAD = """record Node:
	id, next: u32
record Tree:
	nodes: Node[+]
	names: u8[+]
record Forest:
	trees: Tree[+]
	best: Tree
	two: Tree[2]
sum Item: None, One(tree: Tree), Word(x: u32), Both(a: Tree, xs: u32[+]), Raw(a, b, c, d: u64)
sum Fault: Bad, Odd
fn grow(edit t: Tree): t.nodes.add(Node(id: 1, next: 0))
fn more(edit t: Tree) -> u32:
	t.nodes.add(Node(id: 2, next: 0))
	return 0
fn shrink(edit t: Tree): clear(edit t)
fn turn(edit t: Tree, c: bool):
	if c: t.nodes.cut(t.nodes.len / 2)
	else: grow(edit t)
fn anew(edit t: Tree, n: u32):
	grow(edit t)
	t.nodes = [Node(id: n, next: n)]
fn both(edit w: Forest, n: u32):
	grow(edit w.best)
	for i in 0..<n % 3: w.trees.add(Tree())
fn poke(edit nodes: Node[]):
	if nodes.len > 0: nodes[0].id = 7
fn all(edit trees: Tree[]):
	for i in 0..<trees.len: grow(edit trees[i])
fn sum_of(nodes: Node[]) -> u32:
	var sum: u32 = 0
	for i in 0..<nodes.len: sum +%= nodes[i].id
	return sum
fn first(nodes: Node[], edit t: Tree) -> u32:
	grow(edit t)
	return nodes[0].id if nodes.len > 0 else 0
fn of_one(node: Node, edit t: Tree) -> u32:
	grow(edit t)
	return node.id
fn made(n: u32) -> Tree:
	var t: Tree
	for i in 0..<n % 6: t.nodes.add(Node(id: i, next: i))
	t.names.add_all("abc")
	return t
fn perhaps(n: u32) -> Tree or Fault:
	if n % 4 == 3: return Fault.Odd
	return made(n)
fn into(t: Tree, n: u32) -> Tree:
	var mine = copy(t)
	mine.nodes.add(Node(id: n, next: n))
	return mine
"""
GIVEN = {"t": "Tree", "s": "Tree", "w": "Forest", "it": "Item", "xs": "u32[+]", "ts": "Tree[+]"}


class Maker:
    """One function. `names` has what is in scope: a type and whether it may change."""

    def __init__(self, r, k):
        self.r, self.k, self.n = r, k, 0
        self.given = {n: r.random() < 0.85 for n in r.sample(list(GIVEN), r.choice([2, 3, 3, 4]))}
        self.names = {n: (GIVEN[n], edit) for n, edit in self.given.items()}
        self.fails, self.loops = r.random() < 0.3, 0
        lines = self.block(r.choice([4, 6, 8, 10]), 1)
        params = ", ".join([f"{'edit ' * e}{n}: {GIVEN[n]}" for n, e in self.given.items()] + ["n, m: u32", "c: bool"])
        self.lines = [f"fn f{k}({params}) -> u32{' or Fault' * self.fails}:", *lines, "\treturn 0"]
        args = ", ".join([f"{'edit ' * e}{n}" for n, e in self.given.items()] + ["n", "m", "c"])
        self.law = [f"law r{k}({', '.join([f'edit {n}: {GIVEN[n]}' for n in self.given] + ['n, m: u32', 'c: bool'])}):", f"\tlet x = f{k}({args})"]

    def fresh(self, t, edit=True):
        self.n += 1
        n = f"{self.r.choice('abde')}{self.n}"
        self.names[n] = t, edit
        return n

    def may(self, p):
        """May what this text begins with change?"""
        return all(self.names.get(n, (0, True))[1] for n in re.findall(r"(?<![.\w])[a-z]+\d*", p))

    def index(self):
        r = self.r
        t = self.place("Tree", 1, True) if r.random() < 0.04 else None
        return f"more(edit {t})" if t else r.choice(["0", "0", "0", "1", "n % 3", "m % 3", "2", *[n for n, (t, _) in self.names.items() if t == "u32"]])

    def place(self, t, deep=3, edit=False):
        """A place of this type, or None. Mostly by way of a name that is already there, and mostly one that may change if it has to."""
        r = self.r
        edit = edit and r.random() < 0.97
        ways = [lambda n=n: n for n, (x, e) in self.names.items() if x == t and (e or not edit) for _ in range(6 if n not in GIVEN else 1)]
        sub = lambda x: self.place(x, deep - 1, edit)
        def part(x, text):
            def job():
                p = sub(x)
                return p and p + (text() if callable(text) else text)
            return job
        if deep:
            at = lambda: f"[{self.index()}]"
            cut = lambda: r.choice(["[0..<1]", "[0..<n % 3]", "[1..+1]", "[0..<2]"])
            ways += {"Tree": [part("Forest", ".best"), part("Forest", lambda: f".two[{r.choice(['0', '1', 'n % 2'])}]"), part("Tree[+]", at), part("Tree[+]", at), part("Tree[]", at)],
                     "Tree[+]": [part("Forest", ".trees")] * 2, "Node[+]": [part("Tree", ".nodes")] * 2, "u8[+]": [part("Tree", ".names")] * 2,
                     "Node": [part("Node[+]", at)] * 2 + [part("Node[]", at)], "Tree[]": [part("Tree[+]", cut), part("Forest", ".two")],
                     "Node[]": [part("Node[+]", cut)] * 2 + [part("Node[]", cut), part("Node[+]", "")], "u8[]": [part("u8[+]", cut)] * 2 + [part("u8[+]", "")],
                     "u32": [part("Node", ".id")] * 2 + [part("Node[+]", ".len"), part("u32[+]", at), part("Node[]", ".len")]}.get(t, [])
        r.shuffle(ways)
        for w in ways:
            p = w()
            if p:
                return p
        return None

    def either(self, t):
        a, b = self.place(t), self.place(t)
        return a and b and f"({a} if {self.r.choice(['c', 'n > m', 'not c'])} else {b})"

    def loan(self, t):
        return self.either(t) if self.r.random() < 0.25 else self.place(t)

    def value(self, t, deep=2):
        """A value that nobody else has, or a place that somebody has, and then it is wrong."""
        r = self.r
        p, q = self.place(t), self.place(t, 3, True)
        ways = [f"take(edit {q or p})", f"copy({p})", f"take(edit {q or p})", p if r.random() < 0.3 else f"copy({p})"] if p else []
        if deep:
            v = lambda x: self.value(x, deep - 1)
            more = {"Tree": lambda: ["made(n)", "Tree()", f"into({p or 'made(m)'}, n)", f"into({p or 'made(m)'}, {self.number()})", "try perhaps(n)" if self.fails else "made(m)", f"{self.place('Tree[+]', 3, True) or 'ts'}.pop()", f"Tree(nodes: {self.value('Node[+]', 0)})"],
                    "Forest": lambda: [f"Forest(trees: [{v('Tree')}, {v('Tree')}], best: {v('Tree')}, two: [{v('Tree')}, made(m)])"],
                    "Item": lambda: [f"Item.One({v('Tree')})", f"Item.Both({v('Tree')}, {v('u32[+]')})", "Item.Word(n)", "Item.None"], "u32[+]": lambda: ["[1, 2, n]", "[]"],
                    "Tree[+]": lambda: [f"[{v('Tree')}]", "[]", f"[{v('Tree')}, {v('Tree')}]"], "Node[+]": lambda: ["[Node(id: n, next: m)]", "[]"], "u8[+]": lambda: ["[1, 2]"]}[t]()
            ways += more
        return r.choice(ways or ["zz"])

    def number(self):
        r, u = self.r, self.place("u32")
        n, l, t = self.place("Node"), self.loan("Node[]"), self.place("Tree", 3, True)
        return r.choice([x for x in [u, u, "n", n and t and f"of_one({n}, edit {t})", l and f"sum_of({l})", l and t and f"first({l}, edit {t})", t and f"more(edit {t})", f"({u or 1} +% {n or 'zz'}.id)"] if x])

    def change(self, p):
        """Something that may move, end or replace what this place has."""
        r, plain = self.r, p.replace("[0..<2]", "")
        x = self.names.get(p, [None])[0] or {"nodes": "Node[+]", "trees": "Tree[+]", "names": "u8[+]"}.get(p.split(".")[-1]) or ("Tree" if re.search(r"(\.best|(\.trees|\.two|\bts)\[[^]]*\])$", plain) else "")
        if x in ("Node[+]", "Tree[+]", "u8[+]"):
            v = {"Node": "Node(id: 5, next: 5)", "Tree": "made(n)", "u8": "5"}[x[:-3]]
            return r.choice([f"{p}.add({v})", f"{p}.add({v})", f"{p} = [{v}]", f"{p}.cut(0)", f"clear(edit {p})", f"let {self.fresh(x)} = take(edit {p})", f"let {self.fresh(x[:-3])} = {p}.pop()", f"{p}.room(99)"])
        if x == "Tree":
            return r.choice([f"grow(edit {p})", f"grow(edit {p})", f"shrink(edit {p})", f"{p} = made(n)", f"clear(edit {p})", f"let {self.fresh('Tree')} = take(edit {p})", f"let {self.fresh('u32')} = more(edit {p})"])
        if x == "Forest":
            return r.choice([f"clear(edit {p})", f"let {self.fresh('Forest')} = take(edit {p})", f"{p}.trees.add(made(m))"])
        if x == "Item":
            return r.choice([f"{p} = Item.Raw(9, 3 | 3 << 32, 9, 3 | 3 << 32)", f"let {self.fresh('Item')} = take(edit {p})"])
        return "pass"

    def trap(self, deep, p=None):
        """A name, then a change of something on the way to its place, and then the name again."""
        r, tab = self.r, "\t" * deep
        x = r.choice(["Node", "Node", "Node[]", "Tree"])
        place = self.loan(x) if x == "Node[]" and not p else self.place(x, 3, True)
        if not place:
            return None
        roots = [m[0] for m in re.finditer(r"(?<![.\w])(?!if\b|else\b|not\b)[a-z]+\d*(\.\w+|\[[^][]*\])*", place) if m[0] in self.names or "." in m[0] or "[" in m[0]]
        root = p or r.choice(roots or ["n"])
        ways = [root[:m.start()] for m in re.finditer(r"[.[]|$", root)] or [root]
        if r.random() < 0.3:                                # the same by way of a piece
            ways = [re.sub(r"\[(0|1|n % 3|m % 3)\]", r"[0..<2][\1]", w) for w in ways]
        name = self.fresh(x, False)
        use = f"var {self.fresh('u32')} = " + {"Node": f"{name}.id", "Node[]": r.choice([f"{name}[0].id", f"sum_of({name})"]), "Tree": r.choice([f"{name}.nodes[0].id", f"sum_of({name}.nodes)"])}[x]
        change, i = self.change(r.choice(ways)), self.fresh("u32", False)
        self.names.pop(i)
        if r.random() < 0.15 and x != "Tree":               # all in one line
            q = root if self.names.get(root, [0])[0] == "Tree" else self.place("Tree", 3, True)
            l = place if x == "Node[]" else self.place("Node[]")
            l, o = r.choice([l, q and f"{q}.nodes"]), self.place("Node[]")
            return q and l and [f"{tab}if {l} == {o}{r.choice(['', '[0..<1]', '[0..<2]'])}: pass", f"{tab}if {l} == {r.choice([f'{o}[0..<{l}.len + more(edit {q})]', f'{o}[0..<{l}.len + more(edit {q})]', f'[Node(id: more(edit {q}), next: 1)]', f'into(take(edit {q}), n).nodes'])}: pass"]
        return [f"{tab}read {name} = {place}"] + r.choice([
            lambda: [tab + change], lambda: [tab + change], lambda: [f"{tab}if c:", f"{tab}\t{change}"], lambda: [f"{tab}if c:", f"{tab}\tpass", f"{tab}else:", f"{tab}\t{change}"],
            lambda: [f"{tab}for {i} in 0..<3:", f"{tab}\tif {r.choice(['c', f'{i} == 1'])}:", f"{tab}\t\t{change}", f"{tab}\t\tbreak"],
            lambda: [f"{tab}for {i} in 0..<3:", f"{tab}\t{use}", f"{tab}\tif {r.choice(['c', f'{i} == 1'])}:", f"{tab}\t\t{change}", f"{tab}\t\tcontinue"],
            lambda: [f"{tab}for {i} in 0..<3:", f"{tab}\t{use}", f"{tab}\t{change}"], lambda: [f"{tab}if c:", f"{tab}\t{change}", f"{tab}\treturn 0"]])() + [f"{tab}{use.replace(' = ', '9 = ', 1)}"]

    def block(self, n, deep):
        """Lines, each with its tabs."""
        keep, out = dict(self.names), []
        for _ in range(n):
            out += self.statement(deep) or []
        self.names = keep
        return out or ["\t" * deep + "pass"]

    def statement(self, deep):
        r, tab = self.r, "\t" * deep
        t = lambda: r.choice(["Tree", "Tree", "Tree", "Tree[+]", "Node[+]", "u32[+]", "u8[+]", "Forest", "Item"])
        kind = r.choice(["name"] * 5 + ["use"] * 6 + ["trap"] * 6 + ["grow"] * 6 + ["own"] * 2 + ["set"] * 2 + (["if", "if", "for", "while", "match", "leave", "else", "call"] if deep < 4 else ["leave"]))
        if kind == "trap":
            return self.trap(deep)
        if kind == "name":
            x = r.choice(["Node", "Node", "Node", "Node[]", "Node[]", "Tree", "Tree", "u32", "u8[]", "Tree[]", "Node[+]"])
            p = self.loan(x) if x.endswith("[]") else self.place(x)
            edit = r.random() < 0.5 and bool(p) and self.may(p) and x != "u32"
            return p and [f"{tab}{'edit' if edit else 'read'} {self.fresh(x, edit)} = {p}"]
        if kind == "use":
            p = self.number()
            return [f"{tab}var {self.fresh('u32')} = {p}"] if r.random() < 0.6 else (q := self.place("Node", 3, True)) and [f"{tab}{q}.id = {p}"]
        if kind == "grow":
            x = r.choice(["Node[+]", "Node[+]", "Tree[+]", "u8[+]", "u32[+]"])
            p = self.place(x, 3, True)
            v = {"Node[+]": lambda: r.choice(["Node(id: n, next: 1)", self.place("Node") or "Node(id: m, next: 1)"]), "Tree[+]": lambda: self.value("Tree"), "u8[+]": lambda: "7", "u32[+]": self.number}[x]
            other = r.choice(["", "", "", " else: return 0"])
            say = "let _ = " if other else ""
            some = self.loan(x[:-3] + "[]") if x in ("Node[+]", "u8[+]") else None
            return p and [tab + r.choice([f"{say}{p}.add({v()}){other}", f"{say}{p}.add({v()}){other}", f"{say}{p}.room({r.choice('0149')}){other}", f"if {p}.len > 0: {p}.cut({p}.len - 1)", f"clear(edit {p})",
                                          f"{say}{p}.add_all({some or '[]'}){other}", f"let {self.fresh(x[:-3], False)} = {p}.pop()", f"let {self.fresh(x[:-3], False)} = {p}.remove({r.choice('012n')})", f"if {p}.len > 1: {p}.remove({p}.len - 2)"])]
        if kind == "own":
            x = t()
            v = self.value(x)
            return [f"{tab}{r.choice(['let', 'var', 'var'])} {self.fresh(x)}: {x} = {v}"]
        if kind == "set":
            x = t()
            p = self.place(x, 3, True)
            return p and [f"{tab}{p} = {self.value(x)}"]
        if kind == "call":
            p, q, l = self.place("Tree", 3, True), self.place("Node[]", 3, True), self.place("Tree[]", 3, True) or self.place("Tree[+]", 3, True)
            return [tab + r.choice([f"grow(edit {p})"] * 2 * bool(p) + [f"shrink(edit {p})"] * bool(p) + [f"poke(edit {q})"] * bool(q) + [f"all(edit {l})"] * 2 * bool(l) + ["pass"])]
        if kind == "else":
            return [f"{tab}let {self.fresh('Tree')} = {r.choice(['perhaps(n)', 'perhaps(m)', (self.place('Tree[+]', 3, True) or 'ts') + '.pop()'])} else: {r.choice(['return 0', 'return n', *['break', 'continue'] * bool(self.loops)])}"]
        if kind == "leave":
            return [f"{tab}if {r.choice(['c', 'n > 3', 'm % 3 == 1', 'n % 4 == 2'])}: {r.choice([*['break', 'continue'] * 2 * bool(self.loops), 'return ' + self.number(), *['return Fault.Bad'] * self.fails])}"]
        if kind == "if":
            out = [f"{tab}if {r.choice(['c', 'n > m', 'n % 2 == 0'])}:", *self.block(r.choice([1, 2, 3]), deep + 1)]
            return out + ([f"{tab}else:", *self.block(r.choice([1, 2]), deep + 1)] if r.random() < 0.4 else [])
        if kind == "for":
            keep = dict(self.names)
            i = self.fresh("u32", False)
            over = self.place(r.choice(["Node[+]", "Tree[+]"]))
            self.loops += 1
            out = [f"{tab}for {i} in 0..<{r.choice(['3', 'n % 5', f'{over}.len' if over else '2'])}:", *self.block(r.choice([2, 3, 4]), deep + 1)]
            self.names = keep
            self.loops -= 1
            return out
        if kind == "while":
            i = self.fresh("u32", False)
            n = self.place("Node")
            self.loops += 1
            out = [f"{tab}var {i}: u32 = 0", f"{tab}while {i} < {r.choice(['3', 'n % 5'])}{f' and {n}.id < 9' if n else ''}:", f"{tab}\t{i} += 1", *self.block(r.choice([2, 3]), deep + 1)]
            self.loops -= 1
            return out
        p = self.place("Item")
        if not p:
            return None
        out = [f"{tab}match {p}:"]
        for case, parts in ("One", [("Tree", "Tree")]), ("Both", [("Tree", ""), ("u32[+]", "")]), ("Word", [("u32", "")]), ("None", []), ("Raw", [("u64", "")] * 4):
            keep = dict(self.names)
            names = [self.fresh(x, self.may(p)) for x, _ in parts]
            again = parts and parts[0][0] == "Tree" and r.random() < 0.5 and [f"{tab}\t\t{self.change(p)}", f"{tab}\t\tvar {self.fresh('u32')} = {names[0]}.nodes[{self.index()}].id"]
            twice = self.twice(p, case, names, deep + 2) if parts and parts[0][0] == "Tree" and self.may(p) and r.random() < 0.4 else []
            out += [f"{tab}\t{case}{'(' + ', '.join(names) + ')' if names else ''}:", *self.block(r.choice([1, 2, 3]), deep + 2), *twice, *(again or [])]
            self.names = keep
        return out


    def twice(self, p, case, names, deep):
        """What `p` holds is taken apart once more, so one tree has two names. One of them changes it, and the other one looks."""
        r, tab, a = self.r, "\t" * deep, names[0]
        b, x, y = self.fresh("Tree", False), self.fresh("u32", False), self.fresh("u32", False)
        if r.random() < 0.5:
            a, b = b, a
        change = r.choice([f"grow(edit {b})", f"{b}.nodes.add(Node(id: n, next: 1))", f"{b} = Tree()", f"shrink(edit {b})"])
        use = r.choice([[f"read {x} = {a}.nodes[{self.index()}]", change, f"var {y} = {x}.id"], [f"read {x} = {a}.nodes", change, f"var {y} = sum_of({x})"],
                        [f"var {y} = first({a}.nodes[0..<1], edit {b})"], [f"var {y} = {a}.nodes[more(edit {b})].id"]])
        new = f"{case}({', '.join([b if a == names[0] else a] + ['_'] * (len(names) - 1))})"
        if r.random() < 0.5:
            return [f"{tab}let Item.{new} = {p} else: return 0", *(tab + u for u in use)]
        return [f"{tab}match {p}:", f"{tab}\t{new}:", *(f"{tab}\t\t{u}" for u in use), f"{tab}\t_: pass"]


def without(lines, i):
    """Without this line, and without what stands under it."""
    tabs = lambda x: len(x) - len(x.lstrip("\t"))
    j = i + 1
    while j < len(lines) and tabs(lines[j]) > tabs(lines[i]):
        j += 1
    if re.match(r"\t*(if|else)\b.*:$", lines[i]) is None or not lines[j:j + 1] or not re.match(r"\t*else:$", lines[j]) or tabs(lines[j]) != tabs(lines[i]):
        end = j
    else:                                                   # an `else` goes with its `if`
        end = j + 1
        while end < len(lines) and tabs(lines[end]) > tabs(lines[i]):
            end += 1
    rest = lines[:i] + lines[end:]
    if re.search(r":$", lines[i - 1]) and tabs(lines[i - 1]) < tabs(lines[i]) and (i >= len(rest) or tabs(rest[i]) <= tabs(lines[i - 1])):
        if re.match(r"\t*match\b", lines[i - 1]):
            return without(rest, i - 1)                     # no arm is left
        rest.insert(i, "\t" * tabs(lines[i]) + "pass")
    return rest


def accepted(r, d, maker=Maker):
    """Programs without the lines that the compiler refused, and how many it refused for which reason."""
    head = getattr(maker, "head", HEAD)
    makers, why = [maker(r, k) for k in range(getattr(maker, "many", MANY))], {}
    texts = [m.lines for m in makers]
    for _ in range(400):
        lines, whose = head.split("\n")[:-1], []
        whose = [(None, 0)] * len(lines)
        for k, x in enumerate(texts):
            lines += x + makers[k].law
            whose += [(k, i) for i in range(len(x))] + [(None, 0)] * len(makers[k].law)
        path = Path(d, "p.lsr")
        path.write_text("\n".join(lines) + "\n")
        try:
            g = Program(path)
            laws = whole(g)
            check(g)
            return g, laws, lines, why
        except Mistakes as e:
            said = {}
            for m in re.finditer(r"p\.lsr:(\d+): (.*)", str(e)):
                said.setdefault(int(m[1]) - 1, m[2])
            gone = set()
            for i in sorted(said):
                k, j = whose[i]
                if k is None:
                    raise AssertionError(f"not a line that can go: {lines[i]}: {said[i]}\n" + "\n".join(texts[0]))
                if k in gone:
                    continue
                gone.add(k)
                if j in (0, len(texts[k]) - 1):
                    raise AssertionError(f"{said[i]} at {texts[k][j]}\n" + "\n".join(texts[k]))
                texts[k] = without(texts[k], j)
                key = next((x for x in ("is over in", "is over", "two cannot own", "in a list of", "same thing", "may change while", "take on a piece", "in the same line") if x in said[i]), "other")
                why[key] = why.get(key, 0) + 1
                if key == "other" and "-v" in sys.argv:
                    print(said[i], "|", lines[i].strip())
            if not gone:
                raise
    raise AssertionError("no end to the mistakes")


GUARD = """
#undef FULL
#define FULL(l, n) (((l)->room - (l)->len < (u64)(n) && !more_((l), (l)->len + (u64)(n), sizeof *(l)->p)) || (__asan_unpoison_memory_region((l)->p + (l)->len, (n) * sizeof *(l)->p), 0))
#define SPOILED(l) __asan_poison_memory_region((l)->p + (l)->len, ((l)->room - (l)->len) * sizeof *(l)->p)
"""
MAIN = """
#undef main
int main(void) {
    int bad = 0;
    u64 all = 0, fine = 0;
    for (u32 k = 0; k < sizeof laws / sizeof *laws; k++) {
        fprintf(stderr, "@%s\\n", laws[k].name);
        for (u32 i = 0; i < RUNS; i++) {
            len = 0, fresh = 1, rare = i % 2 ? 12 : 0;
            int why = once_(laws[k].run);
            all++, fine += !why;
            if (why >> 24 == LEFT) { fprintf(stderr, "left over\\n"); bad = 1; break; }
            memset(hits, 0, sizeof hits);
        }
    }
    printf("%llu %llu\\n", all, fine);
    return bad;
}
"""


def guarded(text):
    """What lies behind the end of a list may not be touched, in the C as well."""
    own = (HERE.parent / "lists.h").read_text()
    assert own.count("    memset(b, 0xdd") == 1
    own = own.replace("    memset(b, 0xdd", "    __asan_unpoison_memory_region(b, sizeof *b + b->bytes);\n    memset(b, 0xdd")
    text = re.sub(r'#include "[^"]*lists\.h"\n', lambda m: "#include <sanitizer/asan_interface.h>\n" + own + GUARD, text, count=1)
    text, a = re.subn(r"(= (list\d+)->p\[--list\d+->len\];)", r"\1 SPOILED(\2);", text)
    text, b = re.subn(r"((list\d+)->len = [^;=]+;)$", r"\1 SPOILED(\2);", text, flags=re.M)
    text, c = re.subn(r"(while \((list\d+)->len > [^;=]+\) \{.*\})$", r"\1 SPOILED(\2);", text, flags=re.M)
    assert text.count("SPOILED(") == a + b + c + 1 and len(re.findall(r"--list\d+->len", text)) == a + c and len(re.findall(r"^    list\d+->len = ", text, re.M)) == b
    return re.sub(r'(#include "[^"]*runner\.h")', r"#define main main_\n\1", text) + f"enum {{ RUNS = {RUNS} }};" + MAIN


DONE = set()


def one(job):
    seed, plant = job
    if plant and plant not in DONE:                         # each worker is a process of its own
        PLANTS[plant]()
        DONE.add(plant)
    r = random.Random(seed)
    with tempfile.TemporaryDirectory() as d:
        try:
            g, laws, lines, why = accepted(r, d)
        except AssertionError as e:
            return seed, f"{e}", {}, (0, 0, 0)
        c, exe = Path(d, "p.c"), Path(d, "p")
        c.write_text(guarded(source(g, laws)))
        done = sp.run([*CLANG, "-O0", "-g", "-fsanitize=address,undefined", "-fno-sanitize-recover=all", "-w", "-o", str(exe), str(c)], capture_output=True, text=True)
        if done.returncode:
            return seed, "C refused it: " + done.stderr[:900], why, (0, 0, 0)
        try:
            done = sp.run([str(exe)], capture_output=True, text=True, timeout=120)
        except sp.TimeoutExpired:
            return seed, "it did not end", why, (0, 0, 0)
        if done.returncode:
            *_, last = done.stderr.split("@")
            name = last.split("\n")[0]
            text = "\n".join(lines)
            fn = re.search(rf"^fn f{name[1:]}\(.*?(?=^law )", text, re.S | re.M)
            what = re.search(r"ERROR: AddressSanitizer: .*|runtime error: .*|left over", last)
            return seed, f"{what[0] if what else last[:300]}\n{fn[0] if fn else name}", why, (0, 0, 0)
        kept = sum(len(x) > 1 for x in lines) - HEAD.count("\n")
        return seed, "", why, (kept, *map(int, done.stdout.split()))


def off(where, name, value):
    return lambda: setattr(where, name, value)


def changed(where, name, *pairs):
    """A function of the compiler with other text in it."""
    import inspect, textwrap
    def job():
        f = getattr(where, name)
        text = textwrap.dedent(inspect.getsource(f))
        for a, b in pairs:
            assert text.count(a) >= 1, (name, a)
            text = text.replace(a, b)
        space = dict(sys.modules[f.__module__].__dict__)
        exec(text.replace("super()", f"super({where.__name__}, self)"), space)
        setattr(where, name, space[name])
    return job


L, B = lists.Lists, body.Body
PLANTS = {
    "nothing is ever over": off(L, "shaken", lambda *a: None),
    "only names for a part of the same place": changed(L, "shaken", ("any(map(dies, below(way, w)))", "False")),
    "a piece on the way": changed(L, "shaken", ("below(way, w)", "w[len(way):]")),
    "names from one of two places": changed(L, "shaken", ("n.places()", "[(n.root, n.way)]")),
    "a choice between lists": changed(B, "choose", ("if listed(p.t) else p.places()", "if 0 else p.places()")),
    "a list lent as a piece": changed(B, "argument", ("if listed(p.t) and loan(t):", "if 0:")),
    "arguments in one list": changed(B, "call", ('if how != "no" and along(', "if 0 and along(")),
    "ways that meet": changed(L, "fork", ("after.update(self.over)", "after = dict(self.over)")),
    "the turn before": changed(L, "turned", ("if id(n) in back and id(n) in outside", "if 0")),
    "over at a break": changed(L, "turned", ("for x in frame.outs for k, v in x.items()", "for x in [] for k, v in x.items()")),
    "over at a continue": changed(L, "turned", ("*frame.again", "*[]")),
    "two owners": off(L, "given_up", lambda self, t, c, at: c),
    "the number of an element": off(L, "quiet", lambda *a: None),
    "a piece beside what changes": changed(B, "together", ("len(self.shakes) > shakes", "False")),
    "a list beside what changes": changed(B, "together", ("self.g.owns(t) and c not in self.held", "False")),
    "a list takes on itself": changed(L, "list_call", ("any(self.meets(root, way, from_) for root, way in p.places())", "False")),
    "nothing ends at a return": changed(B, "s_return", ("self.ends(reversed(self.path))", "pass")),
    "nothing ends at a break": changed(B, "jump", ("self.ends(reversed(self.path[self.path.index(loop) + 1:]))", "pass")),
    "what is written over does not end": changed(L, "replaced", ('self.drop(f"*{x}", p.t)', "pass")),
    "what is written over leaves names": changed(L, "over_written", ("self.shaken(p.places(), at)", "pass")),
    "what was handed over ends too": off(L, "nothing", lambda *a: None),
    "clear leaves names": changed(B, "wipe", ("self.shaken(p.places(), self.now)", "pass")),
    "take leaves names": changed(L, "take", ("self.shaken(p.places(), at)", "pass")),
    "a call leaves names": changed(B, "call", ("if edit and owns(n):", "if 0:")),
    "parts of a match": changed(B, "s_match", ('p.step(x, v, ("of", case, i))', "Name(x, v, p.mode)")),
    "parts go by the names they get in a match": changed(B, "s_match", ('("of", case, i)', '("of", case, n)')),
    "parts go by the names they get in a let": changed(B, "s_open", ('("of", case, i)', '("of", case, n)')),
}


def run(first, files, plant=None, workers=8):
    with ProcessPoolExecutor(workers, max_tasks_per_child=None) if sys.version_info >= (3, 11) else ProcessPoolExecutor(workers) as pool:
        return list(pool.map(one, [(s, plant) for s in range(first, first + files)]))


def main():
    args = [a for a in sys.argv[1:] if a != "-v"]
    if args[:1] == ["--plant"]:
        missed = 0
        part = [int(x) for x in args[1].split("/")] if args[1:] and "/" in args[1] else None       # 1/3 is the first of three parts
        for name in list(PLANTS)[part[0] - 1::part[1]] if part else [n for n in PLANTS if not args[1:] or args[1] in n]:
            got = [x for x in run(1, 24, name) if x[1]]
            missed += not got
            print(f"{'found ' if got else 'MISSED'} {name}" + (f": {len(got)} of 24 files, {got[0][1].splitlines()[0][:110]}" if got else ""), flush=True)
        print(f"{missed} missed")
        return missed > 0
    first, files = [int(x) for x in args] if len(args) == 2 else (1, 8)
    got, why, n = run(first, files), {}, [0, 0, 0]
    bad = [(s, x) for s, x, *_ in got if x]
    for _, _, w, m in got:
        n = [a + b for a, b in zip(n, m)]
        for k, v in w.items():
            why[k] = why.get(k, 0) + v
    for s, x in bad[:3]:
        print(f"seed {s}: {x}\n")
    print(f"{files * MANY} programs, {n[0]} lines left, {n[1]} runs, {n[2]} to the end, {len(bad)} files with a complaint")
    print("refused:", ", ".join(f"{v} {k}" for k, v in sorted(why.items(), key=lambda x: -x[1])))
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main())
