"""Do loops that take many turns at a time, or jump from arm to arm, do the same as they were written? python3 -B tests/loops.py [FROM TO] [--undefined]

Random loops, built both ways, get the same arrays. Then they have to give the same answer, or stop with the same words, and
leave the same behind in every array. FROM and TO number the programs, and each has 50 loops. With `--undefined`, Clang also
looks for things that C does not define."""
import random, re, subprocess as sp, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

TOOL = Path(__file__).resolve().parent / "anything.py"
sys.path.insert(0, str(TOOL.parent.parent))
BITS = {"u8": 8, "u16": 16, "u32": 32, "u64": 64, "i8": 8, "i16": 16, "i32": 32, "i64": 64}
RECORDS = {"Two": {"a": "u8", "b": "u8"}, "Four": {"kind": "u8", "sign": "i8", "wide": "u16"}, "Eight": {"n": "u32", "x": "u16", "y": "u8", "z": "u8"}, "Odd": {"p": "u8", "q": "u8", "r": "u8"},
           "Large": {"key": "u64", "left": "i32", "right": "u32"}, "Run": {"len": "u16", "at": "u16"}, "Row": {"tag": "u16", "at[0]": "u16", "at[1]": "u16", "at[2]": "u16"}}
BOX = 70                                                    # elements of the arrays that a function or a record has itself
LOOPS, NOTHING = 50, (0,) * 7


