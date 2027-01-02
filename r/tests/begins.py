"""Does what C is lent begin where C may read it, and does `stops` know where it may not? begins.py [SEED [MANY [PROCESSES]]] [--plant] [--show]

Laser lays the words of a record side by side, so a part of one may begin anywhere, and so may bytes that are seen as words. A program stops before it lends C such a place, and `stops` says where that
may happen: see `asked_for_c` and `begins_at` in share.py. Some fixed cases are in begins.lsr.

Here random programs lend C variables, parts of records, elements, pieces, bytes seen as something else, tables and results of calls, straight or by way of other functions. C looks at each address.
None may be wrong for its words, and where `stops` has shown that this can't happen, the program may not stop for it. Clang often puts a variable well though nobody has told it to, so each has to say where
it begins: see `unsaid`. `--plant` leaves something out of the compiler, and then this has to find it.
"""
import os
import random
import re
import shutil
import subprocess as sp
import sys
import tempfile
from collections import Counter
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

R = Path(__file__).resolve().parent.parent
WORDS = {"u8": 1, "u16": 2, "u32": 4, "u64": 8, "f64": 8}
RECORDS = {"Good": [("c", "u32"), ("d", "u32[5]")], "Wide": [("b", "u32[2]"), ("g", "Good[2]"), ("a", "u64")], "Odd": [("g", "Good"), ("n", "u32")], "Skew": [("w", "Wide"), ("g", "Good"), ("t", "u32")],
           "Gaps": [("xs", "u32[+]"), ("g", "Good"), ("b", "u8[9]"), ("w", "Wide")]}
