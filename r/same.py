"""`same`: does a fast body always give what the plain one gives?

Both are run side by side on numbers that nobody knows. The plain body is one loop that takes one element after the other.
Wherever the fast one gets back to the start of one of its loops, the plain one is let go until it has seen as many
elements. What must hold between the two at such a place is guessed from runs on real numbers, and then shown for every
input: if it holds at one of these places, it holds at the next, whichever way the fast body takes from here to there. So

- when the fast body gives something, the plain one gives the same, and has left the same in memory,
- it stops the program if the plain one does, and only then,
- and it comes to an end, because the plain one does.

If anything is missing on the way, the answer is `no`, and the plain body is what ships."""
import hashlib
import itertools
import json
import os
import random
import re
import signal
import subprocess as sp
import sys
import tempfile
from concurrent.futures import ProcessPoolExecutor
from math import gcd
from pathlib import Path

from disk import cache, keep
from generic import leads_to
from ir import Run, State, module, typed
from laws import HERE, tables
from program import BITS, REALS, cid, loan, vec, word
from terms import KIND, PARTS, Beyond, Broken, Facts, Real, add, eq, inside, le, no, num, one, swap, swap_all, times, undecided, var

FLAGS = ["-O1", "-S", "-DWATCHED", "-emit-llvm", "-fno-vectorize", "-fno-slp-vectorize", "-fno-unroll-loops", "-fno-discard-value-names", "-fno-strict-aliasing",
         *(x for y in ("rotation-max-header-size=0", "inline-threshold=10000", "disable-loop-idiom-all") for x in ("-mllvm", "-" + y))]
TURNS = 130                                                 # how many turns of the plain loop one turn of a fast one may stand for
GROWS = 1, 2, 4, 255, 510, 1020, 65535, 131070, 262140         # by how much a lane may grow in one turn
SPLITS = 80                                                 # how often a question may be cut in two


def code(g, names):
    """C with a way in for each function that takes every pointer and every length as it is."""
    doors = []
    for n in names:
        d, outer, inner = g.decls[n], [], []
        if any(mode == "shared" for mode, _, _ in g.params(d)):
            raise Beyond("other threads share what it is lent, so looking twice isn't looking once")
        for _, p, t in g.params(d):
            if loan(t):
                outer += [f"{g.at(t[1])} *p_{p}", f"u32 n_{p}"]
                inner.append(f"({g.c(t)}){{p_{p}, n_{p}}}")
            else:
                place = not g.small(t) or _ == "edit"
                outer.append(f"{g.at(t) if place else g.c(t)} {'*' if place else ''}p_{p}")
                inner.append(f"p_{p}")
        gives = g.function(d)["gives"]
        if gives and not g.small(gives) or vec(gives):
            raise Beyond("it gives more than a word")
        doors.append(f"{g.c(gives)} side_{cid(n)}({', '.join(outer) or 'void'}) {{ {'return ' if gives else ''}{g.cname(d)}({', '.join(inner)}); }}")
    bodies = g.bodies([g.cname(g.decls[n]) for n in names])
    return "\n".join([tables(g), f'#define SHIP 1\n#define SAME 1\n#include "{HERE}/rt.h"', *g.types, *g.consts.values(), *g.helpers.values(), *g.externs.values(), *bodies, *doors]) + "\n"


def compiled(text):
    with tempfile.TemporaryDirectory() as d:
        c, out = Path(d, "same.c"), Path(d, "same.ll")
        c.write_text(text)
        run = lambda *more: sp.run(["clang", "-w", "-I", str(HERE), *FLAGS, *more, "-o", str(out), str(c)], capture_output=True, text=True)
        done = run("-Xclang", "-fno-split-cold-code")       # Apple's Clang makes functions of their own of what hardly ever happens, and only that one knows this word
        if "unknown argument: '-fno-split-cold-code'" in done.stderr:
            done = run()
        if done.returncode:
            raise Beyond("the C compiler does not take it: " + done.stderr[:300])
        return out.read_text()


