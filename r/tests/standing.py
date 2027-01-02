"""Where a program stands: LLP 0068.038.001. Is a question the same text whoever writes it, and in whatever order? Does nothing else change if several processes write them, or if one of them dies?
Are the last lines of `stops` right: the numbers as in a count that was written apart, and each fact that others count on and that is open itself? And does `--within` end in time, say what it doesn't know
yet, and keep the rest?"""
import contextlib
import io
import os
import random
import re
import select
import signal
import subprocess as sp
import sys
import tempfile
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from importlib.machinery import SourceFileLoader
from pathlib import Path
from types import SimpleNamespace

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
sys.setrecursionlimit(10_000)

import beside  # noqa: E402
import clock  # noqa: E402
import held  # noqa: E402
import laser  # noqa: E402
import leads  # noqa: E402
import names  # noqa: E402
import question  # noqa: E402
import remember  # noqa: E402
import stands  # noqa: E402
import stops  # noqa: E402
import until  # noqa: E402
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


def easy_ones_first():
    """`in_time` with a prover that is made up: whom it asks when, and what it makes of the answers."""
    asked, lock, start = [], threading.Lock(), time.monotonic()
    work = {"quick": 0, "late": 0, "hard": .2, "never": 9, "hopeless": 0, "waits": 9, "begun": 0}       # seconds, once it gets more than one
    answer = lambda open_: {"open": [["5"]] * open_, "again": []}

    def ask(n, limit, seen):
        with lock:
            asked.append((n, limit))
        said = SimpleNamespace(late=False, cut=False)
        seen.append(said)
        if n == "quick":
            return answer(1), False
        if limit > 1:
            left = clock.UNTIL[0] - time.monotonic()
            time.sleep(max(0, min(work[n], left)))
            said.cut = work[n] > left
        said.late = limit == 1 or n in ("hopeless", "late") or said.cut
        return (None if n == "waits" and said.cut else answer(3 if limit == 1 else 4 if said.cut else 2 if said.late else 0)), False       # one that was stopped may know less than after the first second
    got, cut, clock.UNTIL[0] = {}, set(), start + 2
    try:
        with ThreadPoolExecutor(3) as pool:
            until.in_time(pool, ask, ["quick", "late", "hard", "never", "hopeless", "waits", "begun"], {"hopeless", "waits", "begun"}, 10, got, cut)
        took = time.monotonic() - start
    finally:
        clock.UNTIL[0] = None
    first = [(n, 1) for n in ("quick", "late", "hard", "never")]
    if sorted(asked[:4]) != sorted(first) or {n for n, limit in asked[4:] if limit == 10} != {"late", "hard", "never", "hopeless", "waits", "begun"} or len(asked) != 10:
        wrong(f"--within asks in this order: {asked}")
    open_ = {n: x and len(x["open"]) for n, (x, _) in got.items()}
    if open_ != {"quick": 1, "late": 2, "hard": 0, "never": 3, "hopeless": 2, "waits": None, "begun": 0} or cut != {"never", "waits"}:
        wrong(f"--within knows {open_}, and not yet {cut}")
    if not 1.5 < took < 6:
        wrong(f"--within takes {took:.1f} s for two")


def who_was_cut():
    """To have had no time left is another thing than to have worked for all of it in vain."""
    for left, want in (.05, True), (60, False):
        said, clock.UNTIL[0] = remember.Said(), time.monotonic() + left
        said.ask("a question", lambda: time.sleep(.1), 10)
        if (said.late, said.cut) != (True, want):
            wrong(f"with {left} s left an answer that didn't come is late {said.late}, cut {said.cut}")
    clock.UNTIL[0] = None