LENT = ["u32[]", "u64[]", "u8[]", "Good[]", "Good", "Wide", "Odd", "Skew", "Odd[]", "u16[]", "Wide[]", "Gaps"]       # what other functions are lent
RESULTS = {"good": "Good", "wide": "Wide", "words": "u32[9]"}
HEAD = """extern fn seeu16(xs: u16[]) -> u32
extern fn seeu32(xs: u32[]) -> u32
extern fn seeu64(xs: u64[]) -> u32
extern fn seef64(xs: f64[]) -> u32
extern fn seeGood(edit r: Good) -> u32
extern fn seeGoods(rs: Good[]) -> u32
extern fn seeWide(r: Wide) -> u32
extern fn seeone(edit n: u32) -> u32
record Good: a: u16, b: u16, c: u32, d: u32[5]
record Wide: a: u64, b: u32[2], g: Good[2]
record Odd: t: u8, g: Good, n: u32
record Skew: t: u32, w: Wide, g: Good
record Gaps: t: u8, xs: u32[+], g: Good, b: u8[9], w: Wide
sum Cell: None, One(g: Good), Two(t: u8, xs: u32[6], g: Good)
const T32: u32[7] = [1, 2, 3, 4, 5, 6, 7]
const T8: u8[13] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13]
const TG: Good[2] = [Good(a: 1, b: 2, c: 3, d: [1, 2, 3, 4, 5]), Good(a: 1, b: 2, c: 3, d: [1, 2, 3, 4, 5])]
record Five: a: u8[37]
fn five(k: u32) -> Five:
	ships
	var f: Five
	f.a[k % 37] = 1
	return f
fn words(k: u32) -> u32[9]:
	ships
	var a: u32[9]
	a[k % 9] = k
	return a
fn good(k: u32) -> Good:
	ships
	var g: Good
	g.c = k
	return g
fn wide(k: u32) -> Wide:
	ships
	var w: Wide
	w.b[k % 2] = k
	return w
sum Fault: Three
fn may_wide(k: u32) -> Wide or Fault:
	ships
	if k == 3: return Fault.Three
	return wide(k)
"""
SEES = """#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/wait.h>
#include <unistd.h>
static int lent, odd;
static uint32_t see(const void *p, unsigned w) { lent++; odd += (uintptr_t)p % w != 0; return 1; }
#define MANY(name, w) uint32_t name(const void *p, uint32_t n) { return see(p, w); }
#define ONE(name, w) uint32_t name(const void *p) { return see(p, w); }
MANY(seeu16, 2) MANY(seeu32, 4) MANY(seeu64, 8) MANY(seef64, 8) MANY(seeGoods, 4) ONE(seeGood, 4) ONE(seeWide, 8) ONE(seeone, 4)
DECLARED
int main(void) {
    uint32_t (*fs[])(uint32_t) = {NAMES};
    for (unsigned f = 0; f < sizeof fs / sizeof *fs; f++) for (uint32_t k = 0; k < 4; k++) {
        int to[2], st; char s[400] = {0}; size_t have = 0; ssize_t m; fflush(0);
        if (pipe(to)) return 1;
        pid_t c = fork();
        if (!c) { dup2(to[1], 2); fs[f](k); printf("%u %u lent %d odd %d\\n", f, k, lent, odd); fflush(0); _exit(0); }
        close(to[1]);
        while (have < 399 && (m = read(to[0], s + have, 399 - have)) > 0) have += m;
        close(to[0]); waitpid(c, &st, 0); s[strcspn(s, "\\n")] = 0;
        if (st) printf("%u %u stopped %s\\n", f, k, s);
    }
}
"""
SAID = "what C or Rust is lent"
# What is left out with --plant, and the seed of a program that shows it on a Mac. Clang puts things elsewhere on other machines, and then it takes more programs.
PLANTS = {"results of calls begin anywhere": ("body.py", "if told and isinstance(gives, tuple) else self.even(gives)}", "if told and isinstance(gives, tuple) else ''}", 1),
          "a choice between two begins anywhere": ("body.py", "self.put(f\"{self.declare(r, t)}; if ({c}) {{\")", "self.put(f\"{self.g.c(t)} {r}; if ({c}) {{\")", 9),
          "a choice between pieces begins anywhere": ("body.py", "head += [f\"    {self.declare(c, t)};\" for c, t in self.lasts.items()]", "head += [f\"    {self.declare(c, t) if t[0] == 'pointer' else self.g.c(t) + ' ' + c};\" for c, t in self.lasts.items()]", 5),
          "what comes of `at once` begins anywhere": ("once.py", "self.put(f\"{self.declare(x, gives)};\")", "self.put(f\"{self.g.c(gives)} {x};\")", 3),
          "a part of a packed record begins right": ("share.py", "gcd(start, sum(g.size(y) for _, y in fields[:k]))", "16", 4),
          "nobody asks for a function that lends on": ("generic.py", "        if d[0] == \"extern\" and (shared or g.cname(d) == d[2]):\n            return True", "        if d[0] == \"extern\":\n            return shared", 3)}


def listed(t):
    """What an array, a list or a loan has, and what stands in the brackets."""
    m = re.fullmatch(r"(.+)\[(\d*|\+)\]", t)
    return (m[1], m[2]) if m else (None, None)


