"""Does the check of who holds what let anything pass that goes wrong? python3 -B tests/who_random.py [SEED COUNT]

Random functions make objects, link them, hold them or forget to, call each other, fail, go round in loops and let go. Only those are kept about which `holds.py` says nothing, and of these
everything that is held is left out again, one after the other, as long as it still says nothing. Then they run, with a collector that marks and sweeps at most chances, and none of them may ever
touch an object that is gone. How well that notices a mistake in `holds.py` was tried with mistakes that somebody planted: see LLP 0068.028.000."""
import os
import random
import re
import subprocess as sp
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from held import looked  # noqa: E402
from joins import NO_SLP  # noqa: E402
from program import Program  # noqa: E402

SIZE, FIRST = 0x80000, 0x40000                              # below is what is held, and from there on lie the objects, each of 32 bytes
CAGE = f"""sum Bad: Bad
record Two: a, b: u32
sum Pair: None, One(a: u32), Both(a, b: u32)
record Cage: sp, luck: u64, next, bad: u32, b: u8[{SIZE}]
fn held(m: Cage) -> u64: return m.sp
fn hold(edit m: Cage, x: u64):
	undone by drop(held)
	holds x
	edit w = m.b[u32(m.sp & 0xffffffff)..+8] as u64
	w = x
	m.sp +%= 8
fn hold_two(edit m: Cage, x, y: u64):
	undone by drop(held)
	holds x, y
	m.hold(x)
	m.hold(y)
fn drop(edit m: Cage, was: u64): m.sp = was
fn place(m: Cage, at: u64) -> u64: return m.b[u32(at & 0xffffffff)..+8] as u64
fn put_at(edit m: Cage, at, v: u64):
	edit w = m.b[u32(at & 0xffffffff)..+8] as u64
	w = v
fn push(edit m: Cage, x: u64): m.hold(x)
fn end_at(edit m: Cage, at: u64): m.drop(at)
fn end_at2(edit m: Cage, plain what: u32, at: u64):
	if what == 1: m.end_at(at)
fn swap_at(edit m: Cage, plain what: u32, at, v: u64):
	if what == 1 or m.coin(): m.put_at(at, v)
fn mark(r: u32) -> u64: return 0xfff8 << 48 | u64(r)
fn of(x: u64) -> u32: return u32(x & 0xffffffff)
extern fn chance(edit m: Cage) -> u32: quiet
extern fn made(edit m: Cage) -> u32: quiet
extern fn look(edit m: Cage, r: u32): quiet
extern fn stays(edit m: Cage, r: u32, plain i: u32): quiet
extern fn goes(edit m: Cage, r: u32, plain i: u32): quiet
extern fn run(edit m: Cage, f: u64) -> u64: holds f
extern fn sends(edit m: Cage, x: u64) -> u64: takes x
fn coin(edit m: Cage) -> bool: return m.chance() & 1 == 1
fn next(edit m: Cage, plain what: u32, edit x: u32):
	if what == 1: x = m.made()
fn sets(edit m: Cage, edit x: u32) -> bool:
	x = m.made()
	return m.coin()
fn again(edit m: Cage, edit x: u32) -> plain u32:       // whoever is lent `x` after this in its line finds what is there now
	if m.coin(): x = m.made()
	if m.coin():
		let _ = m.run(0)
	return 0
fn shown(edit m: Cage, edit x: u32, plain i: u32) -> u32: return m.part(x, i)
fn fill(edit m: Cage, edit xs: u32[]):
	if m.coin(): xs[0] = m.made()
	if m.coin(): xs[1] = m.made()
fn either(plain what: u32, x, y: u32) -> u32: return x if what == 1 else y
fn maybe(plain what: u32, edit x: u32, y: u32):
	if what == 1: x = y
fn both(edit m: Cage, x: u32) -> Two: return Two(a: m.made(), b: x)
inline fn peek(edit m: Cage, at: u64, t: u32) -> u32:
	with m.hold(mark(t)):
		return of(m.place(at))
inline fn fetch(edit m: Cage, at: u64, edit x: u32):
	x = of(m.place(at))
fn part(edit m: Cage, r: u32, plain i: u32) -> u32:
	m.look(r)
	return m.b[r +% i *% 4..+4] as u32
fn lead(edit m: Cage, r: u32, plain i: u32) -> u32:
	m.stays(r, i)
	return m.part(r, i)
fn put(edit m: Cage, r: u32, plain i: u32, v: u32):
	m.goes(r, i)
	m.look(r)
	m.look(v)
	edit w = m.b[r +% i *% 4..+4] as u32
	w = v
"""
# An object has four references, and behind them whether it is alive. Number 0 is an object that always is. What is dead stays dead, so that nobody is taken for someone else.
C = """#include "out.c"
#include <setjmp.h>
#include <signal.h>
#include <stdio.h>
#include <unistd.h>
enum { FIRST = %d, SIZE = %d, FUEL = 3000 };
static jmp_buf out;
static u32 fuel;
static int now;
static u32 *at(T_Cage *m, u32 r) { return (u32 *)((u8 *)&(*m).b_ + r); }
u32 chance(T_Cage *m) {
    if (!--fuel) longjmp(out, 1);
    m->luck_ = m->luck_ * 6364136223846793005ull + 1442695040888963407ull;
    return (u32)(m->luck_ >> 40);
}
static u32 one(T_Cage *m) {
    if (m->next_ + 32 > SIZE) longjmp(out, 1);
    u32 r = m->next_;
    m->next_ += 32;
    at(m, r)[4] = 1;
    return r;
}
/* Most of what a new object refers to is new, too, and nobody else knows it. */
u32 made(T_Cage *m) {
    u32 r = one(m);
    for (int i = 0; i < 4; i++) if (chance(m) %% 4) {
        u32 x = at(m, r)[i] = one(m);
        for (int k = 0; k < 4; k++) if (chance(m) %% 4) at(m, x)[k] = one(m);
    }
    return r;
}
void look(T_Cage *m, u32 r) {
    if (r %% 32 || (r && r < FIRST) || r >= m->next_ || !at(m, r)[4]) m->bad_ = 1, longjmp(out, 1);
}
/* `held by` was said of this one. If it is written over all the same, that was no true word, and what comes of it is nobody's mistake but the author's. S notices that only if the name is the same. */
void stays(T_Cage *m, u32 r, u32 i) { look(m, r), at(m, r)[6] |= 1u << i; }
void goes(T_Cage *m, u32 r, u32 i) { look(m, r); if (at(m, r)[6] >> i & 1) longjmp(out, 1); }
static void live(T_Cage *m, u32 r) {
    static u32 todo[4 * SIZE / 32];
    u32 n = 0;
    todo[n++] = r;
    while (n) {
        u32 *o = at(m, todo[--n]);
        if (o[5]) continue;
        o[5] = 1;
        for (int i = 0; i < 4; i++) if (o[i] && at(m, o[i])[4] && !at(m, o[i])[5]) todo[n++] = o[i];
    }
}
static void sweep(T_Cage *m) {
    live(m, 0);
    for (u64 p = 0x100; p < m->sp_; p += 8) {
        u64 x = *(u64 *)at(m, (u32)p);
        if (x >> 48 == 0xfff8) look(m, (u32)x), live(m, (u32)x);
    }
    for (u32 r = FIRST; r < m->next_; r += 32) at(m, r)[4] &= at(m, r)[5], at(m, r)[5] = 0;
    at(m, 0)[5] = 0;
}
/* It holds this until it has used it, and may collect before that and after it. */
u64 sends(T_Cage *m, u64 x) {
    look(m, (u32)x);
    *(u64 *)at(m, (u32)m->sp_) = x;
    m->sp_ += 8;
    if (chance(m) %% 2) sweep(m);
    look(m, (u32)x);
    m->sp_ -= 8;
    if (chance(m) %% 4) sweep(m);
    return 0xfff8ull << 48 | made(m);
}
/* Something of the program runs: it holds what it was given, may collect, changes the last reference of any object that it can reach, and gives back a new one or one of those. */
u64 run(T_Cage *m, u64 f) {
    u64 was = m->sp_;
    look(m, (u32)f);
    *(u64 *)at(m, (u32)was) = f;
    m->sp_ += 8;
    if (chance(m) %% 4) sweep(m);
    u32 some[64], n = 0;
    for (u32 r = FIRST; r < m->next_ && n < 64; r += 32) if (at(m, r)[4] && chance(m) %% 2) some[n++] = r;
    u32 v = made(m);
    if (n) {
        at(m, some[chance(m) %% n])[3] = some[chance(m) %% n];
        if (chance(m) %% 2) at(m, v)[chance(m) %% 4] = some[chance(m) %% n];
        if (chance(m) %% 4 == 0) v = some[chance(m) %% n];
    }
    m->sp_ = was;
    return 0xfff8ull << 48 | v;
}
static void ended(int s) { dprintf(1, "%%d ended by signal %%d\\n", now, s); _exit(3); }
int main(int argc, char **argv) {
    static T_Cage m;
    signal(SIGTRAP, ended), signal(SIGILL, ended), signal(SIGABRT, ended), signal(SIGSEGV, ended), signal(SIGBUS, ended);
    for (now = 0; now < atoi(argv[1]); now++)
        for (u32 luck = 1; luck <= 400; luck++) {
            memset(&m, 0, sizeof m);
            m.sp_ = 0x100, m.next_ = FIRST, m.luck_ = luck * 0x9e3779b97f4a7c15ull, fuel = FUEL;
            at(&m, 0)[4] = 1;
            if (!setjmp(out)) go(&m, (u32)now, luck %% 3);
            if (m.bad_) { printf("%%d %%u\\n", now, luck); break; }
        }
    return 0;
}
""" % (FIRST, SIZE)