def in_so_many_seconds(folder):
    """Nothing is known at once, and all of it with enough time. What one command finds the next one has."""
    path, real, slow = Path(folder, "facts.lsr"), laser.CBMC, Path(folder, "slow")
    path.write_text(FACTS.replace("five", "slow"))
    tool = Path(folder, "cbmc")                             # a prover that needs a minute for one function as long as there is a file `slow`, and whose answers are kept apart
    tool.write_text(f'#!/bin/sh\nif [ -e "{slow}" ] && grep -q "f_slow(p_n);\\|f_slow(p_n, " "$1"; then exec sleep 60; fi\nexec "{real}" "$@"\n')
    tool.chmod(0o755)
    slow.touch()
    try:
        laser.CBMC = tool
        code, now, _ = told("stops", path, "--within", ".001")
        if code != 1 or "0 of 5 functions fail no check" not in now or len(re.findall(r"^facts.lsr:\d+ \w+: not known yet$", now, re.M)) != 5 or "All of that is not known yet. The same command goes on from there" not in now or "Stack: " not in now:
            wrong(f"--within .001 says {now}")
        if not re.search(r"^one: not known yet$", got := told("check", HERE / "rings.lsr", "--within", ".001")[1], re.M) or "0 of 6 functions proved to fail no check" not in got:
            wrong(f"check --within .001 says {got}")
        start = time.monotonic()
        some = told("stops", path, "--within", "4")[1]
        took = time.monotonic() - start
        if not re.search(r"slow: .*not known yet", some) or took > 9:       # a question that may work for one second would otherwise get ten by the clock
            wrong(f"--within 4 takes {took:.1f} s and says {some}")
        if left := sp.run(["pgrep", "-f", str(tool)], capture_output=True, text=True).stdout.split():
            wrong(f"--within leaves {len(left)} at work")
        slow.unlink()
        all_, laser.CBMC = told("stops", path), real        # it goes on from what is kept, and the other one begins anew
        if (soon := told("stops", path, "--within", "60")) != all_:
            wrong(f"with enough time --within says {soon}, and what goes on after it {all_}")
        if "not known yet" in all_[1] or told("stops", path, "--within", "0")[0] != 2 or told("ask", path, "--within", "1")[0] != 2:
            wrong("--within is there where nobody has asked for it, or takes 0")
    finally:
        laser.CBMC = real
    path.write_text("extern fn collects(x: u32) -> u32: holds x\npub fn twice(x: u32) -> u32:\n\tholds x\n\treturn collects(x) ^ x\n")
    found, held.found = held.found, lambda path: time.sleep(60)
    for limit in 1, 5, 20:                                  # with others at work, the function itself may need more than a second
        start, said = time.monotonic(), told("stops", path, "--within", str(limit))
        took = time.monotonic() - start
        if "1 of 1 functions fail no check" in said[1]:
            break
    held.found = found
    if said[0] != 1 or "1 of 1 functions fail no check" not in said[1] or "Who holds what is not known yet" not in said[1] or took > limit + 8:
        wrong(f"--within {limit} takes {took:.1f} s and says of who holds what: {said}")
    if (said := told("stops", path, "--within", "60"))[0] != 2 or "so it has to say how it lets go" not in said[2]:
        wrong(f"with enough time who holds what is wrong, and `stops` says {said}")


def with_more_time(folder):
    """That something comes back from a function is only guessed if there was no time to ask. So with more time somebody finds out that nothing does."""
    path, real, slow, tool = Path(folder, "back.lsr"), laser.CBMC, Path(folder, "no time"), Path(folder, "back")
    path.write_text("fn never(x: u32) -> u32:\n\tassert x +% 1 == x\n\treturn x\nfn after(x: u32) -> u32: return never(x) +% 1\n")
    tool.write_text(f'#!/bin/sh\nif [ -e "{slow}" ] && grep -q \'"comes back"\' "$1"; then kill -XCPU $$; fi\nexec "{real}" "$@"\n')
    tool.chmod(0o755)
    slow.touch()
    try:
        laser.CBMC = tool
        first = told("stops", path, "after", "--seconds", "1")[1]
        slow.unlink()
        then = [told("stops", path, "after")[1] for _ in range(2)]
    finally:
        laser.CBMC = real
    if "1 of 1 functions fail no check" not in first or any("after: nothing ever comes back from it" not in x for x in then):
        wrong(f"nothing comes back from this, but nobody had time to ask: {first}, and with more time {then}")


