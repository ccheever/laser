"""Random functions for many types, against the same text with the types written in by hand: python3 -B tests/kinds.py [SEED] [HOW MANY] [--plant].

Both have the same lines, so apart from names the C has to be the same, letter by letter. The types that are written in come from this file and not from the compiler. With several kinds in one
program, each copy has to be what it is alone. `--plant` changes the compiler in small ways, one after another, and shows that this notices it."""
import random
import re
import shutil
import subprocess as sp
import sys
import tempfile
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))
sys.setrecursionlimit(10_000)
from laws import library                                  
from program import Program                               

WORDS, OWNERS = ["u8", "u16", "u32", "u64", "i8", "i32", "i64"], ["u8[+]", "Name", "u32[+]"]
RECORDS = "record Name:\n\tletters: u8[+]\n\tn: u32\nrecord Point: x, y: i32\n"


HELP = ["fn alike0(a, b: K) -> bool: return a == b", "inline fn alike1(a, b: K) -> bool:", "\tif a != b: return false", "\treturn true"]
SMALL = ["fn least(a, b: K) -> K: return a if a < b else b", "record Two<A, B>:", "\tone: A", "\ttwo: B", "fn turned(p: Two<A, B>) -> Two<B, A>: return Two(one: p.two, two: p.one)"]      # for words. A and B are always K here