SHAPES = [(takes, fails, sets) for takes in range(4) for fails in (False, True) for sets in (False, True)]     # what a function that is handed over takes, and what it does
CALM = "".join(f"fn {name}{takes}{int(fails)}{int(sets)}(edit m: Cage, plain what: u32{''.join(f', a{i}: u32' for i in range(takes))}{', edit e0: u32' * sets}) -> u32{' or Bad' * fails}:\n"
               + "\tlet _ = m.run(0)\n" * (name == "wild") + "\tif m.coin(): return Bad.Bad\n" * fails + "\te0 = m.made()\n" * sets + f"\treturn {'a0' if takes and name == 'calm' else 'm.made()'}\n"
               for takes, fails, sets in SHAPES for name in ("calm", "wild"))     # one that never collects, and one that always may


class Given:
    """A function that another one is given, as it is called in there."""

    def __init__(self, name, shape):
        self.name, self.given, (self.takes, self.fails, self.sets) = name, (), shape

    def type(self):
        return f"{self.name}: fn(edit Cage, u32{', u32' * self.takes}{', edit u32' * self.sets}) -> u32{' or Bad' * self.fails}"


class Body:
    """One function, line by line."""

    def __init__(self, r, name, takes, fails, others):
        self.r, self.name, self.takes, self.fails, self.others, self.out, self.n = r, name, takes, fails, others, [], 0
        self.given = [Given(f"f{i}", r.choice([f[1:] for f in map(shape, others) if not f[0]] or SHAPES)) for i in range(r.choice([1, 1, 2]) if r.random() < .25 else 0)]
        self.arrays = []
        self.sets = r.random() < .3                         # is it given something that it may change?
        self.care = r.choice([0, .8, .95, 1, 1])            # how likely this author holds a value as soon as it has a name

    def new(self, what="v"):
        self.n += 1
        return f"{what}{self.n}"

    def text(self):
        have = [f"a{i}" for i in range(self.takes)] + ["e0"] * self.sets
        if self.r.random() < .8 or not have:
            have.append("v0")
            self.say(1, "let v0 = m.made()")
        if not self.block(1, have, ["e0"] * self.sets, self.r.randint(3, 7), 0):
            self.say(1, f"return {self.r.choice(have)}")
        return f"{'inline ' * bool(self.given)}fn {self.name}(edit m: Cage, plain what: u32{''.join(f', a{i}: u32' for i in range(self.takes))}{', edit e0: u32' * self.sets}{''.join(f', {f.type()}' for f in self.given)}) -> u32{' or Bad' * self.fails}:\n" + "\n".join(self.out) + "\n"

    def say(self, deep, line):
        self.out.append("\t" * deep + line)
        if m := re.match(r"(?:let|var) (v\d+)(: u32\[2\])? = (Two\(|m\.both)?", line):
            for part in ("[0]", "[1]") if m[2] else (".a", ".b") if m[3] else ("",):
                if self.r.random() < self.care:
                    self.out.append("\t" * deep + f"m.hold(mark({m[1]}{part}))")

    def value(self, have):
        return self.r.choice(have[-4:] if self.r.random() < .7 else have)

    def cond(self):
        return self.r.choice(["m.coin()", "m.coin()", "what == 1", "what == 1", "what == 2", "what != 1"])

    def block(self, deep, have, vars_, many, loop):
        """`have`: what can be used here. `vars_`: what may be set. Tells if nothing gets to what stands behind it."""
        r, have, vars_, marks = self.r, list(have), list(vars_), []
        first = len(self.out)
        for _ in range(many):
            x, y = self.value(have), self.value(have)
            arrays = sorted({h.split("[")[0] for h in have if h.split("[")[0] in self.arrays})
            does = {"made": 7, "part": 14, "put": 10, "run": 12, "call": 18 * bool(self.others) + 12 * len(self.given), "with": 8 * (deep < 5), "hold": 12, "stack": 9 * bool(marks), "if": 9 * (deep < 5), "for": 6 * (deep < 4), "var": 5, "set": 9 * bool(vars_),
                    "two": 9, "zero": 6, "late": 6 * bool(vars_), "either": 6, "array": 9 * bool(arrays), "match": 5 * (deep < 5), "next": 9 * bool(vars_), "push": 2, "copy": 3}
            does = r.choices(list(does), list(does.values()))[0]
            if does == "made":
                self.say(deep, f"let {(v := self.new())} = m.made()")
                have.append(v)
            elif does == "part":
                i = r.randrange(4)
                by = i < 3 and x.isidentifier() and r.random() < .5      # `run` only changes the last one
                self.say(deep, f"let {(v := self.new())} = m.{'lead' if by else 'part'}({x}, {i})" + f" held by {x}" * by)
                have.append(v)
            elif does == "put":
                self.say(deep, f"m.put({x}, {r.randrange(4)}, {y})")
            elif does == "run":
                self.say(deep, f"let {(v := self.new())} = of(m.{r.choice(['run', 'run', 'sends'])}(mark({x})))")
                if r.random() < .6:
                    have.append(v)
            elif does == "call":
                f = r.choice(self.others + self.given * 2)
                hands = [[g.name for g in (self.others + self.given) * 2 if shape(g) == shape(h)] + [f"{name}{h.takes}{int(h.fails)}{int(h.sets)}" for name in ("calm", "wild")] for h in f.given]     # which could be handed over
                call = (f"m.{f.name}(" if type(f) is Body else f"{f.name}(edit m, ") + f"{r.choice(['what', '1', '2', '0'])}{''.join(', ' + self.value(have) for _ in range(f.takes))}"
                if f.sets and not vars_:
                    self.say(deep, f"var {(v := self.new())} = {x}")
                    have.append(v)
                    vars_.append(v)
                call += (f", edit {r.choice(vars_)}" if f.sets else "") + "".join(", " + r.choice(some) for some in hands) + ")"
                v = self.new()
                if not f.fails:
                    self.say(deep, f"let {v} = {call}")
                elif self.fails and r.random() < .5:
                    self.say(deep, f"let {v} = try {call}")
                else:
                    self.say(deep, f"let {v} = {call} else: " + (f"return {y}" if r.random() < .6 else x))
                have.append(v)
            elif does == "with":
                self.say(deep, "with " + r.choice([f"m.hold(mark({x})):", f"m.hold(mark({x})):", f"m.hold_two(mark({x}), mark({y})):", f"m.hold(mark({x})), m.hold(mark({y})):"]))
                if self.block(deep + 1, have, vars_, r.randint(1, 5), loop):
                    return True
            elif does == "hold":
                was, at = self.new("was"), None
                self.say(deep, f"let {was} = m.held()")
                k = r.random()
                if k < .25:
                    self.say(deep, f"if {self.cond()}: m.hold(mark({y}))")
                elif k < .5:
                    self.say(deep, f"if {self.cond()}: m.hold(mark({x}))")
                    self.say(deep, f"else: m.hold({r.choice(['0', f'mark({y})'])})")
                elif k < .8:
                    self.say(deep, f"let {(at := self.new('at'))} = m.held()")
                    self.say(deep, f"m.hold({r.choice(['0', f'mark({y})'])})")
                marks.append((was, at))
                if k > .7 or r.random() < .5:
                    self.say(deep, f"m.hold(mark({x}))")
            elif does == "stack":
                was, at = r.choice(marks)
                if at and r.random() < .8:
                    k, v = r.random(), self.new()
                    if k < .1 and vars_:
                        self.say(deep, f"m.fetch({at}, edit {r.choice(vars_)})")
                    elif k < .6:
                        self.say(deep, r.choice([f"m.put_at({at}", f"if {self.cond()}: m.put_at({at}", f"m.swap_at({r.choice(['what', '1', '2'])}, {at}"]) + f", mark({x}))")
                    else:
                        self.say(deep, f"let {v} = " + r.choice([f"of(m.place({at}))", f"m.peek({at}, {x})"]))
                        have.append(v)
                else:
                    self.say(deep, r.choice([f"m.drop({was})", f"m.end_at({was})", f"if {self.cond()}: m.drop({was})", f"m.end_at2({r.choice(['what', '1', '2'])}, {was})"]))
                    marks = marks[:next(i for i, m in enumerate(marks) if m[0] == was)]
            elif does == "if":
                self.say(deep, f"if {self.cond()}:")
                left = self.block(deep + 1, have, vars_, r.randint(1, 4), loop)
                if r.random() < .5:
                    self.say(deep, "else:")
                    if self.block(deep + 1, have, vars_, r.randint(1, 4), loop) and left:
                        return True
            elif does == "for":
                self.n += 1
                self.say(deep, r.choice([f"for i{self.n} in 0..<m.chance() % 4:", f"for i{self.n} in 0..<3:"]))
                self.block(deep + 1, have, vars_, r.randint(2, 6), loop + 1)
            elif does == "two":                             # each part of it is one of its own
                v, how = self.new(), r.randrange(6)
                self.say(deep, r.choice(["let", "var"]) + f" {v}" + (f": u32[2] = [{x}, {y}]" if how < 2 else f" = m.both({x})" if how == 2 else f" = Two(a: {x}, b: {y})"))
                its = [f"{v}[0]", f"{v}[1]"] if how < 2 else [f"{v}.a", f"{v}.b"]
                have += r.sample(its, r.choice([1, 2, 2]))
                if any(line.strip().startswith(f"var {v}") for line in self.out[-3:]):
                    vars_ += its
                    self.arrays += [v] * (how < 2)          # only those that may be changed
            elif does == "zero":                            # 0 is no object, or here the one that is always there
                v = self.new()
                self.say(deep, r.choice([f"let {v} = {x} if {self.cond()} else 0", f"var {v}: u32 = 0", f"let {v} = {x} if {self.cond()} else {y}"] + [f"{r.choice(vars_ or [v])} = 0"] * bool(vars_)))
                if re.search(rf"\b{v}\b", " ".join(self.out[-2:])):
                    have.append(v)
                    if any(line.strip().startswith(f"var {v}") for line in self.out[-2:]):
                        vars_.append(v)
            elif does == "late":
                v, to = self.new(), r.choice(vars_)
                self.say(deep, r.choice([f"let {v} = m.shown(edit {to}, m.again(edit {to}))", f"{to} +%= m.again(edit {to})", f"let {v} = m.shown(edit {to}, m.again(edit {r.choice(vars_)}))"]))
            elif does == "either":
                v, how = self.new(), r.choice(["what", "1", "2", "m.chance() & 1"])
                if vars_ and r.random() < .5:
                    self.say(deep, f"maybe({how}, edit {r.choice(vars_)}, {r.choice([x, '0'])})")
                else:
                    self.say(deep, f"let {v} = either({how}, {x}, {r.choice([y, '0'])})")
                    have.append(v)
            elif does == "array":
                v, xs = self.new(), r.choice(arrays)
                self.say(deep, r.choice([f"m.fill(edit {xs})", f"m.fill(edit {xs})", f"{xs}[what & 1] = {r.choice([x, '0'])}", f"let {v} = {xs}[what & 1]"]))
                if " let " in " " + self.out[-1].strip() or self.out[-1].strip().startswith("m.hold"):
                    have.append(v)
            elif does == "match":
                v = self.new("s")
                self.say(deep, f"let {v} = " + r.choice([f"Pair.Both({x}, {y})", f"Pair.Both({x}, {y}) if {self.cond()} else Pair.One({y})", f"Pair.One({x}) if {self.cond()} else Pair.None"]))
                self.say(deep, f"match {v}:")
                a, b, c = self.new("c"), self.new("c"), self.new("c")
                ends = []
                for head, names in (f"Both({a}, {b}):", [a, b]), (f"One({c}):", [c]), ("None:", []):
                    self.say(deep + 1, head)
                    ends.append(self.block(deep + 2, have + names, vars_, r.randint(1, 4), loop))
                if all(ends):
                    return True
            elif does == "next":
                v = r.choice(vars_)
                self.say(deep, r.choice([f"m.next({r.choice(['what', '1', '2'])}, edit {v})", f"if {self.cond()} and m.sets(edit {v}): pass", f"if {self.cond()} or m.sets(edit {v}): pass", f"let {self.new('w')} = m.sets(edit {v})"]))
            elif does == "push":
                self.say(deep, f"m.push(mark({x}))")
            elif does == "copy":                            # as a record that lies there
                n, v = self.new("n"), self.new()
                self.say(deep, f"m.look({x})")
                self.say(deep, f"read {n} = m.b[{x}..+8] as Two")
                self.out.append("\t" * deep + f"let {v} = {n}")
                have += [f"{v}.a", f"{v}.b"]
            elif does == "var":
                self.say(deep, f"var {(v := self.new())} = {x}" + r.choice(["", f" if {self.cond()} else {y}"]))
                have.append(v)
                vars_.append(v)
            else:
                self.say(deep, f"{r.choice(vars_)} = {x}")
        k = r.random()
        if marks and r.random() < .5:
            self.say(deep, f"m.drop({marks[0][0]})")
        if deep > 1 and k < .12:
            self.say(deep, f"return {self.value(have)}")
        elif deep > 1 and k < .18 and self.fails:
            self.say(deep, "return Bad.Bad")
        elif loop and deep > 1 and k < .3:
            self.say(deep, r.choice(["break", "continue"]))
        else:
            if len(self.out) == first:
                self.say(deep, "pass")
            return False
        return deep > 1