class Pair:
    def __init__(self, g, name, seed=1, blind=False):
        """`blind` is for tests: runs that differ are kept quiet, so that the proof has to find it out by itself."""
        self.g, self.name, self.luck, self.blind = g, name, random.Random(seed), blind
        self.params = g.params(g.decls[name])
        text = code(g, [name, name + "_fast"])
        if g.errors:
            raise Beyond(f"the program is wrong: {g.errors[0].what}")
        text = compiled(text)
        get = module(text)
        self.a, self.b = get(f"side_{cid(name)}"), get("side_" + cid(name + "_fast"))
        if len(self.a.heads) != 1:
            raise Beyond("the plain body has to be one loop" + (" and nothing in it that loops" if self.a.heads else ""))
        self.head = next(iter(self.a.heads))
        self.live = self.alive()
        self.log = []

    def alive(self):
        """For each block, what was worked out before it and is looked at from there on."""
        f, before = self.b, {b: set() for b in self.b.blocks}
        changed = True
        while changed:
            changed = False
            for b, cs in f.blocks.items():
                now = set()
                for n in f.next[b]:
                    into = [c for c in f.blocks[n] if c[1][0] == "phi"]
                    now |= before[n] | {x for c in into for x, _, come in zip(c[1], c[1][1:], c[1][2:]) if x[0] == "%" and _ == "," and come == "%" + b}
                for name, t, _ in reversed(cs):
                    now.discard(name)
                    if t[0] != "phi":
                        now |= {x for x in t if x[0] == "%"}
                changed |= now != before[b]
                before[b] = now
        there = {c[0] for cs in f.blocks.values() for c in cs}
        return {h: sorted(before[h] & there) for h in f.heads}

    # Runs on real numbers.
    def input(self):
        L = self.luck
        n = L.choice([0, 1, 2, 3, 5, 8, 15, 16, 17, 31, 33, 40, 64, 70, 100, 130, 200, 300, 600]) + L.randrange(3)
        likely = [x for x in {*self.a.numbers, *self.b.numbers} if x < 256] or [0]
        rare = L.choice([0, 0.003, 0.02, 0.3])
        env, memory = {}, {}
        small = L.random() < 0.5                            # so that sums do not run over all the time
        for mode, p, t in self.params:
            if loan(t) or not self.g.small(t) or mode == "edit":
                m = n if L.random() < 0.9 else L.randrange(n + 2)
                step = self.g.size(t[1] if loan(t) else t)
                if not step:
                    raise Beyond("it takes something that is more than words")
                size = step * (m if loan(t) else 1)
                memory["%p_" + p] = bytearray(L.choice(likely) if L.random() < rare else 97 + L.randrange(20) if small and (step == 1 or i % 4 == 0) else 0 if small and step > 1 and i % 4 > 1 else L.randrange(256) for i in range(size))
                env["%p_" + p] = "%p_" + p, num(0)
                if loan(t):
                    env["%n_" + p] = num(m)
            elif t == "bool":
                env["%p_" + p] = L.random() < 0.5
            else:
                v = L.choice([*likely, L.randrange(200), L.randrange(1 << 32)])
                env["%p_" + p] = num(v % (1 << BITS[t]) if word(t) else v % len(self.g.cases(t)))
        return env, memory

    def trace(self):
        """Each time that a run gets to the start of a loop: where, and what is there."""
        env, memory = self.input()
        out, small = [], sum(map(len, memory.values())) < 3000
        shots = []
        for f in (self.a, self.b):
            run, s, seen = Run(f, {k: bytearray(v) for k, v in memory.items()}), State(), []
            s.env, s.block = dict(env), f.first
            how = "at"
            while how == "at":
                how, s, v = next(iter(run.go(s, f.heads)))
                s.wrote = {}
                if how == "at":
                    names = [x for x, _ in f.phis(s.block)] + ([x for x in self.live[s.block]] if f is self.b else [])
                    seen.append((s.block, {x: s.env[x] for x in names}))
                    if small and f is self.b:
                        shots.append({k: bytes(v) for k, v in run.memory.items()} if self.written else memory)
                    if len(seen) > 3000:
                        break
            out.append((how, seen, v, run.memory))
        (how, at, v, mem), (how2, bt, v2, mem2) = out
        if "at" in (how, how2):                             # one of them was cut off, and nobody knows what it would have done
            return None
        if self.blind and (how != how2 or how == "gives" and (v != v2 or mem != mem2)):
            return None
        if how != how2 or how == "gives" and (v != v2 or mem != mem2):
            raise Beyond(f"it does not: with {self.show(env, memory)} the plain body {self.said(how, v)}, and the fast one {self.said(how2, v2)}")
        if small:
            self.real.append((env, {k: bytes(v) for k, v in memory.items()}, shots, bt, how, v2, mem2))
        return env, at, bt, how

    def said(self, how, v):
        return "stops" if how == "stops" else "gives " + (str(v[0]) if isinstance(v, tuple) else str(v).lower()) if v is not None else "leaves other things in memory"

    def show(self, env, memory):
        return ", ".join(f"{k[3:]} = {list(v[:40])}{'...' if len(v) > 40 else ''}" for k, v in memory.items()) + "".join(f", {k[1:]} = {v[0]}" for k, v in env.items() if k[1] == "p" and k not in memory and isinstance(v, tuple))

    # What may hold between the two.
    def guess(self):
        """For each loop of the fast body: which of its numbers says how far it is, and how the rest hang together."""
        self.real = []
        runs = [x for x in [self.trace() for _ in range(300 if self.blind else 60)] if x][:60]
        if not runs:
            raise Beyond("no two runs are the same")
        kinds = dict(self.a.phis(self.head))
        # The plain side: what counts turns, and what adds up.
        self.steady, self.sums = {}, []
        turns = [[e for _, e in at] for _, at, _, _ in runs]
        for x, t in kinds.items():
            if t[0] != "i":
                raise Beyond("the plain loop keeps more than words from turn to turn")
            found = None
            if t[1] > 1:
                d = next((e[0][x][0] for e in turns if e), 0)
                c = next((e[1][x][0] - e[0][x][0] for e in turns if len(e) > 1), 0)
                if all(e[x][0] == d + c * k for es in turns for k, e in enumerate(es)) and c > 0:
                    found = c, d
            if found:
                self.steady[x] = found
            else:
                self.sums.append(x)
        if not self.steady:
            raise Beyond("nothing in the plain loop counts its turns")
        self.i = var("turn", (1 << 32) - 1)
        self.places = {}
        for h in sorted(self.b.heads):
            seen = [(env, at, e, how) for env, at, bt, how in runs for b, e in bt if b == h]
            if not seen:
                raise Beyond(f"no run got to the loop at {h}")
            self.places[h] = self.relations(h, seen, kinds)

    def relations(self, h, seen, kinds):
        """All that fits the runs, the likely ones first."""
        phis = dict(self.b.phis(h))
        types = {**phis, **{x: self.type_of(x) for x in self.live[h]}}
        words = [x for x, t in types.items() if t[0] == "i" and t[1] > 1]
        out = []
        moves = [x for x in words if x in phis and len({e[x] for _, _, e, _ in seen}) > 1]
        for pos in (moves or [x for x in words if x in phis]) + [None]:
            if out and pos is None:
                break
            good = []
            for env, at, e, how in seen:
                t = e[pos][0] if pos else 0
                if t >= len(at) and not (how == "stops" and t >= len(at) - 1):
                    break
                good.append((env, at[t][1] if t < len(at) else None, e, t))
            else:
                both = [x for x in good if x[1] is not None]
                fits = [self.made_of(p, kinds[p][1], both, types, pos) for p in self.sums]
                for sums in itertools.islice(itertools.product(*fits), 8):
                    out.append(self.facts_for(h, pos, dict(zip(self.sums, sums)), types, both, [x for x in good if x[1] is None]))
        if not out:
            raise Beyond("nothing says how the numbers of the fast loop hang together with those of the plain one")
        return out

    def type_of(self, x):
        for cs in self.b.blocks.values():
            for name, t, _ in cs:
                if name == x:
                    if t[0] == "icmp":
                        ty = typed(t, 2, self.b.types)[0]
                        return ("vec", ty[1], ("i", 1)) if ty[0] == "vec" else ("i", 1)
                    if t[0] == "getelementptr":
                        return "ptr"
                    if t[0] in ("zext", "sext", "trunc", "bitcast"):
                        return typed(t, t.index("to") + 1, self.b.types)[0]
                    if t[0] == "select":
                        i = typed(t, 1, self.b.types)[1]
                        while t[i] != ",":
                            i += 1
                        return typed(t, i + 1, self.b.types)[0]
                    if t[0] == "extractvalue":
                        return typed(t, 1, self.b.types)[0][2][int(t[-1])]
                    if t[0] in ("extractelement",):
                        return typed(t, 1, self.b.types)[0][2]
                    i = 1
                    while t[0] == "call" and t[i] == "range":
                        i = t.index(")", i) + 1
                    return typed(t, i, self.b.types)[0]
        raise Beyond(f"{x} is nowhere")

    def made_of(self, p, w, seen, types, pos):
        """p as a sum of what the fast loop keeps: numbers, and all lanes of vectors, each times 2^k. What was 0 in all runs
        may well belong to it too: then no run was long enough to put anything there."""
        size, parts = 1 << w, {}
        for x, t in types.items():
            if t[0] == "i" and t[1] > 1 and x != pos and t[1] <= w:
                parts[x] = [e[x][0] for _, _, e, _ in seen]
            elif t[0] == "vec" and t[2][1] > 1:
                parts[x] = [sum(v[0] for v in e[x]) for _, _, e, _ in seen]
        want = [a[p][0] for _, a, _, _ in seen]
        if not seen:
            return [[]]
        none = [x for x, v in parts.items() if not any(v)]
        for many in range(5):
            for xs in itertools.combinations(parts, many):
                for ks in itertools.product((1, 1 << 16, 1 << 8, 1 << 32), repeat=many):
                    if all((v - sum(k * parts[x][n] for x, k in zip(xs, ks))) % size == 0 for n, v in enumerate(want)):
                        found = list(zip(xs, ks))
                        more = [(x, 1) for x in none if types[x] == ("i", w) and x not in xs]
                        return [found + more, *([m] + found for m in more if len(more) > 1), found] if more else [found]
        return []

    def facts_for(self, h, pos, sums, types, seen, stopped):
        """Lines that hold in all the runs: each is <= 0, over names. `turn` is how far the plain loop is."""
        value = lambda n, row: row[3] if n == "turn" else row[0][n][0] if n in row[0] else row[1][n[2:]][0] if n[:2] == "a." else row[2][n][0]
        words = [x for x, t in types.items() if t[0] == "i" and t[1] > 1 and x != pos]
        mine, given = ["turn", *words], [k for k, v in seen[0][0].items() if isinstance(v[0], int)] if seen else []
        ok = lambda line: all(sum(c * (1 if n is None else value(n, r)) for n, c in line) <= 0 for r in seen)
        out = [((x, 1), (y, -1)) for x in [*given, *mine] for y in [*given, *mine] if x != y]
        numbers = sorted({int(n) for cs in self.b.blocks.values() for _, t, _ in cs for n in t if n.isdigit() and int(n) > 1})
        for x in words:
            out += [((x, 1), (None, -n)) for n in numbers]
        out += [((None, k), (n, -1)) for n in given for k in numbers]
        for p in self.sums:
            out += [((("a." + p), 1), ("turn", -c)) for c in (1, 255, 65535, (1 << 32) - 1)]
        for x, y in itertools.permutations(words, 2):       # so many turns are left, and there is room for them
            out += [(("turn", 1), (x, k), (y, -k), (n, -1)) for k in (2, 4, 8, 16, 32, 64, 128) for n in given]
        for x in words:
            out += [(("turn", 1), (x, k), (n, -1)) for k in (2, 4, 8, 16, 32, 64, 128) for n in given]
            out += [((x, k), ("turn", 1), (n, -1), (None, 0)) for k in (1,) for n in given]
        out = [x for x in dict.fromkeys(out) if ok(x)]
        lanes = {}
        for v, t in types.items():                          # how large a lane can be by now
            if t[0] == "vec" and t[2][1] > 1:
                for y in [*words, "turn"]:
                    c = next((c for c in GROWS if all(max(l[0] for l in r[2][v]) <= c * value(y, r) for r in seen)), None)
                    if c:
                        lanes[v, y] = c
        flags = [x for x, t in types.items() if t[0] == "i" and stopped and all(r[2][x] not in (False, num(0)) for r in stopped) and all(r[2][x] in (False, num(0)) for r in seen)]
        same = [x for x in types if types[x][0] == "i" and x not in flags and seen and all(r[2][x] in (False, num(0)) for r in seen)] if stopped else []
        # The sums that lose nothing, however they are cut into lanes.
        raw = lambda sum_, e: sum(k * (sum(v[0] for v in e[x]) if types[x][0] == "vec" else e[x][0]) for x, k in sum_)
        kinds = dict(self.a.phis(self.head))
        whole = {p for p, sum_ in sums.items() if all(raw(sum_, r[2]) < 1 << kinds[p][1] for r in seen)}
        by = gcd(*(r[3] for r in seen), 0) if pos else 1
        return {"by": by or 256, "whole": whole, "pos": pos, "sums": sums, "types": types, "facts": out, "lanes": lanes, "flags": flags, "none": flags + same}

    # Any state that all this allows.
    def replay(self, rels):
        """The real runs once more: each step in them has to be one of the cases that were looked at, with the same numbers.
        This is not part of the proof. It is there to find mistakes in this tool, which would drop a case or work it out wrongly."""
        heads, checked = [h for h in rels], 0
        for env, memory, shots, bt, how, v, _ in self.real:
            names = {k: (x[0] if isinstance(x[0], int) else None) if isinstance(x, tuple) else int(x) for k, x in env.items()}
            steps = [(None, {})] + bt
            for i in range(len(steps)) if len(steps) < 12 else [0, 1, 2, 3, len(steps) // 2, *range(len(steps) - 4, len(steps))]:
                h, e = steps[i]
                rel = rels.get(h)
                if rel and any(e[x] not in (False, num(0)) for x in rel["flags"]):
                    continue                                # the plain side has stopped, and there is another proof for that
                now = dict(names)
                if rel:
                    t = e[rel["pos"]][0] if rel["pos"] else 0
                    now.update(turn=t, rounds=t // rel["by"])
                    for x, val in e.items():
                        if isinstance(val, list):
                            now.update({f"{x}[{k}]": int(y) if isinstance(y, bool) else y[0] for k, y in enumerate(val)})
                        elif isinstance(val, bool) or isinstance(val[0], int):
                            now[x] = int(val) if isinstance(val, bool) else val[0]
                real = Real(now, shots[i - 1] if i else memory)
                fit = [d for d in self.done.get(h, ()) if real.fits(d[1])]
                goal = steps[i + 1][0] if i + 1 < len(steps) else how
                if not fit:
                    if goal in heads and any(steps[i + 1][1][x] not in (False, num(0)) for x in rels[goal]["flags"]):
                        continue
                    raise Broken("a run went a way that it has not seen")
                for where, _, says in fit:
                    if where != goal:
                        raise Broken(f"a run went to {goal}, and not to {where}")
                    if where == "gives" and says is not None and self.really(real, says) != self.plainly(v):
                        raise Broken("a run gave something else")
                    if where in rels:
                        for x, val in steps[i + 1][1].items():
                            if self.really(real, says[x]) != self.plainly(val):
                                raise Broken(f"{x} was something else in a run")
                checked += 1
        self.checked = checked

    def really(self, real, x):
        if isinstance(x, list):
            return [self.really(real, y) for y in x]
        if isinstance(x, tuple) and isinstance(x[0], int):
            return real.number(x)
        return int(real.holds(x)) if isinstance(x, bool) or x[0] in ("le", "eq", "or", "not") else real.number(x[1])

    def plainly(self, x):
        return [self.plainly(y) for y in x] if isinstance(x, list) else int(x) if isinstance(x, bool) else x[0] if isinstance(x[0], int) else x[1][0]

    def params_of(self, s):
        for mode, p, t in self.params:
            if loan(t) or not self.g.small(t) or mode == "edit":
                s.env["%p_" + p] = "%p_" + p, num(0)
                if loan(t):
                    s.env["%n_" + p] = self.var("%n_" + p, 32)
            elif t == "bool":
                s.env["%p_" + p] = eq(add(self.var("%p_" + p, 1), num(-1)))
            else:
                s.env["%p_" + p] = self.var("%p_" + p, BITS[t if word(t) else self.g.tag(t)], None if word(t) else len(self.g.cases(t)))

    def var(self, n, w, most=None):
        return var(n, (most or 1 << w) - 1)

    def any(self, h, rel, dead=False):
        """Both sides at the start of this loop. With `dead`, the plain one has stopped the program already."""
        s, a, f = State(), State(), Facts()
        self.params_of(s)
        self.params_of(a)
        s.env.update(self.fixed)
        turn = num(0) if not rel["pos"] else self.var(rel["pos"], min(32, rel["types"][rel["pos"]][1])) if dead else self.i if rel["by"] == 1 else times(self.var("rounds", 32), rel["by"])
        if turn != self.i and not dead:
            f.put[self.i[1][0][0]] = turn
        for x, t in rel["types"].items():
            if x == rel["pos"]:
                s.env[x] = turn
            elif t == ("i", 1):
                s.env[x] = eq(add(self.var(x, 1), num(-1)))
            elif t[0] == "i":
                s.env[x] = self.var(x, t[1])
            elif t[0] == "vec":
                s.env[x] = [self.var(f"{x}[{k}]", t[2][1]) if t[2][1] > 1 else eq(add(self.var(f"{x}[{k}]", 1), num(-1))) for k in range(t[1])]
            else:
                raise Beyond("a pointer that changes from turn to turn")
        a.env.update(self.steady_a)
        kinds = dict(self.a.phis(self.head))
        for p in self.sums:
            a.env[p] = self.var("a." + p, kinds[p][1])
        for p, sum_ in () if dead else rel["sums"].items():
            total = self.total(sum_, s)
            a.env[p] = total if p in rel["whole"] else f.fit(total, kinds[p][1])
        for c in self.said_of(rel, s, a, turn, dead):
            if f.holds(c) is not True:                      # few lines are quicker than many
                f.assume(c)
        f.fewer()
        for x, (c, d) in () if dead else self.steady.items():
            a.env[x] = f.fit(add(num(d), turn, c), kinds[x][1])
        s.facts, a.facts, s.block, a.block = f, f, h, self.head
        if not dead:
            f.past = self.past
        return s, a, turn

    def total(self, sum_, s):
        out = num(0)
        for x, k in sum_:
            out = add(out, self.all_of(s.env[x]), k)
        return out

    def all_of(self, v):
        if not isinstance(v, list):
            return v
        out = num(0)
        for x in v:
            out = add(out, x)
        return out

    def said_of(self, rel, s, a, turn, dead=False):
        """All that this relation says, about these two states."""
        out = []
        if dead:
            some = [no(self.off(s.env[x])) for x in rel["flags"]]
            if not some:
                raise Beyond("nothing in the fast loop remembers that the plain one has stopped the program")
            return [either_(some)]                          # one of them is all that is ever shown
        kinds = dict(self.a.phis(self.head))
        out += [le(add(self.total(rel["sums"][p], s), num(-(1 << kinds[p][1]) + 1))) for p in sorted(rel["whole"])]
        value = lambda n: num(1) if n is None else turn if n == "turn" else a.env[n[2:]] if n[:2] == "a." else s.env[n]
        for line in rel["facts"]:
            x = num(0)
            for n, c in line:
                x = add(x, value(n), c)
            out.append(le(x))
        for (v, y), c in rel["lanes"].items():
            out += [le(add(x, value(y), -c)) for x in s.env[v]]
        out += [self.off(s.env[x]) for x in rel["none"]]
        return out

    def off(self, v):
        return eq(v) if isinstance(v, tuple) and isinstance(v[0], int) else no(v)

    def past(self, facts, c):
        """The plain loop is still there, so nothing before this turn was a reason to leave it."""
        out, i = [], self.i[1][0][0]
        for p in inside(c):
            what = PARTS[p][KIND]
            if what[0] != "byte" or what[1] in self.written:
                continue
            for base, step, rest in self.looks:
                if base != what[1]:
                    continue
                d = add(what[2], rest, -1)
                if d[0] % step or any(k % step for _, k in d[1]):
                    continue
                at = d[0] // step, tuple((q, k // step) for q, k in d[1])
                now = facts.again(self.i)
                if facts.least(at) >= 0 and facts.least(add(now, at, -1)) >= 1:
                    out += [no(all_([swap_all(x, {i: at}) for x in cs])) for cs in self.leaves]
        return dict.fromkeys(out)

    def leaving(self):
        """Every way in which one turn of the plain loop is the last one, as the conditions on that way."""
        s = State()
        self.params_of(s)
        s.env.update(self.steady_a)
        for x, (c, d) in self.steady.items():
            s.env[x] = s.facts.fit(add(num(d), self.i, c), dict(self.a.phis(self.head))[x][1])
        for x in self.sums:
            s.env[x] = self.var("a." + x, dict(self.a.phis(self.head))[x][1])
        s.facts.keep = True
        s.block, own = self.head, {p for x in self.sums for p, _ in s.env[x][1]}
        self.leaves, self.looks = [], set()
        for how, n, _ in Run(self.a).go(s, {self.head}):
            if how == "at":
                for x, (c, d) in self.steady.items():       # and what counts turns does so
                    if n.facts.differ(n.env[x], add(num(d), add(self.i, num(1)), c), dict(self.a.phis(self.head))[x][1]) != num(0):
                        raise Beyond(f"{x} does not count the turns of the plain loop")
                continue
            cs = [c for c, yes in n.facts.sure.items() if yes]      # all of them, or this would say too much
            if not any(p in own or PARTS[p][KIND][0] == "byte" and PARTS[p][KIND][1] in self.written for c in cs for p in inside(c)):
                self.leaves.append(cs)
                for p in set().union(*map(inside, cs)) if cs else ():
                    what, i = PARTS[p][KIND], self.i[1][0][0]
                    if what[0] == "byte":
                        k = dict(what[2][1]).get(i, 0)
                        if k > 0 and all(q == i for q, _ in what[2][1]):
                            self.looks.add((what[1], k, num(what[2][0])))

    # The proof.
    def prove(self):
        self.written = self.stores()
        self.fixed, self.steady_a = self.given(self.b), self.given(self.a)
        self.live = {h: [x for x in xs if x not in self.fixed] for h, xs in self.live.items()}
        self.guess()
        self.leaving()
        last = None
        for choice in itertools.islice(itertools.product(*([(h, r) for r in rs] for h, rs in self.places.items())), 24):
            rels = {h: {**r, "facts": list(r["facts"]), "lanes": dict(r["lanes"]), "whole": set(r["whole"])} for h, r in choice}
            try:
                return self.settle(rels)
            except Beyond as e:
                self.log.append(([(h, r["pos"]) for h, r in choice], str(e)))
                last = last or e
        raise last or Beyond("there is no loop in the fast body")

    def given(self, f):
        """What is worked out before the first loop, from nothing but what the function is given."""
        s = State()
        self.params_of(s)
        s.block, params, out, ways = f.first, set(s.env), {}, 0
        for how, n, _ in Run(f).go(s, f.heads):
            if how == "at":
                now = {x: v for x, v in n.env.items() if x not in params and x not in dict(f.phis(n.block))}
                out = {x: v for x, v in now.items() if not ways or out.get(x) == v}
                ways += 1
        # A byte is what is in memory now. So what was read from a piece that is written to since is not the same later.
        return {x: v for x, v in out.items() if not any(PARTS[p][KIND][0] == "byte" and PARTS[p][KIND][1] in self.written for p in self.within(v))}

    def within(self, v):
        """All the parts of a value, whatever it is."""
        if v is None or v is True or v is False:
            return set()
        if isinstance(v, list) or isinstance(v, tuple) and v and not isinstance(v[0], (int, str)):
            return set().union(*map(self.within, v))
        return self.within(v[1]) if isinstance(v[0], str) and v[0] not in ("le", "eq", "or", "not") else inside(v)

    def stores(self):
        """The pieces of memory that either of them writes to."""
        out = set()
        for f in (self.a, self.b):
            origin = {c[0]: next((x for x in c[1] if x[0] == "%" and x not in f.types), None) for cs in f.blocks.values() for c in cs if c[0] and c[1][0] == "getelementptr"}
            for cs in f.blocks.values():
                for _, t, _ in cs:
                    if t[0] == "store":
                        x = t[len(t) - 1 - t[::-1].index("ptr") + 1]
                        while x in origin:
                            x = origin[x]
                        if x not in {"%p_" + p for _, p, _ in self.params}:
                            raise Beyond("it writes through a pointer that is one of several")
                        out.add(x)
        return out

    def settle(self, rels):
        """Drop what does not hold until all that is left does. What is needed must be among it."""
        for _ in range(60):
            try:
                bad = self.round(rels)
            except Again as e:
                bad = e.args[0]
            if not bad:
                if not self.blind:
                    self.replay(rels)
                return rels
            for h, what in bad:
                kind, x = what
                if kind == "fact" and x in rels[h]["facts"]:
                    rels[h]["facts"].remove(x)
                elif kind == "by":
                    rels[h]["by"] = max(1, rels[h]["by"] // 2)
                elif kind == "whole":
                    rels[h]["whole"].discard(x)
                elif kind == "lanes" and x in rels[h]["lanes"]:     # no run got that far, so try the next one
                    c = next((c for c in GROWS if c > rels[h]["lanes"][x]), None)
                    rels[h]["lanes"].pop(x)
                    rels[h]["lanes"].update({x: c} if c else {})
        raise Beyond("it takes too many rounds")

    def round(self, rels):
        bad, self.done = [], {}
        s, a = State(), State()
        self.params_of(s)
        self.params_of(a)
        s.block, a.block = self.b.first, self.a.first
        a.facts = s.facts
        self.step(None, s, a, None, rels, bad)
        for h, rel in rels.items():
            s, a, turn = self.any(h, rel)
            if not s.facts.dead:
                self.step(h, s, a, turn, rels, bad)
            if rel["flags"]:
                s, _, turn = self.any(h, rel, dead=True)
                if not s.facts.dead:
                    self.stopped(h, s, turn, rels, bad)
        return bad

    def stopped(self, h, s, turn, rels, bad):
        """The plain side has stopped the program. So the fast one has to do it too, sooner or later."""
        self.moves(s, turn, rels, why="the fast body may never end once the plain one has stopped the program")
        for how, n, _ in Run(self.b).go(s, self.b.heads):
            if how == "gives":
                raise Beyond("the fast body gives something where the plain one stops the program")
            if how == "at":
                rel = rels[n.block]
                if not self.shown(n.facts, either_(no(self.off(n.env[x])) for x in rel["flags"])):
                    raise Beyond("the fast body can forget that the plain one has stopped the program")
                self.small(n.facts, n, rels)

    def small(self, f, n, rels):
        """All that `any` says of the position once the plain side has stopped."""
        pos = rels[n.block]["pos"]
        if pos and not self.shown(f, le(add(n.env[pos], num(1 - (1 << 32))))):
            raise Beyond("the fast body may get further than 2^32 once the plain one has stopped the program")

    def step(self, h, s, a, turn, rels, bad):
        """Let the fast side go to the next loop, or to the end, and the plain one after it."""
        for how, n, v in Run(self.b).go(s, self.b.heads):
            goal = None
            if how == "at":
                pos = rels[n.block]["pos"]
                goal = n.env[pos] if pos else num(0)
            before = State(a)
            before.facts = Facts(n.facts)
            self.follow(h, how, n, v, before, turn, goal, rels, bad)

    def follow(self, h, how, n, v, a, turn, goal, rels, bad, count=0, splits=0):
        run = Run(self.a)
        todo = [(a, turn, count, splits)]
        while todo:
            a, turn, count, splits = todo.pop()
            f = a.facts
            if f.dead:
                continue
            if turn is not None and how == "at":
                left = f.again(add(goal, turn, -1))
                if left[1] and f.holds(eq(left)) is True:
                    f.assume(eq(left))
                    left = num(0)
                if left == num(0):
                    self.arrived(h, n, a, turn, count, rels, bad)
                    self.done.setdefault(h, []).append((n.block, f, n.env))
                    continue
                if f.least(left) < 1:
                    c = le(left)
                    if splits > SPLITS or f.most(left) <= 0:
                        raise Beyond("the plain loop is further than the fast one")
                    for x in (c, no(c)) if f.least(left) < 0 else (eq(left), le(add(num(1), left, -1))):
                        b = State(a)
                        b.facts = f.also(x)
                        todo.append((b, turn, count, splits + 1))
                    continue
            near = self.near(f, turn) if turn is not None else None
            if near and how != "at":                        # few elements are left: look at each number of them by itself
                x, lo, hi = near
                for k in range(lo, hi + 1):
                    b = State(a)
                    b.facts = f.also(eq(add(x, num(k), -1)))
                    todo.append((b, turn, count, splits))
                continue
            if count > TURNS:
                raise Beyond(f"after {TURNS} turns the plain loop is still behind")
            for how2, b, v2 in run.go(State(a), {self.head}):
                b.facts.past = f.past
                if b.facts.dead:
                    continue
                if how2 == "at":
                    todo.append((b, num(0) if turn is None else add(turn, num(1)), count + (turn is not None), splits))
                elif how2 == "stops" and how == "at" and rels[n.block]["flags"]:
                    if not self.shown(b.facts, either_(no(self.off(n.env[x])) for x in rels[n.block]["flags"])):
                        raise Beyond("the plain body can stop the program where the fast one does not notice")
                    self.small(b.facts, n, rels)
                elif how2 != how:
                    if self.impossible(b.facts):
                        continue
                    says = {"at": "goes on", "gives": "gives something", "stops": "stops the program"}
                    self.need(h, bad)
                    raise Beyond(f"the plain body can be one that {says[how2]} where the fast one {says[how]}")
                elif how == "gives":
                    self.equal(b.facts, v, v2)
                    self.memory(b.facts, n, b)
                    self.done.setdefault(h, []).append(("gives", b.facts, v))
                else:
                    self.done.setdefault(h, []).append(("stops", b.facts, None))

    def need(self, h, bad):
        """Something is missing. If a guess was wrong as well, that comes first."""
        if bad:
            raise Again(bad)

    def near(self, f, turn):
        """How many elements are left, if that is one of a few numbers and not known."""
        now = f.again(turn)
        for mode, p, t in self.params:
            if loan(t):
                x = add(f.again(self.var("%n_" + p, 32)), now, -1)
                if x[1]:
                    lo, hi = f.least(x), f.most(x)
                    if 0 <= hi - lo <= 64 and hi < 1 << 20 and len(x[1]) <= 2:
                        return x, -int(-lo // 1), int(hi)

    def impossible(self, f, deep=0):
        """Nothing can be as it is said to be here."""
        if f.dead:
            return True
        for c in [c for c, yes in f.sure.items() if yes]:
            now = f.now(c)
            if now is False or now != c and f.holds(now) is False:
                return True
            if deep < 4 and c[0] != "or":
                x = c[1][1] if c[0] == "not" else c[1]
                d = undecided(x, f) if isinstance(x, tuple) and isinstance(x[0], int) else None
                if d:
                    return self.impossible(f.also(d), deep + 1) and self.impossible(f.also(no(d)), deep + 1)
        return False

    def moves(self, s, at, rels, left=3, why="the fast body may never end"):
        """The plain side has not moved, or is not there any more. So the fast one must get further, or to its end, in a few
        loops from here, whichever loops those are. How far it is has an end, so it cannot go on like that for ever."""
        for how, n, _ in Run(self.b).go(State(s), self.b.heads):
            if how == "at":
                pos = rels[n.block]["pos"]
                if not self.shown(n.facts, le(add(add(at, num(1)), n.env[pos] if pos else num(0), -1))) and not self.impossible(n.facts):
                    if not left:
                        raise Beyond(why)
                    self.moves(n, at, rels, left - 1, why)

    def arrived(self, h, n, a, turn, count, rels, bad):
        """Both are at the start of a loop. Does what is said about it hold?"""
        rel, f, target = rels[n.block], a.facts, n.block
        s2, a2 = State(n), a
        s2.facts = f
        if not count and h is not None:
            self.moves(s2, turn, rels)
        kinds = dict(self.a.phis(self.head))
        if not self.shown(f, le(add(turn, num(1 - (1 << 32))))):
            self.need(h, bad)
            raise Beyond("the plain loop may take more than 2^32 turns")
        for x, (c, d) in self.steady.items():
            if f.differ(a2.env[x], add(num(d), turn, c), kinds[x][1]) != num(0):
                raise Beyond(f"{x} does not count the turns of the plain loop")
        for p, sum_ in rel["sums"].items():
            total = self.total(sum_, s2)
            try:
                self.equal(f, a2.env[p], f.fit(total, kinds[p][1]), kinds[p][1])
            except Beyond:
                self.need(h, bad)
                raise
        self.memory(f, s2, a2)
        kept = {"facts": rel["facts"], "lanes": {}, "flags": [], "none": [], "whole": (), "sums": rel["sums"]}
        for p in sorted(rel["whole"]):
            if not all(self.shown(f, c) for c in self.said_of({**kept, "facts": [], "whole": {p}}, s2, a2, turn)):
                bad.append((target, ("whole", p)))
        now = f.again(turn)
        if any(c % rel["by"] for c in (now[0], *(c for _, c in now[1]))):
            bad.append((target, ("by", None)))
        for line, c in zip(rel["facts"], self.said_of(kept, s2, a2, turn)):
            if not self.shown(f, c):
                bad.append((target, ("fact", line)))
        for key, c in rel["lanes"].items():
            if not all(self.shown(f, x) for x in self.said_of({**kept, "facts": [], "lanes": {key: c}}, s2, a2, turn)):
                bad.append((target, ("lanes", key)))
        for x in rel["none"]:
            if not self.shown(f, self.off(s2.env[x])):
                raise Beyond(f"the fast body can say that something is wrong where the plain one goes on")

    def shown(self, f, c, deep=0):
        """Does this hold? Where a condition in there is open, look at both sides."""
        c = f.now(c)
        got = f.holds(c)
        if got is not None or deep > 6 or c[0] not in ("le", "eq"):
            return got is True or f.dead
        d = undecided(c[1], f)
        return bool(d) and self.shown(f.also(d), c, deep + 1) and self.shown(f.also(no(d)), c, deep + 1)

    def equal(self, f, x, y, w=None, deep=0):
        """Are these two the same? If a condition in there is open, look at both sides of it."""
        if x is None or f.dead:
            return
        if not (isinstance(x, tuple) and isinstance(x[0], int)):
            from terms import bit
            x, y, w = bit(x), bit(y), 64
        d = f.differ(x, y, w or 64)
        if d == num(0):
            return
        c = undecided(d, f) if deep < SPLITS else None
        if c is None:
            raise Beyond("the two do not give the same, as far as this can tell")
        for y_ in (c, no(c)):
            self.equal(f.also(y_), x, y, w, deep + 1)

    def memory(self, f, n, a):
        """Whatever one of them wrote to holds the same in both."""
        ra, rb = Run(self.a), Run(self.b)
        s, t = State(n), State(a)
        s.facts = t.facts = f
        for base in {*n.wrote, *a.wrote}:
            spots = dict.fromkeys((f.again(off), m) for side in (n, a) for off, m, _ in side.wrote.get(base, ()))
            for off, m in spots:
                self.equal(f, rb.load(s, base, off, m), ra.load(t, base, off, m), 8 * m)


class Again(Exception):
    pass


def all_(cs):
    from terms import both
    return both(cs)


def either_(cs):
    from terms import either
    return either(list(cs))


def same(path, name, seconds, blind=False):
    """None if the fast body of this function always does what the plain one does, or what is missing. In a process of its own."""
    from laser import program
    sys.setrecursionlimit(20_000)
    for s, clock, limit in (signal.SIGPROF, signal.ITIMER_PROF, seconds), (signal.SIGALRM, signal.ITIMER_REAL, 5 * seconds):
        signal.signal(s, too_long)                          # of its own time, or a busy machine would change the answer
        signal.setitimer(clock, limit)
    try:
        for seed in 1, 2:                                   # what is guessed hangs on the runs
            try:
                g = program(path)
                ring(g, name)
                return Pair(g, name, seed, blind).prove() and None
            except Beyond as e:
                why = str(e)
                if why.startswith("it does not"):
                    break
        return why
    except RecursionError:
        return "it is nested too deeply"
    except TimeoutError:
        return f"no answer in {seconds:g} s"
    except Exception as e:                                  # whatever is wrong with this tool, it is never a yes
        return f"this tool broke on it, {type(e).__name__} {e}"
    finally:
        signal.setitimer(signal.ITIMER_PROF, 0)
        signal.setitimer(signal.ITIMER_REAL, 0)


def ring(g, name):
    """Each body may be right as long as the others are plain, and all together never end."""
    if odd := next((n for _, n, t in g.params(g.decls[name]) if t in REALS or vec(t)), None):
        raise Beyond(f"{odd} is a float or a vector, and this only knows whole numbers, bools and lists. `bits(…)` of a float is one")
    if there := g.raw.keys() & leads_to(g, name, fast=True):
        raise Beyond(f"it calls {min(there)}, whose instructions nobody has looked at")
    if name in leads_to(g, name, fast=True):
        raise Beyond("it calls itself, by way of this fast body or another one")


def too_long(*_):
    raise TimeoutError


def answers(g, names, seconds=60, jobs=8):
    """What `same` says about each of these. What was asked before, in the same C, is not asked again."""
    tool = "".join((HERE / f).read_text() for f in ("same.py", "ir.py", "terms.py", "rt.h")) + sp.run(["clang", "--version"], capture_output=True, text=True).stdout
    out, kept = {}, {}
    for n in names:
        try:
            again = type(g)(g.path)
            text = tool + code(again, [n, n + "_fast"]) + repr([(mode, p, t, again.small(t), again.size(t[1] if loan(t) else t), t if not isinstance(t, tuple) or not again.flat(t) else len(again.cases(t)))
                                                                for mode, p, t in again.params(again.decls[n])])
            if again.errors:
                raise Beyond(f"the program is wrong: {again.errors[0].what}")
            ring(again, n)
        except Beyond as e:
            out[n] = str(e)
            continue
        kept[n] = cache() / f"{hashlib.sha256(text.encode()).hexdigest()[:40]}.same"
        try:
            out[n] = json.loads(kept[n].read_text())
            os.utime(kept[n])
        except (OSError, ValueError):
            pass
    left = [n for n in names if n not in out]
    if left:
        with ProcessPoolExecutor(jobs) as pool:
            for n, got in zip(left, pool.map(same, [g.path] * len(left), left, [seconds] * len(left))):
                out[n] = got
                if not (got or "").startswith("no answer"):
                    keep(kept[n], json.dumps(got).encode())
    return {n: out[n] for n in names}