class Text:
    """Lines with `K` and `V` where a type stands, and `copy(…)` only where the type has a list."""

    def __init__(self, seed):
        self.r = r = random.Random(seed)
        self.words = words = r.random() < 0.5               # only numbers, so there can be sums as well
        self.used, self.fns, self.n = [], [], 0
        self.lines = [*RECORDS.split("\n")[:-1], *HELP, *SMALL * words, "record Box<K, V>:", "\tkeys: K[+]", "\tvalue: V", "\tn: u32", *[f"\tmore: {r.choice(['K', 'V', 'u8'])}[+]"] * (r.random() < 0.6),
                      *["\teach k in marks: k < keys.len", "\tmarks: u32[+]"][::-1] * (r.random() < 0.5)]
        self.more = next((x.split(": ")[1][:-3] for x in self.lines if x.startswith("\tmore")), None)
        self.marks = any("marks" in x for x in self.lines)
        for i in range(r.randint(2, 6)):
            self.function(f"f{i}")

    def key(self, kind, x):                                 # a value to keep, of something that is only looked at
        return f"<copy {kind} {x}>"

    def function(self, name):
        r = self.r
        b, takes = self.body, [("edit b", "Box<K, V>"), ("k", "K"), *[("v", "V")] * (r.random() < 0.5), *[("xs", "K[]")] * (r.random() < 0.5), *[("n", "u32")] * (r.random() < 0.6), *[("edit w", "V")] * (r.random() < 0.3)]
        self.names, gives = {n for n, _ in takes}, r.choice(["", "u32", "bool", "K", "V"])
        self.lines.append(f"fn {name}({', '.join(f'{n}: {t}' for n, t in takes)}){' -> ' + gives if gives else ''}:")
        if gives in ("K", "V") or r.random() < 0.2:
            self.lines.append("\tneeds b.keys.len > 0")
        if r.random() < 0.3:
            self.lines.append("\tgives b.keys.len < 0xffff_ffff")
        self.lines += ["\tb.n = b.n +% 1"]
        b(1, r.randint(1, 5))
        self.lines += [f"\treturn {self.gives(gives)}"] if gives else []
        self.fns.append((name, [n for n, _ in takes], gives))

    def gives(self, t):
        r = self.r
        return {"u32": lambda: r.choice(["b.n", "b.keys.len", "u32(b.keys[0] == k) if b.keys.len > 0 else 7"]), "bool": lambda: r.choice(["b.n > 3", self.same()]),
                "K": lambda: self.key("K", r.choice(["k", "b.keys[0]"])), "V": lambda: self.key("V", "b.value")}[t]()

    def same(self):
        return self.r.choice(["b.keys.len > 0 and b.keys[0] == k", "alike0(k, k)", *["xs.len > 0 and xs[0] == k"] * ("xs" in self.names), *["b.value == v"] * ("v" in self.names)])

    def body(self, deep, many):
        r, tab = self.r, "\t" * deep
        for _ in range(many):
            self.n += 1
            what, i = r.randrange(20), self.n
            if what == 0 and deep < 4:
                self.lines.append(f"{tab}if {self.same()}:")
                self.body(deep + 1, r.randint(1, 2))
            elif what == 1 and deep < 4:
                self.lines.append(f"{tab}for x{i}, j{i} in {'xs' if 'xs' in self.names else 'b.keys'}:")
                self.lines.append(f"{tab}\tif x{i} == k: b.n +%= j{i}")
            elif what == 2 and deep < 4 and not self.marks:
                self.lines.append(f"{tab}for i{i} in 0..<b.keys.len:")
                self.lines += [f"{tab}\tkeep b.keys.len > 0"] * (r.random() < 0.5) + [f"{tab}\tif b.keys[i{i}] == k: b.keys[i{i}] = {self.key('K', 'k')}"]
            elif what == 3:
                self.lines.append(f"{tab}b.keys.add({self.key('K', 'k')})")
                self.lines += [f"{tab}b.marks.add(b.keys.len - 1)"] * self.marks
            elif what == 4 and "v" in self.names:
                self.lines.append(f"{tab}b.value = {self.key('V', 'v')}")
            elif what == 5 and self.fns:
                name, takes, gives = r.choice(self.fns)
                if set(takes) <= self.names | {"n"}:
                    args = [{"edit b": "edit b", "n": str(r.randrange(9))}.get(n, n) for n in takes]
                    if any(x == name for x, *_ in self.fns) and "needs b.keys.len > 0" in "\n".join(self.lines[next(j for j, x in enumerate(self.lines) if x.startswith(f"fn {name}(")):][:2]):
                        self.lines.append(f"{tab}if b.keys.len == 0: b.keys.add({self.key('K', 'k')})")
                    call = f"b.{name}({', '.join(args[1:])})" if r.random() < 0.5 else f"{name}({', '.join(args)})"
                    self.lines.append(f"{tab}let c{i} = {call}" if gives else f"{tab}{call}")
                    self.lines += [f"{tab}if {self.same()}: b.n +%= 1"] * (r.random() < 0.3)
            elif what == 6:
                self.lines.append(f"{tab}var l{i}: K[+]")
                self.lines += [f"{tab}l{i}.add({self.key('K', 'k')})", f"{tab}b.n = l{i}.len"]
                self.lines += [f"{tab}b.keys = <take K edit l{i}>"] * (not self.marks)
            elif what == 7 and self.more in ("K", "V"):
                self.lines.append(f"{tab}if b.more.len > 9: b.more.cut(3)")
                self.lines.append(f"{tab}b.more.add({self.key(self.more, 'k' if self.more == 'K' else 'b.value')})")
            elif what == 8 and self.words:
                self.lines.append(f"{tab}var s{i} = {self.key('K', 'k')}")
                self.lines += [f"{tab}for y{i} in b.keys: s{i} = s{i} {r.choice(['+%', '^', '|', '*%'])} y{i}", f"{tab}if s{i} < k: b.n = {self.key('u32', 'b.n')}"[:0] or f"{tab}if s{i} < k: b.n +%= 1"]
            elif what == 9:
                self.lines.append(f"{tab}let p{i} = Box<K, V>(keys: [], value: {self.key('V', 'b.value')}, n: {r.randrange(99)}{', more: []' * bool(self.more)}{', marks: []' * self.marks})")
                self.lines.append(f"{tab}b.n = max(b.n, p{i}.n)")
            elif what == 10 and "n" in self.names:
                self.lines.append(f"{tab}while b.n < n: b.n += 1")
            elif what == 12:
                self.lines += [f"{tab}if b.keys.len > 0:", f"{tab}\tvar t{i} = <take K edit b.keys[0]>", f"{tab}\tif t{i} == k: b.n = 1", f"{tab}\tb.keys[0] = <take K edit t{i}>"]
            elif what == 13 and "edit w" in self.names:
                self.lines += [f"{tab}w = {self.key('V', r.choice(['b.value', *['v'] * ('v' in self.names)]))}", f"{tab}b.value = <take V edit w>"]
            elif what in (15, 16) and deep < 4:              # what a turn does becomes a function, and it may be the only one that asks for some copy
                x, j = f"x{i}", f"j{i}"
                self.lines += [f"{tab}var m{i}: u32 = 0", f"{tab}for {x}, {j} in {'xs' if 'xs' in self.names else 'b.keys'} at once:"]
                self.lines += [f"{tab}\t{r.choice([f'if alike{r.randrange(2)}({x}, k): m{i} = max(m{i}, {j})', f'if {x} == k: m{i} +%= {j}', f'if {x}.alike0(k): break'])}"]
                self.lines += [f"{tab}b.n +%= m{i}"]
            elif what == 17 and self.words:
                self.lines += [f"{tab}for edit x{i} in b.keys at once: x{i} = {r.choice([f'x{i} +% k', f'least(x{i}, k)', f'k.least(x{i})'])}"]
            elif what == 18 and self.words and deep < 4:     # blocks of turns, with a call in each turn
                self.lines += [f"{tab}for i{i} in 0..<b.keys.len: b.keys[i{i}] = {r.choice([f'least(b.keys[i{i}], k)', f'Two(one: k, two: b.keys[i{i}]).turned().one', f'b.keys[i{i}].least(k)'])}"]
            elif what == 11 and not self.marks:
                self.lines.append(f"{tab}if b.keys.len > 3: b.keys.pop()")
            else:
                self.lines.append(f"{tab}b.n = b.n +% {r.randrange(1, 99)}")

    def __call__(self, kinds, by_hand=None):
        """The program for these pairs of types, or with the one pair written in."""
        text = "\n".join(self.lines)
        if by_hand is None:
            text = re.sub(r"<(copy|take) \w+ ([^>]*)>", r"\1(\2)", text).replace("<K, V>", "[K, V]").replace("<A, B>", "[A, B]").replace("<B, A>", "[B, A]")
        else:
            by = {"K": by_hand[0], "V": by_hand[1], "u32": "u32"}
            text = re.sub(r"<[AB], [AB]>", "", re.sub(r": [AB]\b(?=\n)", ": K", text))
            text = re.sub(r"<(copy|take) (\w+) ([^>]*)>", lambda m: f"{m[1]}({m[3]})" if by[m[2]] in OWNERS or "edit l" in m[3] else m[3].replace("edit ", ""), text)
            loan = lambda m: f": {by[m[1]].replace('[+]', '[]')}{m[2]}"       # what is only read, and has a list, is given as a piece
            text = "\n".join(re.sub(r"(?<!edit \w): ([KV])([,)])", loan, x) if x.startswith(("fn ", "inline fn ")) else x for x in text.split("\n"))
            text = "\n".join(re.sub(r"\b[KV]\b", lambda m: by[m[0]], x) for x in text.replace("<K, V>", "").split("\n"))
        for i, (k, v) in enumerate(kinds):
            text += f"\npub fn use{i}(n: u32) -> u32:\n\tvar b: Box{'' if by_hand else f'[{k}, {v}]'}\n\tvar k: {k}\n\tvar v: {v}\n\tvar w: {v}\n\tb.keys.add({'k' if k not in OWNERS else 'copy(k)'})\n"
            for name, takes, gives in self.fns:
                call = f"{name}({', '.join({'xs': 'b2', 'edit b': 'edit b'}.get(x, x) for x in takes)})"
                text += f"\tlet b2 = copy(b.keys)\n\t{'let r = ' if gives else ''}{call}\n".replace("b2", f"b_{name}").replace("let r", f"let r_{name}")
            text += "\treturn b.n\n"
        return text + "\n"


