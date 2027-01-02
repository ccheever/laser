"""Does a proof know what was written to an element of which nobody knows the number? any_element.py [SEED MANY [PROCESSES]] [--show] [--plant], or any_element.py --questions [FILE…]

CBMC 6.11 loses some of what is written there by an address, so no question may hold one that it can take apart: see `unsure_of` in content.py.
@ref LLP 0068.023#an-address-that-cbmc-takes-apart — which addresses these are, and what `stops` showed because of them

First come the shapes in any_element.lsr. Then random programs with a way through random records and arrays to one word. It is written by names for places, calls, loans of a part, and views of one as an
array, and read again in the same ways. Each program claims four things of it, and it is known which of them are so. If one is shown that isn't, the prover has lost something.
`--plant` leaves the repair out, and then some have to be shown that aren't so.

An address that is only read makes nothing wrong shown, but something true stays open. So `unsure` looks for each such address in the C itself: in every question of the random programs, and with `--questions` in those of all tests and
examples.
There it also tells of each function that can't be asked about because of a mistake in the tool.
"""
import collections
import contextlib
import io
import os
import random
import re
import sys
import tempfile
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent), str(HERE)]
os.environ.setdefault("LASER_CACHE", tempfile.mkdtemp())
import laser  # noqa: E402
import stops  # noqa: E402
from question import question  # noqa: E402
from syntax import Wrong  # noqa: E402

SIZE = {"u8": 1, "u16": 2, "u32": 4, "u64": 8}
SHAPES = HERE / "any_element.lsr"


class Types:
    """Random types: a word, ("array", type, how many), ("list", type) or ("record", name, fields)."""

    def __init__(self, r):
        self.r, self.records, self.many = r, [], 0
        self.word = r.choice([None, "u8", "u32", "u32", "u64"])       # if all words are the same, everything can be seen as an array of them

    def fresh(self, x):
        self.many += 1
        return f"{x}{self.many}"

    def any(self, deep):
        r, k = self.r, self.r.random()
        if deep <= 0 or k < 0.1:
            return self.word or r.choice([*SIZE])
        if k < 0.55:
            return "array", self.any(deep - 1), 20 if r.random() < 0.04 else r.choice([2, 3, 3, 4, 5])
        return ("list", self.any(deep - 1)) if k < 0.58 and not self.word else self.record([deep - 1, *(deep - r.choice([1, 2]) for _ in range(r.choice([0, 1, 1, 2, 2, 3])))])

    def record(self, deeps):
        name, fields = self.fresh("R"), [(self.fresh("f"), self.any(d)) for d in deeps]
        self.r.shuffle(fields)
        self.records.append(("record", name, fields))
        return self.records[-1]

    def say(self, t):
        return t if isinstance(t, str) else t[1] if t[0] == "record" else self.say(t[1]) + (f"[{t[2]}]" if t[0] == "array" else "[+]")


def deep(t):
    return 0 if isinstance(t, str) else 1 + (max(deep(x) for _, x in t[2]) if t[0] == "record" else deep(t[1]))


def words(t):
    """How many words this has, if all are the same."""
    return 1 if isinstance(t, str) else sum(words(x) for _, x in t[2]) if t[0] == "record" else words(t[1]) * t[2]


