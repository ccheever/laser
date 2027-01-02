"""Two comparisons of floats that Clang has made into one. Of `a < c or b < c` it asks only whether the smaller of `a` and `b` is less than `c`.

Arm's instructions for that are `fminnm` and `fmaxnm`, and they give NaN if one of the two is a NaN that signals. Then `b < c` goes unnoticed: LLVM 18 to 23, their issue 223089. A NaN signals if its bits came
from somewhere and no operation has touched them yet, so any array of floats may have one. QUIET and BOTH in rt.h protect a comparison from that. But that takes time, and a loop that looks for the largest
of many numbers takes five times as long.

For x86-64 it is another one: `x + (y == 0)` for `x if y > 1 else 1`, where y is only the low part of x. That is an `adc` behind a comparison with 1, their issue 249352, and PART_ protects from it.

So whoever compiles says WATCHED, which leaves both protections out, and then looks here for these instructions. `n += y == 0` gives the second pair as well, and is right. If there are some, that one file is
compiled again with protection. C for others has it, unless they do the same: `python3 joins.py FILE.o ...` names those that need it. LLP 0068.007.000.

It is also compiled again if Clang itself breaks on it, and then more calmly: three of 420 random programs, all of them right, broke Clang 21, in its pass that deletes loops and in the one that makes vectors."""
import re
import shutil
import subprocess as sp
import sys
from contextlib import suppress
from pathlib import Path

WATCHED = "-DWATCHED"
BROKE = re.compile("frontend command failed|PLEASE submit a bug report|clang.* unable to execute command")
# Clang always hears that it makes no vectors of code without a loop, because it makes mistakes there: see rt.h. -fno-slp-vectorize says the same, but Apple's Clang forgets that one if an -O3 stands behind it.
SLP = ["-mllvm", "-vectorize-slp=false"]
NO_SLP = [*SLP, "-fno-builtin-memset", "-DNO_SLP"]
# Below each stack is a page that nobody may touch. A function with a large array gets past it, and writes what belongs to somebody else, unless it touches each page of its own on the way: PROBED. For a Mac, Apple's
# Clang asks how much is left instead, and that is quicker: with 1 MB, 2 ns and not 650. WebAssembly has no such page: see wasm_stack.py.
PROBED = ["-Xclang", "-fstack-clash-protection"]
# But it hands over how much that is in 32 bits, and so doesn't ask at all for 4 GB. No function here may keep more than 1 GB, however many arrays it has, and whatever C has written into it.
FRAME = 1 << 30
FRAMES = [f"-Wframe-larger-than={FRAME}", "-Werror=frame-larger-than="]
ASKS = sys.platform == "darwin" and shutil.which("clang") == "/usr/bin/clang"
CALMER = (), ("-O1", "-fno-vectorize"), ("-O0",)
UNFINISHED = b"BC\xc0\xde", b"\xde\xc0\x17\x0b", b"; ModuleID"      # for `-flto`, what is only made into instructions when it is linked
NAMED = re.compile(rb"\bf(min|max)nm")
# Their four bytes: for one number, for each in a vector, the same for 16 bits, for all in one vector, and those of SVE.
THERE = re.compile(rb"(?s)(?=.(?:[\x68-\x6b\x78-\x7b][\x20-\x3f\x60-\x7f\xe0-\xff]\x1e|[\xc4-\xc7][\x20-\x3f\x60-\x7f\xa0-\xbf\xe0-\xff][\x0e\x2e\x4e\x6e]|[\x04-\x07][\x40-\x5f\xc0-\xdf][\x0e\x2e\x4e\x6e]"
                   rb"|[\xc8-\xcb][\x30\x70\xb0\xf0][\x0e\x4e\x2e\x6e\x5e\x7e]|[\x20-\x3f\x80-\x9f][\x04\x05\x14\x15\x1c\x1d\x44\x45\x54\x55\x5c\x5d\x84\x85\x94\x95\x9c\x9d\xc4\xc5\xd4\xd5\xdc\xdd][\x64\x65]))")


