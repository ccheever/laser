"""Inputs that break what is open: `stops FILE --inputs`. LLP 0068.038.002.

`stops` says which checks it can't show to hold, and not whether anything can break them. So each function with such a check becomes a law: it is given whatever fits its `needs` and what
its records say, and runs look for a way to each of these checks. What a `pub` function can be given comes from outside, so a check that breaks there is a mistake. For any other function it is a
question to the author, because perhaps nobody ever hands that over."""
import os
import re
import subprocess as sp
import tempfile
from concurrent.futures import ThreadPoolExecutor
from itertools import groupby
from pathlib import Path

import laws
from body import Body
from bounded import outside
from generic import Given, said, tidiers
from names import AT_ONCE, LONG, MEMORY, NEEDS, Name
from program import loan, waits
from syntax import Wrong
from telling import open_check

LONGEST, LONGER, SOON = 160, 1.5, 0.3                       # letters of an input, if nobody has asked for this function by its name, and seconds for each `pub` function and for each other
DULL = re.compile(r'0|0\.0|false|""|\[\]|none')
MADE = re.compile(r"([A-Za-z][\w.]*(?:\[[^()]*\])?)\((\w+: .*)\)", re.S)
GIVEN = re.compile(r"^  (\w+)(?: = (.*(?:\n(?!  ).*)*)| is all zeros, but for((?:\n    .*(?:\n(?!  ).*)*)*))", re.M)      # the second is for what no stack has room for


class Drawn(Body):
    def s_leave_unless(self, s):
        """What doesn't fit is no run at all."""
        self.check(s[2], "{ era = 1; stops(0); }")


def calling(g, d):
    """A law that calls this function with anything it may be given."""
    at, params = d[1], g.params(d)
    args = [(mode, at, ("name", at, n)) if mode != "read" else ("name", at, n) for mode, n, _ in params]
    call, gives = ("call", at, ("name", at, Given(d[2])), args), g.function(d)["gives"]
    may_fail = isinstance(gives, tuple) and gives[0] == "or"
    does = [("leave_unless", at, s[2]) for s in d[5] if s[0] == "needs"] + [("let", at, "_", None, call, [("return", at, None)]) if may_fail else ("do", at, call)]
    b = Drawn(g, ("law", at, d[2], [], None, does))
    b.path[0].names = {n: Name(t, f"(*p_{n})" if g.huge(t) else f"p_{n}", "edit" if t == "Luck" or mode == "shared" else mode, kind="lent") for mode, n, t in params}
    b.path[0].own = laws.owned(g, params)
    text = b.whole()
    return d[2], "    " + "\n    ".join(laws.draws(g, params)) + "\n" + text, b.calls | tidiers(g, params)


def flat(name, text):
    """`o = Owner(id: 0, bought: 7)` as `o.bought = 7`. What is nothing or zero isn't said."""
    if m := MADE.fullmatch(text):
        return [x for part in parts(m[2]) for k, v in [part.split(": ", 1)] for x in flat(f"{name}.{k}", v)]
    return [f"{name} = {brief(text)}"] if brief(text) else []


def parts(text):
    """What stands between the commas, but not between those of what is inside."""
    out, deep, quote, skip = [""], 0, None, False
    for c in text:
        if quote:
            quote, skip = None if c == quote and not skip else quote, c == "\\" and not skip
        elif c in "\"'":
            quote = c
        deep += (c in "([") - (c in ")]") if not quote else 0
        if c == "," and not deep and not quote:
            out.append("")
        else:
            out[-1] += c
    return [x.strip() for x in out if x.strip()]


def brief(text):
    """Without what is nothing or zero in there, and equal elements in a row are counted."""
    if text[:1] == "[" and text[-1:] == "]":
        rows = [(brief(k) or text_of(k), len(list(many))) for k, many in groupby(parts(text[1:-1]))]
        return f"[{', '.join(x if n < 3 else f'{n} times {x}' for x, n in rows for _ in range(n if n < 3 else 1))}]" if rows else ""
    if m := MADE.fullmatch(text):
        some = [f"{k}: {short}" for x in parts(m[2]) for k, v in [x.split(": ", 1)] if (short := brief(v))]
        return f"{m[1]}({', '.join(some)})" if some else ""
    return "" if DULL.fullmatch(text) else text


def text_of(k):
    """An element with nothing in it."""
    return f"{m[1]}()" if (m := MADE.fullmatch(k)) else k


def given(text):
    """What a run was given, from what it has printed: for each name the value, and what in there isn't nothing or zero."""
    out = {}
    for n, value, few in GIVEN.findall(text):
        rows = dict(x.split(" = ", 1) for x in few.split("\n    ")[1:])      # a place can be there twice, and then the last word counts
        out[n] = (value or "zeros", flat(n, value) if value else [x for k, v in rows.items() for x in flat(k if k.startswith(n + "[") else f"{n}.{k}", v)])
    return out


