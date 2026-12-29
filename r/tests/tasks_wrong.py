"""What `tasks:` refuses, and with which words: python3 -B tests/tasks_wrong.py. LLP 0068.030."""
import os, subprocess as sp, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

TOOL = Path(__file__).resolve().parent.parent / "laser.py"
TOP = """use line
record M: n: u32
record S: n: u32, xs: u32[+]
record V:
	a: S
	b: S
	z: S
	l: Line[M]
	k: Line[M]
extern fn outside(x: u32) -> u32
extern fn outside_too(x: u32) -> u32
extern fn outside_alone() -> Turn
record Odd: sender: V
sum Maybe: Nothing, One(l: Line[M])
sum Mine: Again(more: u8[+]), Rest
fn give(edit s: S, edit o: Sender[M]) -> Turn:
	if s.n == 0 or not o.room(): return Turn.Rest
	s.n -= 1
	var m = M(n: s.n)
	o.send(edit m) else: return Turn.Rest
	return Turn.Again
fn get(edit s: S, edit i: Receiver[M]) -> Turn:
	let m = i.next() else: return Turn.Rest
	s.n +%= m.n
	return Turn.Again
fn look(edit s: S, other: S, edit i: Receiver[M]) -> Turn:
	s.n = other.n
	return Turn.Rest
fn flag(edit s: S, edit i: Receiver[M]) -> bool: return false
fn whole(edit s: S, edit l: Line[M]) -> Turn: return Turn.Rest
fn all_of(edit v: V) -> Turn: return Turn.Rest
fn calls_c(edit s: S, edit o: Sender[M]) -> Turn:
	s.n = outside(1)
	return Turn.Rest
fn calls_too(edit s: S, edit i: Receiver[M]) -> Turn:
	s.n = deeper(2)
	return Turn.Rest
fn deeper(x: u32) -> u32: return outside(x)
fn numbered(edit s: S, n: u32, edit i: Receiver[M]) -> Turn: return Turn.Rest
fn calls_other(edit s: S, edit i: Receiver[M]) -> Turn:
	s.n = outside_too(1)
	return Turn.Rest
fn sees_half(edit s: S, o: Sender[M]) -> Turn: return Turn.Rest
fn sees_box(v: V) -> Turn: return Turn.Rest
fn in_a_sum(edit m: Maybe) -> Turn: return Turn.Rest
fn mine(edit s: S, edit i: Receiver[M]) -> Mine: return Mine.Rest
fn reads(edit s: S, xs: M[], edit i: Receiver[M]) -> Turn:
	s.n = xs.len
	return Turn.Rest
"""
GIVE, GET = "give(edit v.a, edit v.l.sender)", "get(edit v.b, edit v.l.receiver)"
RIGHT = {
    "two tasks and a line": [GIVE, GET],
    "a number": [GIVE, "numbered(edit v.b, 3, edit v.l.receiver)"],
    "a number nobody changes": [GIVE, "numbered(edit v.b, w.n, edit v.l.receiver)"],
    "C from one of them": ["calls_c(edit v.a, edit v.l.sender)", GET],
}
# The lines in the block, and a piece of what has to be said.
WRONG = {
    "the same state twice": ([GIVE, "get(edit v.a, edit v.l.receiver)"], "are the same thing, or one lies in the other"),
    "it looks at what another changes": ([GIVE, "look(edit v.b, v.a, edit v.l.receiver)"], "are the same thing, or one lies in the other"),
    "two senders": ([GIVE, "give(edit v.b, edit v.l.sender)", "get(edit w, edit v.l.receiver)"], "has the sender of this line already"),
    "two receivers": ([GIVE, GET, "get(edit w, edit v.l.receiver)"], "has the receiver of this line already"),
    "nobody takes": ([GIVE], "no task has the receiver"),
    "nothing comes": ([GET], "no task has the sender"),
    "a whole line": ([GIVE, GET, "whole(edit w, edit v.k)"], "there is a line in here"),
    "all of it": (["all_of(edit v)"], "there is a line in here"),
    "no turn": ([GIVE, "flag(edit v.b, edit v.l.receiver)"], "a task gives a `Turn`"),
    "two that call C": (["calls_c(edit v.a, edit v.l.sender)", "calls_too(edit v.b, edit v.l.receiver)"], "Only one task of a block may lead out"),
    "two that call C, each something else": (["calls_c(edit v.a, edit v.l.sender)", "calls_other(edit v.b, edit v.l.receiver)"], "Only one task of a block may lead out"),
    "C is the task": ([GIVE, "outside_task(edit v.b, edit v.l.receiver)"], ""),
    "C is the task, and takes nothing": (["outside_alone()"], "a task is a function in Laser S"),
    "a half that is only looked at": ([GIVE, GET, "sees_half(edit w, v.k.sender)"], "there is a line in here"),
    "a field that is called like a half": (["sees_box(odd.sender)"], "there is a line in here"),
    "a line in a sum": ([GIVE, GET, "in_a_sum(edit maybe)"], "there is a line in here"),
    "a turn of one's own, with a list": ([GIVE, "mine(edit v.b, edit v.l.receiver)"], "a task gives a `Turn`"),
    "what is on its way": ([GIVE, "reads(edit v.b, v.l.way.held, edit v.l.receiver)"], "Nobody is lent that"),
    "on its way in another line": ([GIVE, GET, "give(edit w, edit v.k.sender)", "reads(edit v.z, v.l.way.held, edit v.k.receiver)"], "Nobody is lent that"),
    "a piece of what is on its way": ([GIVE, "reads(edit v.b, v.l.way.held[0..<1], edit v.l.receiver)"], ""),
    "how much is on its way": ([GIVE, "numbered(edit v.b, v.l.way.held.len, edit v.l.receiver)"], ""),
    "what another one has received": ([GIVE, GET, "give(edit w, edit v.k.sender)", "reads(edit v.z, v.l.receiver.come, edit v.k.receiver)"], "are the same thing"),
    "no call": ([GIVE, GET, "v.a.n = 1"], "is a call"),
    "an if": ([GIVE, GET, "if v.a.n == 1: v.a.n = 2"], "is a call"),
    "a value worked out": ([GIVE, "numbered(edit v.b, v.a.n + 1, edit v.l.receiver)"], "worked out once"),
    "a number another changes": ([GIVE, "numbered(edit v.b, v.a.n, edit v.l.receiver)"], ""),
    "a number it changes itself": ([GIVE, "numbered(edit v.b, v.b.n, edit v.l.receiver)"], ""),
    "a number out of a line": ([GIVE, "numbered(edit v.b, v.l.sender.most, edit v.l.receiver)"], ""),
    "one of many, by a number": ([GIVE, "get(edit many[at], edit v.l.receiver)"], "worked out once"),
    "keep after a task": ([GIVE, GET, "keep v.a.n < 9"], "above the tasks"),
    "a loan of all": ([GIVE, "get(shared v.b, edit v.l.receiver)"], ""),
    "nothing": (["keep v.a.n <= 9"], "no task in"),
    "within at once": (None, "at once"),
    "the picker by name": (None, ""),
}