def shape(f):
    """Those with the same one can stand in for each other."""
    return bool(f.given), f.takes, f.fails, f.sets


def ran(text, d, roots):
    """Which of these functions touch what is gone, and with what luck. The program is built as one that nobody looks at."""
    Path(d, "run.lsr").write_text("held elsewhere\n" + text)
    Path(d, "main.c").write_text(C)
    env = {**os.environ, "LASER_CACHE": str(Path(d, "kept"))}
    p = sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", Path(d, "run.lsr"), "-o", Path(d, "out.c")], capture_output=True, text=True, env=env)
    q = p.returncode or sp.run(["clang", "-std=c11", "-O1", *NO_SLP, "-w", "-o", Path(d, "main"), Path(d, "main.c")], capture_output=True, text=True)
    if p.returncode or q.returncode:
        sys.exit(f"it isn't built: {p.stderr or q.stderr}")
    r = sp.run([Path(d, "main"), str(roots)], capture_output=True, text=True, timeout=300)
    if r.returncode:
        sys.exit(f"it ended: {r.stdout[-300:]}")
    return {int(a): int(b) for a, b in (x.split() for x in r.stdout.splitlines())}


def text_of(fs, only=()):
    """All of them, one more for each that is to be given something, which holds that as long as it runs, and a door that leads to them."""
    ways = []
    for f in only or fs:
        xs = [f"x{i}" for i in range(f.takes)]
        ways.append(f"fn way_{f.name}(edit m: Cage, plain what: u32) -> u32:\n" + "".join(f"\tlet {x} = m.made()\n\tm.hold(mark({x}))\n" for x in xs) + "".join(f"\tm.put({x}, {i}, {y})\n" for i, (x, y) in enumerate(zip(xs, xs[1:]))) + "\tvar e0 = m.made()\n\tm.hold(mark(e0))\n" * f.sets
                    + f"\tlet v = m.{f.name}(what{''.join(', ' + x for x in xs)}{', edit e0' * f.sets}{''.join(f', calm{h.takes}{int(h.fails)}{int(h.sets)}' for h in f.given)})" + " else: 0" * f.fails + "\n" + "\tm.look(e0)\n" * f.sets + "\treturn v\n")
    door = "".join(f"\t\t{i}: return m.way_{f.name}(what)\n" for i, f in enumerate(only or fs))
    return CAGE + CALM + "\n".join(f.body for f in fs) + "\npub fn given(edit m: Cage, x: u32) -> u32:\n\theld x\n\tlet _ = m.run(0)\n\treturn m.part(x, 0)\n" + "\n".join(ways) + "pub fn go(edit m: Cage, plain which, plain what: u32) -> u32:\n\tmatch which:\n" + door + "\t\t_: return 0\n"


