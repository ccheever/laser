"""Does `stops` list every check that a run can fail, also where lists grow? python3 -B tests/proves.py [SEED FILES] [--plant [WORD]]

The random programs of grows.py, with claims in them about what a list holds and how long it is after something happened to it. Many of
those are wrong. They run, and each check that failed in a run has to be on the list of what may fail. How many claims that never failed are not on
the list says how much `stops` can show. With `--plant`, one thing that a proof should know is wrong, and this has to notice."""
import random, re, subprocess as sp, sys, tempfile
from concurrent.futures import ProcessPoolExecutor, as_completed
from pathlib import Path

import grows
from grows import HEAD, MANY, Maker, accepted, changed
from names import ASSERT, KINDS, LONG, MANY as DRAWS, MEMORY, facts
from laser import CBMC, CLANG
from laws import source
import stops
from stops import Model, Proof, ends, known, question
from syntax import Wrong

MAIN = """
#undef main
int main(void) {
    for (u32 k = 0; k < sizeof laws / sizeof *laws; k++) for (u32 i = 0; i < 3000; i++) {
        len = 0, fresh = 1, rare = i % 2 ? 12 : 0;
        printf("%u %d\\n", k, once_(laws[k].run));
        memset(hits, 0, sizeof hits);
    }
}
"""


class Claims(Maker):
    def statement(self, deep):
        r, tab = self.r, "\t" * deep
        if r.random() < 0.55:
            return super().statement(deep)
        x = r.choice(["Node[+]", "Node[+]", "Tree[+]", "u32[+]"])
        p, q = self.place(x, 3, True), self.place(x)
        if not p or not q:
            return None
        inner = x[:-3]
        v = {"Node": "Node(id: n, next: 5)", "Tree": r.choice(["made(n)", "Tree()", "Tree(nodes: [Node(id: 3, next: 3)])"]), "u32": "n"}[inner]
        look = {"Node": lambda e: f"{e}.id == {r.choice(['n', 'n', 'm', '3'])}", "Tree": lambda e: f"{e}.nodes.len {r.choice(['== 0', '== 1', '< 6', '== n % 6'])}", "u32": lambda e: f"{e} == {r.choice(['n', 'n', 'm', '2'])}"}[inner]
        n, m = self.fresh("u32", False), self.fresh("u32", False)
        a, b, c = self.fresh(x), self.fresh(inner), self.fresh("Tree")
        tree = p[:-6] if p.endswith(".nodes") and r.random() < 0.8 else self.place("Tree", 3, True)
        op, more = r.choice([
            ([f"{p}.add({v})"], [f"{p}.len == {n} + 1", look(f"{p}[{n}]"), look(f"{p}[{p}.len - 1]")]), ([f"{p}.add({v})"], [f"{p}.len == {n} + 1", look(f"{p}[{n}]")]),
            ([f"if {n} > 0: {p}.cut({n} - 1)"], [f"{p}.len < {n}", f"{p}.len == {n} - 1 or {n} == 0"]), ([f"let {b} = {p}.pop() else: return 0"], [f"{p}.len + 1 == {n}", look(b)]),
            ([f"var {a} = take(edit {p})"], [f"{p}.len == 0", f"{a}.len == {n}", look(f"{a}[0]")]), ([f"let {a} = copy({p})"], [f"{a} == {p}", f"{a}.len == {n}", f"{a}.len == 0 or {look(f'{a}[0]')}"]),
            ([f"{p} = [{v}]"], [f"{p}.len == 1", look(f"{p}[0]")]), ([f"clear(edit {p})"], [f"{p}.len == 0", f"{p} == {q}"]), ([f"{p}.room(9)"], [f"{p}.len == {n}", look(f"{p}[0]")]),
            ([f"grow(edit {tree})"] if tree else ["pass"], [f"{tree or p}{'.nodes' * bool(tree)}.len > 0", f"{p}.len == {n}"]),
            ([r.choice([f"grow(edit {tree})", f"turn(edit {tree}, c)", f"anew(edit {tree}, n)", f"for {self.fresh('u32', False)} in 0..<n % 3: turn(edit {tree}, {r.choice(['c', 'false'])})"]) if tree else "pass"],
             [f"{n} == 0 or {tree or p}{'.nodes' * bool(tree)}.len >= {n}", f"{tree or p}{'.nodes' * bool(tree)}[{n} - 1].{'id' if tree or inner == 'Node' else 'nodes.len' if inner == 'Tree' else 'x'} < 9 or {n} == 0"]),
            ([f"both(edit {self.place('Forest', 3, True) or 'w'}, {r.choice('nm')})"], [f"{p}.len >= {n}", f"{q}.len >= 1"]),
            ([f"all(edit {self.place('Tree[+]', 3, True) or 'ts'})"], [f"{p}.len == {n}", look(f"{p}[0]")]),
            ([f"for {self.fresh('u32', False)} in 0..<n % 4: {p}.add({v})"], [f"{p}.len >= {n}", f"{p}.len == {n} + n % 4", f"{p}.len == {n}"]),
            ([f"for {self.fresh('u32', False)} in 0..<n % 3:", f"\tlet {self.fresh(inner, False)} = {p}.pop() else: return 0"], [f"{p}.len >= {n}", f"{p}.len == {n}", f"{p}.len <= {n}"]),
            ([f"edit {a} = {p}", f"{a}.add({v})"], [f"{p}.len == {n} + 1", f"{a}.len == {p}.len", look(f"{a}[{n}]"), look(f"{p}[{n}]")]),
            ([f"let {b} = {p}.pop() else: return 0", f"{p}.add({v})"], [f"{p}.len == {n}", look(b), look(f"{p}[{n} - 1]")]),
            ([f"if c: {p}.add({v})"], [f"{p}.len == {n} + 1", f"{p}.len == {n}", f"{p}.len >= {n}"])])
        self.names.pop(c)
        return [f"{tab}let {n} = {p}.len", *(f"{tab}{x}" for x in op), f"{tab}let {m} = {q}.len"] + [f"{tab}{r.choice(['assert ', 'assert ', 'assert not '])}({x})" for x in r.sample(more, r.choice([1, min(2, len(more))]))]


