"""Who holds what: a place of the stack, or an object, waits somewhere while a call lets go, collects or holds something else. python3 -B tests/who_waits.py [COUNT [SEED]]

Three times the check had renewed all that it keeps in its lists after such a call, and forgot a value that stood outside of them: LLP 0068.028.000. So here one waits in each way that the language has:
as an argument, in a record, an array, a list or a sum, behind `else:`, in a condition, in a `with`, lent by `edit`, in an inline function or in one that is handed over. A hunter wrote these ways down on
2026-12-29. The programs about which nothing is said run beside a collector that marks and sweeps, and there none may use an object that is gone. COUNT programs of each kind, and all of them if it is 0."""
import itertools
import random
import sys
import tempfile
from pathlib import Path

import who_hunted
import who_random

import held

held.MOST = 1 << 30                                         # each program counts by itself
MANY = 150                                                  # so many in one file
CAGE = who_random.CAGE + """fn mayb(edit m: Cage, plain what: u32) -> u32 or Bad:
	let _ = m.run(0)
	if m.coin(): return Bad.Bad
	return m.made()
"""

# What the call does with the stack. It is given the place `at`, and what it gives is always 0.
LETS_GO = {
    "drop": "\tm.drop(at)\n",
    "drop1": "\tm.drop(at)\n\tm.hold(0)\n",
    "maybe": "\tif m.coin(): m.drop(at)\n",
    "drop2": "\tm.drop(at)\n\tm.hold(0)\n\tm.hold(0)\n",
    "less": "\tm.drop(at + 8)\n",
    "more": "\tm.hold(0)\n",
    "maybe1": "\tif m.coin():\n\t\tm.drop(at)\n\t\tm.hold(0)\n",
    "made": "\tm.drop(at)\n\tlet n = m.made()\n\tm.hold(mark(n))\n",
}
# How a place, PLACE, waits while that call, LET, runs. Afterwards it is `q`. `$` is the number of the program, and `|` ends a line.
PLACE_WAITS = {
    "arg": ("fn one$(a: u64, plain b: u64) -> u64: return a\n", "let q = one$(PLACE, LET)"),
    "arg_in": ("inline fn one$(a: u64, plain b: u64) -> u64: return a\n", "let q = one$(PLACE, LET)"),
    "rec": ("record Pl$: a: u64, plain b: u64\n", "let r = Pl$(a: PLACE, b: LET)|let q = r.a"),
    "rec2": ("record Pl$: a, b: u64\nrecord Out$: p: Pl$, plain n: u64\n", "let r = Out$(p: Pl$(a: PLACE, b: 0), n: LET)|let q = r.p.a"),
    "arr": ("", "let xs: u64[2] = [PLACE, LET]|let q = xs[0]"),
    "arr9": ("", "var xs: u64[9]|xs[3] = PLACE|let _ = LET|let q = xs[3]"),
    "slot": ("", "var xs: u64[2]|xs[0] = PLACE|xs[1] = LET|let q = xs[0]"),
    "slot_i": ("", "var xs: u64[2]|let plain i = m.chance() & 1|xs[i] = PLACE|let _ = LET|let q = xs[i] if xs[i] != 0 else at"),
    "sum": ("sum Way$: No, Yes(p: u64)\n", "let w = Way$.Yes(p: PLACE)|let _ = LET|var q = at|match w:|\tYes(p): q = p|\tNo: pass"),
    "sum_in": ("sum Way$: No, Yes(p: u64)\n", "let w = Way$.Yes(p: PLACE)|var q = at|match w:|\tYes(p):|\t\tlet _ = LET|\t\tq = p|\tNo: pass"),
    "list": ("", "var ys: u64[+]|ys.add(PLACE)|let _ = LET|let q = ys[0]"),
    "alias": ("record Pl$: a, b: u64\n", "var r: Pl$|edit e = r.a|e = PLACE|let _ = LET|let q = e"),
    "read": ("record Pl$: a, b: u64\n", "var r: Pl$|r.b = PLACE|read e = r.b|let _ = LET|let q = e"),
    "edit": ("fn via$(edit m: Cage, edit p: u64, at: u64):\n\tp = m.held()\n\tlet _ = LET\n", "var q = PLACE|via$(edit m, edit q, at)"),
    "edit2": ("fn via$(edit m: Cage, edit p, r: u64, at: u64):\n\tr = p\n\tlet _ = LET\n\tp = at\n", "var o = PLACE|var q: u64|via$(edit m, edit o, edit q, at)"),
    "edit_in": ("inline fn via$(edit m: Cage, edit p, r: u64, at: u64):\n\tr = p\n\tlet _ = LET\n\tp = r\n", "var q = PLACE|var o: u64|via$(edit m, edit q, edit o, at)"),
    "sum_of": ("", "let q = PLACE + LET"),
    "sum_of2": ("", "let q = PLACE +% LET *% 8"),
    "pick": ("", "let p = PLACE|let q = p if LET == 0 else at"),
    "cond": ("", "var q = PLACE|if LET == 0 and q > at: q = q|else: q = at"),
    "cond2": ("", "var q = PLACE|if q > at + LET: pass|else: q = at"),
    "else": ("fn bad$(edit m: Cage, at: u64) -> u64 or Bad:\n\tlet _ = LET\n\tif m.coin(): return Bad.Bad\n\treturn at\n", "let p = PLACE|let q = bad$(edit m, at) else: p"),
    "else2": ("fn bad$(edit m: Cage, at, p: u64) -> u64 or Bad:\n\tlet _ = LET\n\tif m.coin(): return Bad.Bad\n\treturn p\n", "let q = bad$(edit m, at, PLACE) else: at"),
    "try": ("fn bad$(edit m: Cage, at, p: u64) -> u64 or Bad:\n\tlet _ = LET\n\tif m.coin(): return Bad.Bad\n\treturn p\nfn tr$(edit m: Cage, at, p: u64) -> u64 or Bad:\n\tlet x = try bad$(edit m, at, p)\n\treturn x\n", "let q = tr$(edit m, at, PLACE) else: at"),
    "match": ("", "let p = PLACE|var q = at|match LET:|\t0: q = p|\t_: pass"),
    "while": ("", "var q = PLACE|while LET != 0: q = at"),
    "for": ("", "var q = at|for p in [at, PLACE]:|\tlet _ = LET|\tq = p"),
    "for1": ("", "var q = PLACE|for i in 0..<2:|\tif i == 1: q = q + LET|\telse: pass"),
    "inl": ("inline fn af$(edit m: Cage, p, at: u64) -> u64:\n\tlet _ = LET\n\treturn p\n", "let q = af$(edit m, PLACE, at)"),
    "inl_ret": ("inline fn af$(edit m: Cage, p, at: u64) -> u64:\n\tif LET == 0: return p\n\treturn at\n", "let q = af$(edit m, PLACE, at)"),
    "inl_with": ("inline fn af$(edit m: Cage, p, at: u64) -> u64:\n\tfor i in 0..<1:\n\t\tif LET == 0: return p\n\treturn m.held()\n", "let q = af$(edit m, PLACE, at)"),
    "ret_let": ("inline fn via$(edit m: Cage, at: u64) -> u64: return LET\n", "let p = PLACE|let _ = via$(edit m, at)|let q = p"),
    "ret_let2": ("inline fn via$(edit m: Cage, at: u64) -> u64: return LET\ninline fn one$(edit m: Cage, at: u64) -> u64: return via$(edit m, at)\n", "var q = PLACE|for i in 0..<2:|\tlet _ = one$(edit m, at)"),
    "hand": ("inline fn af$(edit m: Cage, p, at: u64, how: fn(edit Cage, u64) -> u64) -> u64:\n\tlet _ = how(edit m, at)\n\treturn p\n", "let q = af$(edit m, PLACE, at, lets$)"),
    "hand_arg": ("inline fn af$(edit m: Cage, p, at: u64, how: fn(edit Cage, u64) -> u64) -> u64: return p + how(edit m, at)\n", "let q = af$(edit m, PLACE, at, lets$)"),
    "swap": ("fn sw$(edit a, b: u64):\n\tlet t = a\n\ta = b\n\tb = t\n", "var o = PLACE|var q = at|let _ = LET|sw$(edit o, edit q)"),
    "take": ("record Bx$: xs: u64[+]\n", "var b = Bx$()|b.xs.add(PLACE)|let _ = LET|let c = take(edit b)|let q = c.xs[0]"),
    "max": ("", "let q = max(PLACE, at + LET)"),
    "min": ("", "let q = min(PLACE, at + 800 + LET)"),
    "cast": ("record Pl$: a, b: u64\n", "var r: Pl$|r.a = PLACE|let _ = LET|let q = (r as u64[2])[0]"),
    "whole": ("record Pl$: a, b: u64\n", "var r = Pl$(a: PLACE, b: at)|let sv = r|r.a = at + LET|let q = sv.a"),
}
PLACES = {
    "held": "m.held()",
    "at8": "at + 8",
    "at16": "at + 16",
    "sub": "m.held() - 8",
}
# What is done with it then. `s` and `t` were held before, and `u` is held from here on.
THEN = {
    "a1": "m.drop(q)|let _ = m.run(0)|let _ = m.part(t, 0)",
    "a1s": "m.drop(q)|let _ = m.run(0)|let _ = m.part(s, 0)",
    "a0": "let _ = m.run(0)|m.drop(q)|let _ = m.run(0)",
    "a2": "let u = m.made()|m.hold(mark(u))|m.drop(q)|let _ = m.run(0)|let _ = m.part(u, 0)",
    "a3": "let u = m.made()|m.hold(mark(u))|m.hold(0)|m.drop(q)|let _ = m.run(0)|let _ = m.part(u, 0)",
    "a4": "m.hold(0)|let u = m.made()|m.hold(mark(u))|m.drop(q)|let _ = m.run(0)|let _ = m.part(u, 0)",
    "a5": "let u = m.made()|m.hold(0)|m.hold(mark(u))|m.hold(0)|m.put_at(q, 0)|let _ = m.run(0)|let _ = m.part(u, 0)",
    "a6": "let u = m.made()|m.hold(mark(u))|m.hold(0)|m.hold(0)|m.put_at(q - 8, 0)|let _ = m.run(0)|let _ = m.part(u, 0)",
    "a7": "m.hold(0)|m.hold(0)|m.hold(0)|let u = m.made()|m.put_at(q, mark(u))|let _ = m.run(0)|let _ = m.part(u, 0)",
}
# What the call does with the object `x`, which may be held at `at`.
DOES = {
    "run": "\tlet _ = m.run(0)\n",
    "drop": "\tm.drop(at)\n\tlet _ = m.run(0)\n",
    "zero": "\tm.put_at(at, 0)\n\tlet _ = m.run(0)\n",
    "anew": "\tx = m.made()\n\tlet _ = m.run(0)\n",
    "anew2": "\tlet _ = m.run(0)\n\tx = m.made()\n",
    "coin": "\tif m.coin():\n\t\tm.drop(at)\n\t\tm.hold(0)\n\tlet _ = m.run(0)\n",
    "over": "\tx = m.made()\n\tm.put_at(at, mark(x))\n\tlet _ = m.run(0)\n",
    "with": "\twith m.hold(mark(x)):\n\t\tm.put_at(at, 0)\n\t\tlet _ = m.run(0)\n",
    "none": "\tpass\n",
    "loop": "\tfor i in 0..<3:\n\t\tif i == 2: m.drop(at)\n\t\tlet _ = m.run(0)\n",
    "fail": "\tlet y = mayb(edit m, 0) else: 0\n\tx = y if y != 0 else m.made()\n",
}
# How it is held before that.
HELD = {
    "no": "let at = m.held()|m.hold(0)",
    "hold": "let at = m.held()|m.hold(mark(x))",
    "twice": "m.hold(0)|let at = m.held()|m.hold(mark(x))|m.hold(mark(x))",
    "up": "m.hold(mark(x))|let at = m.held()|m.hold(0)",
    "put": "let at = m.held()|m.hold(0)|m.put_at(at, mark(x))",
    "putco": "let at = m.held()|m.hold(0)|if m.coin(): m.put_at(at, mark(x))",
}
# How the object waits while CALL runs. Afterwards `q` is used.
OBJECT_WAITS = {
    "arg": ("fn one$(a: u32, plain b: u32) -> u32: return a\n", "let q = one$(x, CALL)|let _ = m.part(q, 0)"),
    "arg_in": ("inline fn one$(edit m: Cage, a: u32, plain b: u32) -> u32: return m.part(a, 0)\n", "let _ = one$(edit m, x, CALL)"),
    "part": ("", "let _ = m.part(x, CALL)"),
    "part_in": ("inline fn one$(edit m: Cage, edit x: u32, a: u32, at: u64) -> u32: return m.part(a, CALL)\n", "var x2 = x|let _ = one$(edit m, edit x, x2, at)"),
    "rec": ("record Pl$: a: u32, plain b: u32\n", "let r = Pl$(a: x, b: CALL)|let q = r.a|let _ = m.part(q, 0)"),
    "rec2": ("record Pl$: a, b: u32\nrecord Out$: p: Pl$, plain n: u32\n", "let r = Out$(p: Pl$(a: 0, b: x), n: CALL)|let q = r.p.b|let _ = m.part(q, 0)"),
    "arr": ("", "let xs: u32[2] = [x, CALL]|let q = xs[0]|let _ = m.part(q, 0)"),
    "arr9": ("", "var xs: u32[9]|xs[3] = x|let _ = CALL|let q = xs[3]|let _ = m.part(q, 0)"),
    "slot_i": ("", "var xs: u32[2]|let plain i = m.chance() & 1|xs[0] = x|xs[1] = x|let _ = CALL|let q = xs[i]|let _ = m.part(q, 0)"),
    "sum": ("sum Way$: No, Yes(p: u32)\n", "let w = Way$.Yes(p: x)|let _ = CALL|match w:|\tYes(q): let _ = m.part(q, 0)|\tNo: pass"),
    "sum_in": ("sum Way$: No, Yes(p: u32)\n", "let w = Way$.Yes(p: x)|match w:|\tYes(q):|\t\tlet _ = CALL|\t\tlet _ = m.part(q, 0)|\tNo: pass"),
    "list": ("", "var ys: u32[+]|ys.add(x)|let _ = CALL|let q = ys[0]|let _ = m.part(q, 0)"),
    "alias": ("record Pl$: a, b: u32\n", "var r: Pl$|edit e = r.a|e = x|let _ = CALL|let q = r.a|let _ = m.part(q, 0)"),
    "read": ("record Pl$: a, b: u32\n", "var r: Pl$|r.b = x|read e = r.b|let _ = CALL|let q = e|let _ = m.part(q, 0)"),
    "edit2": ("fn via$(edit m: Cage, edit p, r: u32, at: u64):\n\tr = p\n\tlet _ = CALL_P\n\tp = r\n", "var o = x|var q: u32|via$(edit m, edit o, edit q, at)|let _ = m.part(q, 0)"),
    "edit_in": ("inline fn via$(edit m: Cage, edit p, r: u32, at: u64):\n\tr = p\n\tlet _ = CALL_P\n\tp = r\n", "var q = x|var o: u32|via$(edit m, edit q, edit o, at)|let _ = m.part(q, 0)"),
    "pick": ("", "let q = x if CALL == 0 else x|let _ = m.part(q, 0)"),
    "cond": ("", "if m.part(x, 0) == CALL or m.part(x, 0) == 1: pass"),
    "cond2": ("", "let y = x|if CALL == 0 and m.part(y, 0) == 1: pass"),
    "ret": ("fn gives$(edit m: Cage, edit x: u32, at: u64) -> u32:\n\tlet y = x\n\tif CALL == 0: return y\n\treturn y\n", "let q = gives$(edit m, edit x, at)|let _ = m.part(q, 0)"),
    "ret_in": ("inline fn gives$(edit m: Cage, edit x: u32, at: u64) -> u32:\n\tlet y = x\n\tif CALL == 0: return y\n\treturn y\n", "let q = gives$(edit m, edit x, at)|let _ = m.part(q, 0)"),
    "ret_g": ("fn one$(a: u32, plain b: u32) -> u32: return a\ninline fn gives$(edit m: Cage, edit x: u32, at: u64) -> u32: return one$(x, CALL)\n", "let q = gives$(edit m, edit x, at)|let _ = m.part(q, 0)"),
    "else": ("fn bad$(edit m: Cage, edit x: u32, at: u64) -> u32 or Bad:\n\tlet _ = CALL\n\tif m.coin(): return Bad.Bad\n\treturn x\n", "let p = x|let q = bad$(edit m, edit x, at) else: p|let _ = m.part(q, 0)"),
    "else2": ("fn bad$(edit m: Cage, edit x: u32, at: u64) -> u32 or Bad:\n\tlet y = x\n\tlet _ = CALL\n\tif m.coin(): return Bad.Bad\n\treturn y\n", "let q = bad$(edit m, edit x, at) else: x|let _ = m.part(q, 0)"),
    "match": ("", "let p = x|match CALL:|\t0:|\t\tlet q = p|\t\tlet _ = m.part(q, 0)|\t_: pass"),
    "for": ("", "for q in [x, x]:|\tlet _ = CALL|\tlet _ = m.part(q, 0)"),
    "forlate": ("", "var q = x|for i in 0..<2:|\tlet _ = m.part(q, 0)|\tlet _ = CALL"),
    "whl": ("", "var plain n: u32 = 0|let q = x|while m.part(q, 0) == 0 and n < 2:|\tn += 1|\tlet _ = CALL"),
    "brk": ("", "let q = x|while true:|\tif CALL == 0: break|let _ = m.part(q, 0)"),
    "ret_call": ("inline fn via$(edit m: Cage, edit x: u32, at: u64) -> u32: return CALL\n", "let q = x|let _ = via$(edit m, edit x, at)|let _ = m.part(q, 0)"),
    "hand": ("inline fn af$(edit m: Cage, edit x: u32, at: u64, how: fn(edit Cage, edit u32, u64) -> u32) -> u32:\n\tlet y = x\n\tlet _ = how(edit m, edit x, at)\n\treturn y\n", "let q = af$(edit m, edit x, at, does$)|let _ = m.part(q, 0)"),
    "hand2": ("inline fn af$(edit m: Cage, edit x: u32, y: u32, at: u64, how: fn(edit Cage, edit u32, u64) -> u32) -> u32:\n\tlet _ = how(edit m, edit x, at)\n\treturn y\n", "let y = x|let q = af$(edit m, edit x, y, at, does$)|let _ = m.part(q, 0)"),
    "swap": ("fn sw$(edit a, b: u32):\n\tlet t = a\n\ta = b\n\tb = t\n", "var o = x|var q: u32|let _ = CALL|sw$(edit o, edit q)|let _ = m.part(q, 0)"),
    "swap1": ("fn sw$(edit a, b: u32):\n\tlet t = a\n\ta = b\n\tb = t\n", "var q: u32|sw$(edit x, edit q)|let _ = CALL|let _ = m.part(q, 0)"),
    "take": ("record Bx$: xs: u32[+]\n", "var b = Bx$()|b.xs.add(x)|let _ = CALL|let c = take(edit b)|let q = c.xs[0]|let _ = m.part(q, 0)"),
    "whole": ("record Pl$: a, b: u32\n", "var r = Pl$(a: x, b: 0)|let sv = r|r.a = CALL|let q = sv.a|let _ = m.part(q, 0)"),
    "opas": ("", "var q = x|q +%= CALL|let _ = m.part(q, 0)"),
    "opas2": ("record Pl$: a, b: u32\n", "var r = Pl$(a: x, b: 0)|r.a ^= CALL|let q = r.a|let _ = m.part(q, 0)"),
    "index": ("", "let y = x|let w = m.b[y +% CALL..+4] as u32|m.look(y)"),
    "put": ("", "m.put(x, 0, CALL)"),
    "putv": ("", "m.stays(x, 0)|m.put(x, CALL, x)"),
    "same": ("", "let _ = m.part(x, 0) +% CALL +% m.part(x, 0)"),
    "with": ("", "let y = x|with m.hold(mark(y)):|\tlet _ = CALL|let q = y|let _ = m.part(q, 0)"),
    "with2": ("", "let y = x|with m.hold(mark(y)), m.hold(u64(CALL)):|\tlet q = y|\tlet _ = m.run(0)|\tlet _ = m.part(q, 0)"),
    "two": ("", "let d = m.both(x)|let _ = CALL|let q = d.b|let _ = m.part(q, 0)"),
    "pick2": ("", "let q = x if m.coin() else m.made() +% CALL|let _ = m.part(q, 0)"),
    "nest": ("", "let _ = either(CALL, x, x) +% m.part(either(CALL, x, x), 0)"),
}