class Programs:
    """A place is what one writes for it, its type, and whether it may change."""

    def __init__(self, seed):
        self.r, self.fns, self.n = random.Random(seed), [], 0
        text = []
        for i in range(self.r.randint(2, 6)):
            lent, edit = self.r.choice(LENT), self.r.random() < .4
            text += self.function(f"f{i}", lent, edit)
            self.fns.append((f"f{i}", lent, edit))
        self.tops = [f"t{i}" for i in range(6)]
        self.text = HEAD + "\n".join(sum((self.function(t) for t in self.tops), text)) + "\n"

    def source(self):
        """Something new: the lines that make it, and its place. Without lines it is what the function was lent."""
        r, v = self.r, f"v{self.n}"
        k = r.randrange(14)
        if k == 0:
            t = r.choice(["u16[6]", "u32[8]", "u64[4]", "f64[4]"])
            return [f"var {v}: {t}"], (v, t, True)
        if k in (1, 2, 8):
            t = {1: "u8[64]", 2: r.choice(["Good", "Wide", "Odd", "Skew"]), 8: r.choice(["Good[3]", "Odd[3]", "Wide[3]"])}[k]
            return [f"var {v}: {t}"], (v, t, True)
        if k == 3:
            return [], r.choice([("T32", "u32[7]", False), ("T8", "u8[13]", False), ("TG", "Good[2]", False)])
        if k == 4:
            t = r.choice(["u32", "Good", "Odd", "u8", "Wide", "u64"])
            return [f"var {v}: {t}[+]", *([f"{v}.add_many(40, 7)"] if t in WORDS else [f"var e{v}: {t}", *[f"{v}.add(e{v})"] * 3])], (v, f"{t}[+]", True)
        if k == 5:
            return [f"var g{v}: Good", f"let {v} = Cell.One(g: g{v})" if r.random() < .5 else f"let {v} = Cell.Two(t: 1, xs: [1, 2, 3, 4, 5, 6], g: g{v})"], (v, "Cell", False)
        if k == 6:
            f = r.choice(list(RESULTS))
            return ([], (f"{f}(k)", RESULTS[f], False)) if r.random() < .5 else ([f"let {v} = {f}(k)"], (v, RESULTS[f], False))
        if k == 7:
            return [f"var {v}: Gaps", f"{v}.xs.add_many(5, 3)"], (v, "Gaps", True)
        if k == 9:
            return [f"let {v} = may_wide(k) else: return 7"], (v, "Wide", False)
        if k == 10:
            f = r.choice(list(RESULTS))
            return ["at once:", f"\tlet {v} = {f}(k)"], (v, RESULTS[f], False)
        return None, None

    def inside(self, place, deep):
        """Something in this place, or None if nobody can write it so."""
        r, (x, t, may) = self.r, place
        for _ in range(deep):
            each, many = listed(t)
            if t in RECORDS:
                name, t = r.choice(RECORDS[t])
                x = f"{x}.{name}"
            elif each == "u8" and r.random() < .8:
                to, size = r.choice([("u32", 4), ("u64", 8), ("u16", 2), ("Good", 28)])
                few = many in ("9", "13")
                at, n = "1" if few else r.choice(["0", "1", "2", "4", "8", "k", "k *% 4"]), size * (1 if size == 28 or few else r.choice([1, 2]))
                if many.isdigit() and at.isdigit() and int(at) + n > int(many):
                    return None
                x, t = f"({x}[{at}..+{n}] as {to}[])", f"{to}[]"
            elif each and r.random() < .45:
                x, t = f"{x}[{r.choice(['0', '1', 'k % 2'])}]", each
            elif each and each != "u8" and r.random() < .6:
                x, t = x if "(" in x else f"{x}[{r.choice(['0', '1', 'k % 2'])}..<{x}.len]", f"{each}[]"
            elif each == "u32" and many in ("", "8") and "(" not in x:
                x, t = f"({x}[0..+2] as u64[])", "u64[]"
            else:
                break
        return x, t, may

    def lend(self, place):
        """A call that lends this to C, or to a function that may do so, or None."""
        x, t, may = place
        each, _ = listed(t)
        some = [f"see{each}({x})"] * (each in WORDS and each != "u8") + [f"seeGoods({x})"] * (each == "Good") + [f"seeWide({x})"] * (t == "Wide")
        some += [f"seeGood(edit {x})"] * (may and t == "Good") + [f"seeone(edit {x})"] * (may and t == "u32")
        for name, lent, edit in self.fns:
            if lent == t and (may or not edit) or each and not edit and lent == f"{each}[]":
                some += [f"{name}({'edit ' * edit}{x}, k)"] * 2
        return self.r.choice(some) if some else None

    def used(self, place):
        """Lines that lend something in this place."""
        r, v = self.r, f"q{self.n}"
        q = self.inside(place, r.randint(0, 3))
        if not q:
            return []
        for f, t in RESULTS.items():
            if t == q[1] and r.random() < .4 or q[1] in ("u32[]", "u32[8]") and f == "words" and r.random() < .3:               # one of two, and this has no name
                return [f"s +%= {call}" for call in [self.lend((f"{q[0]} if k % 2 == {r.randrange(2)} else {f}(k)", "u32[]" if f == "words" else t, False))] if call]
        how, (each, _) = r.random(), listed(q[1])
        if how < .25 and q[1] not in WORDS:
            mode = "edit" if q[2] and r.random() < .5 else "read"
            call = self.lend((v, q[1], mode == "edit"))
            return [f"{mode} {v} = {q[0]}", f"s +%= {call}"] if call else []
        if how < .4 and each and each not in WORDS:
            mode = "edit " if q[2] and r.random() < .5 else ""
            part = self.inside((v, each, bool(mode)), r.randint(0, 2))
            call = part and self.lend(part)
            return [f"for {mode}{v} in {q[0]}: s +%= {call}"] if call else []
        call = self.lend(q)
        return [f"s +%= {call}"] if call else []

    def function(self, name, lent=None, edit=False):
        """One that lends some things. `lent`: what it is lent by others, if it isn't called from C."""
        r, lines, places = self.r, [], [("p", lent, edit)] if lent else []
        for _ in range(r.randint(1, 3)):
            self.n += 1
            new, place = self.source()
            lines += [f"s +%= five(k).a[{r.randrange(37)}]"] * (r.random() < .5) + (new or [])       # what this leaves on the stack begins anywhere, and moves the others
            places += [place] if place else []
            for _ in range(r.randint(1, 2) if places else 0):
                self.n += 1
                place = r.choice(places)
                if place[1] == "Cell":
                    one, two = (self.lend(r.choice(x)) for x in ([("g", "Good", False)], [("g", "Good", False), ("xs", "u32[6]", False)]))
                    lines += [f"match {place[0]}:", "\tNone: pass", f"\tOne(g): s +%= {one or 'g.c'}", f"\tTwo(t, xs, g): s +%= {two or 'g.c +% xs[0] +% t'}"]
                else:
                    lines += self.used(place)
        head = [f"fn {name}({'edit ' * edit}p: {lent}, k: u32) -> u32:", "\tships"] if lent else [f"pub fn {name}(k: u32) -> u32:", "\tif k > 3: return 0"]
        return [*head, "\tvar s: u32 = 0", *("\t" + x for x in lines), "\treturn s"]


