"""A second reader for the QEMU virt timer. No Laser imports.

@ref LLP 0068.022.004#revised-trial — inspect a trusted linker's static image, not the compiler's account.
Assumes objdump and the linker, ordinary AAPCS calls/returns, mapped stack and devices,
a live aligned Clock outside the interrupt's frames, one writer and no faults or nesting.
"""
import argparse
import re
import struct
import subprocess
from pathlib import Path


def require(condition, why):
    if not condition:
        raise ValueError(why)


def signed(word, width):
    top = 1 << (width - 1)
    return ((word & (2 * top - 1)) ^ top) - top


class Image:
    def __init__(self, path):
        data = path.read_bytes()
        require(data[:6] == b'\x7fELF\x02\x01' and data[16:20] == b'\x02\0\xb7\0', "expected static little-endian AArch64 ELF")
        self.entry, phoff = struct.unpack_from('<QQ', data, 24)
        size, count = struct.unpack_from('<HH', data, 54)
        require(size == 56 and phoff + size * count <= len(data), "invalid program headers")
        code = []
        for i in range(count):
            kind, flags, offset, va, pa, length, memory, _ = struct.unpack_from('<II6Q', data, phoff + size * i)
            require(kind not in (2, 3), "dynamic image")
            if kind == 1 and flags & 1:
                require(flags == 5 and va == pa and memory == length and length + offset <= len(data), "unexpected code segment")
                code.append((va, offset, length))
        require(len(code) == 1, "expected a single executable segment")
        self.base, self.offset, self.size = code[0]
        self.symbols, self.instructions = {}, {}
        dump = subprocess.check_output(['objdump', '-d', '-z', str(path.resolve())], text=True)
        for line in dump.splitlines():
            if m := re.fullmatch(r'([0-9a-f]+) <([^>]+)>:', line):
                require(m[2] not in self.symbols, f"duplicate symbol {m[2]}")
                self.symbols[m[2]] = int(m[1], 16)
            elif m := re.match(r'\s*([0-9a-f]+):\s+([0-9a-f]{8})\s+(\S+)\s*(.*)', line):
                pc, word = int(m[1], 16), int(m[2], 16)
                require(pc not in self.instructions and pc % 4 == 0, "duplicate or unaligned instruction")
                require(struct.unpack_from('<I', data, self.position(pc))[0] == word, "loaded bytes differ from disassembly")
                self.instructions[pc] = word, m[3], m[4].split('//')[0].strip()

    def position(self, pc):
        require(0 <= pc - self.base <= self.size - 4, f"outside executable segment at {pc:#x}")
        return self.offset + pc - self.base

    def at(self, name):
        require(name in self.symbols, f"missing symbol {name}")
        return self.symbols[name]

    def read(self, pc):
        require(pc in self.instructions, f"missing instruction at {pc:#x}")
        return self.instructions[pc]

    def words(self, name, *expected):
        """Check whole blocks. Resolve direct transfers from their encoded displacement."""
        start = self.at(name) if isinstance(name, str) else name
        for i, want in enumerate(expected):
            pc = start + 4 * i
            word = self.read(pc)[0]
            if isinstance(want, str):
                op, target = want.split()
                match = word >> 26 == {'b': 5, 'bl': 37}[op] and pc + signed(word, 26) * 4 == self.at(target)
            else:
                match = word in want if isinstance(want, tuple) else word == want
            require(match, f"{name}+{4*i}: unexpected instruction {word:08x}")


UART, GIC = 0x09000000, 0x08000000                          # where the board has them, as the records of the program say