class Loop:
    """One function with one loop. It is always a right program, or nearly."""

    def __init__(self, r, k):
        self.r, self.k, self.kinds = r, k, random.Random(k)
        some = r.choice([["u8"], ["u32"], ["u8", "u16", "u32"], ["i32", "i16"], ["i8", "u8"], ["i32", "u32"], ["u64", "u32"], ["i64", "u64"], list(BITS)])      # few kinds of words, or none becomes a vector
        self.words = some
        self.arrays = {n: r.choice(some if r.random() < 0.7 else [*RECORDS, "bool"]) for n in "xyz"[:r.choice([1, 2, 2, 3])]}
        self.edits = [n for n in self.arrays if r.random() < 0.4]
        self.names = {"k": r.choice(some), "m": "u32", "LIMIT": "u8", "x.len": "u32"}       # what an expression may use, and its type
        self.given, self.before = dict(self.arrays), []     # the arrays that C hands over, and what stands before the loop
        self.box = r.choice([r.choice(some), "Run", r.choice(list(RECORDS))]) if r.random() < 0.25 else None
        if self.box:                                        # a record with arrays in it, one of them a table
            self.arrays.update({"box.items": self.box, "box.more[1]": self.box})
            self.edits += [n for n in ("box.items", "box.more[1]") if r.random() < 0.6]
            self.names["box.len"] = "u32"
        if r.random() < 0.2:
            self.arrays["own"] = r.choice(some)
            self.before.extend([f"var own: {self.arrays['own']}[{BOX}]", f"if k > 3: own[{r.randrange(BOX)}] = 5"])
            self.edits += ["own"] * (r.random() < 0.7)
        for n in list(self.arrays):                         # the same array once more, under another name
            if r.random() < 0.15:
                mode = "edit" if n in self.edits and r.random() < 0.5 else "read"
                lo = r.choice(["0", "0", "1", "2"])
                name = f"{n[0]}_again"
                if name in self.arrays:
                    continue
                self.before += [f"if {n}.len < 3: return 0", f"{mode} {name} = {n}[{lo}..<{n}.len{r.choice(['', '', ' - 1'])}]"]
                self.arrays[name] = self.arrays[n]
                self.edits += [name] * (mode == "edit")
        if r.random() < 0.1:                                # a name of its own that hides the constant
            self.before.append("let LIMIT = k")
            self.names["LIMIT"] = self.names["k"]
        self.far = []                                       # numbers that begin somewhere else, as in `xs[y * wide + x]`
        if r.random() < 0.25:
            self.before += ["let by = m & 3", "let half = m / 2"]
            self.names.update({"by": "u32", "half": "u32"})
            self.far = ["by + i", "i + by", "half + i", "half + i", "by * 3 + i", "i + by + 1", "half + i - 1", "half - by + i", "1 + (half + i)", "(half +% by) + i", "i + w0", "half"]
        self.vars, self.deep = {}, 0

    def index(self, else_):
        """The number of an element, if it isn't that of the turn."""
        x = self.r.choice(self.far) if self.far and self.r.random() < 0.4 else else_
        return else_ if "w0" in x and self.vars.get("w0", "i")[0] == "i" else x

    def literal(self, t):
        return str(self.r.choice([0, 1, 2, 3, 5, 7, 10, 34, 100, 127] + [2 ** (BITS[t] - 1) - 1] + ([255, 2 ** BITS[t] - 1] if t[0] == "u" else [])))

    def leaf(self, t):
        """A value of type t, or of a smaller one that fits."""
        fits = lambda x: x and x in BITS and (x == t or x[0] == "u" and BITS[x] < BITS[t] or x[0] == t[0] and BITS[x] < BITS[t])
        have = [n for n, x in self.names.items() if fits(x)]
        for n, x in self.arrays.items():
            at = "i" if self.r.random() < 0.95 else self.r.choice(["i + 1", "i - 1", "m", "0", "0", "2"])
            at = self.index(at)
            have += [f"{n}[{at}]"] * 3 if fits(x) else [f"{n}[{at}].{f}" for f, y in RECORDS.get(x, {}).items() if fits(y)]
        if self.box and fits(self.box):
            have += ["box.more[i][i]", "box.more[2][i]", "box.items[1]"] + ["row[i]"] * ("row" in self.names)
        if self.box in RECORDS:
            have += [f"box.items[{k}].{f}" for k in (0, 33) for f, y in RECORDS[self.box].items() if fits(y)]
        if t[0] == "u" and fits(self.names.get("i")) and self.r.random() < 0.1:
            return self.r.choice(["(i - 1)", "(i + 2)", *["(k + i)"] * 2 * fits(self.names["k"])])
        if self.r.random() < 0.2 or not have:
            return self.literal(t)
        return self.r.choice(have)

    def value(self, t, deep=2):
        """An expression of type t, mostly with a type of its own if it is a number."""
        r = self.r
        if t[0] == "i" and r.random() < 0.04:
            return f"abs({self.leaf(t)})"
        if r.random() < 0.12:                               # numbers take their type from what is around them
            n, x, y = self.literal(t), self.leaf(t), self.leaf("u32")
            either = f"({n} if {self.truth(0)} else {self.literal(t)})"
            return r.choice([either, f"min({n}, {self.literal(t)})", f"max({x}, {n})", f"({r.choice('123')} << {y})", f"({r.choice('15')} << ({y} & {r.choice([7, 15, 31, 63])}))", f"({either} {r.choice('+*|')} {x})",
                             f"(~{x})", f"rotl({x}, {y})", f"{t}(TAB[{r.randrange(4)}])", f"({n} if fine(may_{t}({x})) else {x})", f"({x} if may_{t}({x}) == Fault.Bad else {n})"])
        if deep == 0 or r.random() < 0.25:
            x = self.leaf(t)
            return f"{t}({x})" if r.random() < 0.8 else x
        a, b = self.value(t, deep - 1), self.value(t, deep - 1)
        how = r.random()
        if how < 0.45:
            return f"({a} {r.choice(['+'] * 6 + ['-', '*', '*', '+%', '-%', '*%', '&', '|', '^', '-%'])} {b})"
        if how < 0.52:
            return f"({a} {r.choice(['/', '%'])} {self.r.choice([b, f'({b} | 1)', '3', '10'])})"
        if how < 0.62:
            return f"({a} {r.choice(['<<', '>>'])} {r.choice(['1', '1', '3', '7', '31', 'm'])})"
        if how < 0.76:
            return f"{t}({self.value(r.choice(self.words), deep - 1)})"
        if how < 0.82:
            return f"{r.choice(['min', 'max'])}({a}, {b})"
        if how < 0.9:
            return f"({a} if {self.truth(1)} else {b})"
        k, way = r.randrange(4), self.kinds.random()
        return (f"help{k}_{t}({a}, {b})" if way < 0.6 else f"any{k}({a}, {b})" if way < 0.75 else f"{a}.any{k}({b})" if way < 0.85 else f"by_way({a}, {b}, help{k}_{t})" if way < 0.9
                else f"{r.choice(['Duo(one: {1}, two: {0})', 'swapped(Duo(one: {0}, two: {1}))', 'Duo(one: {1}, two: {0}).swapped().swapped()']).format(a, b)}.two")

    def truth(self, deep=1):
        r = self.r
        if deep and r.random() < 0.35:
            return f"({self.truth(deep - 1)} {r.choice(['and', 'or'])} {self.truth(deep - 1)})"
        have = [n for n, x in self.names.items() if x == "bool"] + [f"{n}[i]" for n, x in self.arrays.items() if x == "bool"] + [f"({n} {r.choice(['==', '!='])} Kind.Low)" for n, x in self.names.items() if x == "Kind"]
        if have and r.random() < 0.3:
            return r.choice(have)
        t = r.choice(self.words)
        x = f"{self.value(t, deep)} {r.choice(['<', '<=', '==', '!=', '>', '>='])} {self.literal(t) if r.random() < 0.6 else self.value(t, 0)}"
        return f"not ({x})" if r.random() < 0.1 else f"({x})"

    def rare(self):
        """Something that is seldom true, as a way out should be."""
        t = self.r.choice(self.words)
        return f"{self.value(t, 1)} == {self.literal(t)}" if self.r.random() < 0.7 else self.truth()

    def block(self, tab, n, last=list):
        names, out = dict(self.names), []
        for _ in range(n):
            out += self.statement(tab)
        out += last()
        self.names = names
        return out or [f"{tab}pass"]

    def statement(self, tab):
        r, how = self.r, self.r.random()
        if how < 0.03 and self.box and "row" not in self.names and not self.deep:
            self.names["row"] = None
            return [f"{tab}read row = box.more[{r.choice(['i', '0'])}]"]
        if how < 0.2:
            n, t, records = f"v{len(self.names)}_{self.deep}", r.choice(self.words), [x for x in self.arrays if self.arrays[x] in RECORDS]
            what = r.random()
            if what < 0.3:                                  # something else than a word
                x = r.choice(records) if records and what < 0.15 else None
                line = f"{tab}let {n} = {f'{x}[i]' if x else self.truth() if what < 0.22 else f'Kind.Low if {self.truth()} else Kind.High'}"
                self.names[n] = self.arrays[x] if x else "bool" if what < 0.22 else "Kind"
                self.names.update({f"{n}.{f}": t for f, t in RECORDS[self.arrays[x]].items()} if x else {})
                return [line]
            line = f"{tab}let {n} = {self.value(t)}"
            self.names[n] = t
            return [line]
        if how < 0.45 and self.sums:
            n = r.choice(list(self.sums))
            if self.sums[n] == "u64" and r.random() < 0.15:  # numbers that are only as wide as the sum is
                return [f"{tab}{n} += ({r.choice('124')} if {self.truth(0)} else {r.choice('23')}) << {r.choice([25, 54, 57, 59, 61])}"]
            return [f"{tab}{n} {'-=' if self.sums[n][0] == 'i' and r.random() < 0.3 else '+='} {self.value(self.sums[n], r.choice([1, 2])) if r.random() < 0.5 else self.leaf(self.sums[n])}"]
        if how < 0.6 and self.vars:
            n = r.choice(list(self.vars))
            if self.vars[n] == "bool":
                return [f"{tab}{n} = {r.choice(['', '', f'{n} or ', f'{n} and '])}{self.truth()}"]
            return [f"{tab}{n} {r.choice(['=', '=', '+=', '^=', '+%='])} {self.value(self.vars[n])}"]
        if how < 0.8 and self.edits:
            n = r.choice(self.edits)
            t = self.arrays[n]
            if t == "bool":
                return [f"{tab}{n}[i] = {self.truth()}"]
            if t in BITS:
                return [f"{tab}{n}[{self.index('i')}] {r.choice(['=', '=', '=', '+=', '-%='])} {self.value(t)}"]
            whole = [f"{x}[i]" for x, y in self.arrays.items() if y == t] + [x for x, y in self.names.items() if y == t] * 2
            if r.random() < 0.3:
                return [f"{tab}{n}[i] = {r.choice([r.choice(whole), f'mix_{t}({r.choice(whole)}, {r.choice(whole)})', f'either({r.choice(whole)}, {r.choice(whole)}, {self.truth(0)})'])}"]
            if r.random() < 0.4 and t != "Row":
                return [f"{tab}{n}[i] = {t}({', '.join(f'{f}: {self.value(x, 1)}' for f, x in RECORDS[t].items())})"]
            f = r.choice(list(RECORDS[t]))
            return [f"{tab}{n}[i].{f} {r.choice(['=', '+=', '+%='])} {self.value(RECORDS[t][f], 1)}"]
        if how < 0.92 and self.deep < 2:
            self.deep += 1
            out = [f"{tab}if {self.truth() if r.random() < 0.8 else 'guess(' + self.truth() + ')'}:", *self.block(tab + "\t", r.choice([1, 1, 2]))]
            if r.random() < 0.4:
                out += [f"{tab}else:", *self.block(tab + "\t", 1)]
            self.deep -= 1
            return out
        way = r.random()
        if way < 0.15 and not self.deep:                    # the other side goes on
            sides = [[f"{tab}\tbreak"], self.block(tab + "\t", 1)]
            what = self.rare()
            return [f"{tab}if {what}:", *sides[0], f"{tab}else:", *sides[1]] if way < 0.08 else [f"{tab}if not ({what}):", *sides[1], f"{tab}else:", *sides[0]]
        if way < 0.3 or self.deep and way < 0.5:
            return [f"{tab}assert {r.choice([f'not ({self.rare()})', f'({self.rare()}) == false'])}"]
        if way < 0.45:                                      # changes something, and then leaves
            v = r.choice(list(self.vars) or [None])
            return [f"{tab}if {self.rare()}:", *([f"{tab}\t{v} = {self.value(self.vars[v], 1) if self.vars[v] in BITS else 'true'}"] if v else self.block(tab + "\t", 1)), f"{tab}\t{r.choice(['break', 'break', 'return ' + self.leaf(self.gives)])}"]
        if way < 0.5:                                       # a variable of the turn that changes
            n, t = f"y{len(self.names)}_{self.deep}", r.choice(self.words)
            self.names[n] = t
            return [f"{tab}var {n}: {t} = {self.value(t, 1)}", f"{tab}if {self.truth()}: {n} {r.choice(['=', '+=', '^=', '+%='])} {self.value(t, 1)}"]
        return [f"{tab}if {self.rare()}: {'break' if way < 0.6 else 'return ' + self.leaf(self.gives) if way < 0.85 else 'continue'}"]

    def nasty(self, tab):
        """What is most likely to go wrong: one place under two names, where a turn needs what an earlier one did."""
        r, out = self.r, []
        for n in self.edits:
            if self.arrays[n] == "bool":
                continue
            t, others = self.arrays[n], [m for m in self.arrays if m != n and m[0] == n[0] and self.arrays[m] == self.arrays[n]]
            f = "" if t in BITS else "." + r.choice(list(RECORDS[t]))
            word = t if t in BITS else RECORDS[t][f[1:]]
            out += [f"{tab}{n}[i]{f} = {m}[i]{f} +% {word}(1)" for m in others]
            if n in ("own", "box.items", "box.more[1]"):
                out += [f"{tab}{n}[i]{f} = {n}[{k}]{f} +% {word}(3)" for k in (0, 1, 33)]
        return [r.choice(out)] if out else []

    def steps(self, tab, what, goes):
        """Each turn ends in a `match`, as in an interpreter. What ships goes from each arm straight to the next one."""
        r, out = self.r, [f"{tab}match {what}{self.r.choice([' & 7', ' & 7', ' & 31', ''])}:"]
        for k in range(0, r.choice([3, 5, 7]) * 2, 2):
            jump = [f"{tab}\t\tat {r.choice(['+=', '+%=', '-%=', '='])} {r.choice(['1', '2', '40'])}"] if goes and r.random() < 0.3 else []
            out += [f"{tab}\t{k}{f', {k + 1}' if k % 3 else ''}:", *self.block(tab + "\t\t", r.choice([0, 1, 1, 2])), *jump, *([f"{tab}\t\t{r.choice(['continue', 'break', 'return 0'])}"] if r.random() < 0.15 else [])]
        return [*out, f"{tab}\t_:", *self.block(tab + "\t\t", 1)]

    def text(self):
        r = self.r
        self.gives = r.choice(self.words + ["u64"])
        self.sums = {f"sum{i}": r.choice(["u64", "u32", r.choice(self.words)]) for i in range(r.choice([0, 1, 1, 2]))}
        outer = {f"w{i}": r.choice(self.words * 2 + ["bool"]) for i in range(r.choice([0, 0, 1, 2]))}
        head = [f"\tvar {n}: {t} = {'false' if t == 'bool' else self.literal(t) if r.random() < 0.2 else 0}" for n, t in {**self.sums, **outer}.items()]
        self.vars = dict(outer)
        self.names.update(outer)
        self.names.update({n: t for n, t in self.sums.items() if r.random() < 0.25})       # it also reads them
        for n in [*outer, *self.sums]:                      # a second name for a variable that the loop changes
            if r.random() < 0.1:
                self.before.append(f"read {n}_too = {n}")
                self.names[f"{n}_too"] = {**outer, **self.sums}[n]
        lens = [f"{n}.len" for n in self.arrays]
        if self.box and r.random() < 0.2:
            lens = ["box.more.len"]
        hi = r.choice(lens * 3 + ["m", f"min({lens[0]}, {lens[-1]})", f"min(m, {lens[0]})"])
        if self.far and r.random() < 0.8:
            hi = r.choice(["half", "half", f"{lens[0]} - by" if lens[0] == "x.len" else "half"])
        self.count = r.choice(["u32", "u32", "u32", "u16", "u8", "u64"])
        self.names["i"] = self.count
        steps, goes = r.random() < 0.2 and [f"{n}[i]" for n, t in self.arrays.items() if t[0] == "u"], r.random() < 0.7
        row = [f"\t\tread row = box.more[{r.choice(['i & 1', 'm', '2'])}]"] if steps and self.box and r.random() < 0.7 else []
        self.names.update({"row": None} if row else {})
        if steps and r.random() < 0.6:                      # a name for something that this turn has made
            made = r.choice(steps)
            row.append(f"\t\tread made = [{made}, {made} ^ 5, 9]")
            self.names.update({f"made[{k}]": self.arrays[made[:-3]] for k in range(3)})
            steps.append("made[1]")
        body = row + (self.nasty("\t\t") if r.random() < 0.3 else []) + self.block("\t\t", r.choice([1, 2, 2, 3, 4]), lambda: self.steps("\t\t", r.choice(steps), goes) if steps else [])
        if "let LIMIT = k" in self.before:                  # how much a sum can come to depends on what the name means here
            body += [f"\t\t{n} += {t}(LIMIT)" for n, t in self.sums.items()]
        args = ", ".join(f"{'edit ' if n in self.edits else ''}{n}: {t}[]" for n, t in self.given.items())
        out = " ^ ".join(f"u64({n})" if t == "bool" else f"u64({n} & {2 ** min(63, BITS[t] - (t[0] == 'i')) - 1})" for n, t in {**self.sums, **outer}.items()) or "7"
        box = f"edit box: Box{self.box}, " if self.box else ""
        first = r.choice(["0", "0", "0", "1", f"{self.count}(min(m, {r.choice([9, 90])}))"])
        last = {"u32": hi, "u64": f"u64({hi})"}.get(self.count, f"{self.count}(min({hi}, {2 ** BITS[self.count] - 1}))")
        around = f"for i in {first}..<{last}:"
        if steps and goes:                                  # where it wants to, but not forever
            head += ["\tvar at: u32 = 0", "\tvar left: u32 = 0"]
            around, body = f"while {r.choice(['at < ' + hi, 'true'])}:", [f"\t\tlet i = {self.count}(at)", "\t\tleft += 1", "\t\tif left > 300: break", f"\t\tat {r.choice(['+=', '+%='])} 1", *body]
        return "\n".join([f"pub fn loop{self.k}({args}, {box}k: {self.names['k']}, m: u32, edit out: u64[]) -> {self.gives}:", *head, *("\t" + x for x in self.before), *self.around(around, body),
                          f"\tif out.len > 0: out[0] = {out}", "\treturn 0"])

    def around(self, head, body):
        """Where the loop stands: by itself, in another one, or twice in a row."""
        r, how = self.r, self.r.random()
        far = lambda lines: ["\t" + x for x in lines]
        if how < 0.6:
            return ["\t" + head, *body]
        if how < 0.75:
            return [f"\tfor j in 0..<{r.choice(['2', '3', 'min(m, 4)'])}:", "\t\t" + head, *far(body)]
        if how < 0.85:
            return ["\tvar j: u32 = 0", "\twhile j < 3:", "\t\tj += 1", "\t\t" + head, *far(body), *([f"\t\tif {self.rare_outside()}: break"] if r.random() < 0.5 else [])]
        if how < 0.93:
            return ["\t" + head, *body, "\t" + head.replace("for i ", "for i2 "), *(re.sub(r"\bi\b", "i2", re.sub(r"\b([vy]\d+_\d)\b", r"\1b", x)) for x in body)]
        return [f"\tif m {r.choice(['>', '<'])} 9:", "\t\t" + head, *far(body)]

    def rare_outside(self):
        v = [n for n, t in {**self.sums, **self.vars}.items() if t in BITS]
        return f"{self.r.choice(v)} > 5" if v else "m == 7"


