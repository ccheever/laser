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
from verify import Image, address, depth, register, verify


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
    ("interrupted", 16, 0xf240041f),            # weaker alignment guard
    ("interrupted", 24, 0x52a12000),            # the serial port in the place of the gate
    ("f_interrupted", 0, 0xa9bb7bfd),           # larger frame
    ("f_interrupted", 28, 0xaa0003f4),          # clobber another register
    ("f_interrupted", 80, 0xf90063e8),          # write into the caller's frame
    ("f_interrupted", 72, 0x540001a0),          # reversed dispatch
    ("f_interrupted", 104, 0xd503201f),         # no rearm, even if the deadline is unchanged
    ("f_interrupted", 148, 0xd65f03c0),         # no acknowledgement
    ("set_due", 12, 0xd503201f),               # no ISB
    ("open", 8, 0x5280000a),                    # wrong enable mask
    ("put", 0, 0xf9000001),                     # 64-bit access
    ("take", 4, 0xb9401120),                    # wrong register
    ("end", 0, 0x91404409),                     # wrong bank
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
        if QEMU and (name, offset) in {("open", 8), ("f_interrupted", 104), ("f_interrupted", 148)}:
            output = boots(path.parent, "changed", wait=2, clock=STEADY)
            assert "hello from S" in output and not fine(output, 210000), output[-500:]
    _, calls, _ = depth(image, "kernel")
    at = {name: min(pc for pc, dest, *_ in calls if dest == image.at(name)) - image.at("kernel") for name in ("put", "open", "listen", "silence")}
    clock = next(n for n in range(at["listen"], 0, -4) if image.read(image.at("kernel") + n)[0] & 0xffc003ff == 0x910003e2)
    call = lambda name, n: 0x94000000 | (image.at(name) - image.at("kernel") - n) // 4 & 0x3ffffff
    for offset, word, reason in [(at["silence"] - 8, 0x14000002, "branch skips x0"),           # the address is still put there, but a direct jump skips it
                                 (at["silence"] - 4, address(0x09000000), "another address"),  # another device
                                 (at["put"] - 8, address(0x08000000), "another address"),
                                 (clock, 0xaa1303e2, "unexpected Clock location"),             # not on the kernel's own stack
                                 (clock, 0x913ff3e2, "Clock outside the frame"),
                                 (at["silence"] + 4, 0xd503201f, "unexpected instruction"),    # the program goes on after `silence`
                                 (at["listen"] + 4, call("end", at["listen"] + 4), "the program asks the gate"),
                                 (at["listen"] + 4, call("open", at["listen"] + 4), "nothing says what x0 is"),
                                 (at["open"], call("silence", at["open"]), "expected one setup")]:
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
    source = (BOARD / "kernel.lsr").read_text().replace("raw record Alarm: due: u64", "raw record Alarm: due, times: u64").replace("a.due = at", "a.due = at\n\ta.times +%= 1")
    (folder / "events.lsr").write_text("""use kernel
law saw_rearm():
	var a = Alarm(due: 17, times: 0)
	var c = Clock(ticks: 0, due: 17, step: 0)
	serve(edit a, shared c, TIMER)
	assert c.ticks == 1 and c.due == 17 and a.due == 17
	assert a.times == 1
""")
    for kernel, want in [(source, 0), (source.replace("set_due(edit a, due +% step)", "pass"), 1)]:
        (folder / "kernel.lsr").write_text(kernel)
        status, message = laser(folder, "ask", "events.lsr", "saw_rearm")
        assert status == want and ("the assert is false" if want else "always") in message, message


def run(folder):
    clock_rate(folder)
    same_deadline(folder)
    for args in [(4, 2, 1), (8, 2, 1), (64, -4, 1), (64, 64, 1), (8, 0, 31), (0x20000, 0x20000, 1), (1 << 26, 1 << 24, 1)]:
        refused(register, *args)
    for base in 1, 0x09000004, 1 << 32:
        refused(address, base)
    for opt, peak in [("2", 432), ("3", 432), ("s", 480)]:
        path = folder / "kernel.elf"
        subprocess.run([sys.executable, "-B", R / "laser.py", "build", BOARD / "kernel.lsr", "--target", "arm64-bare",
                        f"--flags=-O{opt} -fno-stack-protector", "-o", path], check=True, timeout=90)
        elapsed = []
        for _ in range(5):
            start = time.perf_counter()
            image = Image(path)
            result = verify(image, peak)
            elapsed.append(1000 * (time.perf_counter() - start))
        assert f"+ one IRQ 256 = {peak} bytes" in result
        refused(verify, image, peak - 1, why="exceeds")
        assert "64 bytes" in verify(image, 64, "f_interrupted")
        refused(verify, image, 63, "f_interrupted", why="exceeds")
        if opt == "3":
            mutations(path, image)
        if QEMU:
            output = boots(folder, "kernel", clock=STEADY)
            assert fine(output, 210000), output
        print(f"-O{opt} {result}, median {statistics.median(elapsed):.1f} ms, " + ("booted" if QEMU else "no QEMU"))


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        run(Path(tmp))
