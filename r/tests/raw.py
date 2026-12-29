"""`raw` functions and a program with nothing under it: the kernel in one/raw runs on the board that QEMU has, a stop says its line there, and each mistake is found by a law or by a
run. python3 -B tests/raw.py. LLP 0068.004.000."""
import platform
import re
import shutil
import subprocess as sp
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

R = Path(__file__).resolve().parent.parent
KERNEL, LAWS = (R.parent / "one/raw/kernel.lsrr").read_text(), (R.parent / "one/raw/laws.lsrr").read_text()
QEMU = shutil.which("qemu-system-aarch64")
RUNS = 10


def laser(d, *a):
    done = sp.run([sys.executable, "-B", R / "laser.py", *a], cwd=d, capture_output=True, text=True, timeout=240)
    return done.returncode, done.stdout + done.stderr


def board(d, text, name="k"):
    """What the kernel says on its serial port, or why there is none. A board that is still on after a while is switched off."""
    Path(d, f"{name}.lsrr").write_text(text)
    code, said = laser(d, "build", f"{name}.lsrr", "--target", "arm64-bare", "-o", f"{name}.elf")
    if code:
        return said
    return boots(d, name)


def boots(d, name, wait=20, clock=()):
    p = sp.Popen([QEMU, *clock, "-M", "virt,gic-version=2", "-cpu", "cortex-a57", "-nographic", "-kernel", f"{name}.elf"], cwd=d, stdin=sp.DEVNULL, stdout=sp.PIPE, stderr=sp.STDOUT, text=True)
    try:
        return p.communicate(timeout=wait)[0]
    except sp.TimeoutExpired:
        p.kill()
        return p.communicate()[0] + "\nstill on"


STEADY = "-icount", "shift=4,sleep=off"                     # the clock of the board counts instructions, so it doesn't matter how busy this machine is


def fine(said, most=10000000):
    """20 interrupts in 200 ms and not before. How late the last one may be can only be asked if the board has a clock of its own."""
    lines = said.strip().split("\n")
    end = re.fullmatch(r"all in (\d+) us", lines[-1])
    return len(lines) == 22 and lines[0] == "hello from S" and all(re.fullmatch(rf"tick {i} after \d+ us", x) for i, x in enumerate(lines[1:-1], 1)) and end and 190000 <= int(end[1]) <= most


# The kernel sleeps when an interrupt comes, so it wouldn't miss a register. This one has a number in each, waits for the next interrupt, and counts those that have changed.
ALL = ", ".join(map(str, [*range(19), 30]))
FULL = ("fn start(): pass\n", f"""fn changed(shared c: Clock) -> u32: return 0
raw changed arm64:
	stp x19, x20, [sp, #-32]!
	stp x21, x30, [sp, #16]
	mov x19, x0
	ldr x20, [x0]
	.irp n, {ALL}
	mov x\\n, #(\\n + 100)
	.endr
	1: ldr x21, [x19]
	cmp x21, x20
	b.eq 1b
	mov x21, #0
	.irp n, {ALL}
	cmp x\\n, #(\\n + 100)
	csinc x21, x21, x21, eq
	.endr
	mov x0, x21
	ldp x21, x30, [sp, #16]
	ldp x19, x20, [sp], #32
	ret
fn start(): pass
""")
ASKED = ("	listen(shared c)\n", """	listen(shared c)
	say(edit s, "changed ")
	say_number(edit s, u64(changed(shared c)))
	say(edit s, "\\n")
""")
OVER = "	let id = g.take()\n	if id >= 1020: return\n"
STOPS = {"in the program": ('	say(edit s, "hello from S\\n")\n', '	say(edit s, "hello from S\\n")\n	let far = u32(hertz(edit t) & 63) + 64\n	say(edit s, "ab"[far..<far + 1])\n'),
         "in the interrupt": (OVER, OVER + "	var few: u8[4]\n	few[id] = 1\n")}