class Usual(Loop):
    """What programs are full of: a sum, a copy, a search, rows. It is right in nearly all runs, so that all of its turns are done, and it is about the same for every type."""

    def text(self):
        r, self.box = self.r, None
        T, U, S = r.choice(list(BITS)), r.choice(list(BITS)), r.choice(["i32", "i64", "i64", "u32", "u64", "u64"])
        if T[0] == "i" and S[0] == "u":
            S = "i64"
        self.given, self.edits, self.gives, self.names = {"x": T, "y": T}, ["x"] * (r.random() < 0.5), "u32", {"k": S if r.random() < 0.7 else U}
        k, x, n = self.names["k"], r.choice(["x[i]", "x[i]", "y[i]", "x[half + i]", "x[i + by]", "y[by * 2 + i]"]), r.choice(["half", "half", "x.len", "min(x.len, y.len)"])
        many = self.kinds.random() < 0.35                   # by way of functions that are there for many types
        cast = lambda e: f"{S}({e})" if not many else self.kinds.choice([f"{S}(any{self.kinds.randrange(3)}({e}, {T}(2)))", f"{S}({e}).any{self.kinds.randrange(3)}({S}(1))", f"by_way({S}({e}), {S}(3), help0_{S})", f"swapped(Duo(one: {S}({e}), two: {T}(1))).two"])
        when = r.choice(["", "", "", f"if {x} > {T}(3): ", "if x[i] != y[i]: ", f"if y[i] == {T}(2): break\n\t\t"])
        grow = lambda s: r.choice([f"{s} {'-=' if S[0] == 'i' and r.random() < 0.4 else '+='} {cast(x)}"] * 3 + [f"{s} = {s} + {cast(x)}", f"{s} += {cast('x[i]')} * {cast('y[i]')}", f"{s} += {cast(x)} & 63", f"{s} += 1", f"{s} += {cast(x)} if x[i] < y[i] else 7"])
        body, more = r.choice([
            ([when + grow("sum")], "sum"),
            ([when + grow("sum"), grow("sum")], "sum"),
            ([f"if {x} > {T}(9): {grow('sum')}", f"else: {grow('more')}"], "sum ^ more"),
            ([f"if x[by + i] != y[i + half]: return u32(i)"], "sum"),
            ([f"if {x} == {T}(5):", "\tmore = sum", "\tbreak", grow("sum")], "sum ^ more"),
            ([grow("sum"), f"if {x} != y[i]: continue", grow("more")], "sum ^ more"),
            ([f"if x[i] > {T}(2) {r.choice(['and', 'or'])} x[i] {r.choice('+-*')} y[i] == {T}(9): sum += 1"], "sum"),
            ([f"sum = max(sum, {cast(x)})"], "sum"),
            (r.sample([r.choice([f"if {cast('x[i]')} == too: more += 1", f"more += too / 2"]), r.choice([grow("sum"), "sum += 3"])], 2), "sum ^ more"),
            (r.sample([grow("sum").replace("x[i]", "last"), f"if x[i] == last: more += 1", f"last = {x}"], 3), "sum ^ more"),
            (["last = last2", f"last2 = {x}"] + [when + "sum += 1"] * (r.random() < 0.5), "sum ^ (u64(last) & 63) ^ (u64(last2) & 31)" if S == "u64" else "sum"),
            ([f"sum += {cast(r.choice(['x[i + at]', 'y[at]']))}", r.choice([f"if {x} == {T}(7): at += 1", "at += 1", "at += 1"])], "sum"),
            ([f"sum += {cast(f'(x[i] % 20 -{chr(37)} {r.choice([2, 3])}) + {r.choice([4, 5])}')}"], "sum"),
        ])
        if self.edits and r.random() < 0.7:
            body += r.choice([["x[i] = min(x[i], y[i])", "x[i + 1] = y[i]"], ["x[i + 1] = x[i]", "x[i] = y[i]"], ["x[i + 1] = x[i]"], ["x[i + 1] = min(x[i], y[i])"]]) if r.random() < 0.2 else [r.choice([f"x[{r.choice(['i', 'i + half', 'half + i'])}] = y[{r.choice(['i', 'i + by', 'half + i - 1'])}]", "x[i] = min(y[i], y[half + i])"])]
        lines, start = ["\t\t" + x for x in body], "k" if k == S else "0"
        head = [f"\tfor i in 0..<{n}:"]
        if r.random() < 0.2:                                # rows
            lines = ["\t" + re.sub(r"x\[i\]", "x[row * wide + i]", re.sub(r"\n", "\n\t", x)) for x in lines]
            head = ["\tlet wide = m / 3", "\tfor row in 0..<3:", "\t\tfor i in 0..<wide:"]
        bits = 2 ** (BITS[S] - (S[0] == "i")) - 1
        return "\n".join([f"pub fn loop{self.k}({'edit ' if self.edits else ''}x: {T}[], y: {T}[], k: {k}, m: u32, edit out: u64[]) -> u32:", f"\tvar sum: {S} = {start}", f"\tvar more: {S} = 0",
                          "\tlet by = m & 3", "\tlet half = m / 2", *(["\tvar at: u32 = 0"] if "at +=" in str(lines) else []), *[f"\tvar {v}: {T} = 1" for v in ("last", "last2") if v in str(lines)], *["\tread too = sum"] * ("too" in str(lines)), *head, *lines, f"\tif out.len > 0: out[0] = u64(({more}) & {bits})", "\treturn 0"])


