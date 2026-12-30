"""`doubt --ran`: what a test in Python notices of small mistakes in a finished library, which tests say nothing about one, and whether anything stays behind."""
import importlib.util
import os
import random
import re
import signal
import subprocess as sp
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
LASER = HERE.parent / "laser.py"
JOBS = 3

PROGRAM = """// Two loops here never end with a small mistake, and one of them asks for memory.
fn most(a, b: u32) -> u32:
	if a > b: return a
	return b

fn spare(x: u32) -> u32: return x * 3 + 1

pub fn open(x: u32) -> u32: return spare(x)

pub fn largest(xs: u32[]) -> u32:
	var top: u32 = 0
	for x in xs: top = most(top, x)
	return top

pub fn down(n: u32) -> u32:
	var at = n
	while at > 10: at -= 3
	return at

pub fn squares(n: u32) -> u64:
	var all: u64[+]
	var i: u32 = 0
	while i < n:
		all.add(u64(i) * i)
		i += 1
	var sum: u64 = 0
	for x in all: sum += x
	return sum
"""

# What somebody may have as a test. ONES is a file with a line for each time that it began.
TEST = """import ctypes, os, signal, subprocess as sp, sys, time
lib, how, ones, sleep = sys.argv[1:5]
with open(ones, "a") as f: f.write("1\\n")
def right():
	l = ctypes.CDLL(lib)
	l.squares.restype = ctypes.c_uint64
	return (l.largest((ctypes.c_uint32 * 4)(3, 9, 2, 4), 4), l.down(19), l.squares(4)) == (9, 10, 14)
if how == "many":
	for _ in range(20): sp.Popen(["/bin/sleep", sleep], start_new_session=True)
	time.sleep(100)
if how == "right": sys.exit(not right())
if how == "blind": right(), sys.exit(0)
if how == "never": sys.exit(1)
if how == "others": right(), sys.exit(len(open(ones).readlines()) % 2 == 0)
if how == "killed":                                         # what a process has reached is known also if it is killed, and if somebody loads the library after it
	if not os.fork():
		right()
		os.kill(os.getpid(), signal.SIGKILL)
	os.wait()
	ctypes.CDLL(lib)
if how in ("behind", "stuck"):                              # two that nobody waits for, in sessions of their own. The parent of the second one has ended, and nobody is shown the environment of the first
	sp.Popen(["/bin/sleep", sleep], start_new_session=True)
	if not os.fork():
		os.setsid()
		if os.fork(): os._exit(0)
		ctypes.CDLL(lib)
		time.sleep(100)
	if how == "stuck" and os.environ["LASER_DOUBT"][0] != "0": time.sleep(100)
	sys.exit(not right())
"""


def sleep(folder):
    """So many seconds as nobody else sleeps, and not many, since what stays behind has to end by itself."""
    return f"100.{os.getpid()}{folder.name}"


def command(folder, how, *more, jobs=JOBS):
    ran = f"{sys.executable} -B {folder / 'test.py'} {{}} {how} {folder / 'ones'} {sleep(folder)}"
    return [sys.executable, "-B", str(LASER), "doubt", str(folder / "small.lsr"), *more, "--ran", ran, "--jobs", str(jobs)]


def doubt(folder, how, *more, want=0, jobs=JOBS):
    done = sp.run(command(folder, how, *more, jobs=jobs), capture_output=True, text=True, timeout=100)
    said = done.stdout + done.stderr
    assert done.returncode == want and "Traceback" not in said, (how, done.returncode, said)
    assert bool(re.search(r"\d+ of \d+ small mistakes are noticed", said)) == (want == 0), (how, said)      # numbers, or none at all
    return said


def left(folder):
    """What the tests in this folder have started, and is still there."""
    rows = sp.run(["ps", "-axo", "pid=,stat=,command="], capture_output=True, text=True).stdout.splitlines()
    return [x for x in rows if (sleep(folder) in x or f"{folder}/test.py" in x) and x.split()[1][0] != "Z"]


def notices(folder):
    said = doubt(folder, "right")
    for x in ("The command reaches 13 of 15 small mistakes", "Nothing gets to spare\n",
              "most: 2 of 3 are noticed, and not these:\nsmall.lsr:3: if a > b: return a\n    > is read as >=\n",
              "largest: 1 of 3 are noticed, and not these:\nsmall.lsr:12: for x in xs: top = most(top, x)\n    a and b are swapped, or one turn less\n"):
        assert x in said, (x, said)
    late = [*re.finditer(r"It (goes on for too long|takes too much memory) with a small mistake at (.*)\n", said)]
    assert any("small.lsr:17" in x[2] for x in late) and any("small.lsr:25" in x[2] for x in late), said      # the second one is ended for its memory, or on a slow machine for its time
    assert "small mistakes are noticed. The others: 3 not noticed, " in said and ", 2 never reached (" in said, said
    only = doubt(folder, "right", "most", "down", "--in", "small")
    assert "largest" not in only and "3 of 5 small mistakes are noticed. The others: 1 not noticed, 1 too long (" in only, only