def c_of(text):
    """The C of each function, with names as they are without types."""
    with tempfile.TemporaryDirectory() as d:
        Path(d, "it.lsrr").write_text(text)
        g = Program(Path(d, "it.lsrr"))
        if not g.errors:
            library(g, marks=True)                          # with marks every copy stays, so each of them can be looked at
    if g.errors:
        raise ValueError("\n".join(f"{g.where(e.at)}: {e.what}" for e in g.errors[:4]))
    return g, {n: f"{x['head']} {{{x['text']}}}" for n, x in g.made.items() if x["text"]}


def look(seed):
    made = Text(seed)
    r = random.Random(seed)
    some = WORDS if made.words else WORDS + OWNERS + ["Point"]
    kinds = list(dict.fromkeys((r.choice(some), r.choice(WORDS + OWNERS)) for _ in range(3)))
    try:
        g, all_ = c_of(made(kinds))
    except ValueError as e:
        try:                                                # then the one written by hand has to be wrong as well
            [c_of(made([kind], kind)) for kind in kinds]
        except ValueError:
            return "both wrong", 0
        return f"seed {seed}: only the one for many types is wrong: {e}", 0
    same = 0
    for kind in kinds:
        end = "".join("__" + t.replace("[+]", "_l") for t in kind)
        try:
            _, one = c_of(made([kind], kind))
        except ValueError as e:
            return f"seed {seed}: only the one written by hand is wrong, {kind}: {e}", 0
        plain = lambda text: re.sub(r"\b((?:f|T|S)_(?:alike[01]|least|turned|Two))__\w+", r"\1", re.sub(r"#line .*\n", "", re.sub(r"\b(CALL\(|HIT\(|l\d+_[a-z]+)\d+", r"\1", text)))      # the numbers that are only counted
        for name, *_ in made.fns:
            a, b = plain(all_.get(f"f_{name}{end}", "nothing")).replace(end, ""), plain(one.get(f"f_{name}", "nothing"))
            if a != b:
                x, y = next(((x, y) for x, y in zip(a.split("\n"), b.split("\n")) if x != y), (a[:200], b[:200]))
                return f"seed {seed}: {name} for {kind} is not what was written by hand:\n    {x[:300]}\n    {y[:300]}", 0
            same += 1
    return "", same