class Adds(Loop):
    """A list that grows in each turn: with room or without, with one value or many, and with a way out in front of it or behind it."""

    def text(self):
        r, self.box = self.r, None
        T = r.choice([*BITS, *RECORDS, *["u32"] * 4])
        self.given, self.edits, self.gives, self.names = {"x": T, "y": "u32"}, [], "u32", {"k": "u32"}
        zero = f"\tvar one: {T}\n\tif x.len > by: one = x[by]" if T in RECORDS else f"\tlet one: {T} = {r.choice(['7', '0', '100'])}"
        value = lambda: r.choice(["one", "one", "i" if T == "u32" else "x[i]", "x[i]", "x[i + by]", "x[i]" if T in RECORDS else r.choice(["3", f"min(x[i], {T}(9))"])])
        way = r.choice(["", "", "", "if y[i] == 5: break", "if y[i] == 7: continue", "if y[i + by] == 34: return i", "if xs.len > k: break"])
        body = [f"xs.add({value()})", *[f"xs.add({value()})"] * (r.random() < 0.25), *["ys.add(i)"] * (r.random() < 0.25), *["if y[i] > 90: xs.cut(xs.len / 2)"] * (r.random() < 0.1)]
        body.insert(r.randrange(len(body) + 1), way) if way else None
        body = ["ys.add(i)"] if r.random() < 0.1 else body
        look = f"u64(v & {2 ** (BITS[T] - 1) - 1})" if T in BITS else f"weigh_{T}(v)"
        return "\n".join([f"pub fn loop{self.k}(x: {T}[], y: u32[], k: u32, m: u32, edit out: u64[]) -> u32:", "\tlet by = m & 3", "\tlet half = m / 2", zero, f"\tvar xs: {T}[+] = []", "\tvar ys: u32[+] = []", "\tvar sum: u64 = 0",
                          *[f"\txs.room({r.choice(['half', 'by', 'half * 2', '1'])})"] * (r.random() < 0.5), *["\txs.add(one)"] * (r.random() < 0.3), f"\tfor i in {r.choice(['0', '0', 'by', '3'])}..<{r.choice(['half', 'half', 'x.len', 'm'])}:", *("\t\t" + x for x in body),
                          f"\tfor v in xs: sum = sum *% 31 +% {look}", "\tfor v in ys: sum = sum *% 31 +% v", "\tif out.len > 0: out[0] = sum", "\treturn xs.len"])


class Cases(Loop):
    """Sums without parts in arrays and in records. There they are words of one byte or two, and anywhere else of four."""

    def text(self):
        r, self.box = self.r, None
        self.given, self.edits, self.gives, self.names = {"x": "u8", "y": "u32"}, [], "u32", {"k": "u32"}
        K, most = r.choice([("Kind", ["Low", "High", "Other"])] * 2 + [("Lots", ["C0", "C1", "C255", "C256", "C299"])])
        case, at = lambda: f"{K}.{r.choice(most)}", lambda: r.choice(["i"] * 6 + ["i + by", "i + 1", "by"])
        one = lambda: r.choice([f"ks[{at()}]", f"ts[{at()}].kind", f"ts[{at()}].op", f"ks[{at()}]", case(), "last"])
        test = lambda: r.choice([f"{one()} {r.choice(['==', '==', '!='])} {one()}", f"{one()} == {case()}", f"x[i] > {r.choice([9, 100, 200])}", f"u32({one()}) > {r.choice('012')}"])
        value = lambda: r.choice([one(), one(), f"({one()} if {test()} else {one()})"])
        change = lambda: r.choice([f"ks[{at()}] = {value()}", f"ks[i] = {value()}", f"ts[i].{r.choice(['kind', 'op'])} = {value()}", "ts[i].n = x[i]", f"ts[i] = Told{K}(kind: {value()}, n: x[i], op: {value()}, wide: 7)", f"last = {value()}", f"ts[i] = ts[{at()}]"])
        count = lambda: r.choice(["sum +%= 1", f"sum +%= u32({one()})", "sum +%= ts[i].wide", f"sum +%= 1 if {test()} else 2"])
        body = [r.choice([change, count, count, lambda: f"if {test()}: {r.choice([count, change])()}"])() for _ in range(r.choice([1, 1, 2, 3]))]
        if r.random() < 0.3:
            body.insert(r.randrange(len(body) + 1), f"if {test()}: {r.choice(['break', 'continue', 'return i'])}")
        chosen = " else ".join(f"{K}.{x} if x[i] % {len(most) + 3} == {n}" for n, x in enumerate(most[:-1])) + f" else {K}.{most[-1]}"
        return "\n".join([f"pub fn loop{self.k}(x: u8[], y: u32[], k: u32, m: u32, edit out: u64[]) -> u32:", f"\tvar ks: {K}[{BOX}]", f"\tvar ts: Told{K}[{BOX}]", f"\tfor i in 0..<min(x.len, {BOX}):", f"\t\tks[i] = {chosen}",
                          f"\t\tts[i] = Told{K}(kind: {K}.{most[1]} if x[i] & 4 == 0 else ks[i], n: 9, op: ks[i], wide: u16(i))", f"\tlet gives = cases{self.k}(edit ks, edit ts, x, k, m & 3)", "\tvar sum = u64(gives)",
                          f"\tfor i in 0..<{BOX}: sum = (sum *% 31 +% u64(ks[i])) *% 31 +% (u64(ts[i].kind) << 20 ^ u64(ts[i].op) << 40 ^ u64(ts[i].n) << 11 ^ ts[i].wide)", "\tif out.len > 0: out[0] = sum & 0xffffffff", "\treturn gives",
                          f"fn cases{self.k}(edit ks: {K}[], edit ts: Told{K}[], x: u8[], k, by: u32) -> u32:", "\tvar sum: u32", f"\tvar last = {case()}", f"\tfor i in 0..<min(x.len, ks.len{r.choice(['', ' - by'])}):",
                          *("\t\t" + x for x in body), "\treturn sum *% 4 +% u32(last)"])


