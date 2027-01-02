"""The programs in one/raw/virt: drivers for two disks, a page table and two processes, LLP 0068.004.001. Each runs on QEMU's board, and with one mistake at a time somebody has to notice that:
the compiler, the proof, a law, or else only the board. `python3 -B tests/virt.py [WORD ...]`: only the mistakes with such a word. Without qemu-system-aarch64 nobody looks at the board."""
import re
import shutil
import subprocess as sp
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

R = Path(__file__).resolve().parent.parent
HERE = R.parent / "one/raw/virt"
QEMU = shutil.which("qemu-system-aarch64")
IN = "	with listen(edit g, edit a, shared b, shared m, edit t, shared tq):\n"
READ, WRITE = "	with reading(shared q, shared d, edit to): pass\n", "	with writing(shared q, shared d, from): pass\n"
RINGS = "	strh w9, [x0, #82]\n	dsb sy\n	str wzr, [x1, #0x50]\n	ret\nfn writing("
# What is wrong, how it is written, and who notices
DISKS = [("the program writes to the disk of the interrupt meanwhile", [("disks", IN, "	var other: u8[512]\n" + IN + "		if t.write_sector(shared tq, 9, other): wrong = 1\n")], "refused: t is lent to listen"),
         ("it reads what the interrupt counts as if that stood still", [("disks", IN, IN + "		if b.ticks == 3: wrong = 1\n")], "refused: this is shared with the instructions of listen"),
         ("the interrupt takes my disk for itself", [("disks", "pub fn interrupted(edit g: Gate, edit a: Alarm, shared b: Beat, shared m: mine_Disk,", "pub fn interrupted(edit g: Gate, edit a: Alarm, shared b: Beat, edit m: mine_Disk,")], "refused: m is lent to be changed"),
         ("the interrupt writes to my disk", [("disks", "	if id == TIMER: beat(edit a, shared b, shared t, shared q)\n", "	if id == TIMER: beat(edit a, shared b, shared m, shared q)\n")], "refused: d is theirs_Disk, not mine_Disk"),
         ("a disk gets the queue of the other one", [("disks", "t.start(shared tq)", "t.start(shared mq)")], "refused: q is theirs_Queue, not mine_Queue"),
         ("both disks lie at one address", [("disks", "with AT = 0x0a003c00", "with AT = 0x0a003e00")], "refused: .* would lie in there"), ("one lies inside of the other", [("disks", "with AT = 0x0a003c00", "with AT = 0x0a003d00")], "refused: .* would lie in there"),
         ("a page is looked at while the disk writes", [("disk", READ, READ.replace(" pass\n", "\n		if to[0] == 65: return true\n"))], r"refused: to\[0\] is lent to \w+_reading"),
         ("nobody waits for the disk", [("disk", READ, "	reading(shared q, shared d, edit to)\n")], "refused: .* only called as `with"), ("nobody says how the lending ends", [("disk", "	needs to.len == 512\n	undone by arrived\n", "	needs to.len == 512\n")], "refused: nothing says how"),
         ("the page of a function goes to a disk that nobody waits for", [("disk", "	q.part[1].at.store(place(shared q, 136))\n", "	var mine: Queue\n	q.part[1].at.store(place(shared mine, 136))\n")], "refused: the instructions of .* may keep"),
         ("the program looks into the disk", [("disk", "	d.tell(0x44, 1)\n", "	d.tell(0x44, 1)\n	if d.word.load() == 3: return false\n")], "refused: .* only what we believe"),
         ("a page is shorter than a sector", [("disk", READ, READ.replace("edit to)", "edit to[0..<256])"))], "open: .*without what it needs"), ("a register that isn't there", [("disk", "const STATUS: u32 = 0x70\n", "const STATUS: u32 = 0x270\n")], "open: .*without what it needs"),
         ("a part of the queue that isn't there", [("disk", "place(shared q, 136)", "place(shared q, 648)")], "open: .*without what it needs"), ("an interrupt is never ended", [("disks", "	g.end(id)\n", "")], "open: .*not what it gives"),
         ("it is ended with another number", [("disks", "	g.end(id)\n", "	g.end(TIMER)\n")], "open: .*without what it needs"), ("the gate was never set up", [("disks", "	open(edit g)\n", "")], "open: .*without what it needs"),
         ("read and write are mixed up", [("disk", "store(3 if kind == 0 else 1)", "store(1 if kind == 0 else 3)")], "false: asked"), ("the sector beside it", [("disk", "	q.sector.store(sector)\n", "	q.sector.store(sector +% 1)\n")], "false: asked"),
         ("a beat comes a little late", [("disks", "	let due = b.due.load() +% b.step.load()\n", "	let due = b.due.load() +% b.step.load() +% 1\n")], "false: one_beat"), ("the timer is never set again", [("disks", "	set_due(edit a, due)\n", "")], "false: one_beat"),
         ("a length that the disk wrote is used as it comes", [("disks", "say(edit s, page[0..<16])", "say(edit s, page[0..<mq.done[0].len.load()])")], "open: .*no such piece"),
         ("the clock is taken to stand still", [("disks", "	let begin = now(edit n)\n", "	let begin = now(edit n)\n	let again = now(edit n)\n	assert again == begin\n")], "open: .*assert"),
         ("nobody tells my disk that it was heard", [("disks", "	else if id == MINE: m.heard()\n", "")], "board"), ("the instructions ring no bell", [("disk", RINGS, RINGS.replace("	str wzr, [x1, #0x50]\n", ""))], "board"),
         ("the page goes to another part of the order", [("disk", "raw reading arm64:\n	str x2, [x0, #16]\n", "raw reading arm64:\n	str x2, [x0, #32]\n")], "board")]