# @ref LLP 0068.022.004#device-checks — each operation is exactly one 32-bit load or store, and the address of the device came in x0.
def register(extent, offset, reg, write=False):
    require(0 <= offset <= extent - 4 and offset < 1 << 24, "outside register bank")
    require(offset % 4 == 0 and 0 <= reg < 31, "bad offset or register")
    far, near = (offset >> 12, offset & 4095) if offset >= 16384 else (0, offset)
    step = (0xb9000000 if write else 0xb9400000) | (near // 4 << 10) | reg
    return (0x91400009 | far << 10, step | 9 << 5) if far else (step,)


def address(base, reg=0):
    """`mov w0, #0x9000000`, and nothing in the lower half."""
    require(0 <= base < 1 << 32 and base % 65536 == 0, "base must fit one shifted movz")
    return 0x52a00000 | base >> 11 | reg


RET, ISB = 0xd65f03c0, 0xd5033fdf


def devices(image):
    image.words("full", *register(4096, 24, 9), 0x53051520, RET)
    image.words("put", *register(4096, 0, 1, True), RET)
    image.words("take", *register(0x20000, 0x1000c, 0), RET)
    image.words("end", *register(0x20000, 0x10010, 1, True), RET)
    to_cpu, priority = register(0x20000, 0x10004, 10, True)
    image.words("open", 0x5280002a, *register(0x20000, 0, 10, True), 0x52a8000a, *register(0x20000, 256, 10, True),
                to_cpu, 0x52801fea, priority, 0x5280002a, register(0x20000, 0x10000, 10, True)[1], ISB, RET)
    image.words("set_due", 0xd51be241, 0xd2800029, 0xd51be229, ISB, RET)
    image.words("hertz", 0xd53be000, RET)
    image.words("now", ISB, 0xd53be020, RET)


def timer(image):
    """Audited timer profile, including all stores on its returning paths. Assumes TPIDR_EL1 names Clock."""
    devices(image)
    vector, listen = image.at("vectors"), image.at("listen")
    require(vector % 2048 == 0, "misaligned exception vectors")
    image.words(vector + 5 * 128, "b irq")
    distance = vector - (listen + 4)
    require(-(1 << 20) <= distance < 1 << 20, "vectors too far from listen")
    image.words("listen", 0xd518d082, 0x10000009 | ((distance & 0x1fffff) >> 2 << 5),
                0xd518c009, ISB, 0xd50342ff, RET)
    image.words("silence", 0xd50342df, ISB, RET)

    # stp/ldp Xi,Xj,[sp,#16*k], including x18/LR and the saved ELR/SPSR.
    pairs = [(i, i+1) for i in range(0, 18, 2)] + [(18, 30), (9, 10)]
    saves = [0xa90003e0 | (k << 16) | (b << 10) | a for k, (a, b) in enumerate(pairs)]
    restores = [word | 0x400000 for word in saves]
    image.words("irq", 0xd10303ff, *saves[:-1], 0xd5384029, 0xd538400a, saves[-1], 0xd538d080,
                "bl interrupted", restores[-1], 0xd5184029, 0xd518400a, *reversed(restores[:-1]), 0x910303ff, 0xd69f03e0)

    # cbz x0 and tst x0,#7 / b.ne preserve the public checks. Only valid Clock takes the fallthrough, and the gate comes with it. The alarm has no address, so it gets a 1.
    image.words("interrupted", 0xa9bf7bfd, 0x910003fd, 0xb4000100, 0xaa0003e2, 0xf240081f, (0x540000c1, 0x54000101),
                address(GIC), 0x52800021, 0xa8c17bfd, "b f_interrupted")
    # Small enough to check every operand. In particular, no store can touch saved state
    # through an arbitrary address. Changing code generation calls for a fresh reading.
    image.words("f_interrupted",
                0xa9bc7bfd, 0xa9015ff8, 0x910003fd, 0xa90257f6, 0xaa0103f6, 0xa9034ff4, 0xaa0203f4, 0xaa0003f3,
                "bl take", 0x710fec1f, 0x540000c9,                 # an event -> go on
                0xa9434ff4, 0xa94257f6, 0xa9415ff8, 0xa8c47bfd, RET,       # spurious
                0x2a0003f5, 0x7100781f, 0x540001a1,              # other event -> end
                0x91002298, 0x91004288, 0xaa1603e0, 0xc8dfff09, 0xc8dffd08, 0x8b090117, 0xaa1703e1,
                "bl set_due", 0xc89fff17, 0xc8dffe88, 0x91000508, 0xc89ffe88,
                0xaa1303e0, 0x2a1503e1, 0xa9434ff4, 0xa94257f6, 0xa9415ff8, 0xa8c47bfd, "b end")
    return {image.at("interrupted") + n for n in (8, 20)}


# @ref LLP 0068.022.003#revised-trial — track live SP displacement, including tail jumps and callees.
PLAIN = set("""add sub mov movz movk movn neg adrp adr cmp cmn tst csel cset csinc and ands eor orr ubfx
            lsr lsl asr mul msub madd umulh umull udiv ldar stlr ldr str ldrb strb stur sturb ldur ldp stp
            nop isb wfi""".split())
BRANCH = {"cbnz", "cbz", "tbz", "tbnz"}


def depth(image, root, guards=()):
    """Direct control flow only. The bound measures SP, assumes valid returns and in-frame memory."""
    active, peaks, calls, targets = set(), {}, [], set()

    def visit(start):
        if start in peaks:
            return peaks[start]
        require(start not in active, f"recursive call at {start:#x}")
        active.add(start)
        high, seen, todo = 0, {}, [(start, 0)]
        while todo:
            pc, used = todo.pop()
            if pc in seen:
                require(seen[pc] == used, f"ambiguous stack at {pc:#x}")
                continue
            seen[pc] = used
            word, op, args = image.read(pc)
            if op == "bl":
                to = pc + signed(word, 26) * 4
                calls.append((pc, to, start, used))
                targets.add(to)
                high = max(high, used + visit(to))
            elif op == "b":
                to = pc + signed(word, 26) * 4
                targets.add(to)
                todo.append((to, used))
                continue
            elif op in BRANCH or op.startswith("b."):
                if pc not in guards:
                    to = pc + signed(word >> 5, 14 if op.startswith("tb") else 19) * 4
                    targets.add(to)
                    todo.append((to, used))
            elif word in (RET, 0xd69f03e0):
                require(used == 0, f"unbalanced return at {pc:#x}")
                continue
            elif word & 0xffc003ff in (0xd10003ff, 0x910003ff):
                used += (1 if op == "sub" else -1) * (word >> 10 & 4095)
            elif word & 0xffc003e0 in (0xa98003e0, 0xa8c003e0):  # stp pre-index or ldp post-index on SP
                used -= signed(word >> 15, 7) * 8
            elif word in (0xd4000002, 0xd50342df, 0xd50342ff, 0xd518d082, 0xd518c009, 0xd5384029,
                          0xd538400a, 0xd538d080, 0xd5184029, 0xd518400a, 0xd51be241, 0xd51be229, 0xd53be000, 0xd53be020):
                pass  # Board system operations and the power-off call. No synchronous faults in this model.
            else:
                require(op in PLAIN and not re.search(r'^(?:w?sp),|\[sp[^\]]*\](?:!|,)', args)
                        and not re.search(r'\b[vqdsbh]\d+', args), f"unsupported at {pc:#x}: {op} {args}")
            require(used >= 0 and used % 16 == 0, f"invalid stack at {pc:#x}")
            high = max(high, used)
            todo.append((pc + 4, used))
        peaks[start] = high
        active.remove(start)
        return high

    return visit(image.at(root)), calls, targets


def given(image, pc, reg, targets):
    """The instruction that puts something into this register for a call, in a straight line before it."""
    at = pc
    while True:
        require(at not in targets, f"branch skips x{reg} at {pc:#x}")
        at -= 4
        word, op, args = image.read(at)
        if re.match(rf"[wx]{reg}\b", args):
            return word
        require(op not in BRANCH and op not in ("b", "bl", "ret") and not op.startswith("b."), f"nothing says what x{reg} is at {pc:#x}")


def handed(image, calls, targets):
    """The program has the serial port at each call, and the gate and the alarm only before `listen`. After that the interrupt has them until `silence`."""
    takes = {image.at(n): base for n, base in [("full", UART), ("put", UART), ("open", GIC), ("listen", GIC), ("silence", GIC)]}
    for pc, dest, _, _ in calls:
        if dest in takes:
            require(given(image, pc, 0, targets) == address(takes[dest]), f"another address at {pc:#x}")
    sites = {n: [(pc, frame, used) for pc, dest, frame, used in calls if dest == image.at(n)] for n in ("open", "set_due", "listen", "silence", "take", "end")}
    require(not sites["take"] and not sites["end"], "the program asks the gate")
    require(all(len(sites[n]) == 1 and sites[n][0][1] == image.at("kernel") for n in ("open", "set_due", "listen", "silence")), "expected one setup and one masking site")
    return [sites[n][0] for n in ("open", "set_due", "listen", "silence")]


def verify(image, budget, entry=None):
    if entry:
        peak, _, _ = depth(image, entry)
        result = f"{entry} SP displacement {peak} bytes"
    else:
        guards = timer(image)
        require(image.entry == image.at("start"), "wrong ELF entry")
        image.words("start", 0xd2a88009, 0x9100013f, "bl kernel", "b off")
        image.words("off", 0xd50342df, 0x52800100, 0x72b08000, 0xd4000002, "b off")
        main, calls, targets = depth(image, "kernel")
        (opened, *_), (set_, *_), (begin, _, before), (end, _, after) = handed(image, calls, targets)
        require(opened < begin and set_ < begin < end and before == after, "unexpected order, or different Clock frames")
        require(end + 4 not in targets, "branch skips masking")
        image.words(end, "bl silence", "bl off")
        # The Clock lies in the frame of `kernel`, which stays where it is until interrupts are off. That nobody else writes there remains an assumption.
        place = given(image, begin, 2, targets)
        require(place & 0xffc003ff == 0x910003e2, "unexpected Clock location")
        offset = place >> 10 & 4095
        require(offset % 8 == 0 and offset + 24 <= before, "Clock outside the frame")
        irq, _, _ = depth(image, "irq", guards)
        peak = main + irq
        result = f"virt timer: foreground {main} + one IRQ {irq} = {peak} bytes of SP displacement (valid Clock, no faults or nesting)"
    require(peak <= budget, f"{result}, exceeds {budget}")
    return result


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("image", type=Path)
    p.add_argument("--stack", type=int, required=True, metavar="BYTES")
    p.add_argument("--entry", help="check only SP displacement from this symbol, without timer assumptions")
    a = p.parse_args()
    try:
        print(verify(Image(a.image), a.stack, a.entry))
    except (ValueError, OSError, subprocess.CalledProcessError, struct.error, RecursionError) as e:
        p.exit(1, f"cannot verify: {e}\n")


if __name__ == "__main__":
    main()