class Types(Loop):
    """Words of different widths side by side without a cast, numbers that don't fit the word beside them, and names that mean something else here than elsewhere: seven mistakes of `lower.py`,
    which also works out types by itself, were of this kind. The loop is in a function of its own, which changes a word of its caller and may end early."""

    def free(self, deep, have):
        """An expression of whatever type comes out."""
        r = self.r
        if deep == 0 or r.random() < 0.15:
            return r.choice(have)
        a, b = self.free(deep - 1, have), self.free(deep - 1, have)
        return r.choice([f"({a} {r.choice(['+', '+', '+%', '+%', '-%', '*%', '&', '|', '^'])} {b})"] * 6 + [f"({a} {r.choice(['>>', '>>', '<<%'])} {r.choice('1247')})"] * 2 + [f"({a} {r.choice('/%')} {r.choice(['3', '10', '300'])})", f"(~{a})", f"(-{a})" if self.sign == "i" else f"(~{a})",
                         f"{r.choice(['min', 'max'])}({a}, {b})", f"({a} if {b} {r.choice(['<', '>=', '==', '!='])} {r.choice(have)} else {r.choice(have)})"])

    def text(self):
        r, self.box, K = self.r, None, self.k
        T, U = r.choice([("u8", "u16"), ("u8", "u32"), ("u16", "u32"), ("u8", "u8"), ("u32", "u64"), ("u8", "u64"), ("i8", "i16"), ("i8", "i32"), ("i16", "i64"), ("i32", "i32")])
        self.sign = T[0]
        S = r.choice([f"{T[0]}32", f"{T[0]}64"]) if U[1:] != "64" else U
        self.given, self.edits, self.gives, self.names = {"x": T, "y": U, "z": "Run"}, [], "u32", {"k": r.choice([T, S])}
        numbers = ["1", "3", "200", "256", "300", "70000", "LIMIT", "WIDE"] + ["-1", "-300"] * (T[0] == "i")
        p, (a, b), size = r.choice(["k", "k", "LIMIT", "WIDE", "odd"]), r.sample(["x", "y", "n", "m", "i", "sum", "c", "d", "LIMIT", "WIDE", "z", "k"], 2), BITS[S] - (T[0] == "i")
        have = [*["x[i]"] * 5, *["y[i]"] * 4, p, *r.sample(numbers, 4), f"other{K}(x[i], y[i])", f"get{K}({r.choice('xx')}, i)", *["i", "z[i].len", f"span{K}(z[i])"] * (T[0] == "u")]
        body = []
        for n in r.sample(["c", "d", "LIMIT", "WIDE"], r.choice([0, 1, 1, 2])):         # with a type, or with the one it gets
            if n != p:
                body.append(f"let {n}{r.choice([f': {S}', f': {S}', ''])} = {self.free(r.choice([0, 1, 1, 2]), [x for x in have if x != n])}")
                have += [n] * 3
        body += [f"let e: u8 = {r.choice(['WIDE - 45', '256 - 1', 'WIDE / 2'])}"] * (T == "u8" and "let WIDE" not in str(body) and p != "WIDE" and r.random() < 0.2)
        have += ["e"] * ("let e" in str(body))
        for _ in range(r.choice([1, 2, 3])):
            what, test = self.free(r.choice([1, 2]), have), f"{r.choice(['x[i]', 'x[i]', 'y[i]', *have])} {r.choice(['==', '==', '>=', '<', '!='])} {r.choice(have)}"
            body.append(r.choice([f"sum +%= {what}", f"sum +%= {what}", f"n +%= {what}", f"n = n +% {what}", f"for j in 0..<{r.choice('23')}: sum +%= {r.choice(['x[i]', 'y[i]'])} {r.choice(['+%', '*%', '^'])} {'j' if T[0] == 'u' else r.choice(have)}",
                                  f"if {test}: return {r.choice(['i', '3'])}", f"if x[i] == {r.choice(['7', '10', '34'])}: return i", f"if {test}: {r.choice(['sum', 'n'])} +%= {what}", f"if {test}: continue", f"if x[i] == 5: break"]))
        return "\n".join([f"pub fn loop{K}(x: {T}[], y: {U}[], z: Run[], k: {self.names['k']}, m: u32, edit out: u64[]) -> u32:", f"\tvar n: {S} = 5", f"\tlet gives = turns{K}(edit n, x, y, z, k)", f"\tif out.len > 0: out[0] = u64(n & {2 ** size - 1})", "\treturn gives",
                          f"fn turns{K}(edit n: {S}, x: {T}[], y: {U}[], z: Run[], {p}: {self.names['k']}) -> u32:", f"\tvar sum: {S} = 0", f"\tfor i in 0..<min(min(x.len, y.len), z.len):", *("\t\t" + x for x in body), "\tn = n +% sum", "\treturn 77",
                          f"fn other{K}({a}, {b}: {U}) -> {S}: return {self.free(2, [a, a, b, b, *r.sample(numbers, 4)])}",
                          f"fn get{K}(y: {T}[], i: u32) -> {S}: return {'y.len +% y[i]' if T[0] == 'u' else 'y[i] if y.len > 3 else 2'}", f"fn span{K}(x: Run) -> u32: return x.len +% x.at"])


# The seven programs that lower.py got wrong, as plain loops, with what the function gives and what it takes as `k`. `n` is a word of the caller. Each program has three of them.
SEVEN = [
    ("u8", "u32", "", "if x[i] == 0: return i; n +%= 1", ""),                       # a changed word is lost when the loop returns
    ("u8", "u32", "", "n = n +% x[i]; if x[i] == 7: return n", ""),
    ("i32", "i32", "", "n +%= x[i] >> 1", ""),                                      # a shift without a sign
    ("i8", "i64", "", "let v: i64 = x[i] >> 2; n +%= v -% (x[i] >> 7)", ""),
    ("u8", "u32", "", "if x[i] >= 256: return i; n +%= 1", ""),                     # a number too large for its neighbor
    ("u8", "u32", "", "let most: u8 = WIDE - 45; if x[i] == most: return i", ""),
    ("u8", "u32", "", "let one: u32 = 1; n +%= x[i] + one", ""),                    # a number behind a `let`, or of an inner loop, loses its type
    ("u8", "u32", "", "for j in 0..<2: n +%= x[i] +% j", ""),
    ("u8", "u32", "LIMIT", "if x[i] == LIMIT: return i", ""),                       # a name of the function that is a constant elsewhere, and the reverse
    ("u8", "u32", "", "let LIMIT = x[i] / 2; n +%= deep{K}(x[i]) +% LIMIT", "fn deep{K}(v: u8) -> u32: return v + LIMIT"),
    ("u8", "u32", "", "let v: u32 = ~x[i]; n +%= v", ""),                           # the type that is wanted comes too early
    ("u8", "u32", "", "let v: u32 = x[i] <<% 4; n +%= v", ""),
    ("u8", "u32", "", "let v: u32 = 1 +% x[i]; n +%= v", ""),
    ("u8", "u32", "", "n +%= deep{K}(z[i]) +% reads{K}(y, i)", "fn deep{K}(x: Run) -> u32: return x.len\nfn reads{K}(x: u8[], i: u32) -> u32: return x.len +% x[i]"),      # `x.len` in a called function
    ("u8", "u32", "", "n +%= x[i] + TYPED{K}", "const TYPED{K}: u32 = 1"),          # a constant with a type has it everywhere
    ("u8", "u32", "", "let v: u32 = TYPED{K} +% x[i]; n +%= v ^ ~TYPED{K}", "const TYPED{K}: u8 = 200"),
]


class Seven(Loop):
    def __init__(self, r, k, which):
        super().__init__(r, k)
        self.which = which

    def text(self):
        K, (T, S, p, body, more) = self.k, self.which
        self.box, self.given, self.edits, self.gives, self.names = None, {"x": T, "y": T, "z": "Run"}, [], "u32", {"k": S}
        return "\n".join([f"pub fn loop{K}(x: {T}[], y: {T}[], z: Run[], k: {S}, m: u32, edit out: u64[]) -> u32:", f"\tvar n: {S} = 5", f"\tlet gives = turns{K}(edit n, x, y, z, k)", f"\tif out.len > 0: out[0] = u64(n & {2 ** (BITS[S] - (S[0] == 'i')) - 1})", "\treturn gives",
                          f"fn turns{K}(edit n: {S}, x: {T}[], y: {T}[], z: Run[], {p or 'odd'}: {S}) -> u32:", "\tfor i in 0..<min(min(x.len, y.len), z.len):", *("\t\t" + x for x in body.replace("{K}", str(K)).split("; ")), "\treturn 77", *more.replace("{K}", str(K)).split("\n")[:2 * bool(more)]])