def about_place(does, waits, place, then, inline):
    own, body = PLACE_WAITS[waits]
    call = f"{'inline ' * inline}fn lets$(edit m: Cage, at: u64) -> {'' if waits.startswith('hand') else 'plain '}u64:\n{LETS_GO[does]}\treturn 0\n"
    first = "let at = m.held()|let t = m.made()|m.hold(mark(t))|let s = m.made()|m.hold(mark(s))|"
    lines = (first + body + "|" + THEN[then] + "|m.drop(at)|return 0").split("|")
    return own + call, lines, {"LET": "lets$(edit m, at)", "PLACE": PLACES[place]}


def about_object(does, how, waits, inline):
    own, body = OBJECT_WAITS[waits]
    call = f"{'inline ' * inline}fn does$(edit m: Cage, edit x: u32, at: u64) -> {'' if waits.startswith('hand') else 'plain '}u32:\n{DOES[does]}\treturn 0\n"
    lines = ("var x = m.made()|let base = m.held()|" + HELD[how] + "|" + body + "|m.drop(base)|return 0").split("|")
    return own + call, lines, {"CALL_P": "does$(edit m, edit p, at)", "CALL": "does$(edit m, edit x, at)"}


def text(i, own, lines, words):
    out = own + "fn go$(edit m: Cage, plain what: u32) -> u32:\n" + "".join(f"\t{x}\n" for x in lines)
    for a, b in words.items():
        out = out.replace(a, b)
    return out.replace("$", str(i))


