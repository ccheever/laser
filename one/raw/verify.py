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


# @ref LLP 0068.022.004#device-checks — each operation is exactly one 32-bit load or store via x9.
def register(base, extent, offset, reg, write=False):
    require(0 <= base < 1 << 32 and base % 65536 == 0, "base must fit one shifted movz")
    require(4 <= extent <= (1 << 32) - base and 0 <= offset <= extent - 4, "outside register bank")
    require(offset % 4 == 0 and offset < 16384 and 0 <= reg < 31, "bad offset or register")
    return (0xd2a00009 | ((base >> 16) << 5), (0xb9000000 if write else 0xb9400000) | (offset // 4 << 10) | (9 << 5) | reg)


RET, ISB = 0xd65f03c0, 0xd5033fdf


def devices(image):
    uart, gic, cpu = 0x09000000, 0x08000000, 0x08010000
    image.words("full", *register(uart, 4096, 24, 9), 0x53051520, RET)
    image.words("put", *register(uart, 4096, 0, 1, True), RET)
    image.words("take", *register(cpu, 4096, 12, 0), RET)
    image.words("end", *register(cpu, 4096, 16, 1, True), RET)
    enable, distributor = register(gic, 4096, 0, 10, True)
    iface, priority = register(cpu, 4096, 4, 10, True)
    image.words("open", enable, 0x5280002a, distributor, 0x52a8000a, register(gic, 4096, 256, 10, True)[1],
                iface, 0x52801fea, priority, 0x5280002a, register(cpu, 4096, 0, 10, True)[1], ISB, RET)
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
    image.words("listen", 0xd518d080, 0x10000009 | ((distance & 0x1fffff) >> 2 << 5),
                0xd518c009, ISB, 0xd50342ff, RET)
    image.words("silence", 0xd50342df, ISB, RET)

    # stp/ldp Xi,Xj,[sp,#16*k], including x18/LR and the saved ELR/SPSR.
    pairs = [(i, i+1) for i in range(0, 18, 2)] + [(18, 30), (9, 10)]
    saves = [0xa90003e0 | (k << 16) | (b << 10) | a for k, (a, b) in enumerate(pairs)]
    restores = [word | 0x400000 for word in saves]
    image.words("irq", 0xd10303ff, *saves[:-1], 0xd5384029, 0xd538400a, saves[-1], 0xd538d080,
                "bl interrupted", restores[-1], 0xd5184029, 0xd518400a, *reversed(restores[:-1]), 0x910303ff, 0xd69f03e0)

    # cbz x0 and tst x0,#7 / b.ne preserve the public checks. Only valid Clock takes the fallthrough.
    image.words("interrupted", 0xa9bf7bfd, 0x910003fd, 0xb40000a0, 0xf240081f, (0x54000081, 0x540000c1),
                0xa8c17bfd, "b f_interrupted")
    # Small enough to check every operand. In particular, no store can touch saved state
    # through an arbitrary address. Changing code generation calls for a fresh reading.
    image.words("f_interrupted",
                0xd10183ff, 0xa9037bfd, 0x9100c3fd, 0xb20027e8, 0xa9054ff4, 0xaa0003f3, 0xd10043a0,
                0xf81f03a8, 0x52800028, 0xa90457f6, 0xa9007fff, 0xf9000be8,
                "bl take", 0x710fec1f, 0x54000268,                 # spurious -> restore
                0x2a0003f4, 0x7100781f, 0x540001a1,              # other event -> end
                0x91002276, 0x91004268, 0x910003e0, 0xc8dffec9, 0xc8dffd08, 0x8b090115, 0xaa1503e1,
                "bl set_due", 0xc89ffed5, 0xc8dffe68, 0x91000508, 0xc89ffe68,
                0xd10043a0, 0x2a1403e1, "bl end",
                0xa9454ff4, 0xa94457f6, 0xa9437bfd, 0x910183ff, RET)
    return {image.at("interrupted") + n for n in (8, 16)}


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
            elif word in (0xd4000002, 0xd50342df, 0xd50342ff, 0xd518d080, 0xd518c009, 0xd5384029,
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


def clock_guards(image, name):
    """The checks of the public pointer, before anything is called: null, and begins at a multiple of 8."""
    pc, found = image.at(name), []
    while image.read(pc)[1] != "bl":
        word = image.read(pc)[0]
        if word & 0xff00001f == 0xb4000000:                 # cbz x0
            found.append(pc)
        elif word == 0xf240081f:                            # tst x0, #7, and then b.ne
            require(image.read(pc + 4)[0] & 0xff00001f == 0x54000001, "unexpected alignment guard")
            found.append(pc + 4)
        pc += 4
    require(len(found) == 2, "expected two guards of Clock")
    return found


def verify(image, budget, entry=None):
    if entry:
        peak, _, _ = depth(image, entry)
        result = f"{entry} SP displacement {peak} bytes"
    else:
        guards = timer(image)
        require(image.entry == image.at("start"), "wrong ELF entry")
        image.words("start", 0xd2a88009, 0xd100813f, 0x910003e0, "bl kernel", "b off")       # the clock lies above the stack
        image.words("off", 0xd50342df, 0x52800100, 0x72b08000, 0xd4000002, "b off")
        main, calls, targets = depth(image, "kernel", clock_guards(image, "kernel"))
        # Both sites must hand over the Clock that came from `start`, whose frame outlives both.
        ends = [[(pc, frame, used) for pc, dest, frame, used in calls if dest == image.at(n)] for n in ("listen", "silence")]
        require(all(len(e) == 1 for e in ends), "expected one setup and one masking site")
        (begin, first, before), (end, last, after) = (e[0] for e in ends)
        require(begin < end, "unexpected masking order")
        require(first == last == image.at("kernel") and before == after, "different Clock frames")
        require(targets.isdisjoint({begin, end, end + 4}), "branch skips Clock argument or masking")
        kept = image.read(begin - 4)[0]
        require(kept in {0xaa0003e0 | r << 16 for r in range(19, 29)}, "unexpected Clock location")      # any register that a call leaves alone
        image.words(begin - 4, kept, "bl listen")
        image.words(end - 4, kept, "bl silence", "bl off")
        # That register gets what `start` hands over, and nothing else until interrupts are off.
        r = kept >> 16 & 31
        into = [pc for pc in range(first, end, 4) if re.match(rf"(?!st|cb|tb|cmp|tst)\S+ [wx]{r}\b|ldp \w+, x{r}\b", " ".join(image.read(pc)[1:]))]
        require(len(into) == 1 and image.read(into[0])[0] == 0xaa0003e0 | r, "another Clock")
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