def laser(r, d, *args):
    done = sp.run([sys.executable, "-B", r / "laser.py", *args], cwd=d, capture_output=True, text=True, env={**os.environ, "LASER_CACHE": f"{d}/cache"})
    return done.returncode, done.stdout + done.stderr


def unsaid(c):
    """Variables that are nothing but words and don't say where they begin. Their type says that they may lie anywhere."""
    words = set(re.findall(r"__attribute__\(\(packed, may_alias\)\) (\w+);", c))
    of = re.findall(r"(?:^|[;{(] ?|\) )\s*(?:static const |const )?(\w+) (\w+)(?: = |;)", re.sub(r"(?m)^ *typedef .*", "", c), re.M)
    return [f"{t} {x}" for t, x in of if t in words and x != "one" and not re.fullmatch(r"A\d+_u8", t)]       # `one` is what `add_many` adds, and bytes may lie anywhere


def functions(text):
    """Where each function begins, and which others it calls, however indirectly."""
    lines = text.split("\n")
    at = {i: m[1] for i, x in enumerate(lines, 1) if (m := re.match(r"(?:pub )?fn (\w+)", x))}
    ends = [*list(at)[1:], len(lines) + 1]
    calls = {name: set(re.findall(r"\b(f\d+)\(", "\n".join(lines[a:b - 1]))) for (a, name), b in zip(at.items(), ends)}
    for name in calls:                                      # each only calls those before it
        calls[name] = {name}.union(*(calls[x] for x in calls[name]))
    return at, calls