SETS, CALLS = "	set(edit t, 31, ", "	say_number(edit s, u64(run_it(edit b)))\n"
TABLE = [("code replaces data in one step", [("table", "	set(edit t, i, 0)\n", "")], "open: table"), ("code can still be written", [("table", "	set(edit t, i, at | THERE | READ_ONLY)", "	set(edit t, i, at | THERE)")], "open: table"),
         ("the new entry comes before the old one goes", [("table", "	set(edit t, i, 0)\n	set(edit t, i, at", "	set(edit t, i ^ 1, at"), ("table", "THERE | READ_ONLY)\n", "THERE | READ_ONLY)\n	set(edit t, i, 0)\n")], "open: table"),
         ("nobody asks for other entries", [("table", "	needs each x, k in t.entry: k == i or memory(x) != at >> 21\n", "")], "open: table"), ("the program may be written", [("code", "of(0) | THERE | READ_ONLY)", "of(0) | THERE)")], "open: code"),
         ("another entry for the same memory was there before", [("code", "	turn_on(edit t)\n", "	set(edit t, 41, of(40) | THERE | NEVER_RUNS)\n	turn_on(edit t)\n")], "open: code"), ("one comes afterwards", [("code", CALLS, "	set(edit t, 41, of(40) | THERE | NEVER_RUNS)\n" + CALLS)], "open: code"),
         ("nobody knows what was in the table", [("code", "	empty(edit t)\n", "")], "open: code"), ("an entry that isn't there", [("code", SETS, SETS.replace("31", "512"))], "open: code"), ("an entry is written over", [("code", SETS, SETS.replace("31", "24"))], "open: code")]
SAYS = {"disks": r"hello\nwrong 0, beats (\d+), lost (\d+)\nbeat \d{8}\nasector 000 \.\.\.\.\n", "code": r"on\n42\nfault 000000009600004e at 00000000400[0-9a-f]{5} about 0000000045000000\n", "processes": r"(A\.+B\.+C\.+D\.+E\.*)\n5 and more than 1000: yes\n"}


def laser(d, *args):
    done = sp.run([sys.executable, "-B", str(R / "laser.py"), *args], cwd=d, capture_output=True, text=True)
    return done.returncode, done.stdout + done.stderr