class Way:
    """A way from `s` down to a word. Each step has its text, the type that it leads to, and for a view how many words lie before it: a number of them, and an index with how many words each one takes."""

    def __init__(self, r, root):
        self.r, self.steps, self.needs, self.apart, self.indexes, t = r, [], {}, [], [], root
        while not isinstance(t, str):
            if t[0] == "record":
                f, x = max((r.choice(t[2]) for _ in range(3)), key=lambda x: deep(x[1])) if r.random() < 0.8 else r.choice(t[2])
                before = t[2][:[n for n, _ in t[2]].index(f)]
                self.steps.append((f".{f}", x, before, None))
            else:
                x = t[1]
                k = "?" if t[0] == "list" else r.choice(["?", 0, 0, 0, r.randrange(t[2])] if self.indexes else ["?", "?", "?", 0])
                if k == "?":
                    k = f"i{len(self.indexes)}"
                    self.needs[k] = f"{k} < {t[2]}" if t[0] == "array" else f"{k} < {self.to()}.len"
                    self.apart += [f"{k} > 0"] * (t[0] == "list" or r.random() < 0.9)       # element 0 is the one that is never lost
                    self.indexes.append(k)
                self.steps.append((f"[{k}]", x, [], (k, x)))
            t = x
        self.word = t

    def worth(self):
        """The prover loses only what lies in an element that nobody knows, and there in the first element of another array."""
        return len(self.indexes) and 1 + ("[0]" in re.split(r"\[i\d\]", self.to())[-1])

    def to(self, end=None, start=0, front="s"):
        return front + "".join(x for x, *_ in self.steps[start:end])

    def in_words(self, start):
        """The number of the word behind these steps, counted in words."""
        number, out = 0, []
        for _, _, before, at in self.steps[start:]:
            number += sum(words(x) for _, x in before)
            if at and isinstance(at[0], int):
                number += at[0] * words(at[1])
            elif at:
                out.append(f"{at[0]} * {words(at[1])}")
        return " + ".join([*out, str(number)])