# What is wrong, how, and who has to notice: a law or a promise, or the board
BROKEN = [("nobody looks if it is full", "		while full(edit s): pass\n", "", "nothing_is_lost"), ("the interrupt isn't ended", "	end(edit g, id)\npub", "pub", "tick"),
          ("it is ended with another number", "	end(edit g, id)\npub", "	end(edit g, 27)\npub", "tick"), ("the next one counts from now", "	set_due(edit t, due +% step)\n	return due +% step\n",
           "	let at = now(edit t) +% step\n	set_due(edit t, at)\n	return at\n", "no_drift"), ("others are not ended", "	if id >= 1020: return\n	if id == TIMER:", "	if id != TIMER: return\n	if id == TIMER:", "tick"),
          ("the timer is ignored", "if id == TIMER:", "if id == 42:", "one_event"),
          ("the timer is never rearmed", "set_due(edit t, due +% step)", "pass", "one_event"),
          ("a register is lost", "	ldp x8, x9, [sp, #64]\n", "", None), ("it never tells the gate", "	str w1, [x9, #0x10]\n", "", None)]
REFUSED = [("the program looks into the device", "while full(edit s): pass", "while s.room == 0: pass", "stands for a device"), ("it goes on after the last instruction", "	bl kernel\n	b off\n", "	bl kernel\n	nop\n", "the last instruction is"),
           ("it compares with the device", 'say(edit s, "hello from S\\n")', 'say(edit s, "hello" if s == serial() else "")', "only what we believe"), ("it makes a second one of it", '	say(edit s, "hello from S\\n")\n', "	var u = s\n	put(edit u, 65)\n", "there is only one of it"),
           ("it copies the device", '	say(edit s, "hello from S\\n")\n', "	var u = copy(s)\n	put(edit u, 65)\n", "there is only one of it"),
           ("it makes one of bytes", '	say(edit s, "hello from S\\n")\n', "	var words: u32[3]\n	edit u = words as Serial\n	put(edit u, 65)\n", "has no bytes"),
           ("it sees the device as bytes", '	say(edit s, "hello from S\\n")\n', "	let w = s as u32[3]\n	if w[0] == 0: off()\n", "has no bytes"), ("nothing says what they do", "fn open(edit g: Gate):                              // for the timer alone\n	pass\n", "", "no function open"), ("no way to say a stop", "pub fn stopped(", "pub fn halted(", "needs `raw start arm64:`")]


# A function that says "nothing but x", and instructions that write down who called and in which order. Whoever reads the plain one and thinks that it knows enough drops or moves a call.
EMIT = """fn emit(x: u32) -> u32: return x
raw emit arm64:
	.section __DATA,__data
	.globl _seen
	.balign 8
	_seen: .quad 0
	.text
	adrp x9, _seen@PAGE
	ldr x10, [x9, _seen@PAGEOFF]
	mov x11, #31
	madd x10, x10, x11, x11
	add x10, x10, w0, uxtw
	str x10, [x9, _seen@PAGEOFF]
	ret
fn ready() -> bool: return true
raw ready arm64:
	stp x29, x30, [sp, #-16]!
	mov w0, #7
	bl _emit
	mov w0, #1
	ldp x29, x30, [sp], #16
	ret
fn quiet(x: u32): pass
raw quiet arm64:
	b _emit
fn by(x: u32) -> u32: return emit(x) +% 1
inline fn within(x: u32) -> u32: return emit(x) ^ 1
fn any_of(x: T, y: u32) -> u32: return emit(y)
"""
# A loop over xs, and what is seen of it, given all of them
LOOPS = {"for edit d, i in to: d = emit(xs[i])": lambda xs: xs, "for x in xs: n +%= emit(x)": lambda xs: xs, "for x in xs: quiet(x)": lambda xs: xs, "for edit d, i in to: d = by(xs[i])": lambda xs: xs,
         "for x in xs: n ^= within(x)": lambda xs: xs, "for x in xs: n +%= any_of(true, x)": lambda xs: xs, "for x in xs:\n		if emit(x) > 5: n +%= 1": lambda xs: xs,
         "for x in xs:\n		if x > 5: n +%= emit(x)": lambda xs: [x for x in xs if x > 5], "for x in xs:\n		if ready() and x > 5: n +%= 1": lambda xs: [7 for _ in xs],
         "for x in xs:\n		if x > 5 and ready(): n +%= 1": lambda xs: [7 for x in xs if x > 5], "for x in xs:\n		if not ready(): return 1": lambda xs: [7 for _ in xs],
         "for x in xs:\n		if emit(x) == 9: return 1": lambda xs: xs[:xs.index(9) + 1] if 9 in xs else xs, "for x in xs: n = max(n, emit(x))": lambda xs: xs, "for edit d in to: d = emit(3)": lambda xs: [3 for _ in xs],
         "for x in xs: n +%= emit(x) -% emit(x)": lambda xs: [x for x in xs for _ in "ab"], "for x in xs: let _ = emit(x)": lambda xs: xs}