def fixed(plant, plants, name):
    """Some mistakes only show in programs that random ones rarely are, so there is a file with those. What does `stops` leave out there?"""
    if plant not in grows.DONE:
        plants[plant]()
        grows.DONE.add(plant)
    path = Path(__file__).with_name(name)
    g, lines, said = Model(path), path.read_text().split("\n"), set()
    for f in g.fns("fn"):
        x = stops.answer(CBMC, question(g, f), 20)
        said |= {int(c) & 65535 for xs in x["open"] for c in xs} if isinstance(x, dict) else set(range(f[1] & 65535, len(lines) + 1))
    return [f"{name}:{i} can fail, but `stops` does not say so: {x.strip()}" for i, x in enumerate(lines, 1) if "//!" in x and i not in said]


def one(job, maker=Claims, plants=None):
    seed, plant = job
    if plant and plant not in grows.DONE:
        (plants or PLANTS)[plant]()
        grows.DONE.add(plant)
    r = random.Random(seed)
    with tempfile.TemporaryDirectory() as d:
        g, laws, lines, _ = accepted(r, d, maker)
        c, exe = Path(d, "q.c"), Path(d, "q")
        c.write_text(re.sub(r'(#include "[^"]*runner\.h")', r"#define main main_\n\1", source(g, laws)) + MAIN)
        done = sp.run([*CLANG, "-O1", "-w", "-o", str(exe), str(c)], capture_output=True, text=True)
        if done.returncode:
            return seed, ["C refused it: " + done.stderr[:900]], (0,) * 6
        failed = {(int(k), int(x)) for k, x in map(str.split, sp.run([str(exe)], capture_output=True, text=True, timeout=100).stdout.splitlines()) if x != "0"}
        g = Model(Path(d, "p.lsrr"))
        got, not_asked, limit = {}, [], getattr(maker, "seconds", 20)
        for f in g.fns("fn"):
            try:
                x = stops.answer(CBMC, question(g, f), limit) if plant else known(CBMC, question(g, f), limit)[0]      # nobody may remember what a planted mistake said
            except Wrong as e:
                x = e.what
            got[f[2]] = x
            if not isinstance(x, dict):
                not_asked.append((f[1] & 65535, x))
        starts = sorted(f[1] & 65535 for f in g.fns("fn", "law"))
        whose = lambda line: max(x for x in starts if x <= line)
        listed = {f: {int(c) & 0xff00ffff for code in x["open"] + x["again"] for c in code} if isinstance(x, dict) else None for f, x in got.items()}
        text = lambda start: "\n".join(lines[start - 1:min([x for x in starts if x > start], default=len(lines) + 1) - 1])
        name = {f[1] & 65535: f[2] for f in g.fns("fn", "law")}
        calls = {n: set(re.findall(r"\b(\w+)\(", text(at))) & set(got) - {n} for at, n in name.items()}
        ran, blind = {}, {x for x, _ in not_asked}
        for k, x in failed:
            if x >> 24 not in (MEMORY, LONG, DRAWS):
                ran.setdefault(x & 0xff00ffff, set()).add(laws[k][0])

        def missing(x, law):
            """Nobody lists it who should. What a function `needs` fails in its own lines, and all programs call the same few functions. So it has to be on the list of somebody who belongs to
            the program that ran, and who has the line or calls whoever has it. While it was enough to be on any list, a call that was wrongly shown went unnoticed in nearly every file."""
            mine, new = set(), {law}
            while new:
                mine |= new
                new = set().union(*(calls[n] for n in new)) - mine
            at = name[whose(x & 65535)]
            who = [n for n in mine if n in listed and (n == at or at in calls[n])]
            return who and all(listed[n] is not None and x not in listed[n] for n in who)
        bad = [f"{KINDS[x >> 24]}, but `stops` does not say so: {lines[(x & 65535) - 1].strip()}\n" + "\n".join(lines[whose(x & 65535) - 1:(x & 65535)] + [text(n) for n in name if name[n][1:] == law[1:] and n != whose(x & 65535)][:1])
               for x, ks in ran.items() for law in sorted(ks) if missing(x, law)]
        never = getattr(maker, "never", None)               # what may not fail in any run, whatever `stops` says
        bad += [f"a run got past what should have stopped it: line {x & 65535}\n" + "\n".join(lines[whose(x & 65535) - 1:(x & 65535)]) for x in ran if never and x >> 24 == ASSERT and never in lines[(x & 65535) - 1]]
        claims = [i + 1 for i, x in enumerate(lines) if re.match(r"\t+assert", x) and not (never and never in x) and whose(i + 1) not in blind]
        held = [i for i in claims if ASSERT << 24 | i not in ran]
        listed = set().union(*(x for x in listed.values() if x))
        return seed, bad, (len(ran), len(claims), len(held), sum(ASSERT << 24 | i not in listed for i in held), len(not_asked), len(laws), *[f"{x}" for _, x in not_asked])


