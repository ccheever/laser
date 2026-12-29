"""Does `stops` believe a fact about a loop that isn't one? python3 -B tests/guesses.py [SEED FILES] [--plant [WORD]]

Random loops that move a few numbers, by the same step or not, with a way out in the middle, one in another, and with claims about these numbers in them and
after them. Many claims are wrong. Each one that fails in a run has to be on the list of `stops`. With `--plant`, the guessing in guess.py is wrong in one way."""
import sys
from pathlib import Path

sys.path[:0] = [str(Path(__file__).resolve().parent.parent), str(Path(__file__).resolve().parent)]
import grows, guess, proves
from grows import changed
from stops import Proof


class Loops:
    """A function with loops, and the law that runs it."""
    head, many = "// Random loops.\n", 12

    def __init__(self, r, k):
        self.r = r
        self.lines = [f"fn f{k}(xs, ys: u32[], n, m: u32) -> u32:", *self.body()]
        self.law = ["", f"law try{k}(xs, ys: u32[], n, m: u32): f{k}(xs, ys, n, m)"]

    def number(self):
        return self.r.choice(["0", "0", "0", "1", "n", "n % 5", "m % 9", "xs.len", "xs.len / 2", "ys.len", "m"])

    def bound(self):
        return self.r.choice(["xs.len", "xs.len", "ys.len", "n", "n % 7", "10"])

    def claim(self, names):
        r, a = self.r, self.r.choice(names)
        b = r.choice([*names, "xs.len", "xs.len", "ys.len", "n"])
        return r.choice([f"assert {a} {r.choice(['<=', '<=', '<', '>=', '=='])} {b}", f"assert {a} {r.choice(['<=', '<'])} {b}", f"assert xs.len - {a} < 0xffffffff", f"assert {a} >= {self.number()}",
                         f"assert {a} *% {r.choice('123')} == {b} *% {r.choice('123')}", f"assert xs[0..<{a}].len == {a}", f"sum +%= xs[{a}]"])

    def step(self, names, deep):
        r, a, b = self.r, self.r.choice(names), self.r.choice(names)
        n = r.choice("1123")
        kind = r.choice(["add"] * 6 + ["some"] * 2 + ["out", "on", "back", "set", "claim", "claim", "claim"] + ["loop"] * (deep < 1))
        if kind == "add":
            return [f"{a} {r.choice(['+=', '+=', '+%='])} {n}"]
        if kind == "some":
            return [f"if {r.choice([f'{a} < {b}', f'{a} < {self.bound()}', 'xs.len > 2', f'{a} < xs.len and xs[{a}] == 0'])}: {b} += {n}"]
        if kind == "out":
            return [f"if {a} >= {self.bound()}: break"]
        if kind == "on":
            return [f"if {a} == {r.choice('0123')}: continue"]
        if kind == "back":
            return [f"if {a} > 0: {a} -= {n}" if n == "1" else f"{a} = {a} / 2"]
        if kind == "set":
            return [f"{a} = {r.choice([b, self.number()])}"]
        if kind == "claim":
            return [self.claim(names)]
        return self.loop(names, deep + 1)

    def loop(self, names, deep):
        r, a = self.r, self.r.choice(names)
        inner = [y for _ in range(r.choice([1, 2, 2, 3, 4])) for y in self.step(names, deep)]
        if r.random() < 0.4:
            head = [f"for t{deep} in {r.choice(['0', '0', 'n % 3', a])}..<{r.choice([self.bound(), f'min({self.bound()}, 9)', f'(xs.len -% {a}) / 4'])}:"]
        else:
            head = [f"while {r.choice([f'{a} < {self.bound()}', f'{self.bound()} > {a}', f'xs.len - {a} >= {r.choice(chr(49) + chr(50) + chr(52))}', f'{a} != {self.bound()}'])}:"]
        return [*head, "\tif fuel == 0: return 0", "\tfuel -= 1", *("\t" + x for x in inner)]

    def body(self):
        r = self.r
        names = ["i", "j", "k"][:r.choice([1, 2, 2, 3])]
        out = ["var sum: u32 = 0", "var fuel: u32 = m % 40", *(f"var {x}: u32 = {self.number()}" for x in names)]
        if r.random() < 0.3:
            out.append(f"if {names[0]} > {self.bound()}: return 0")
        for _ in range(r.choice([1, 1, 2])):
            out += self.loop(names, 0) + [self.claim(names) for _ in range(r.choice([1, 2]))]
        return ["\t" + x for x in [*out, "return sum"]]


def one(job):
    return proves.one(job, Loops, {**PLANTS, "nobody guesses": lambda: setattr(proves.stops, "better", lambda ask, text, got: got)})


G = guess.Guess
PLANTS = {
    "nobody asks where the loop begins": changed(Proof, "guesses", ('first_ones.append(f"SAY({k}, {x});")', "pass")),
    "nobody asks after a turn": changed(Proof, "guesses", ('say.append(f"SAY({k}, {x});")', "pass")),
    "what is taken for granted is something else": changed(Proof, "guesses", ('take.append(f"TAKE({k}, {x});")', 'take.append(f"TAKE({k}, {x.replace(chr(60) + chr(61), chr(60))});")')),
    "what fails is kept": lambda: setattr(guess, "better", None) or setattr(proves.stops, "better", lambda ask, text, got: {**ask(guess.with_(text, set(range(99)))), "on": []}),
    "only the first one that fails is dropped": lambda: setattr(proves.stops, "better", hasty),
}


def hasty(ask, text, got):
    """Drops what does not hold once, and does not look whether the rest still does."""
    on = {int(k) for k in guess.re.findall(r"\bSAY\((\d+),", text)}
    more = ask(guess.with_(text, on))
    more = ask(guess.with_(text, on - set(more["guess"]))) if isinstance(more, dict) else more
    return {**more, "on": []} if isinstance(more, dict) else got


if __name__ == "__main__":
    if "--without" in sys.argv:                             # what `stops` can show of the same programs if nobody guesses
        sys.argv.remove("--without")
        got = proves.run(*map(int, sys.argv[1:3]), "nobody guesses", one)
        print(f"{sum(x[2][2] for x in got)} claims never failed, and `stops` shows {sum(x[2][3] for x in got)} of those")
        sys.exit()
    sys.exit(proves.main(PLANTS, one))
