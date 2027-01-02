"""Run with each Clang on PATH. Exercise the second reader on real linked bytes. LLP 0068.022.004."""
import statistics
import struct
import subprocess
import sys
import tempfile
import time
from pathlib import Path

from raw import R, QEMU, STEADY, boots, fine, laser

BOARD = R.parent / "one/raw"
sys.path.insert(0, str(BOARD))
from verify import Image, clock_guards, depth, register, verify


def refused(f, *args, why=""):
    try:
        f(*args)
    except ValueError as e:
        assert why in str(e), e
        return
    raise AssertionError(f"{f.__name__} accepted {args}")


# The S model still gives the same answers in each of these cases.
BROKEN = [
    ("vectors", 5 * 128, 0x14000000),          # branch to itself
    ("listen", 8, 0xd503201f),                  # no VBAR
    ("silence", 0, 0xd503201f),
    ("irq", 4, 0xa90007e2),                    # save x2 instead of x0
    ("irq", 60, 0x94000001),                   # wrong handler
    ("irq", 64, 0xd503201f),                   # saved ELR and SPSR lost
    ("interrupted", 12, 0xf240041f),            # weaker alignment guard
    ("f_interrupted", 0, 0xd101c3ff),           # larger frame
    ("f_interrupted", 20, 0xaa0003f4),          # clobber another register
    ("f_interrupted", 44, 0xf90063e8),          # write into the caller's frame
    ("f_interrupted", 68, 0x540001a0),          # reversed dispatch
    ("f_interrupted", 100, 0xd503201f),         # no rearm, even if the deadline is unchanged
    ("f_interrupted", 128, 0xd503201f),         # no acknowledgement
    ("set_due", 12, 0xd503201f),               # no ISB
    ("open", 12, 0x5280000a),                   # wrong enable mask
    ("put", 4, 0xf9000121),                     # 64-bit access
    ("take", 4, 0xb9401120),                    # wrong register
    ("end", 0, 0xd2a10009),                     # wrong bank
]


def mutations(path, image):
    changed = path.with_name("changed.elf")

    def alter(name, offset, word):
        data = bytearray(path.read_bytes())
        where = image.position(image.at(name) + offset)
        assert struct.unpack_from("<I", data, where)[0] != word
        struct.pack_into("<I", data, where, word)
        changed.write_bytes(data)
        return Image(changed)

    for name, offset, word in BROKEN:
        bad = alter(name, offset, word)
        refused(verify, bad, 4096, why="unexpected instruction")
        if QEMU and (name, offset) in {("open", 12), ("f_interrupted", 100), ("f_interrupted", 128)}:
            output = boots(path.parent, "changed", wait=2, clock=STEADY)
            assert "hello from S" in output and not fine(output, 210000), output[-500:]
    _, calls, _ = depth(image, "kernel", clock_guards(image, "kernel"))
    at = {name: pc - image.at("kernel") for name in ("listen", "silence") for pc, dest, _, _ in calls if dest == image.at(name)}
    for offset, word, reason in [(at["silence"] - 8, 0x14000002, "branch skips Clock"),       # the argument move is still there, but a direct jump skips it
                                 (at["listen"] - 4, 0x910003e0, "unexpected Clock location"),  # a place on the kernel's own stack
                                 (at["listen"] + 4, 0xaa1f03f3, "another Clock"),              # the register gets something else on the way
                                 (at["silence"] - 4, 0xaa1403e0, "unexpected instruction")]:   # another register
        refused(verify, alter("kernel", offset, word), 4096, why=reason)
    for word, reason in [(0x94000000, "recursive"), (0xd61f0120, "unsupported"), (0x9100013f, "unsupported"),
                         (0x3d8003e0, "unsupported"), (0xd10023ff, "invalid stack"), (0xd10403ff, "unbalanced return")]:
        bad = alter("f_interrupted", 0, word)
        refused(verify, bad, 4096, "f_interrupted", why=reason)


def clock_rate(folder):
    # A rate below a megahertz would make the unguarded divisor zero. The plain model always gives one MHz.
    text = (BOARD / "kernel.lsr").read_text()
    for guarded in (True, False):
        (folder / "rate.lsr").write_text(text if guarded else text.replace("max(rate / 1000000, 1)", "rate / 1000000"))
        status, message = laser(folder, "stops", "rate.lsr", "kernel", "--seconds", "5")
        assert ("1 of 1 functions fail no check" if guarded else "called without what it needs") in message, (status, message)


def same_deadline(folder):
    # In this execution the deadline alone cannot tell us whether the device was touched.
    # Use a spare model field as a counter, and run the actual body, without assuming its postconditions.
    source = (BOARD / "kernel.lsr").read_text().replace("t.due = at", "t.due = at\n\tt.hertz +%= 1")
    (folder / "events.lsr").write_text("""use kernel
law saw_rearm():
	var g = Gate(waiting: TIMER, taken: NOBODY)
	var t = Timer(now: 0, due: 17, hertz: 0)
	var c = Clock(ticks: 0, due: 17, step: 0)
	tick(edit g, edit t, shared c)
	assert g.taken == NOBODY and c.ticks == 1 and c.due == 17 and t.due == 17
	assert t.hertz == 1
""")
    for kernel, want in [(source, 0), (source.replace("set_due(edit t, due +% step)", "pass"), 1)]:
        (folder / "kernel.lsr").write_text(kernel)
        status, message = laser(folder, "ask", "events.lsr", "saw_rearm")
        assert status == want and ("the assert is false" if want else "always") in message, message


def run(folder):
    clock_rate(folder)
    same_deadline(folder)
    for args in [(1, 20, 4, 1), (0xffff0000, 65537, 0, 1), (0, 4, 2, 1), (0, 8, 2, 1),
                 (0, 64, -4, 1), (0, 64, 64, 1), (0, 8, 0, 31), (0, 32768, 16384, 1)]:
        refused(register, *args)
    for opt, peak in [("2", 496), ("3", 496), ("s", 544)]:
        path = folder / "kernel.elf"
        subprocess.run([sys.executable, "-B", R / "laser.py", "build", BOARD / "kernel.lsr", "--target", "arm64-bare",
                        f"--flags=-O{opt} -fno-stack-protector", "-o", path], check=True, timeout=90)
        elapsed = []
        for _ in range(5):
            start = time.perf_counter()
            image = Image(path)
            result = verify(image, peak)
            elapsed.append(1000 * (time.perf_counter() - start))
        assert f"+ one IRQ 288 = {peak} bytes" in result
        refused(verify, image, peak - 1, why="exceeds")
        assert "96 bytes" in verify(image, 96, "f_interrupted")
        refused(verify, image, 95, "f_interrupted", why="exceeds")
        if opt == "3":
            mutations(path, image)
        if QEMU:
            output = boots(folder, "kernel", clock=STEADY)
            assert fine(output, 210000), output
        print(f"-O{opt} {result}, median {statistics.median(elapsed):.1f} ms, " + ("booted" if QEMU else "no QEMU"))


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        run(Path(tmp))