def said(lines, name):
    body = "\t\t" + "\n\t\t".join(lines) if lines else ""
    text = TOP + f"pub fn go(edit v: V, edit w: S, edit many: S[+], edit maybe: Maybe, odd: Odd, at: u32):\n\ttasks:\n{body}\n"
    if name == "within at once":
        text = TOP + f"fn one(edit v: V):\n\ttasks:\n\t\t{GIVE}\n\t\t{GET}\npub fn go(edit v: V, edit x: V):\n\tat once:\n\t\tone(edit v)\n\t\tone(edit x)\n"
    if name == "the picker by name":
        text = TOP + "pub fn go(a, b: u32) -> u32: return $next_task(a, b)\n"
    out = []
    for more in ([], ["--cores"]):                          # both ways of building have to say the same
        with tempfile.TemporaryDirectory() as d:
            Path(d, "x.lsrr").write_text(text)
            got = sp.run([sys.executable, "-B", TOOL, "build", "x.lsrr", *more, "-o", "x.c"], cwd=d, capture_output=True, text=True)
            out.append((got.returncode, got.stderr.strip()))
    return out


def main():
    jobs = [(n, ls, None) for n, ls in RIGHT.items()] + [(n, ls, w) for n, (ls, w) in WRONG.items()]
    with ThreadPoolExecutor(int(os.environ.get("JOBS", 6))) as pool:
        got = list(pool.map(lambda j: said(j[1], j[0]), jobs))
    bad = 0
    for (name, _, want), out in zip(jobs, got):
        for how, (code, err) in zip(("plain", "--cores"), out):
            ok = code == 0 if want is None else code != 0 and want in err and "Traceback" not in err
            if not ok:
                bad += 1
                print(f"{name}, {how}: {'refused' if code else 'taken'}: {err[-300:]}")
    with tempfile.TemporaryDirectory() as d:                # and all of it has to get through Clang for Linux too, with threads, and a function in C may still be called as it was before
        body = "\n".join("\t\t" + x for x in RIGHT["two tasks and a line"])
        Path(d, "x.lsrr").write_text(TOP + f"extern fn ask_(n: u32) -> u32\npub fn take(x, y: u32) -> u32: return x +% y\nextern fn call_(n: u32) -> u32\npub fn go(edit v: V, edit xs: u32[]) -> u32:\n\ttasks:\n{body}\n\tfor edit x, i in xs at once: x = i\n\treturn ask_(1) + call_(2)\n")
        for more in (["-o", "x.o"], ["--target", "x86_64-linux", "-o", "y.o"], ["--target", "arm64-linux", "-o", "z.o"], ["--js", "-o", "j.dylib"]):
            got = sp.run([sys.executable, "-B", TOOL, "build", "x.lsrr", "--cores", *more], cwd=d, capture_output=True, text=True)
            if got.returncode:
                bad += 1
                print(f"{' '.join(more)}: {got.stderr[-600:]}")
        Path(d, "f.lsrr").write_text("record R:\n\ttasks: u32\npub fn f(r: R) -> u32:\n\treturn r.tasks\n")
        two = [sp.run([sys.executable, "-B", TOOL, "build", "f.lsrr", *more, "-o", "f.c"], cwd=d, capture_output=True).returncode or Path(d, "f.c").read_text() for more in ([], ["--cores"])]
        if two[0] != two[1]:
            bad += 1
            print("a field called tasks makes a program another one")
    print(f"{len(RIGHT)} right and {len(WRONG)} wrong programs, each built both ways: {bad} not as expected")
    return bad > 0


if __name__ == "__main__":
    sys.exit(main())
