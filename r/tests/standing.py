"""Where a program stands: LLP 0068.038.001. Is a question the same text whoever writes it, and in whatever order? Does nothing else change if several processes write them, or if one of them dies?"""
import contextlib
import io
import os
import random
import re
import signal
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
sys.setrecursionlimit(10_000)

import beside  # noqa: E402
import laser  # noqa: E402
import names  # noqa: E402
import question  # noqa: E402
import stops  # noqa: E402
from syntax import Wrong  # noqa: E402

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
    for d, (text, _, why) in zip(fns, rows):
        x.texts[d[2]] = why or text
    return x, rows


def alike(path):
    one = texts(path)
    ways = {f"in drawn order {mix}": texts(path, mix) for mix in (1, 2)}
    ways["from four processes"] = by_many(path)[0]
    x, rows = by_many(path, lambda text: ("an answer", True))
    if any(text or not (got or why) for text, got, why in rows):
        wrong(f"{path.name}: a question that has an answer hands back its text")
    ways["written again"] = x
    for how, other in ways.items():
        if one.keys() != other.keys():
            wrong(f"{path.name} {how}: other functions")
        if bad := [n for n in one if one[n] != other[n]]:
            wrong(f"{path.name} {how}: {len(bad)} of {len(one)} questions are not the same, as {bad[0]}: {differs(one[bad[0]], other[bad[0]])}")
    return len(one)


def told(*args):
    """What a command says, without how long it took and how often it ran."""
    out, said = io.StringIO(), io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(said):
        was, sys.argv = sys.argv, ["laser.py", *map(str, args)]
        try:
            code = laser.main()
        finally:
            sys.argv = was
    return code, re.sub(r"\([\d.]+ s(, \d+ known from before)?\)|[\d,]+(?= runs)", "()", out.getvalue()), said.getvalue()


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
    return bool(BAD)


if __name__ == "__main__":
    sys.exit(main())