def effects(d, front=""):
    """Each call of a `raw` function happens, once and in its turn, whatever the plain one makes a reader think. `front` uses a file that calls something else so."""
    import ctypes
    bad = []
    Path(d, "other.lsrr").write_text("fn emit(x: u32) -> u32: return x +% 1\nfn ready() -> bool: return false\n")
    Path(d, "mid.lsrr").write_text("use other\nconst NOTHING = 0\n")
    text = front + EMIT + "".join(f"pub fn f{i}(edit to: u32[], xs: u32[]) -> u32:\n	if to.len != xs.len: return 0\n	var n: u32 = 0\n	{x}\n	return n\n" for i, x in enumerate(LOOPS))
    Path(d, "e.lsrr").write_text(text)
    code, said = laser(d, "build", "e.lsrr", "--target", "arm64-macos", "-o", "e.dylib")
    if code:
        return [said]
    lib = ctypes.CDLL(str(Path(d, "e.dylib")))
    seen = ctypes.c_uint64.in_dll(lib, "seen")
    for i, (loop, right) in enumerate(LOOPS.items()):
        for many in 0, 1, 3, 4, 7, 16, 33, 200:
            xs, h = [(k * 5 + many) % 11 for k in range(many)], 0
            to, given = (ctypes.c_uint32 * (many + 1))(), (ctypes.c_uint32 * (many + 1))(*xs)
            seen.value = 0
            getattr(lib, f"f{i}")(to, many, given, many)
            for x in right(xs):
                h = (h * 31 + 31 + x) % 2 ** 64
            if seen.value != h:
                bad.append(f"other calls than the program makes, with {many} elements: {loop}")
                break
    return bad