def wrong(fs, d, only=()):
    """About which of these something is said, if all or `only` some of them are called from outside. What is lost is told once, also if several could tell of it."""
    path = Path(d, "main.lsr")
    path.write_text(text_of(fs, only))
    g = Program(path)
    if g.errors:
        sys.exit(f"{g.where(g.errors[0].at)}: {g.errors[0].what}: {path.read_text().splitlines()[(g.errors[0].at & 0xffff) - 1]}")
    p = looked(g)
    if [x for x in p.wrong if "is an object, so it holds nothing" not in x[1]]:   # what comes from a function that always fails is one
        sys.exit(str(p.wrong))
    told = {x[3] for x in p.told.values()}
    return told | {f.name for f in fs if any(o.given and o.name in told for o in f.others)}      # what one of them does with a function that it is given is told in there


def thinner(r, body, stay):
    """The same with one thing less that is held, and which one that is, or None if all others have to `stay`."""
    lines, where = body.split("\n"), []
    for i, line in enumerate(lines):
        if "hold" in line or "put_at" in line or "swap_at" in line:
            all_ = [m for m in re.finditer(r"mark\([^()]+\)", line)]
            where += [(i, len(all_) - k, m) for k, m in enumerate(all_) if m[0] != "mark(0)" and (i, len(all_) - k) not in stay]
    if not where:
        return None, None
    i, k, m = r.choice(where)
    if lines[i].strip().startswith("m.hold(") and r.random() < .5:
        lines[i] = re.match(r"\t*", lines[i])[0] + "pass"
    else:
        lines[i] = lines[i][:m.start()] + "mark(0)" + lines[i][m.end():]
    return "\n".join(lines), (i, k)