def one(job):
    """What came of the program of this seed, and what is wrong with it."""
    seed, r = job
    p, count, wrong = Programs(seed), Counter(programs=1), []
    with tempfile.TemporaryDirectory() as d:
        lines = p.text.split("\n")
        for _ in range(60):                                 # what the compiler refuses is left out
            Path(d, "p.lsr").write_text("\n".join(lines))
            code, out = laser(r, d, "build", "p.lsr", "-o", "p.o", "-o", "p.c", f"--flags=-O{'3102'[seed % 4]}", *["--cores"] * (seed % 3 == 0))
            refused = {int(x) for x in re.findall(r"^p\.lsr:(\d+):", out, re.M)}
            if not refused or any(not re.match(r"\t+(s \+%=|read |edit |for )", lines[i - 1]) for i in refused):
                break
            for i in refused:
                lines[i - 1] = re.match(r"\t+", lines[i - 1])[0] + "pass"
        if code:
            return count, [f"seed {seed} doesn't build: {out[:300]}"]
        text, c = "\n".join(lines), Path(d, "p.c").read_text()
        Path(d, "m.c").write_text(SEES.replace("DECLARED", " ".join(f"uint32_t {t}(uint32_t);" for t in p.tops)).replace("NAMES", ", ".join(p.tops)))
        sp.run(["clang", "-w", "-O1", "m.c", "p.o", "-o", "m"], cwd=d, check=True)
        ran = sp.run(["./m"], cwd=d, capture_output=True, text=True).stdout.splitlines()
        code, out = laser(r, d, "stops", "p.lsr", "--seconds", "30")
    wrong += [f"seed {seed}: nobody says where this begins: {', '.join(unsaid(c)[:4])}"] * bool(unsaid(c))
    at, calls = functions(text)
    may = {at[max(a for a in at if a <= int(i))] for i in re.findall(rf"p\.lsr:(\d+): {SAID}", out)}
    wrong += [f"seed {seed}: {x[:300]}" for x in out.split("\n") if "cannot be asked" in x or "mistake in the tool" in x or "Error" in x]
    wrong += [f"seed {seed}: {len(ran)} calls of 24 came back"] * (len(ran) != 24)
    for x in ran:
        f, k, how, rest = x.split(" ", 3)
        name = p.tops[int(f)]
        count["calls"] += 1
        if how == "lent":
            n, _, odd = rest.split()
            count["lent"] += int(n)
            wrong += [f"seed {seed}: {name}({k}) lends C something that begins where C may not read it"] * (odd != "0")
        elif SAID in rest:
            count["stopped"] += 1
            wrong += [f"seed {seed}: {name}({k}) stops, and it was shown that it doesn't: {rest}"] * (not calls[name] & may)
    return count, wrong + [text] * bool(wrong and "--show" in sys.argv)


def planted():
    """Is each of these mistakes found?"""
    unseen = []
    with tempfile.TemporaryDirectory() as d, ProcessPoolExecutor(4) as pool:
        for i, (what, (name, old, new, seed)) in enumerate(PLANTS.items()):
            r = Path(d, str(i))
            shutil.copytree(R, r, ignore=shutil.ignore_patterns("tests", "guide", "control", "examples", "__pycache__"))
            text = (r / name).read_text()
            if text.count(old) != 1:
                unseen.append(f"{what}: {name} no longer says this, so nothing was planted")
                continue
            (r / name).write_text(text.replace(old, new))
            found = next((x for s in range(seed, seed + 200, 4) for _, x in pool.map(one, [(s + i, r) for i in range(4)]) if x), [])
            print(f"{what}: {found[0][:200] if found else 'not found'}")
            unseen += [f"{what}: not found"] * (not found)
    print("\n".join(unseen) or "as it should be")
    return bool(unseen)


def main():
    if "--plant" in sys.argv:
        return planted()
    words = [int(x) for x in sys.argv[1:] if not x.startswith("--")]
    seed, many, processes = [*words, *(1, 40, min(6, os.cpu_count() or 4))[len(words):]]
    count, wrong = Counter(), []
    with ProcessPoolExecutor(processes) as pool:
        for c, w in pool.map(one, [(s, R) for s in range(seed, seed + many)]):
            count, wrong = count + c, wrong + w
    print("begins:", ", ".join(f"{n} {what}" for what, n in count.items()))
    wrong += ["nothing was lent, or nothing stopped, so this has shown nothing"] * (not count["lent"] or many > 20 and not count["stopped"])
    print("\n".join(wrong[:12]) or "as it should be")
    return bool(wrong)


if __name__ == "__main__":
    sys.exit(main())