def main():
    bad = []
    if sys.platform == "darwin" and platform.machine() == "arm64":
        with tempfile.TemporaryDirectory() as d:
            bad += effects(d) or effects(d, "use mid\n")
    with tempfile.TemporaryDirectory() as d, ThreadPoolExecutor(8) as pool:
        def change(a, b):
            assert KERNEL.count(a) == 1, a
            return KERNEL.replace(a, b)

        def refused(x):
            i, (_, a, b, _) = x
            Path(d, f"r{i}.lsrr").write_text(change(a, b))
            return laser(d, "build", f"r{i}.lsrr", "--target", "arm64-bare", "-o", f"r{i}.elf")

        def laws(k, text):
            at = Path(d, f"laws{k}")
            at.mkdir()
            Path(at, "kernel.lsrr").write_text(text), Path(at, "laws.lsrr").write_text(LAWS)
            return laser(at, "check", "laws.lsrr", "--seconds", "10")[1]
        first = pool.submit(laws, "", KERNEL)
        broken = [pool.submit(laws, i, change(a, b)) if who else None for i, (_, a, b, who) in enumerate(BROKEN)]
        refusals = [pool.submit(refused, x) for x in enumerate(REFUSED)]
        Path(d, "k.lsrr").write_text(KERNEL)
        stops_, show_ = pool.submit(laser, d, "stops", "k.lsrr", "tick", "say", "serial", "--seconds", "20"), pool.submit(laser, d, "show", "k.lsrr", "interrupted")
        said = first.result()
        for x in "one_event: proved", "nothing_is_lost: proved, if full and put do what they say", "any_number: proved, if", "no_drift: proved, if set_due does what it says":
            if x not in said:
                bad.append(f"not said: {x}\n{said}")
        for (name, a, b, who), got in zip(BROKEN, (x and x.result() for x in broken)):
            if who and (f"{who}: proved" in got or not re.search(rf"^{who}\b.*(Open|gave|:\d+:)|:\d+", got, re.M) or got == said):
                bad.append(f"{name}: nobody noticed\n{got}")
        for (name, a, b, what), (code, got) in zip(REFUSED, (x.result() for x in refusals)):
            if not code or what not in got:
                bad.append(f"{name}: {got or 'taken'}")
        for out in ("k.dylib", "k.c"):
            if "ships only for a machine that you name" not in laser(d, "build", "k.lsrr", "-o", out)[1]:
                bad.append(f"{out} was built")
        for to in (["--js", "-o", "k.dylib"], ["--wasm", "w"], ["--target", "x86_64-linux", "-o", "k.o"], ["--target", "wasm32", "-o", "k.wasm"]):
            code, got = laser(d, "build", "k.lsrr", *to)
            if not code or "full, put" not in got:
                bad.append(f"{to} was built, or nobody said why not: {got}")
        got = stops_.result()[1]
        if "This is so if the instructions of end, full, put, set_due, take do what these functions say" not in got or "as it is made in serial" not in got:
            bad.append(f"stops doesn't say whom it believes: {got}")
        if "calls end, set_due, take" not in (got := show_.result()[1]):
            bad.append(f"show has what is believed and not what ships: {got[:600]}")
        Path(d, "g.lsrr").write_text(re.search(r"## A device.*?```lsrr\n(.*?)```", (R / "guide/machine.md").read_text(), re.S)[1] + "pub fn main_():\n	var s = Serial(room: 1)\n	put(edit s, 65)\n")
        got = laser(d, "stops", "g.lsrr")
        if got[0] or "instructions of put do" not in got[1] or "made in main_" not in got[1] or "of stack beside what put takes, which nobody has counted" not in got[1]:
            bad.append(f"the guide: {got[1]}")
        if not QEMU:
            print("no qemu-system-aarch64 here, so nobody looked whether the kernel runs. `brew install qemu` has it")
            return bool(bad and print("\n".join(bad)) is None)
        said = board(d, KERNEL)
        for got in [said, *pool.map(lambda _: boots(d, "k"), range(RUNS - 1))]:
            if not fine(got):
                bad.append(f"the kernel said\n{got[-900:]}")
        if not fine(got := boots(d, "k", clock=STEADY), 210000):
            bad.append(f"by a steady clock the kernel said\n{got[-900:]}")
        for i, (name, (a, b)) in enumerate(STOPS.items()):
            text = change(a, b)
            # The deliberately failing interrupt cannot also promise to have no check.
            if name == "in the interrupt":
                text = text.replace("ships no check, no memory", "ships no memory")
            got, line = board(d, text, f"s{i}"), next(n for n, x in enumerate(text.split("\n"), 1) if "ab\"[far" in x or "few[id]" in x)
            if not re.search(rf"^stopped: .*, s{i}\.lsrr:{line}$", got, re.M) or "still on" in got or "all in" in got:
                bad.append(f"a stop {name}: {got[-400:]}")
        said = board(d, change(*FULL).replace(*ASKED), "f")
        if "\nchanged 0\n" not in said:
            bad.append(f"an interrupt changes registers, or nobody looked: {said[:300]}")
        for i, (name, a, b, who) in enumerate(BROKEN):
            if not who and fine((got := board(d, change(a, b).replace(*FULL).replace(*ASKED), f"b{i}")).replace("changed 0\n", "")):
                bad.append(f"{name}: the board says nothing of it\n{got[-300:]}")
    print("\n".join(bad) or f"the kernel ran {RUNS} times, {len(STOPS)} stops said their line, and {len(BROKEN)} mistakes were found")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main())