# On x86-64: what gives a carry, with its size, and whether it asks if something is below 1.
CARRY = re.compile(rb"[ \t](add|adc|sub|sbb|cmp|test|and|or|xor|neg|sh[lr]d?|sa[lr]|r[oc][lr]|bt[src]?|i?mul|i?div|bs[fr]|[tl]zcnt|popcnt|andn|bls\w+|bextr|bzhi|v?u?comis[sd]|v?ptest|cmpxchg\w*|xadd|call|syscall|[sc]tc|cmc|popf)([bwlq]?)[ \t]+(\$(?:0x)?1,)?")
JUMPS = re.compile(rb"[ \t]j[a-z]+[ \t]+(?:0x)?([0-9a-f]+)\b")
LEAVES = re.compile(rb"[ \t](?:jmp|ret|ud2)|^\S.*:$")       # what comes next is reached from somewhere else, and so is what has a name


def carried(lines):
    """Is something added to a number if a narrower one is below 1? One that is as wide is no part of it. `lines` are instructions, and between two of them there may be any that give no carry."""
    size, none, unknown = lambda name, other: b"bwlq".index(name) if name else other, 4, -1      # who can't tell says what makes it true
    asked, there = unknown, {m[1] for line in lines if (m := JUMPS.search(line))}
    for line in lines:
        if line.split(b":", 1)[0].strip() in there or LEAVES.search(line):
            asked = unknown
        if one := CARRY.search(line):
            if one[1] == b"adc" and size(one[2], none) > asked:
                return True
            asked = size(one[2], unknown) if one[1] in (b"cmp", b"sub") and one[3] else none
    return False


def of_x86(data):
    return data[:8] == b"\xcf\xfa\xed\xfe\x07\0\0\x01" or data[:4] == b"\x7fELF" and data[18:20] == b"\x3e\0"


def joined(path):
    """Is there one of either kind in this file? Who can't tell says yes, since the protection is always right."""
    path = Path(path)
    data = path.read_bytes()
    if data.startswith(UNFINISHED) or b".llvm.lto" in data:
        return True
    if path.suffix == ".s":
        return bool(NAMED.search(data)) or carried(data.splitlines())
    x86 = of_x86(data)
    if data[:4] == b"\0asm" or not x86 and all(m.start() % 4 for m in THERE.finditer(data)):
        return False
    with suppress(OSError):                                 # it could be a number in a table, too
        done = sp.run(["objdump", "-d", str(path)], capture_output=True)
        if not done.returncode:
            return carried(done.stdout.splitlines()) if x86 else bool(NAMED.search(done.stdout))
    return True


# What the linker hears last. `fmod` and the like have a library of their own on Linux, and on a Mac they are in the one that every program gets.
LIBM = ["-lm"] if sys.platform[:5] == "linux" else []


def linked(system=sys.platform):
    """With -flto it is the linker that makes the instructions, so it has to hear SLP as well. GNU's takes `-mllvm` for a kind of machine that is called `llvm`, and Apple's knows nothing else."""
    return f"-Wl,{f'-plugin-opt={SLP[1]}' if 'linux' in system else ','.join(SLP)}"


def too_large(said, most, whose):
    """What Clang says about a function that keeps too much on the stack, in words that help."""
    if large := re.search(r"stack frame size \((\d+)\) exceeds limit \(\d+\) in '(?:f_|door_)?(\w+)(?:\$at\d)?'", said):
        return f"`{large[2]}` keeps {int(large[1]):,} bytes on the stack, and {whose} {most:,}. Let whoever calls lend it the memory, as in `edit buffer: u8[0x1000000]`"


def settled(code, said, again, out):
    """Clang was asked for the file `out` with WATCHED, and ended with this code and these words. Is that good? If not, `again` asks with more flags at the end, until it is or the program is wrong."""
    for calm in CALMER:
        if calm:
            code, said = again((*calm, WATCHED))
        if not code and out and joined(out):
            code, said = again(calm)
        if not (code and BROKE.search(said)):
            break
    if calm and not code:
        print(f"Clang itself broke on a part of this, so that part was compiled with {' '.join(calm)} and may be slower", file=sys.stderr)
    return code, said


if __name__ == "__main__":                                  # for whoever compiles the C: see guide/building.md
    found = [x for x in sys.argv[1:] if joined(x)]
    for x in found:
        print(f"{x}: compile this one again, without {WATCHED}")
    sys.exit(bool(found))