# What `--plant` changes in the compiler: where, what, and by what.
PLANTS = [
    ("generic.py", 'loans = lambda mode, t, raw: ("loan", written(by[raw][1])) if', 'loans = lambda mode, t, raw: ("list", written(by[raw][1])) if'),
    ("generic.py", "out += words(by[w], here)", "out += words(list(by.values())[0], here)"),
    ("generic.py", '"".join("__" + short(t) for t in by.values())', '"__" + short(list(by.values())[0])'),
    ("lists.py", "if self.d[2] in self.g.copies and not self.g.owns(t := self.type_of(e[2])) and not loan(t):", "if False:"),
    ("generic.py", 'if mode == "read" and isinstance(raw, str)', 'if isinstance(raw, str)'),
]


def plant():
    """Each change in a copy of the compiler, and what this says about it."""
    missed = 0
    for file, old, new in PLANTS:
        with tempfile.TemporaryDirectory() as d:
            here = Path(d, "r")
            shutil.copytree(ROOT, here, ignore=shutil.ignore_patterns("blocks", "__pycache__"))
            text = (here / file).read_text()
            assert text.count(old) == 1, old
            (here / file).write_text(text.replace(old, new))
            done = sp.run([sys.executable, "-B", here / "tests/kinds.py", "1", "40"], capture_output=True, text=True)
        said = (done.stdout + done.stderr).strip().split("\n")
        print(f"{'noticed' if done.returncode else 'NOT NOTICED'}: {new.strip()}\n    {said[0][:160]}")
        missed += not done.returncode
    return missed


def main():
    if "--plant" in sys.argv:
        return bool(plant())
    args = [int(x) for x in sys.argv[1:] if x.isdigit()]
    first, many = args[0] if args else 1, args[1] if len(args) > 1 else 60
    with ProcessPoolExecutor(6) as pool:
        got = list(pool.map(look, range(first * 100_000, first * 100_000 + many)))
    bad, both = [x for x, _ in got if x and x != "both wrong"], sum(x == "both wrong" for x, _ in got)
    print(*bad[:5], sep="\n", end="\n" * bool(bad))
    print(f"{many} programs, {sum(n for _, n in got)} copies are what was written by hand, {both} programs are wrong both ways, {len(bad)} differ")
    return bool(bad) or both > many // 4


if __name__ == "__main__":
    __import__("checker").there()
    sys.exit(main())
