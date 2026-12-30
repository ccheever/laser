"""Where a program stands: LLP 0068.038.001. Is a question the same text whoever writes it, and in whatever order? Does nothing else change if several processes write them, or if one of them dies?
Are the last lines of `stops` right: the numbers as in a count that was written apart, and each fact that others count on and that is open itself?"""
import contextlib
import io
import os
import random
import re
import signal
import subprocess as sp
import sys
import tempfile
import threading
from concurrent.futures import ThreadPoolExecutor
from importlib.machinery import SourceFileLoader
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
sys.setrecursionlimit(10_000)

import beside  # noqa: E402
import laser  # noqa: E402
import leads  # noqa: E402
import names  # noqa: E402
import question  # noqa: E402
import stands  # noqa: E402
import stops  # noqa: E402
from syntax import Wrong  # noqa: E402

KINDS = HERE.parents[1] / "one/aims/kinds.py"               # not the one in this folder
kinds = SourceFileLoader("kinds_of_checks", str(KINDS)).load_module() if KINDS.exists() else None

ME, BAD = os.getpid(), []
# While one of these is compiled nobody knows yet what the other writes to.
RING = """record Pair:
	a, b: u32
fn up(edit p: Pair, left: u32) -> u32:
	needs left <= 100
	if left == 0: return p.b
	p.a +%= 1
	let was = p.b
	let r = down(edit p, left - 1)
	assert p.b == was
	return r
fn down(edit p: Pair, left: u32) -> u32:
	needs left <= 100
	if left == 0: return p.a
	let was = p.b
	let r = up(edit p, left - 1)
	assert p.b == was
	return r
pub fn go(edit p: Pair) -> u32: return up(edit p, 100) +% down(edit p, 3)
"""


def wrong(what):
    BAD.append(what)
    print("  " + what)


def differs(a, b):
    """The first lines that aren't the same."""
    return next((f"{x[:120]!r} and {y[:120]!r}" for x, y in zip(a.split("\n"), b.split("\n")) if x != y), "one is longer")


def texts(path, mix=None):
    """All questions about a program, each asked for after the ones before it: in the order of the file, or in a drawn one."""
    g, out = stops.Model(path), {}
    order = list(g.fns("fn", "pub"))
    if mix is not None:
        random.Random(mix).shuffle(order)
    for d in order:
        try:
            out[d[2]] = question.question(g, d)
        except Wrong as e:
            out[d[2]] = f"cannot be asked, because {e.what}"
    return out


def by_many(path, there=lambda text: None):
    """The same from four processes, for any number of functions."""
    g = stops.Model(path)
    x, fns = question.Asked(g), g.fns("fn", "pub")
    rows = question.written(g, fns, there)
    for d, (text, *_, why) in zip(fns, rows):
        x.texts[d[2]] = why or text
    return x, rows


def alike(path):
    one = texts(path)
    ways = {f"in drawn order {mix}": texts(path, mix) for mix in (1, 2)}
    ways["from four processes"] = by_many(path)[0]
    x, rows = by_many(path, lambda text: ("an answer", True))
    if any(text or not (got or why) for text, got, _, why in rows):
        wrong(f"{path.name}: a question that has an answer hands back its text")
    ways["written again"] = x
    for how, other in ways.items():
        if one.keys() != other.keys():
            wrong(f"{path.name} {how}: other functions")
        if bad := [n for n in one if one[n] != other[n]]:
            wrong(f"{path.name} {how}: {len(bad)} of {len(one)} questions are not the same, as {bad[0]}: {differs(one[bad[0]], other[bad[0]])}")
    return len(one)


def told(*args):
    """What a command says, without how long it took and how often it ran. It begins without threads, as every command does."""
    for x, n in (stops, "MANY"), (leads, "POOL"):
        getattr(x, n).shutdown()
        setattr(x, n, ThreadPoolExecutor(4))
    if threading.active_count() > 1:
        wrong(f"somebody else is at work, so no process can be started: {threading.enumerate()}")
    out, said = io.StringIO(), io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(said):
        was, sys.argv = sys.argv, ["laser.py", *map(str, args)]
        try:
            code = laser.main()
        finally:
            sys.argv = was
    return code, re.sub(r"\([\d.]+ s(, \d+ known from before)?\)|[\d,]+(?= runs)", "()", out.getvalue()), said.getvalue()


# A fact of each kind that is open, and what closes it. Others count on all of them.
FACTS = """record Node: first, next: u32
record Doc:
	nodes: Node[+]
	each n, i in nodes: n.first == 0xffffffff or n.first < i  // a child comes before its parent
fn half(n, by: u32) -> u32:
	needs by > 0
	return n / by
fn after(n: u32) -> u32:
	gives result > n
	return n +% 1
fn five(n: u32) -> u32:
	var at: u32 = 0
	var s: u32 = 5
	while at < n:
		keep s == 5
		at += 1
		if at == 77: s = 6
	return s
pub fn set(edit d: Doc, at, to: u32):
	if at < d.nodes.len: d.nodes[at].first = to
pub fn go(n, by: u32) -> u32: return half(n, by) +% after(n) +% five(n)
"""
OPEN = {"facts.lsr:4 Doc each n, i in nodes: n.first == 0xffffffff or n.first < i": ("first = to", "first = 0xffffffff"), "facts.lsr:6 half needs by > 0": ("half(n, by)", "half(n, by | 1)"),
        "facts.lsr:9 after gives result > n": ("result > n", "result == n +% 1"), "facts.lsr:15 five keep s == 5": ("s = 6", "s = 5")}