def nothing_is_left():
    """What a process beside this one has started ends with it, and all of that with the first process."""
    clang = laser.CLANG
    with tempfile.TemporaryDirectory() as d:
        for how in "its time is over", "the first process is killed":
            note = Path(d, how)
            laser.CLANG = ["sh", "-c", 'echo $$ > "$0"; exec sleep 60', str(note)]
            work = lambda told: laser.compiling([]).wait()
            first = 0 if how[:3] == "its" else os.fork()
            if first == 0:
                x = beside.Beside(work)
                if how[:3] == "the":
                    time.sleep(60)
                    os._exit(0)
            while not (note.exists() and note.read_text().strip()):
                time.sleep(.01)
            if first:
                os.kill(first, signal.SIGKILL)
                os.waitpid(first, 0)
            elif x.end(until=time.monotonic()) is not None:
                wrong("a process beside this one isn't stopped when its time is over")
            end = time.monotonic() + 10
            while time.monotonic() < end:
                try:
                    os.kill(int(note.read_text()), 0)
                    time.sleep(.01)
                except ProcessLookupError:
                    break
            else:
                wrong(f"when {how}, what that has started is still at work")
    laser.CLANG = clang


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
    x = beside.Beside(lambda told: (told(), time.sleep(.2)))
    select.select([x.pipes[0]], [], [], 60)                 # until it waits for us
    if (got := x.end(7, until=time.monotonic() - 1)) != (7, None):
        wrong(f"a process that has only waited for us is stopped, although little was missing: {got}")
    for what, some in ("fork", 0), ("pipe", 0), ("pipe", 1):    # the first ones are to be had
        real, left, files = getattr(os, what), [some], os.listdir("/dev/fd")

        def none_left(*args):
            left[0] -= 1
            if left[0] < 0:
                raise OSError("no more of them")
            return real(*args)
        setattr(os, what, none_left)
        try:
            if beside.side_by_side(lambda lot: (os.getpid() == ME, sum(lot)), [[1, 2]]) != [(True, 3)]:
                wrong(f"os.{what} fails, and the work isn't done here")
        finally:
            setattr(os, what, real)
        if os.listdir("/dev/fd") != files:
            wrong(f"os.{what} fails, and files stay open")
    if beside.AT_WORK:
        wrong("a process that nobody ended")


def nothing_is_missing(path, many=24):
    """A helper that a question doesn't carry is a mistake that the prover would believe to be right, so each one is left out in turn, and then there must be no answer."""
    g, real, lots = stops.Model(path), question.led_to, []
    def used(h, text):                                      # some of them stand in lines that `#if` leaves out, or in what a macro doesn't take
        c = sp.run([*laser.CLANG, "-E", "-P", "-x", "c", "-"], input=stops.placed(stops.left(None) + text, set()), capture_output=True, text=True)
        return re.search(rf"\b{h}\(", c.stdout) or c.returncode
    for d in g.fns("fn", "pub"):
        text = question.question(g, d)
        for h in (h for h in list(g.helpers) if re.search(rf"\b{h}\b", text)):
            question.led_to = lambda g, *texts, h=h: {n: x for n, x in real(g, *texts).items() if n != h}
            lots.append((d[2], h, question.question(g, d)))
            question.led_to = real
    with ThreadPoolExecutor(4) as pool, contextlib.redirect_stderr(io.StringIO()) as said:
        lots = random.Random(1).sample(lots, 2 * many)
        lots = [x for x, one in zip(lots, pool.map(lambda x: used(x[1], x[2]), lots)) if one][:many]
        got = list(pool.map(lambda x: stops.asked(laser.CBMC, stops.left(None) + x[2], 20), lots))
    for (name, h, _), x in zip(lots, got):
        if not isinstance(x, str):
            wrong(f"{path.name} {name}: without {h} the prover says {x}")
    if len(lots) < many // 2 or "is not declared" not in said.getvalue():
        wrong(f"{path.name}: nobody hears that something is missing, in {len(lots)} questions")


def writes(f):
    with contextlib.suppress(OSError):
        return os.write(f, b"") == 0