def with_all(fs, new):
    """These, and all that they call."""
    names, todo = {f.name for f in new}, list(new)
    while todo:
        for f in todo.pop().others:
            if f.name not in names:
                names.add(f.name)
                todo.append(f)
    return [f for f in fs if f.name in names] + new


def program(seed, d, thin=True):
    """Functions about which nothing is said, and in which hardly anything can be left out without that something is said. Each layer calls those before it."""
    r, fs, tried = random.Random(seed), [], 0
    for layer in range(4):
        new = []
        for i in range(24):
            takes = r.choice([0, 1, 1, 2, 2, 3])
            with_given = [f for f in fs if f.given]
            f = Body(r, f"do{layer}_{i}", takes, r.random() < .4, list(dict.fromkeys(r.sample(fs, min(3, len(fs))) + ([r.choice(with_given)] if with_given and r.random() < .5 else []))))
            f.body = f.text()
            new.append(f)
        tried += len(new)
        told = wrong(with_all(fs, new), d)
        new = [f for f in new if f.name not in told]
        stay = {f: set() for f in new if thin}              # what can't be left out
        while stay:
            olds = {}
            for f in list(stay):
                body, which = thinner(r, f.body, stay[f])
                if which:
                    olds[f], f.body = (f.body, which), body
                else:
                    del stay[f]
            told = wrong(with_all(fs, list(stay)), d) if stay else ()
            for f, (body, which) in olds.items():
                if f.name in told or f"way_{f.name}" in told:
                    f.body = body
                    stay[f].add(which)
        fs += new
    return fs, tried


def main(args):
    seed, count = (args + [1])[0], args[1] if len(args) > 1 else 5
    many = all_ = missed = 0
    for s in range(seed, seed + count):
        with tempfile.TemporaryDirectory() as d:
            fs, tried = program(s, d)
            told = wrong(fs, d)
            got = {fs[i].name: luck for i, luck in ran(text_of(fs), d, len(fs)).items()}
            bad = [f for f in fs if f.name in got and not told & {f.name, f"way_{f.name}"} and not wrong(with_all([x for x in fs if x is not f], [f]), d, [f])]
        many, all_ = many + len(fs), all_ + tried
        if told & {f.name for f in fs}:
            print(f"seed {s}: something is said about {told}, and only since others were taken in")
        if bad:                                             # the first one calls no other that is wrong
            missed += len(bad)
            print(f"seed {s}: nothing is said about {bad[0].name}, and it touches what is gone, with luck {got[bad[0].name]}\n{bad[0].body}")
    print(f"{many} of {all_} functions were taken, and {missed} of them touch what is gone")
    return bool(missed) or not many


if __name__ == "__main__":
    sys.exit(main([int(x) for x in sys.argv[1:]]))