PLANTS = {
    "a list that is one longer has the same content": changed(Proof, "grown", ('self.becomes(p, v, ', 'self.becomes(p, here, ')),
    "adding does not make it longer": changed(Proof, "grown", ('f"(u32)({old} + {n})"', "old")),
    "a write in a list leaves the list as it was": changed(Proof, "around", ("if listed(t) and all_of_it is not True:", "if listed(t) and not all_of_it: pass\n    elif listed(t) and all_of_it is not True:")),
    "a list is as long as before whatever a call does": changed(Proof, "around", (" and all_of_it is not True:", ":"), ('if old else ""', 'if 0 else ""')),
    "a cut only makes a list longer": changed(Proof, "shortened", ("self.written(p)", "self.written(p, MORE)")),
    "pop only makes a list longer": changed(Proof, "popped", ("self.written(p)", "self.written(p, MORE)")),
    "another list in its place is never shorter": changed(Proof, "put_in", ("self.written(p)", "self.written(p, *[MORE] * listed(p.t))")),
    "a loop that adds leaves the list as it was": changed(Proof, "around", ("if listed(t) and all_of_it is not True:", "if all_of_it == MORE: pass\n    elif listed(t) and all_of_it is not True:")),
    "pop leaves the list as it was": changed(Proof, "popped", ('self.becomes(p, v, f"{n} - 1")', "pass")),
    "a name for a list does not change the list": changed(Proof, "grown", ("self.written(p, MORE)", "pass")),
    "take leaves what was there": changed(Proof, "taken", ("self.put_in(", "(lambda *a: None)(")),
    "a list in a list keeps its content": changed(Proof, "becomes", ('self.put_element(p, f"({self.g.c(p.t)}){{.v = {v}, .len = {n}}}")', "pass")),
    "length and content hang together": changed(Model, "helper", ("(within(v)); x.len", "(v); x.len")),
}


def run(first, files, plant=None, one=one):
    with ProcessPoolExecutor(8) as pool:
        return list(pool.map(one, [(s, plant) for s in range(first, first + files)]))


def noticed(plant, one, files=16):
    """What gave this mistake away first, and after how many files."""
    with ProcessPoolExecutor(8) as pool:
        got = pool.submit(one, (1, plant)).result()[1]      # which may be the fixed programs
        if got:
            return 1, got[0]
        jobs = [pool.submit(one, (s, plant)) for s in range(2, files + 1)]
        for k, job in enumerate(as_completed(jobs), 2):
            if job.result()[1]:
                [j.cancel() for j in jobs]
                return k, job.result()[1][0]


def main(PLANTS=PLANTS, one=one):
    args = [a for a in sys.argv[1:] if a != "-v"]
    if args[:1] == ["--plant"]:
        missed = 0
        part = [int(x) for x in args[1].split("/")] if args[1:] and "/" in args[1] else None       # 1/3 is the first of three parts
        for name in list(PLANTS)[part[0] - 1::part[1]] if part else [n for n in PLANTS if not args[1:] or args[1] in n]:
            got = noticed(name, one)
            missed += not got
            print(f"{'found ' if got else 'MISSED'} {name}" + (f": after {got[0]} files, {got[1].splitlines()[0][:120]}" if got else ""), flush=True)
        return missed > 0
    first, files = [int(x) for x in args] if len(args) == 2 else (1, 4)
    got = run(first, files, None, one)
    for s, bad, *_ in [x for x in got if x[1]][:4]:
        print(f"seed {s}: {bad[0]}\n")
    n = [sum(x[2][i] for x in got) for i in range(5)]
    print(f"{sum(x[2][5] for x in got)} programs, {n[0]} checks failed in a run, {sum(len(x[1]) for x in got)} of them not listed. {n[1]} claims, {n[2]} never failed, and `stops` shows {n[3]} of those. {n[4]} functions not asked")
    if "-v" in sys.argv or n[4] > files * 8:
        print(*sorted({y for x in got for y in x[2][6:]})[:9], sep="\n")
    return any(x[1] for x in got)


if __name__ == "__main__":
    sys.exit(main())