# Whom an answer has to name, if only some are asked: also behind functions that a question sees through, for any type, for what holds when somebody fails, and for whoever changes a record.
WORDS = """sum No: Full, Empty
record Node: next: u32
record Tree:
	nodes: Node[+]
	each n in nodes: n.next < nodes.len
record Box[T]: xs: T[+]
fn small(x: u32) -> u32:
	gives result < 10
	return x
fn through(x: u32) -> u32: return small(x)
fn within(b: Box[T], x: u32) -> u32:
	gives result < 10
	return x
fn set(edit x: u32, to: u32) or No:
	fails to > 100
	if to > 5: return No.Full
	x = to
fn one(x: u32):
	let y = through(x)
	assert y < 10
fn two(x: u32):
	let b: Box[u8] = Box[u8]()
	let y = b.within(x)
	assert y < 10
fn three(x: u32):
	var n: u32 = 0
	match set(edit n, x):
		Fine: pass
		Failed(why): assert x > 100
fn four(t: Tree, i: u32) -> u32:
	needs i < t.nodes.len
	return t.nodes[t.nodes[i].next].next
fn spoil(edit t: Tree): t.nodes.add(Node(next: 100))
fn alone(x: u32) -> u32: return x / 2
fn more(edit i: u32) -> u32:
	i +%= 1
	return 0
fn odd(xs: u32[]) -> u32:                                   // no question can be asked about this one
	gives result < 10
	var i: u32 = 0
	return xs[0..<2][more(edit i)]
fn five(xs: u32[]):
	let y = odd(xs)
	assert y < 10
fn made() -> Tree:
	var t: Tree
	t.nodes.add(Node(next: 100))
	return t
fn six(i: u32) -> u32:                                      // what others leave in a Tree is nothing to it
	let t = made()
	if i >= t.nodes.len: return 0
	return t.nodes[t.nodes[i].next].next
fn picky(i: u32) -> u32:
	needs i < 10
	return i
fn hands(i: u32) -> u32: return picky(i)
fn seven(i: u32):
	let y = hands(i)
	assert y < 10
fn eight(i: u32) -> u32:
	if i > 9: return 0
	return picky(i)
fn sum_of(xs: u32[]) -> u32:
	var s: u32 = 0
	for x in xs: s +%= picky(x)
	return s
fn nine(x: u32):
	let xs: u32[1] = [x]
	let s = sum_of(xs)
	assert x < 10 and s < 10
fn stops_at_ten(x: u32) -> u32:
	assert x < 10
	return x
fn same(x: T) -> T: return x
fn ten(n: u32):
	var i: u32 = 0
	while i < n:
		keep stops_at_ten(i) == same(i)
		i +%= 1
	assert i < 11
fn eleven(n: u32) -> u32: return stops_at_ten(n)            // the program that ships stops there as well
fn like_ten(x: u32) -> u32:
	gives result == stops_at_ten(x)
	return x
fn twelve(x: u32):
	let y = like_ten(x)
	assert y < 10
"""
NAMED = {"one": "what small gives", "two": "what within[u8] gives", "three": "what holds when set fails", "four": "what made and spoil leave in Tree", "alone": "", "one small": "", "one through": "what small gives", "four spoil": "what made leaves in Tree", "four spoil made": "", "five": "what odd gives", "five odd": "what odd gives", "one three four": "what small gives, what holds when set fails and what made and spoil leave in Tree",
         "six": "the facts in made", "six made": "", "seven": "the facts in hands", "seven hands": "", "eight": "", "nine": "the facts in sum_of", "nine sum_of": "", "ten": "what stops_at_ten checks", "ten stops_at_ten": "", "eleven": "", "twelve": "what like_ten gives and what stops_at_ten checks", "four six": "what spoil leaves in Tree and the facts in made"}


def on_whose_word(folder):
    path = Path(folder, "words.lsr")
    path.write_text(WORDS)
    for names_, want in NAMED.items():
        got = re.findall("This stands on (.*), and that wasn't asked about now", told("stops", path, *names_.split())[1])
        if got != [want] * bool(want):
            wrong(f"stops words.lsr {names_}: it stands on {want or 'nobody'}, and is told {got}")


def for_any_type(folder):
    """A function for any type that nobody uses has no copy, so nobody asked about it. Those of the library are left out."""
    Path(folder, "another.lsr").write_text("fn first(xs: T[]) -> T: return xs[0]\nfn no_type(x: u32) -> u32: return x\n")
    path = Path(folder, "any.lsr")
    path.write_text("use sort\nuse another\nfn bad(xs: T[], i: u32) -> T: return xs[i]\nfn many(xs: T[]) -> u32: return xs.len\npub fn ok(xs: u32[]) -> u32: return many(xs)\n")
    for args, want in {"stops": "bad and first", "check": "bad and first", "stops --in another": "first", "stops --in any": "bad", "stops ok": ""}.items():
        what, *more = args.split()
        got = re.findall("Nobody here uses (.*), so nothing is known about (?:it|them)", told(what, path, *more)[1])
        if [sorted(x.split(" and ")) for x in got] != [want.split(" and ")] * bool(want):
            wrong(f"{args}: nobody uses {want or 'what'}, and is told {got}")


def main():
    question.FEW = question.LOT = 1
    names.AT_ONCE[0] = 4
    beside_others()
    nothing_is_left()
    easy_ones_first()
    who_was_cut()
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
        on_whose_word(folder)
        for_any_type(folder)
        if sum(as_the_prover_lists(p, folder) for p in (ring, HERE / "where.lsr", HERE / "unseen.lsr")) < 3:
            wrong("nothing calls itself")
        in_so_many_seconds(folder)
        with_more_time(folder)
    nothing_is_missing(HERE / "lengths.lsr")
    if kinds:
        for n in "rings", "counted", "open", "unseen":
            as_counted_apart(HERE / f"{n}.lsr")
    return bool(BAD)


if __name__ == "__main__":
    sys.exit(main())