def board(d, name):
    """What the program says on the board, and if that is what it should be. Both disks begin with known sectors, and afterwards the interrupt has written its lines."""
    code, got = laser(d, "build", f"{name}.lsr", "--target", "arm64-bare", "-o", f"{name}.elf")
    if code:
        return False, got
    Path(d, "a.img").write_bytes(b"".join(f"Asector {i:03d} ......"[:16].encode().ljust(512, b"\0") for i in range(64)))
    Path(d, "b.img").write_bytes(bytes(512 * 64))
    disks = [x for k in "ab" for x in ("-drive", f"file={k}.img,if=none,format=raw,id={k}", "-device", f"virtio-blk-device,drive={k}")]
    args = [QEMU, "-M", "virt,gic-version=3", "-cpu", "cortex-a72", "-nographic", "-global", "virtio-mmio.force-legacy=false", "-kernel", f"{name}.elf", *(disks if name == "disks" else [])]
    try:
        got = sp.run(args, cwd=d, stdin=sp.DEVNULL, capture_output=True, text=True, timeout=20).stdout.replace("\r", "")
    except sp.TimeoutExpired as e:
        return False, "still on\n" + (e.stdout or b"").decode(errors="replace")
    fine = re.fullmatch(SAYS[name], got)
    return bool(fine and (name != "disks" or int(fine[1]) > int(fine[2]) and re.match(rb"beat \d{8}\n", line := Path(d, "b.img").read_bytes()[:14]) and int(line[5:13]) % 64 == 0)), got


def one(x):
    """Who notices this, and what is said."""
    main, (_, pairs, who) = x
    with tempfile.TemporaryDirectory() as d:
        for f in HERE.glob("*.lsr"):
            shutil.copy(f, d)
        for n, a, b in pairs:
            for f in [n] + ["disk_laws"] * (a[:7] == "with AT"):
                text = Path(d, f"{f}.lsr").read_text()
                assert text.count(a) == 1, (f, a)
                Path(d, f"{f}.lsr").write_text(text.replace(a, b))
        code, got = laser(d, "stops", f"{main}.lsr", "--seconds", "10")
        if code == 2:
            return "refused: " + got
        rows = [x for x in re.findall(r"^    (.*)", got, re.M) if "may go on for ever" not in x]
        if rows:
            return "open: " + rows[0]
        if main == "disks":
            got = laser(d, "check", "disk_laws.lsr", "--seconds", "2")[1]
            if found := re.search(r"^(asked|one_beat): (?!proved|always|not found)", got, re.M):
                return f"false: {found[1]}"
        if who == "board" and QEMU:
            fine, got = board(d, main)
            return "nobody" if fine else "board"
        return "board" if who == "board" else "nobody"


def main():
    words, bad = sys.argv[1:], []
    rows = [(m, x) for m, xs in (("disks", DISKS), ("code", TABLE)) for x in xs if not words or any(w in x[0] for w in words)]
    with ThreadPoolExecutor(6) as pool:
        for (_, (name, _, who)), got in zip(rows, pool.map(one, rows)):
            if not (got == who if who == "board" else re.match(who.replace("refused: ", r"refused: [\s\S]*?"), got)):
                bad.append(f"{name}: {who!r} should notice that, and it was\n{got[:600]}")
    if not words:
        with tempfile.TemporaryDirectory() as d:
            for f in HERE.glob("*.lsr"):
                shutil.copy(f, d)
            for n, waits in ("disks", 2), ("code", 0), ("processes", 0):
                got = laser(d, "stops", f"{n}.lsr", "--seconds", "30")[1]
                if got.count("may go on for ever") != waits or len(re.findall(r"^    ", got, re.M)) != waits:
                    bad.append(f"{n} should only wait {waits} times for a disk\n{got}")
                if QEMU and not (said := board(d, n))[0]:
                    bad.append(f"{n} said\n{said[1][-600:]}")
            got = laser(d, "check", "disk_laws.lsr", "--seconds", "5")[1]
            bad += [f"{law} isn't proved\n{got}" for law in ("asked", "one_beat") if f"{law}: proved, if" not in got]
    bad += ["no mistake has such a word"] * (not rows)
    print("\n\n".join(bad) or f"{'three programs ran, and ' if QEMU and not words else ''}{len(rows)} mistakes were noticed")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main())
