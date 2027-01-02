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
KERNEL, LAWS = (R.parent / "one/raw/kernel.lsr").read_text(), (R.parent / "one/raw/laws.lsr").read_text()
QEMU = shutil.which("qemu-system-aarch64")
RUNS = 10


def laser(d, *a):
    done = sp.run([sys.executable, "-B", R / "laser.py", *a], cwd=d, capture_output=True, text=True, timeout=240)
    return done.returncode, done.stdout + done.stderr


def board(d, text, name="k"):
    """What the kernel says on its serial port, or why there is none. A board that is still on after a while is switched off."""
    Path(d, f"{name}.lsr").write_text(text)
    code, said = laser(d, "build", f"{name}.lsr", "--target", "arm64-bare", "-o", f"{name}.elf")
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
FULL = ("fn start(): pass\n", f"""fn changed() -> u32: return 0
raw changed arm64:
	stp x19, x20, [sp, #-32]!
	stp x21, x30, [sp, #16]
	mrs x19, tpidr_el1              // the clock: see listen
	ldr x20, [x19]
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
HELLO, IN, OVER, LETS = '	say(edit s, "hello from S\\n")\n', "	with listen(edit g, edit a, shared c):\n", "	let id = g.take()\n	if id >= 1020: return\n", "		interrupted(edit g, edit a, shared c)\n"
ASKED = (IN, IN + """		say(edit s, "changed ")
		say_number(edit s, u64(changed()))
		say(edit s, "\\n")
""")
ODD = ("fn start(): pass\n", "fn odd(): pass\nraw odd arm64:\n	udf #0\n	ret\nfn start(): pass\n")
# What is added where, and what the board says then
STOPS = {"in the program": ([(HELLO, HELLO + '	let far = u32(hertz(edit n) & 63) + 64\n	say(edit s, "ab"[far..<far + 1])\n')], r"stopped: .*, s0\.lsr:LINE", '"ab"[far'),
         "in the interrupt": ([(OVER, OVER + "	var few: u8[4]\n	few[id] = 1\n"), ("ships no check, no memory", "ships no memory")], r"stopped: .*, s1\.lsr:LINE", "few[id]"),      # it can't promise both
         "at an instruction that there isn't": ([ODD, (IN, IN + "		odd()\n")], r"fault 0000000002000000 at 00000000400[0-9a-f]{5}", "odd()")}
# What is wrong, how, and who has to notice: a law or a promise, or the board
BROKEN = [("nobody looks if it is full", "		while full(edit s): pass\n", "", "nothing_is_lost"), ("the interrupt isn't ended", "	g.end(id)\n", "", "interrupted"),
          ("it is ended with another number", "	g.end(id)\n", "	g.end(27)\n", "interrupted"), ("the next one is a little late", "	set_due(edit a, due +% step)\n	return due +% step\n",
           "	set_due(edit a, due +% step +% 3)\n	return due +% step +% 3\n", "no_drift"), ("others are not ended", OVER, OVER + "	if id != TIMER: return\n", "interrupted"),
          ("the timer is ignored", "if id == TIMER:", "if id == 42:", "one_event"), ("the timer is never rearmed", "set_due(edit a, due +% step)", "pass", "one_event"), ("the gate was never set up", "	open(edit g)\n", "", "kernel"),
          ("nobody says what the gate is like after that", "	gives g.taken == NOBODY\n	g.taken = NOBODY\nraw open", "	g.taken = NOBODY\nraw open", "kernel"),
          ("a register is lost", "	ldp x8, x9, [sp, #64]\n", "", None), ("it never tells the gate", "	str w1, [x9, #0x10]\n", "", None)]
LENT, BLOCK, BOTH = "stands for a device, and all that can be done with that is to lend it", "until the block of line", "and instructions may call one while the other runs"
# What is refused, how it is written, and what the compiler says
REFUSED = [("the port lies where the program does", [("raw record Serial at 0x09000000, 4096:", "raw record Serial at 0x40080000, 4096:")], "there lies the program itself"), ("the program looks into the device", [("while full(edit s): pass", "while s.room == 0: pass")], "only what we believe"), ("it goes on after the last instruction", [("	bl kernel\n	b off\n", "	bl kernel\n	nop\n")], "the last instruction is"),
           ("it compares with the device", [(HELLO, '	say(edit s, "hello" if s == s else "")\n')], LENT), ("it takes another name for it", [(HELLO, "	var u = s\n	put(edit u, 65)\n")], LENT), ("it copies the device", [(HELLO, "	var u = copy(s)\n	put(edit u, 65)\n")], LENT),
           ("it makes one", [(HELLO, "	var u = Serial(room: 1, busy: 0, wait: 0)\n	put(edit u, 65)\n")], "can't be made here"), ("it makes one of bytes", [(HELLO, "	var words: u32[3]\n	edit u = words as Serial\n	put(edit u, 65)\n")], "can't be seen in something else"),
           ("it sees the device as bytes", [(HELLO, "	let w = s as u32[3]\n	if w[0] == 0: off()\n")], LENT), ("it asks for what the device moves", [(HELLO, "	if g.waiting.load() == 3: off()\n")], "only what we believe"),
           ("nothing says what they do", [("fn open(edit g: Gate):                              // for the timer alone\n	gives g.taken == NOBODY\n	g.taken = NOBODY\n", "")], "there is no function open"),
           ("the interrupt writes between `full` and `put` of the program", [("fn serve(edit a: Alarm, shared c: Clock, id: u32):\n", "fn serve(edit a: Alarm, shared c: Clock, edit s: Serial, id: u32):\n	say(edit s, \"!\")\n"), ("	serve(edit a, shared c, id)\n", "	serve(edit a, shared c, edit s, id)\n"),
            ("pub fn interrupted(edit g: Gate, edit a: Alarm, shared c: Clock):\n", "pub fn interrupted(edit g: Gate, edit a: Alarm, shared c: Clock, edit s: Serial):\n"), ("	ships no check, no memory, only take, set_due, end\n", ""),
            ("fn listen(edit g: Gate, edit a: Alarm, shared c: Clock):\n", "fn listen(edit g: Gate, edit a: Alarm, shared c: Clock, edit s: Serial):\n"), (LETS, "		interrupted(edit g, edit a, shared c, edit s)\n"), (IN, "	with listen(edit g, edit a, shared c, edit s):\n")], f"s is lent to listen {BLOCK}"),
           ("what a fault says goes to the port that the program has", [("pub fn fault(edit to: u8[42], kind, at: u64):\n", "pub fn fault(edit to: u8[42], kind, at: u64, edit s: Serial):\n	say(edit s, \"!\")\n")], f"fault and kernel both take Serial, {BOTH}"),
           ("a second one has the gate", [("pub fn kernel(", "pub fn other(edit g: Gate): open(edit g)\npub fn kernel(")], f"other both take Gate, {BOTH}"), ("the gate comes in twice", [("edit a: Alarm, edit g: Gate):\n	say(", "edit a: Alarm, edit g: Gate, edit h: Gate):\n	say(")], "kernel takes Gate twice, and there is one"),
           ("the program uses the gate that the interrupt has", [(IN, IN + "		open(edit g)\n")], f"g is lent to listen {BLOCK}"), ("it sets the timer that the interrupt sets", [(IN, IN + "		set_due(edit a, 5)\n")], f"a is lent to listen {BLOCK}"),
           ("a fact looks at it there", [(IN, IN + "		assert g.taken == NOBODY\n")], "only what we believe"), ("the clock is read as if nobody changed it", [(IN, IN + "		let x = c.ticks\n		if x == 3: off()\n")], f"this is shared with the instructions of listen {BLOCK}"),
           ("the clock is set as if nobody read it", [(IN, IN + "		c.ticks = 0\n")], f"this is shared with the instructions of listen {BLOCK}"), ("nobody says how long it has all that", [(IN + "		count(", "	listen(edit g, edit a, shared c)\n	count(")], "only called as `with listen(…):`"),
           ("nobody says how that ends", [("	undone by silence\n", "")], "so say in listen how that ends: `undone by NAME`"), ("it comes only once, as the model has it", [("	while g.waiting.load() != NOBODY:\n		keep g.taken == NOBODY\n" + LETS, LETS[1:])], "may come again and again after listen"),
           ("the model forgets to let it in", [("	while g.waiting.load() != NOBODY:\n		keep g.taken == NOBODY\n" + LETS, "")], f"interrupted and kernel both take"), ("an entry asks for a word that nobody promises", [("	gives g.taken == NOBODY                         // whatever", "	needs c.step.load() > 3\n	gives g.taken == NOBODY                         // whatever")], "nobody makes sure of what C or a law brings along"),
           ("the kernel asks for a state that nobody made", [("edit a: Alarm, edit g: Gate):\n	say(", "edit a: Alarm, edit g: Gate):\n	needs g.taken == NOBODY\n	say(")], "nobody knows how g is when kernel begins")]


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
    Path(d, "other.lsr").write_text("fn emit(x: u32) -> u32: return x +% 1\nfn ready() -> bool: return false\n")
    Path(d, "mid.lsr").write_text("use other\nconst NOTHING = 0\n")
    text = front + EMIT + "".join(f"pub fn f{i}(edit to: u32[], xs: u32[]) -> u32:\n	if to.len != xs.len: return 0\n	var n: u32 = 0\n	{x}\n	return n\n" for i, x in enumerate(LOOPS))
    Path(d, "e.lsr").write_text(text)
    code, said = laser(d, "build", "e.lsr", "--target", "arm64-macos", "-o", "e.dylib")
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
        def change(*pairs):
            text = KERNEL
            for a, b in pairs:
                assert text.count(a) == 1, a
                text = text.replace(a, b)
            return text

        def refused(x):
            i, (_, pairs, _) = x
            Path(d, f"r{i}.lsr").write_text(change(*pairs))
            return laser(d, "build", f"r{i}.lsr", "--target", "arm64-bare", "-o", f"r{i}.elf")

        def laws(k, text):
            at = Path(d, f"laws{k}")
            at.mkdir()
            Path(at, "kernel.lsr").write_text(text), Path(at, "laws.lsr").write_text(LAWS)
            return laser(at, "check", "laws.lsr", "--seconds", "10")[1]
        first = pool.submit(laws, "", KERNEL)
        broken = [pool.submit(laws, i, change((a, b))) if who else None for i, (_, a, b, who) in enumerate(BROKEN)]
        refusals = [pool.submit(refused, x) for x in enumerate(REFUSED)]
        Path(d, "k.lsr").write_text(KERNEL)
        stops_, show_ = pool.submit(laser, d, "stops", "k.lsr", "interrupted", "say", "--seconds", "20"), pool.submit(laser, d, "show", "k.lsr", "interrupted")
        said = first.result()
        for x in "one_event: proved", "nothing_is_lost: proved, if full and put do what they say", "any_number: proved, if", "no_drift: proved, if set_due does what it says":
            if x not in said:
                bad.append(f"not said: {x}\n{said}")
        for (name, a, b, who), got in zip(BROKEN, (x and x.result() for x in broken)):
            if who and (f"{who}: proved" in got or not re.search(rf"^{who}\b.*(Open|gave|:\d+:)|:\d+", got, re.M) or got == said):
                bad.append(f"{name}: nobody noticed\n{got}")
        for (name, _, what), (code, got) in zip(REFUSED, (x.result() for x in refusals)):
            if not code or what not in got:
                bad.append(f"{name}: {got or 'taken'}")
        Path(d, "low.lsr").write_text(change(("raw record Serial at 0x09000000, 4096:", "raw record Serial at 0x200000, 4096:")))      # there ld.lld puts the head of the file, unless it is told what there is
        if (got := laser(d, "build", "low.lsr", "--target", "arm64-bare", "-o", "low.elf"))[0]:
            bad.append(f"more than the program is loaded: {got[1]}")
        for out in ("k.dylib", "k.c"):
            if "ships only for a machine that you name" not in laser(d, "build", "k.lsr", "-o", out)[1]:
                bad.append(f"{out} was built")
        for to in (["--js", "-o", "k.dylib"], ["--wasm", "w"], ["--target", "x86_64-linux", "-o", "k.o"], ["--target", "wasm32", "-o", "k.wasm"]):
            code, got = laser(d, "build", "k.lsr", *to)
            if not code or "full, put" not in got:
                bad.append(f"{to} was built, or nobody said why not: {got}")
        got = stops_.result()[1]
        if "This is so if the instructions of end, full, put, set_due, take do what these functions say" not in got:
            bad.append(f"stops doesn't say whom it believes: {got}")
        if "calls set_due, take, no checks left" not in (got := show_.result()[1]):
            bad.append(f"show has what is believed and not what ships: {got[:600]}")
        Path(d, "g.lsr").write_text(re.search(r"## A device.*?```lsr\n(.*?)```", (R / "guide/machine.md").read_text(), re.S)[1] + "raw listen arm64:\n	ret\nfn silence(edit g: Gate): pass\nraw silence arm64:\n	ret\n"
                                  "law once(x: u32):\n	var s = Serial(room: 1)\n	put(edit s, 65)\n	assert s.room == 0\n")
        got = laser(d, "check", "g.lsr", "--seconds", "2")
        if got[1].count("may go on for ever") != 1 or "once: proved, if put does what it says" not in got[1] or "4 of 5 functions proved to fail no check" not in got[1] or "KB beside what listen and silence take, which nobody has counted" not in got[1]:
            bad.append(f"the guide: {got[1]}")
        ring, laws_ = ((R.parent / f"one/raw/{n}.lsr").read_text() for n in ("between", "between_laws"))
        early = re.sub(r"(\tlet c = r\.byte_at.*\n)(\tr\.now_read.*\n)", r"\2\1", ring)        # a place is free before its byte was read
        for name, text, what, says in (("between", ring, ("doubt", "--in", "between"), "16 of 16 small mistakes are noticed"), ("early", early, ("ask",), "each_byte_comes_once_and_in_order: the assert is false")):
            Path(d, name).mkdir()
            Path(d, name, "between.lsr").write_text(text), Path(d, name, "between_laws.lsr").write_text(laws_)
            if says not in (got := laser(d, what[0], f"{name}/between_laws.lsr", *what[1:], "--seconds", "1"))[1] or early == ring:
                bad.append(f"an interrupt between two steps, {name}: {got[1]}")
        if not QEMU:
            print("no qemu-system-aarch64 here, so nobody looked whether the kernel runs. `brew install qemu` has it")
            return bool(bad and print("\n".join(bad)) is None)
        said = board(d, KERNEL)
        for got in [said, *pool.map(lambda _: boots(d, "k"), range(RUNS - 1))]:
            if not fine(got):
                bad.append(f"the kernel said\n{got[-900:]}")
        if not fine(got := boots(d, "k", clock=STEADY), 210000):
            bad.append(f"by a steady clock the kernel said\n{got[-900:]}")
        for i, (name, (pairs, says, where)) in enumerate(STOPS.items()):
            got, line = board(d, text := change(*pairs), f"s{i}"), max(n for n, x in enumerate(text.split("\n"), 1) if where in x)
            if not re.search(rf"^{says}$".replace("LINE", str(line)), got, re.M) or "still on" in got or "all in" in got:
                bad.append(f"a stop {name}: {got[-400:]}")
        said = board(d, change(FULL, ASKED), "f")
        if "\nchanged 0\n" not in said:
            bad.append(f"an interrupt changes registers, or nobody looked: {said[:300]}")
        for i, (name, a, b, who) in enumerate(BROKEN):
            if not who and fine((got := board(d, change((a, b), FULL, ASKED), f"b{i}")).replace("changed 0\n", "")):
                bad.append(f"{name}: the board says nothing of it\n{got[-300:]}")
    print("\n".join(bad) or f"the kernel ran {RUNS} times, {len(STOPS)} stops said their line, and {len(BROKEN) + len(REFUSED)} mistakes were found")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main())