def door(n):
    return "pub fn go(edit m: Cage, plain which, plain what: u32) -> u32:\n\tmatch which:\n" + "".join(f"\t\t{i}: return go{i}(edit m, what)\n" for i in range(n)) + "\t\t_: return 0\n"


def look(some, d):
    """The programs about which something is said, and those that use what is gone though nothing is."""
    out, at = CAGE, []
    for i, x in enumerate(some):
        at.append(out.count("\n") + 1)
        out += text(i, *x)
    path = Path(d, "main.lsrr")
    path.write_text(out + door(len(some)))
    told, broken = who_hunted.told(path)
    if told is None:
        sys.exit(f"this doesn't build: {broken}\n{path.read_text().splitlines()[int(broken.split(':')[1]) - 1] if broken.count(':') > 1 else ''}")
    lines = [int(x.split(":")[1]) for x in told]
    said = {i for i, (a, b) in enumerate(zip(at, [*at[1:], out.count("\n") + 1])) if any(a <= n < b for n in lines)}
    silent = [x for i, x in enumerate(some) if i not in said]
    dies = who_random.ran(CAGE + "".join(text(i, *x) for i, x in enumerate(silent)) + door(len(silent)), d, len(silent)) if silent else {}
    bad = []
    for x in (text(0, *silent[i]) for i in dies):           # a field that several of them lose is told of once, where its record stands, so each has to be looked at alone
        path.write_text(CAGE + x + door(1))
        bad += [] if who_hunted.told(path)[0] else [x]
    return len(some) - len(silent) + len(dies) - len(bad), bad


def main(count=600, seed=1):
    r, all_, said, dies = random.Random(int(seed)), [], 0, []
    for make, *of in (about_place, LETS_GO, PLACE_WAITS, PLACES, THEN, (False, True)), (about_object, DOES, HELD, OBJECT_WAITS, (False, True)):
        every = [make(*x) for x in itertools.product(*of)]
        all_ += r.sample(every, min(int(count), len(every))) if int(count) else every
    r.shuffle(all_)
    for i in range(0, len(all_), MANY):
        with tempfile.TemporaryDirectory() as d:
            n, bad = look(all_[i:i + MANY], d)
        said += n
        dies += bad
    for x in dies[:5]:
        print(f"nothing is said, and it uses an object that is gone:\n{x}")
    print(f"{len(dies)} of {len(all_) - said} programs about which nothing is said use what is gone. Of {said} something is said")
    return bool(dies) or not said or said == len(all_)


if __name__ == "__main__":
    sys.setrecursionlimit(10000)
    sys.exit(main(*sys.argv[1:]))