def looks_away(folder):
    """It reaches as much, and the answer is that nobody looks. So it is also for one that a signal ends, and what it reached before counts."""
    for how in "blind", "killed":
        said = doubt(folder, how)
        assert "The command reaches 13 of 15 small mistakes" in said and "Nothing is noticed in most, largest\n" in said, (how, said)
    assert "With each of these the command still ends with 0, whatever the library does." in said and "\n0 of 15 small mistakes are noticed" in said, said


def says_nothing(folder):
    assert "without a small mistake the command ended with 1, so its end says nothing about one" in doubt(folder, "never", want=2)
    for jobs in JOBS, 1:
        (folder / "ones").unlink()
        said = doubt(folder, "others", want=2, jobs=jobs)
        assert re.search(f"the command ended with 0, but . of {jobs} more runs ended with 1", said), said
    done = sp.run([sys.executable, "-B", LASER, "doubt", folder / "small.lsr", "--ran", "echo {}"], capture_output=True, text=True)
    assert done.returncode == 2 and done.stderr == "the command did not use the library {}\n", done
    for more in ("--seconds", "1"), ("--seed", "1"), (str(folder / "small.lsr"),):
        assert "say nothing here" in doubt(folder, "right", *more, want=2)


def stays_behind(folder):
    doubt(folder, "behind")
    assert not left(folder), left(folder)


def interrupted(folder, how):
    """With a signal in the middle, all that it had started is gone when it ends. SIGKILL nobody hears, so there it takes a moment."""
    p = sp.Popen(command(folder, "stuck"), stdout=sp.DEVNULL, stderr=sp.PIPE, text=True, start_new_session=True)
    assert "takes about" in p.stderr.readline()
    while (folder / "ones").stat().st_size <= 2 * (1 + JOBS):       # so there is one with a mistake by now, and it doesn't end by itself
        time.sleep(0.01)
    p.send_signal(how)
    assert p.wait(30) == (-how if how == signal.SIGKILL else 128 + how), p.returncode
    p.stderr.close()
    until = time.monotonic() + 10 * (how == signal.SIGKILL)
    while x := left(folder):
        assert time.monotonic() < until, (how, x)
        time.sleep(0.1)


def in_between(folder):
    """The same at any moment, also just before a new process becomes one of Apple's programs. Then launchd is its parent, it is in a session of its own, and nobody is shown its environment."""
    spec = importlib.util.spec_from_file_location("its_runs", HERE.parent / "outside.py")
    its = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(its)
    for i in range(10):
        (folder / str(i)).mkdir()
        (folder / "ones").write_text("")
        with its.Elsewhere(f"{sys.executable} -B {folder / 'test.py'} none many {folder / 'ones'} {sleep(folder)}", folder / str(i), 1, 4) as run:
            run.it.stdin.write("[0, 0, 0]\n[1, 0, 0]\n[2, 0, 0]\n[3, 0, 0]\n")
            run.it.stdin.flush()
            while not (folder / "ones").stat().st_size:
                time.sleep(0.005)
            time.sleep(random.uniform(0, 0.1))
        assert not left(folder), (i, left(folder))


def same_names(folder):
    """The mistakes are those that `doubt` plants for laws, by the same names."""
    sys.path.insert(0, str(HERE.parent))
    import laser
    from laws import library, source, whole
    def planted(write):
        g = laser.program(folder / "small.lsr")
        g.doubt = set(g.files)
        write(g)
        laser.check(g)
        return set(laser.mistakes(g)[0].values())
    ours, theirs = planted(lambda g: library(g, quick=False, jumps=False)), planted(lambda g: source(g, whole(g)))
    assert ours == theirs and len(ours) == 15, (ours - theirs, theirs - ours)


def main():
    with tempfile.TemporaryDirectory() as d:
        jobs = [notices, looks_away, says_nothing, stays_behind, lambda f: interrupted(f, signal.SIGTERM), lambda f: interrupted(f, signal.SIGKILL)]
        folders = [Path(d).resolve() / str(i) for i in range(len(jobs) + 2)]
        for f in folders:
            f.mkdir()
            (f / "small.lsr").write_text(PROGRAM)
            (f / "test.py").write_text(TEST)
        same_names(folders[-1])
        if sys.platform != "darwin":
            return print(re.search("so far it can only find that on a Mac", doubt(folders[0], "right", want=2))[0])
        with ThreadPoolExecutor(3) as pool:
            for done in [pool.submit(f, x) for f, x in zip(jobs, folders)]:
                done.result()
        in_between(folders[-2])
    print("doubt --ran tells what a test in Python notices, and nothing stays behind")


if __name__ == "__main__":
    sys.exit(main())