class Calls(Loop):
    """An interpreter: a loop around a loop whose turns end in a `match`. `break` begins with other registers, as a call and a return do."""

    def arm(self, tab):
        r = self.r
        names = ["sum", "head", "row[at & 3]", "row[1]", "reg", "z[base]", "u32(op)", "k", "made[at % 3]", "x[at % x.len]"]
        value = lambda: r.choice([r.choice(names), f"({r.choice(names)} {r.choice(['+%', '^', '&', '*%', '-%'])} {r.choice(names + ['3', '7'])})"])
        change = lambda: r.choice([f"sum {r.choice(['+%=', '^=', '='])} {value()}", f"reg {r.choice(['+%=', '='])} {value()}", f"base = {value()} % (z.len - 4)", f"z[{r.choice(['base', 'at % z.len', '0'])}] = {value()}", f"at = {value()} & 63", f"if {value()} > 9: reg ^= 5", "sum += 1"])
        away = lambda: r.choice(["break", "break", "continue", "return sum & 7"])
        out = [change() for _ in range(r.choice([0, 1, 1, 2]))]
        how = r.random()
        if how < 0.25:
            out.append(f"if {value()} {r.choice(['>', '<', '=='])} {r.choice(['5', 'head', '9'])}: {away()}")
        elif how < 0.35:
            out += [f"for j in 0..<{r.choice(['3', 'at & 3'])}:", f"\tif {value()} == j: {r.choice(['break', 'continue'])}", "\tsum +%= j +% 1"]
        elif how < 0.45:
            out += [f"match {value()} & 3:", f"\t0: {away()}", f"\t1: sum +%= {value()}", "\t2:", f"\t\t{change()}", f"\t\t{away()}", "\t_: pass"]
        elif how < 0.5:
            out += ["var some: u32[+]", f"some.add({value()})", f"if some[0] > 4: {away()}", "sum +%= some[0]"]
        out += [change() for _ in range(r.choice([0, 0, 1]))]
        return [tab + x for x in out + [away()] * (r.random() < 0.35)] or [tab + "pass"]

    def text(self):
        r, T = self.r, self.r.choice(["u8", "u16", "u32"])
        self.box, self.given, self.edits, self.gives, self.names = None, {"x": T, "y": "u32", "z": "u32"}, ["z"], "u32", {"k": "u32"}
        few = "left += 1\nif left > 200: return 9".split("\n")
        outer = r.choice(["while true:", "while true:", "while sum != 12:", "for turn in 0..<40:"])
        head = [*few * (outer[0] == "w"), *["if base == 3: base = 4"] * (r.random() < 0.15), "let head = y[base] +% base", "read row = y[base..+4]", "edit reg = z[base + 1]", "read made = [head, base, 7]", *["var owned: u32[+]", "owned.add(head)", "sum +%= owned.len"] * (r.random() < 0.15)]
        inner = r.choice(["while true:", "while true:", "while at != 60:"])
        turn = [*few, *[r.choice(["if at == 50: break", "if head == 3: at += 1", "if at == 40:\n\tat = 0\n\tcontinue"])] * (r.random() < 0.2), "let op = x[at % x.len]", "at = at + 1 & 63"]
        arms = [f"\t{r.choice([k, f'{k}, {k + 8}'])}:\n" + "\n".join(self.arm("\t\t")) for k in range(r.choice([3, 5, 8]))] + ["\t_:\n" + "\n".join(self.arm("\t\t"))]
        far = lambda lines, tab: [tab + y for x in lines for y in x.split("\n")]
        after = [r.choice(["sum +%= 3", "base = 1", "if sum > 9: at = 1"])] * (r.random() < 0.15)
        loop = [outer, *far(head, "\t"), "\t" + inner, *far([*turn, "match op & 15:", *arms], "\t\t"), *far(after, "\t")]
        if r.random() < 0.2:
            loop = ["for again in 0..<2:", *far(loop, "\t")]
        ends = [f"if out.len > 0: out[0] = u64(sum ^ base ^ at)", "return 0"]
        return "\n".join([f"pub fn loop{self.k}(x: {T}[], y: u32[], edit z: u32[], k: u32, m: u32, edit out: u64[]) -> u32:", "\tif x.len < 1 or y.len < 10 or z.len < 10 or y.len < z.len: return 3",
                          *far(["var sum, at, left: u32", "var base = m % (z.len - 4)", *loop, *ends], "\t")])


class States(Calls):
    """Blocks that jump to each other, as a compiler writes them: each arm says which comes next. If all of them know it, there is no table."""

    def jump(self, tab):
        r, wild = self.r, self.wild
        to = r.choice([*self.states, *self.states, self.states[-1] + 1, 4000])
        if r.random() < wild:                               # nobody knows it before it runs
            return [tab + x for x in r.choice([["go = sum & 7"], [f"go = {to}", "go = go ^ 1"], [f"if head > 9: go = {to}"], ["go +%= 1"], [f"go = {to}", "sum +%= go"], [f"go = {r.choice(['LIMIT', 'k & 3'])}"]])] + [tab + "continue"]
        return [f"{tab}go = {r.choice([str(to), str(to), f'{to - 1} + 1' if to else '0'])}", tab + "continue"]

    def arm(self, tab):
        r, out = self.r, [x for x in super().arm(tab) if x != tab + "pass"]
        while out and out[-1].strip().split(" ")[0] in ("break", "continue", "return"):
            out.pop()
        if not self.wild:                                   # but for those of a loop in there
            out = [x if " == j: " in x else re.sub(r"\bcontinue$", "break", x) for x in out]
        if r.random() < 0.6:
            out += [f"{tab}if {r.choice(['sum & 3 == 1', 'head > at', 'row[at & 3] > 5', 'left & 1 == 0'])}:", *self.jump(tab + "\t")]
        if r.random() < 0.15:
            out += [f"{tab}let small = u8(sum & 511) else:", *self.jump(tab + "\t"), f"{tab}sum = u32(small)"]
        return out + (self.jump(tab) if r.random() > self.wild / 3 else [r.choice([f"{tab}break", f"{tab}return sum & 7", f"{tab}sum +%= 1"])])

    def text(self):
        r = self.r
        self.wild, self.states = r.choice([0, 0, 0, 0.1, 0.4]), sorted(r.sample(range(12), r.choice([1, 2, 3, 5, 9])))
        T = r.choice(["u8", "u16", "u32"])
        self.box, self.given, self.edits, self.gives, self.names = None, {"x": T, "y": "u32", "z": "u32"}, ["z"], "u32", {"k": "u32"}
        t = r.choice(["u32", "u32", "u16", "u8"]) if self.wild == 0 else "u32"
        plain = r.random() < 0.6                            # nothing between the loop and the `match`
        few = ["left += 1", f"if left > 90: {r.choice(['break', 'return 9'])}"]
        arms = [x for k in self.states for x in (f"\t{k}{f', {k + 20}' if r.random() < 0.2 else ''}:", *(["\t\t" + x for x in few] if plain else []), *self.arm("\t\t"))]
        arms += ["\t_:", *(["\t\t" + x for x in few] if plain else []), *self.arm("\t\t")]
        if t == "u8":
            arms = [x.replace("go = 4000", "go = 200").replace("go = 3999 + 1", "go = 200") for x in arms]
        turn = [] if plain else [*few, *r.choice([[], ["let op = x[at % x.len]", "at = at + 1 & 63"], ["if go == 3: sum +%= 5"], ["if left == 50: go = 1"]])]
        if turn and r.random() < 0.6:                       # made anew in each turn, and arms read it through a pointer
            turn.append("read now = [left, sum, base, head]")
            arms = [re.sub(r"\bmade\[at % 3\]|\brow\[1\]", "now[at & 3]", x) for x in arms]
        if not any("let op" in x for x in turn):
            arms = [re.sub(r"\bop\b", "head", x) for x in arms]
        loop = [*turn, "match go:", *arms]
        head = ["let head = y[base] +% base", "read row = y[base..+4]", "edit reg = z[base + 1]", "read made = [head, base, 7]"]
        if r.random() < 0.3:                                # `break` leads into the next turn of a loop around it
            loop = [*head, "while true:", *("\t" + x for x in loop)]
            head, loop = [], ["for again in 0..<3:" if r.random() < 0.5 else "while left < 80:", *("\t" + x for x in loop)]
        else:
            loop = ["while true:", *("\t" + x for x in loop)]
        begin, where = r.choice(['0', str(self.states[0]), 'k & 3' if t == 'u32' else '1']), r.choice(["go", "go", "s.go", "cell"])
        more, by = [f"var go: {t} = {begin}"], []         # where the number lies, and who changes it by another name at the top of a turn
        if where == "go" and not plain:
            more, by = r.choice([(more, []), ([*more, "edit g = go"], ["if left & 7 == 5: g = 1"]), ([*more, "edit g = go as u8[]"], ["if left & 7 == 5: g[0] = 2"])])
        if where == "s.go":
            more, by = [f"var s = Held_{t}(go: {begin}, n: 0)"], [] if plain else r.choice([[], ["held_{t}(edit s)"], [f"if left & 7 == 5: s = Held_{t}(go: 1, n: left)"]])
            by = [x.replace("{t}", t) for x in by]
        if where == "cell":
            more, by = [f"var cells: {t}[4] = [{begin}, 1, 2, 3]"], ["edit cell = cells[at & 3]"]
        if by:
            k = next(i for i, x in enumerate(loop) if x.strip() == "match go:")
            i = max(i for i, x in enumerate(loop[:k]) if x.strip() == "while true:") + 1
            loop[i:i] = [loop[i][:len(loop[i]) - len(loop[i].lstrip())] + x for x in by]
        text = "\n".join([f"pub fn loop{self.k}(x: {T}[], y: u32[], edit z: u32[], k: u32, m: u32, edit out: u64[]) -> u32:", "\tif x.len < 1 or y.len < 10 or z.len < 10 or y.len < z.len: return 3",
                          *("\t" + x for x in ["var sum, at, left: u32", "var base = m % (z.len - 4)", *more, *head, *loop,
                                              "if out.len > 0: out[0] = u64(sum ^ base ^ at)", "return left"])])
        return text if where == "go" else re.sub(r"(?<![.\w(])go\b", where, text)