class Programs:
    """One random program and what it claims."""

    def __init__(self, seed):
        self.r = r = random.Random(seed)
        self.types, self.helpers, self.functions = Types(r), [], []
        self.root = self.types.record([4, *(r.choice([0, 1, 2]) for _ in range(r.choice([0, 1, 1, 2])))])
        self.way, self.value = max((Way(r, self.root) for _ in range(6)), key=Way.worth), r.choice([1, 5, 7])
        self.plain = r.random() < 0.6                       # who reads in the way in which it was written may see a lost write as well
        if self.way.indexes:
            self.claims()

    def text(self):
        records = "".join(f"record {n}:\n" + "".join(f"\t{f}: {self.types.say(t)}\n" for f, t in fs) for _, n, fs in self.types.records)
        return records + "".join(self.helpers) + "".join(self.functions)

    def other(self, x):
        """The same with another index in one place, which is `j` there."""
        return x.replace(f"[{self.moved}]", "[j]").replace(f"{self.moved} *", "j *").replace(f"{self.moved} <", "j <")

    def lines(self, end, change=lambda x: x):
        """Down to the word by names for places, views and at last a call or a statement. `end` says what stands there."""
        r, way, at, here, L, types = self.r, self.way, 0, "s", [], self.types
        mode = "edit" if end == "write" else "read"
        if mode == "read" and self.plain:
            return [f"let {end} = {change(way.to())}"]
        while True:
            t, left, k = way.steps[at - 1][1] if at else self.root, len(way.steps) - at, r.random()
            rest = change(way.to(start=at, front=""))
            first = mode == "edit" and not at               # begin with a name for an element that nobody knows, or for a part of it
            if left and k < 0.4 + 0.4 * first:
                many, name = r.randint(1, left), types.fresh("p")
                if first and r.random() < 0.8:
                    many = min(left, 1 + way.steps.index(next(x for x in way.steps if x[3] and isinstance(x[3][0], str))) + r.randint(0, 2))
                L.append(f"{mode} {name} = {here}{change(way.to(at + many, at, ''))}")
                here, at = name, at + many
            elif left and at and k < 0.55 and types.word and 1 < words(t) < 100:
                name = types.fresh("v")
                L.append(f"{mode} {name} = {here} as {types.word}[{words(t)}]")
                place = f"{name}[{change(way.in_words(at))}]"
                if r.random() < 0.5:                        # a name for a part of what is seen there
                    name, part = types.fresh("w"), place
                    L.append(f"{mode} {name} = {part}")
                    place = name
                return L + [f"{place} = {self.value}"] if end == "write" else [*L, f"let {end} = {place}"]
            elif left and at and k < 0.75:
                return L + self.call(end, here, at, t, rest, change)
            else:
                return L + [f"{here}{rest} = {self.value}"] if end == "write" else [*L, f"let {end} = {here}{rest}"]

    def call(self, end, here, at, t, rest, change):
        """A function that does the rest of it. One that writes says what is there then, or it doesn't."""
        name, front = self.types.fresh("put" if end == "write" else "get"), change(self.way.to(at))
        used = [n for n in [*self.way.indexes, "j"] if f"[{n}]" in rest]
        needs = [change(self.way.needs[i]).replace(front, "x", 1) for i in self.way.indexes if change(f"[{i}]")[1:-1] in used]
        said = [f"\tneeds {' and '.join(needs)}\n"] * bool(needs) + [f"\tgives x{rest} == {self.value}\n"] * (end == "write" and self.r.random() < 0.8)
        takes = ", ".join([("edit x: " if end == "write" else "x: ") + self.types.say(t), *(f"{n}: u32" for n in used)])
        self.helpers.append(f"fn {name}({takes})" + (f":\n{''.join(said)}\tx{rest} = {self.value}\n" if end == "write" else f" -> {self.way.word}:\n{''.join(said)}\treturn x{rest}\n"))
        c = f"{name}({', '.join(['edit ' * (end == 'write') + here, *used])})"
        return [c if end == "write" else f"let {end} = {c}"]

    def claims(self):
        way, self.moved = self.way, self.r.choice(self.way.indexes)
        needs, place = [*way.needs.values(), *way.apart], way.to()
        behind = way.indexes[way.indexes.index(self.moved):]
        others = [*(self.other(way.needs[i]) for i in behind if self.other(way.needs[i]) != way.needs[i]), f"j != {self.moved}"]
        for name, more, first, then, gives in (("not_as_it_was", [f"{place} != {self.value}"], True, False, "now == was"), ("so_new", [], False, False, f"now == {self.value}"),
                                               ("so_another", others, True, True, "now == was"), ("not_another", others, True, True, "now != was")):
            change = self.other if then else lambda x: x
            body = [*(self.lines("was", change) if first else []), *self.lines("write"), *self.lines("now", change), f"return {gives}"]
            self.functions.append(f"fn {name}(edit s: {self.root[1]}, {', '.join(way.indexes + ['j'] * then)}: u32) -> bool:\n\tneeds {' and '.join(needs + more)}\n\tgives result\n"
                                  + "".join(f"\t{x}\n" for x in body))
        self.read_by_address([*way.needs.values(), *way.apart], place)

    def read_by_address(self, needs, place):
        """Who goes through the array that the word lies in, and who is told what the word was before a call: both only read, and have to read the right one."""
        ints, word, v = ", ".join(self.way.indexes), self.way.word, self.value
        function = lambda name, edit, gives, more, body: self.functions.append(
            f"fn {name}({edit}s: {self.root[1]}, {ints}: u32) -> {'bool' if edit else 'u32'}:\n\tneeds {' and '.join(needs + more)}\n\tgives {gives}\n" + "".join(f"\t{x}\n" for x in body))
        if self.way.steps[-1][3]:
            for name, gives in ("so_counted", "result > 0"), ("not_counted", "result == 0"):
                function(name, "", gives, [f"{place} == {v}"], [f"return count({self.way.to(-1)}, {v})"])
        self.helpers.append(f"fn one_more(edit x: {word}):\n\tgives x == old(x) +% 1\n\tx +%= 1\n")
        for name, then in ("so_one_more", "was +% 1"), ("not_one_more", "was"):
            function(name, "edit ", "result", [], [f"let was = {place}", f"one_more(edit {place})", f"return {place} == {then}"])


# A word of C, with the point in front if it names a field
WORD = re.compile(r'"(?:\\.|[^"\\])*"|(?:\.|->)?[A-Za-z_$][\w$]*|\.?\d[\w.]*|->|&&|\|\||[-+*/%&|^=!<>]=|<<=?|>>=?|\+\+|--|\S')
WAY = re.compile(r" (?:(?:\.|->)[\w$]+|\[)(?= )")            # how a place goes on
ADDRESS = re.compile(r"(?<= [(,*={?:]) &(?= )|(?<= return) &(?= )| (?:HERE|VIEW)(?= \()")
FAR = re.compile(r" (?:AWAY|sizeof|memcpy) \((?= )")         # the one way that is right, and who doesn't look there or takes all the bytes
PLACE = re.compile(r"(?<= )(?:\( \* \w+ \)|[A-Za-z_]\w*)(?= (?:\.|->|\[))")
TURNS = re.compile(r" for \( u(?:32|64) (\w+) = \w+ ; \1 < \w+ ; \1 \+\+ \)")