def told(text, whole):
    """The input in one line."""
    got = given(text)
    short = ", ".join(f"{n} = {v}" for n, (v, _) in got.items())
    line = ", ".join(x for _, some in got.values() for x in some) or (short if len(short) <= 60 else "nothing but zeros")
    more = ", if there is no memory left" * ("there was no memory left" in text) + ", if unset memory holds something" * ("memory that is unset" in text)
    return (line if whole or len(line) <= LONGEST else line[:LONGEST - 1] + "\u2026") + more


def key(code, *others):
    """An open check as a run knows it: its number, and where it was called from. A function looks at what it needs by itself, so `stops` names the call and a run the fact."""
    return (int(others[0]), int(code) & 0xffffff) if int(code) >> 24 == NEEDS and others else (int(code), 0)


def sought(x):
    """The open checks in the answer of `stops`: for each function what a run would call them, and their own numbers, without those about memory and how deep calls go."""
    out = {}
    for d in x.fns:
        if isinstance(got := x.got.get(d[2]), dict) and (some := {key(*c): int(c[0]) for c in got["open"] if int(c[0]) >> 24 not in (MEMORY, LONG)}):
            out[d[2]] = some
    return out


def found(laser, path, codes, under, seed=0):
    """For each check that a run has broken: the functions that it was reached from, and what they were given. `codes` says for each function what to look for: see `key`."""
    g = laser.program(path)
    laws.all_of(g)
    out, all_codes = [], sorted(set().union(*codes.values()))
    for d in g.fns("fn", "pub"):
        if (d[2] in codes or d[0] == "pub" and codes.keys() & under(d[2])) and not waits(d[5]):
            try:
                made = calling(g, d)
            except Wrong:                                   # it takes a function, or something that nobody can draw
                continue
            if not outside(g, made[2]):
                out.append(made)
    if not out or not all_codes:
        return {}, 0
    with tempfile.TemporaryDirectory() as folder:
        c, exe = Path(folder, "inputs.c"), str(Path(folder, "inputs"))
        c.write_text(f"#define SOUGHT {', '.join(f'{{{why}, {call}}}' for why, call in all_codes)}\n" + laws.source(g, out))
        laser.compile_(["-O1", "-o", exe, c, *laser.objects(path), *laser.STACK])
        with ThreadPoolExecutor(AT_ONCE[0]) as pool:
            runs = list(pool.map(lambda x: sp.run([exe, str(LONGER if g.decls[x[0]][0] == "pub" else SOON), str(seed), x[0]], stdout=sp.PIPE, text=True, errors="replace", env=dict(os.environ)).stdout, out))
    ways = {}
    for (name, _, _), text in zip(out, runs):
        for one in text.split("\2")[1:]:
            code, _, rest = one.partition("\n")
            ways.setdefault(tuple(map(int, code.split())), {})[name] = rest
    return ways, len(out)


def by_c(g, by, whole=False):
    """What C can do to get to a check, if one of these runs shows it. C never looks into a record with a list in it, so there only a run counts that began with an empty one."""
    for n, text in by.items():
        if g.decls[n][0] == "pub":
            got = given(text)
            if all(p in got and not got[p][1] for _, p, t in g.params(g.decls[n]) if g.owns(t[1] if loan(t) else t)):
                return f"{said(n)}({told(text, whole)})"
    return None


def add(laser, path, x):
    """Puts behind each open check what breaks it, and gives a line about all of them. What C can break is a mistake, so that is said there once more."""
    codes = sought(x)
    try:
        ways, tried = found(laser, path, codes, x.g.under) if codes else ({}, 0)
    except laser.Mistakes as e:
        return f"There were no runs: {e}"
    outer = {}
    for d in x.fns:
        for k, code in sorted(codes.get(d[2], {}).items()) if d[2] in x.told else ():
            by = ways.get(k, {})
            outside, who = by_c(x.g, by, bool(x.only)), d[2] if d[2] in by else next(iter(by), None)
            if not who:
                continue
            line = f"    {x.g.where(code & 0xffffff)}: {open_check(d, code)}"
            more = f". C can do that: {outside}" if outside else f", if {said(who)} is given {told(by[who], bool(x.only))}"
            if outside:
                outer[f"{x.g.where(code & 0xffffff)} by {outside.split('(')[0]}"] = 1
            x.told[d[2]] = "\n".join(y.replace(" (or not: no answer in time)", "") + more if y.startswith(line) and ", if " not in y and ". C can" not in y else y for y in x.told[d[2]].split("\n"))
    every = len(set().union(*codes.values()))
    if not every:
        return "No check is open that a run could break"
    from_c = f"C can break {len(outer)} of them, so these are mistakes: {', '.join(list(outer)[:8])}{f' and {len(outer) - 8} more' * (len(outer) > 8)}. " if outer else "None of them broke in a run that began where C does. "
    return f"Runs of {tried} functions broke {len(ways)} of {every} open checks. {from_c}" + "Of the others ask: can a caller hand that over? If not, `needs` says so" * (len(ways) > len(outer))