def program(seed):
    """A program of loops, and what each is given."""
    r = random.Random(seed)
    top = ["const LIMIT = 77", "const WIDE = 300", "sum Kind: Low, High, Other", "sum Lots: " + ", ".join(f"C{k}" for k in range(300)), *(f"record Told{k}:\n\tkind: {k}\n\tn: u8\n\top: {k}\n\twide: u16" for k in ("Kind", "Lots"))] + [f"record {n}:\n\t" + ("tag: u16\n\tat: u16[3]" if n == "Row" else "\n\t".join(f"{f}: {t}" for f, t in fields.items())) for n, fields in RECORDS.items()]
    top += [f"fn mix_{n}(a, b: {n}) -> {n}: return {n}({', '.join(f'{f}: a.{f} {way} b.{f}' for f, way in zip(fields, '+^|'))})" for n, fields in RECORDS.items() if len(fields) < 4]
    top += ["fn mix_Eight(a, b: Eight) -> Eight:\n\tvar c = a\n\tif b.x > 9: c.x = b.x - 9\n\tc.y = b.z\n\treturn c", "fn mix_Row(a, b: Row) -> Row:\n\tvar c = a\n\tc.at[1] = b.at[2] + 1\n\tc.tag = b.tag\n\treturn c"]
    top += [f"record Box{t}:\n\titems: {t}[{BOX}]\n\tlen: u32\n\tmore: {t}[3][{BOX}]" for t in [*BITS, *RECORDS]]
    for t in BITS:
        top += [f"fn help0_{t}(a, b: {t}) -> {t}: return a if a > b else b", f"fn help1_{t}(a, b: {t}) -> {t}:\n\tlet c = a +% b\n\tif c == 9: return a\n\treturn c ^ b", f"fn help2_{t}(a, b: {t}) -> {t}: return a / 2 + b / 2",
                f"fn help3_{t}(a, b: {t}) -> {t}:\n\tassert a != 13 or b < 9\n\treturn b"]
    top += ["fn any0(a, b: T) -> T: return a if a > b else b", "fn any1(a, b: T) -> T:\n\tlet c = a +% b\n\tif c == 9: return a\n\treturn c ^ b", "inline fn any2(a, b: T) -> T: return a / 2 + b / 2",       # the same for many types
            "fn any3(a, b: T) -> T:\n\tassert a != 13 or b < 9\n\treturn b", "fn by_way(a, b: T, how: fn(T, T) -> T) -> T: return how(a, b)", "record Duo[A, B]:\n\tone: A\n\ttwo: B",
            "fn swapped(p: Duo[A, B]) -> Duo[B, A]: return Duo(one: p.two, two: p.one)", "fn either(a, b: T, left: bool) -> T: return a if left else b"]
    top += ["sum Fault: Bad, Worse", "const TAB: u8[4] = [2, 0, 1, 3]"]
    top += [f"record Held_{t}:\n\tgo: {t}\n\tn: u32\nfn held_{t}(edit s: Held_{t}):\n\ts.n +%= 1\n\tif s.n & 7 == 3: s.go = 1" for t in ("u8", "u16", "u32")]
    for t in BITS:
        top += [f"{r.choice(['', 'inline '])}fn may_{t}(a: {t}) -> {t} or Fault:\n\tif a == 7: return Fault.Bad\n\tif a > 100: return Fault.Worse\n\treturn a"]
    top = [x.replace("fn help", "inline fn help") if x.startswith("fn help") and r.random() < 0.3 else x for x in top]
    parts = lambda n: ["v.tag", *(f"v.at[{k}]" for k in range(3))] if n == "Row" else [f"v.{f}" for f in RECORDS[n]]
    top += [f"fn weigh_{n}(v: {n}) -> u64:\n\tvar sum: u64 = 0\n" + "\n".join(f"\tsum = sum *% 7 +% {f'u64({x} & 127)' if t != 'bool' else f'(1 if {x} else 2)'}" for x, t in zip(parts(n), RECORDS[n].values() if n != "Row" else ["u16"] * 4)) + "\n\treturn sum" for n in RECORDS]
    loops = [r.choices([Usual, Adds, Types, Loop], [27, 10, 18, 45])[0](r, k) for k in range(LOOPS)] + [Seven(r, LOOPS + k, SEVEN[(seed // 2 * 3 + k) % len(SEVEN)]) for k in range(3)]     # the same ones with a block where it pays, and always
    mine = random.Random(f"calls {seed}")                   # or every program before this one would be another
    loops += [Calls(mine, LOOPS + 3 + k) for k in range(4)]
    loops += [States(mine, LOOPS + 7 + k) for k in range(6)] + [Cases(mine, LOOPS + 13 + k) for k in range(12)]
    return top, loops, [x.text() for x in loops]


DRIVER = r"""
#include <setjmp.h>
#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32; typedef uint64_t u64; typedef int8_t i8; typedef int16_t i16; typedef int32_t i32; typedef int64_t i64;
enum { ROOM = 300 * 16, WALL = 64 };
static jmp_buf back; static char said[200];
_Noreturn void escape(void) { longjmp(back, 1); }
typedef struct Walled { struct Walled *next, **here; size_t bytes, _; } Walled;         // all memory that a library has. A piece that a list gave back may stay with `pieces.h`, so waiting for `free` isn't enough
static Walled *walled; static u8 wall[WALL];
void walls(void) {                                          // has anything written behind its room?
    for (Walled *b = walled; b; b = b->next) if (memcmp((u8 *)(b + 1) + b->bytes, wall, WALL)) { puts("a list has written behind its room"); exit(3); }
}
void walled_free(void *p) {
    if (!p) return;
    walls();
    Walled *b = (Walled *)p - 1;
    if ((*b->here = b->next)) b->next->here = b->here;
    free(b);
}
void *walled_malloc(size_t n) {
    Walled *b = malloc(sizeof *b + n + WALL);
    *b = (Walled){walled, &walled, n};
    if (walled) walled->here = &b->next;
    walled = b, memset(b + 1, 0xa7, n), memcpy((u8 *)(b + 1) + n, wall, WALL);
    return b + 1;
}
void *walled_calloc(size_t k, size_t n) { return memset(walled_malloc(k * n), 0, k * n); }
void *walled_realloc(void *p, size_t n) {
    void *q = walled_malloc(n);
    if (p) { size_t was = ((Walled *)p - 1)->bytes; memcpy(q, p, was < n ? was : n), walled_free(p); }
    return q;
}
int noted(FILE *to, const char *how, ...) { va_list a; va_start(a, how); vsnprintf(said, sizeof said, how, a); va_end(a); return 0; }
static u64 seed;
static u64 any(void) { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; return seed * 0x2545f4914f6cdd1dull; }
static u64 word(int bits, int wild) {                       // small, or at an end of what fits. 128 more bits say that it has a sign
    if (bits == 1) return any() % 8 == 0;
    if (bits > 128) { bits -= 128; if (any() % 3 == 0) return -(any() % 20); }
    static const u8 usual[] = {0, 1, 2, 3, 5, 7, 10, 34, 92, 100, 127};
    if (any() % 100 >= wild) return any() % 4 ? any() % 20 : usual[any() % sizeof usual];
    u64 top = bits == 64 ? ~0ull : (1ull << bits) - 1, x[] = {top, top >> 1, (top >> 1) + 1, top - any() % 9, any(), any() >> any() % 64};
    return x[any() % 6];
}
static void fill(u8 *p, u32 n, const u8 *widths, int wild) {
    u32 from = any() % 4 ? n : any() % 40, size = 0;        // now and then all are the same from there on
    for (const u8 *w = widths; *w; w++) size += (*w & 127) + 7 >> 3;
    for (u32 i = 0; i < n; i++, p += size) {
        if (i > from) { memcpy(p, p - size, size); continue; }
        u8 *to = p;
        for (const u8 *w = widths; *w; to += (*w++ & 127) + 7 >> 3) { u64 x = word(*w, wild); memcpy(to, &x, (*w & 127) + 7 >> 3); }
    }
}
typedef struct { u8 *p; u32 n, size; const u8 *widths; u8 now[ROOM + 2 * WALL], first[ROOM + 2 * WALL], one[ROOM + 2 * WALL]; } Array;
static Array a[5]; static u64 calls, stopped, wrong; u64 done, undone;
"""


def driver(loops):
    """C that calls every loop, built one way and the other, with the same arrays."""
    out = [DRIVER]
    for one in loops:
        kinds, last = [*one.given.items(), ("out", "u64")], len(one.given)
        c = lambda t: t if t in BITS else "u8"
        sign = ", ".join([*(f"{'' if n in one.edits else 'const '}{c(t)} *, size_t" for n, t in one.given.items()), one.names["k"], "u32", "u64 *, size_t"])
        if one.box:
            kinds.append(("box", "Box"))
            sign = sign.replace(f"{one.names['k']}, u32, u64 *", f"void *, {one.names['k']}, u32, u64 *")
        for how in "ab":
            out.append(f"extern {one.gives} {how}_loop{one.k}({sign});")
        args = ", ".join([*(f"({c(t)} *)a[{i}].p, a[{i}].n" for i, (n, t) in enumerate(one.given.items())), *([f"a[{last + 1}].p"] if one.box else []), f"({one.names['k']})k", "m", f"(u64 *)a[{last}].p, 1"])
        coded = lambda t: BITS.get(t, 1) + 128 * (t[0] == "i")
        widths = lambda t: [coded(x) for x in RECORDS.get(t, {"": t}).values()]
        shapes = [widths(t) for _, t in kinds[:last + 1]] + ([[*widths(one.box) * BOX, 32, *widths(one.box) * BOX * 3]] if one.box else [])
        setup = " ".join(f"{{ static const u8 w[] = {{{', '.join(map(str, s))}, 0}}; a[{i}].widths = w; a[{i}].size = {sum((x & 127) + 7 >> 3 for x in s)}; }}" for i, s in enumerate(shapes))
        out.append(f"""static void try_{one.k}(u32 n) {{
    {setup}
    int wild = (int[]){{0, 0, 1, 1, 5, 40}}[any() % 6]; u64 k = word({coded(one.names['k'])}, 10); u32 m = any() % 3 ? n : any() % 8 ? any() % (n + 3) : any() % 40;
    for (int i = 0; i < {len(kinds)}; i++) {{
        a[i].n = i > {last} ? 1 : any() % 12 ? n : n + any() % 5; if (a[i].n > 205) a[i].n = 205;
        a[i].p = a[i].now + WALL + any() % 16;
        memset(a[i].now, 0xa5, sizeof a[i].now); fill(a[i].p, a[i].n, a[i].widths, wild);
        memcpy(a[i].first, a[i].now, sizeof a[i].now);
    }}
    volatile u64 x = 0, y = 0; char one[200]; volatile int end = 0, end2 = 0;
    said[0] = 0; if (!setjmp(back)) x = (u64)a_loop{one.k}({args}); else end = 1;
    memcpy(one, said, sizeof one);
    for (int i = 0; i < {len(kinds)}; i++) {{ memcpy(a[i].one, a[i].now, sizeof a[i].now); memcpy(a[i].now, a[i].first, sizeof a[i].now); }}
    said[0] = 0; if (!setjmp(back)) y = (u64)b_loop{one.k}({args}); else end2 = 1;
    calls++; stopped += end; walls();
    bool same = x == y && end == end2 && !strcmp(one, said); int where = -1;
    for (int i = 0; i < {len(kinds)}; i++) if (memcmp(a[i].one, a[i].now, sizeof a[i].now)) same = 0, where = i;
    if (!same && wrong++ < 5) printf("loop{one.k} with %u elements, k %llu, m %u: %llu %s, as written %llu %s, and array %d differs\\n", n, (unsigned long long)k, m, (unsigned long long)y, said, (unsigned long long)x, one, where);
}}""")
    tries = ", ".join(f"try_{x.k}" for x in loops)
    out.append(f"""static void (*const all[])(u32) = {{{tries}}};
int main(int n, char **v) {{
    seed = strtoull(v[1], 0, 10) * 0x9e3779b97f4a7c15ull | 1;
    int rounds = atoi(v[2]); memset(wall, 0x5a, WALL);
    for (int r = 0; r < rounds; r++) for (u32 n = 0; n <= 200; n++) for (int f = 0; f < {len(loops)}; f++) all[f](n);
    printf("%llu calls, %llu stopped, %llu blocks, %llu undone\\n", (unsigned long long)calls, (unsigned long long)stopped, (unsigned long long)done, (unsigned long long)undone);
    return wrong > 0;
}}""")
    return "\n".join(out)


def one(seed, rounds=2, undefined=False):
    """What is wrong with this program, and how many loops, quick loops, calls and stops there were."""
    from anything import anything
    from laws import library
    from program import Program
    from syntax import Wrong
    anything()                                              # nobody has meant anything by these
    top, loops, texts = program(seed)
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder, f"loops{seed}.lsrr")
        for _ in range(30):                                 # cut out what R refuses
            text = "\n".join([*top, *texts]) + "\n"
            path.write_text(text)
            try:
                g = Program(path)
                g.every = seed % 2                          # also loops where blocks don't pay, as what a turn does has to be right there, too
                quick = library(g, quick=True)
                wrong = g.errors
                if g.refused and not wrong:
                    return f"the checker refuses {g.refused}", NOTHING
            except Wrong as e:
                wrong = [e]
            if not wrong:
                break
            starts = [m.start() for m in re.finditer(r"^pub fn", text, re.M)]
            lines = [text[:s].count("\n") + 1 for s in starts]
            gone = {max((i for i, x in enumerate(lines) if x <= (e.at & 65535)), default=-1) for e in wrong}
            if -1 in gone or any(isinstance(loops[k], Seven) for k in gone):
                return f"the program is wrong: {wrong[0].what}\n{text}", NOTHING
            loops, texts = ([x for i, x in enumerate(L) if i not in gone] for L in (loops, texts))
        bare = [x.k for x in loops if isinstance(x, Seven) and "own_" not in re.search(rf"^[^\n;]*\bf_turns{x.k}\([^;\n]*\{{\n.*?^\}}", quick, re.M | re.S)[0]]
        if g.every and bare:
            return f"loops {bare} are here for their blocks of turns, and have none", NOTHING
        g2 = Program(path)
        plain, main = library(g2, quick=False, jumps=False), Path(folder, "main.c")
        flags = ["-O1", "-g", "-fsanitize=undefined,address", "-fno-sanitize-recover=all"] if undefined else ["-O3"]
        objects = []
        for how, text in (("a", plain), ("b", quick)):
            c = Path(folder, how + ".c")
            for x in loops:                                 # both have to fit into one program
                text = text.replace(f'CALLED("loop{x.k}")', f'CALLED("{how}_loop{x.k}")').replace(f"DOOR(loop{x.k})", f"DOOR({how}_loop{x.k})")
            if how == "b":                                  # count the blocks of turns, and those that never happened
                text = re.sub(r"^i \+= \d+;", r"\g<0> done++;", re.sub(r"^(if \(.*\)) (break|goto out);$", r"\1 { undone++; \2; }", text, flags=re.M), flags=re.M)
                text = "extern unsigned long long done, undone;\n" + re.sub(r"^for \(; i < last; i\+\+\) \{$", r"done += i < last; \g<0>", text, flags=re.M)
            c.write_text(text)
            objects.append([*flags, "-Dabort=escape", "-Dfprintf=noted", "-Drealloc=walled_realloc", "-Dmalloc=walled_malloc", "-Dcalloc=walled_calloc", "-Dfree=walled_free", "-c", c, "-o", c.with_suffix(".o")])
        main.write_text(driver(loops))
        objects.append([*flags, "-c", main, "-o", main.with_suffix(".o")])
        for args in objects:
            done = sp.run(["clang", "-w", "-fno-strict-aliasing", *map(str, args)], capture_output=True, text=True)
            if done.returncode:
                return done.stderr[:2000], NOTHING
        exe = Path(folder, "main")
        sp.run(["clang", *(flags[2:3] if undefined else []), "-o", exe, *(o[-1] for o in objects)], check=True)
        done = sp.run([str(exe), str(seed + 1), str(rounds)], capture_output=True, text=True, errors="replace")
        n = re.search(r"(\d+) calls, (\d+) stopped, (\d+) blocks, (\d+) undone", done.stdout)
        numbers = (len(loops), len(re.findall(r"= \(\w+\)own_", quick)), *(map(int, n.groups()) if n else (0,) * 4), quick.count("*const step"))
        if done.returncode or not n:                        # one that dies in the middle says nothing at all
            names = {m for m in re.findall(r"^(loop\d+) with", done.stdout, re.M)}
            return f"it ended with {done.returncode}\n" + done.stdout + done.stderr[:3000] + "\n".join(t for t in texts if re.match(r"pub fn (loop\d+)", t)[1] in names), numbers
        return "", numbers


def many(first, last, rounds=2, undefined=False, workers=6):
    """What went wrong, and a line about how much was tried."""
    import own
    pays = own.worth
    own.worth = lambda turn, last: pays(turn, last) if not getattr(turn.g, "every", 0) or not turn.cells else None
    with ThreadPoolExecutor(workers) as pool:
        got = list(pool.map(lambda seed: one(seed, rounds, undefined), range(first, last)))
    sums = [sum(n[k] for _, n in got) for k in range(7)]
    return "".join(f"program {seed}: {bad}\n" for seed, (bad, _) in zip(range(first, last), got) if bad), sums


if __name__ == "__main__":
    __import__("checker").there()
    args = [int(x) for x in sys.argv[1:] if x.isdigit()] or [0, 4]
    bad, n = many(*args, undefined="--undefined" in sys.argv)
    print(bad + "{0:,} loops, {1:,} of them many turns at a time, and {6:,} that jump from arm to arm. {2:,} calls, and {3:,} stopped. {4:,} blocks of turns counted, and {5:,} never happened".format(*n))
    sys.exit(bool(bad))