def closed(x, i):
    """Where the brackets end that begin here."""
    deep = 0
    for k in range(i, len(x)):
        deep += (x[k] in "([{") - (x[k] in ")]}")
        if not deep:
            return k


def place(x, i):
    """Where the place ends that begins here, with a name or with brackets."""
    i = x.index(" ", i + 1) if x[i + 1] != "(" else closed(x, i + 1) + 1
    i = closed(x, i + 1) + 1 if x[i + 1] == "(" else i      # a call, or what stands in brackets
    while m := WAY.match(x, i):
        i = m.end() if x[m.end() - 1] != "[" else closed(x, m.end() - 1) + 1
    return i


def unsure(line):
    """Has this line the address of something in an element, and nobody knows its number? An array is an address by itself unless somebody goes on into it. A loop with a known end is fine, because its turns stand there one by one."""
    x = "" if line.lstrip().startswith("#") else f" {' '.join(WORD.findall(line.split('//')[0]))} "
    while m := FAR.search(x):
        x = f"{x[:m.start()]} 0{x[closed(x, m.end() - 1) + 1:]}"
    known = {*TURNS.findall(x), "u8", "u16", "u32", "u64", "i8", "i16", "i32", "i64"}
    places = [x[m.end():place(x, m.end()) if m[0] == " &" else closed(x, m.end() + 1) + 1] for m in ADDRESS.finditer(x)]
    places += [p for m in PLACE.finditer(x) if (p := x[m.start() - 1:place(x, m.start() - 1)]).endswith((" .a", " ->a"))]
    return any(not w[0].isdigit() and w not in known for p in places for i in re.findall(r" \[ ([^\[\]]*) \]", p) for w in re.findall(r"\w+", i))


LOST = ("l3_p = HERE(T_Item, (*p_s).items_.a[t1]);", "bool t4 = f_first(3, &(*p_s).items_.a[t1].row_);", "A8_u8 *t6 = VIEW(A8_u8, T_Pt, s_.pts_.a[t5]);", "u32 t = f(&s_.a[2].b[t5].c_[1], 1);", "return &x.a[i_];",
        "for (u32 k = 0; k < t7; k++) even_C_u8(&x.a[t2].v);", "u32 t6 = (*&(*p_s).items_.a[t5].row_.a[0]);", "u32 t = count_u32((*p_s).items_.a[t3].row_.a, 3u, 7);", "S_u32 t2 = {of_C_u32(p_r->rs_.a[t1].xs_.a, 8), 0, 8};")
SURE = ("l3_p = HERE(T_Item, (*p_s).items_.a[((u32)2ull)]);", "A8_u8 *t6 = VIEW(A8_u8, T_Pt, (*AWAY(T_Pt, s_.pts_.a[t5])));", "for (u32 i0 = 0; i0 < 4; i0++) { even_C_u8(&x.a[i0].v); }", "t3 = s_.a[t1].b_ & y_.a[t2];",
        "u32 t = count_u32(AWAY(u32, (*p_s).items_.a[t3].row_.a), 3u, 7);", "t3 = (*p_s).items_.a[t3].row_.a[1];", "u32 t = count_u32((*p_s).row_.a, 3u, 7);", "A3_u32 t = (*p_s).items_.a[t3].row_;")


def all_questions():
    wrong = [f"nobody has anything against {x}" for x in LOST if not unsure(x)] + [f"this is fine: {x}" for x in SURE if unsure(x)]
    files = [Path(x) for x in sys.argv[1:] if x.endswith(".lsr")] or sorted([*HERE.glob("*.lsr"), *(HERE.parent / "examples").glob("*.lsr"), *(HERE.parent / "std").rglob("*.lsr")])
    with ProcessPoolExecutor(min(6, os.cpu_count() or 4)) as pool:
        many, found = zip(*pool.map(asked_of, files))
    wrong += sum(found, [])
    print(f"any_element: {sum(many)} questions about {len(files)} files. In {len(wrong)} places there is the address of an element, and nobody knows which one, or a function that can't be asked about")
    print("\n".join(wrong[:20]) or "as it should be")
    return bool(wrong)