def facts_that_are_open(folder):
    path = Path(folder, "facts.lsr")
    for closed in (None, *OPEN):
        path.write_text(FACTS.replace(*OPEN[closed]) if closed else FACTS)
        lines = told("stops", path)[1].split("\n")
        still = [f for f in OPEN if f != closed]
        shown = "Shown: arithmetic 2 of 2, places in lists 1 of 1, what a function needs 0 of 1, loops that end 1 of 1, what a function gives 0 of 1, what a loop keeps 0 of 1, what a record says of its elements 0 of 1"
        want = ["Open: 4 checks in 4 of 5 functions, the most in after (1), five (1) and set (1)"] if not closed else ["Open: 3 checks in 3 of 5 functions, "]
        want += [f"This holds only if these facts do, and they are open themselves: {'; '.join(still)}", "C has to hand back Doc as this program left it, and may not use it again after a stop: 1 fact is about it", "Stack: at most "]
        for x in [shown] * (not closed) + want:
            if not any(y.startswith(x) if x[-1] == " " else x == y for y in lines):
                wrong(f"with {closed or 'nothing'} closed `stops` doesn't say {x!r}: {lines}")
    path.write_text(re.sub(r"\teach .*\n", "", FACTS).replace(*OPEN["facts.lsr:6 half needs by > 0"]).replace(*OPEN["facts.lsr:9 after gives result > n"]).replace(*OPEN["facts.lsr:15 five keep s == 5"]))
    if re.search("This holds|C has to|Open:", got := told("stops", path)[1]):
        wrong(f"nothing is open, and no record says anything: {got}")


def as_counted_apart(path):
    """The shares are those of one/aims/kinds.py."""
    x = stops.look(laser.CBMC, path, (), (), 10)
    n, (all_, open_, late, *_) = stands.counted(x, x.fns), kinds.count(x)
    all_, open_ = ({k: v for k, v in c.items() if v and k not in ("ends", names.MEMORY)} for c in (all_, open_))
    if (dict(n.all), dict(n.open), n.late) != (all_, open_, sum(v for k, v in late.items() if k != names.MEMORY)):
        wrong(f"{path.name}: {n.all} {n.open} {n.late}, and counted apart {all_} {open_} {late}")


def as_the_prover_lists(path, folder):
    """The checks of each question are those that the prover finds in it."""
    g = stops.Model(path)

    def found(d):
        c, text = Path(folder, f"{d[2]}.c"), question.question(g, d)
        c.write_text(stops.placed("#define SAYS(k) 1\n#define ASKED(x) 1\n" + stops.with_(text, ()), set()))
        said = sp.run([laser.CBMC, c, "--function", "question", "--show-properties", "--no-standard-checks", "--verbosity", "4"], capture_output=True, text=True).stdout
        return question.checks(text), {(int(x[0]), int(x[1]) if x[1:] else 0) for x in map(stops.CODE.findall, re.findall(r"^\s*(?:at|ends) .*", said, re.M)) if int(x[0]) >> 24}
    fns, rounds = g.fns("fn", "pub"), 0
    with ThreadPoolExecutor(4) as pool:
        for d, (mine, theirs) in zip(fns, pool.map(found, fns)):
            if set(mine) != theirs or len(mine) != len(theirs):
                wrong(f"{path.name} {d[2]}: the prover finds {sorted(theirs)}, and we count {mine}")
            rounds += bool(g.circle(d[2]))
    return rounds


def beside_others():
    """A process that dies, or that nobody can start: then the first one does the work."""
    def job(told, last=None):
        if os.getpid() != ME and last:
            os.write(max(int(x) for x in os.listdir("/dev/fd") if int(x) < 20 and writes(int(x))), b"\x80\x05") if last == "half" else None
            os.kill(os.getpid(), signal.SIGKILL)
        return os.getpid() == ME, told()
    for last, here in (None, False), ("dies", True), ("half", True):
        if (got := beside.Beside(lambda told: job(told, last)).end(7)) != (here, 7):
            wrong(f"a process beside this one ({last or 'to its end'}): {got}")
    fork, os.fork = os.fork, lambda: (_ for _ in ()).throw(OSError("no more of them"))
    try:
        if beside.side_by_side(lambda lot: (os.getpid() == ME, sum(lot)), [[1, 2], [3]]) != [(True, 3), (True, 3)]:
            wrong("no process can be started, and the work isn't done here")
    finally:
        os.fork = fork
    if beside.AT_WORK:
        wrong("a process that nobody ended")


def writes(f):
    with contextlib.suppress(OSError):
        return os.write(f, b"") == 0


def main():
    question.FEW = question.LOT = 1
    names.AT_ONCE[0] = 4
    beside_others()
    with tempfile.TemporaryDirectory() as folder:
        ring = Path(folder, "ring.lsr")
        ring.write_text(RING)
        many = sum(alike(p) for p in [ring, *(HERE / f"{n}.lsr" for n in ("rings", "each", "counted", "elements", "unseen", "lanes", "features"))])
        if many < 150:
            wrong(f"only {many} questions")
        side = question.side_by_side
        for args in ("stops", HERE / "rings.lsr"), ("stops", HERE / "rings.lsr", "--explain", "go"), ("check", HERE / "rings.lsr"):
            forks, seen = told(*args), []
            question.side_by_side = lambda job, lots: seen.append(1) or [job(lot) for lot in lots]          # in this process
            one = told(*args)
            question.side_by_side = side
            if forks != one or not seen:
                wrong(f"{args[0]} {args[1].name}: several processes say {forks}, and one says {one}")
        facts_that_are_open(folder)
        if sum(as_the_prover_lists(p, folder) for p in (ring, HERE / "where.lsr", HERE / "unseen.lsr")) < 3:
            wrong("nothing calls itself")
    if kinds:
        for n in "rings", "counted", "open", "unseen":
            as_counted_apart(HERE / f"{n}.lsr")
    return bool(BAD)


if __name__ == "__main__":
    sys.exit(main())