def asked_of(path):
    """How many questions there are about this file, and the lines in them that have such an address, or the functions that can't be asked about though they should."""
    many, out = 0, []
    with contextlib.suppress(Wrong):                        # some files are there to be refused
        g = stops.Model(path)
        for d in g.fns("fn"):
            try:
                text = question(g, d) if g.function(d) else ""
            except Wrong as e:                              # some functions can't be asked about, such as those that wait
                out += [f"{path.name} {d[2]}: {e.what[:200]}"] * ("mistake in the tool" in e.what)
                continue
            many += 1
            out += [f"{path.name} {d[2]}: {x.strip()[:200]}" for x in text.split("\n") if unsure(x)]
    return many, out


def left_out():
    """The model as it was before the repair."""
    stops.Proof.unsure_of = lambda self, c: False


def answers(path, plant=False):
    """For each function in there that claims something: is it shown? Or why nobody can say."""
    if plant:
        left_out()
    try:
        g = stops.Model(path)
    except Wrong as e:
        return {"": f"refused: {e.what}"}
    out = {}
    for d in g.fns("fn"):
        if d[2].startswith(("so_", "not_")):
            why = g.function(d) and g.made[g.cname(d)].get("why")
            got = why or stops.answer(laser.CBMC, question(g, d), 30.0)
            out[d[2]] = f"no answer: {got}" if not isinstance(got, dict) else "late" if got.get("late") else "open" if got["open"] else "shown"
    return out


def said_of(path, plant=False):
    """The same, and what the tool said of its own mistakes."""
    with contextlib.redirect_stderr(io.StringIO()) as said:
        got = answers(path, plant)
    return got, [x for x in said.getvalue().splitlines() if "mistake in the tool" in x]


def one(job):
    seed, plant = job
    p = Programs(seed)
    if not p.way.indexes:
        return seed, "", ({}, [])
    with tempfile.TemporaryDirectory() as d:
        path = Path(d, "one.lsr")
        path.write_text(p.text())
        got, said = said_of(path, plant)
        return seed, p.text(), (got, said + ([] if plant else asked_of(path)[1]))


def main():
    if "--questions" in sys.argv:
        return all_questions()
    words = [x for x in sys.argv[1:] if not x.startswith("--")]
    plant, show = "--plant" in sys.argv, "--show" in sys.argv
    seed, many, processes = (int(x) for x in [*words, *("1", "150", str(min(8, os.cpu_count() or 4)))[len(words):]])
    (fixed, wrong), count = said_of(SHAPES, plant), collections.Counter()
    lost = [n for n, how in fixed.items() if n.startswith("not_") and how == "shown"]
    wrong += [f"{SHAPES.name} {n}: {how}" for n, how in fixed.items() if how != ("open" if n.startswith("not_") else "shown")]
    with ProcessPoolExecutor(processes) as pool:
        for s, text, (got, said) in pool.map(one, [(s, plant) for s in range(seed, seed + many)], chunksize=2):
            wrong += [f"seed {s}: {x[:300]}" for x in said]
            for n, how in got.items():
                count[n.split("_")[0], how.split(":")[0]] += 1
                if n.startswith("not_") and how == "shown":
                    lost.append(f"seed {s}, {n}")
                if n.startswith("not_") and how == "shown" or how.startswith(("no answer", "refused")):
                    wrong.append(f"seed {s}, {n}: {how[:200]}" + f"\n{text}" * show)
    shown, so = count["so", "shown"], sum(k for (x, _), k in count.items() if x == "so")
    print(f"any_element: {len(fixed)} fixed claims and {sum(count.values())} random ones, of which {so} are so, and {shown} of these are shown. {len(lost)} are shown that aren't")
    if plant:
        print("\n".join(lost[:20]))
        return not any("seed" in x for x in lost)           # then this test would see nothing
    print("\n".join(wrong[:12]) or "as it should be")
    return bool(wrong)


if __name__ == "__main__":
    sys.exit(main())
