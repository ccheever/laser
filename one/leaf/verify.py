"""Bounded whole-leaf research judge; never called by Laser's build or prover.

@ref LLP 0068.031.006#trial — actual words, explicit preserved state and return.
@ref LLP 0068.031.007#trial — syntax-derived meaning independent of C lowering.
"""
import argparse
from dataclasses import dataclass
from pathlib import Path
import struct
import sys

MASK = (1 << 64) - 1
RET = 0xd65f03c0


class Unsupported(ValueError):
    """Admission or modeling failed: no equivalence claim."""


def require(ok, why):
    if not ok:
        raise Unsupported(why)


def form(index=None, value=0):
    a = [0] * 32
    if index is not None:
        a[index] = 1
    a[31] = value & MASK
    return tuple(a)


def combine(a, b, factor=1):
    return tuple((x + factor * y) & MASK for x, y in zip(a, b))


@dataclass(frozen=True)
class Source:
    name: str
    params: tuple
    expr: tuple
    meaning: tuple


def expression(e, params):
    if e[0] == 'name':
        require(e[2] in params, 'only argument names are supported')
        return form(params.index(e[2]))
    if e[0] == 'num':
        require(type(e[2]) is int and 0 <= e[2] <= MASK, 'literal outside u64')
        return form(value=e[2])
    require(e[0] == 'bin' and e[2] in ('+%', '-%'), 'only wrapping add and subtract are supported')
    def argument(x):
        return x[0] == 'name' or x[0] == 'bin' and (argument(x[3]) or argument(x[4]))
    require(argument(e), 'literal-only arithmetic could infer a narrower word')
    return combine(expression(e[3], params), expression(e[4], params), 1 if e[2] == '+%' else -1)


def admit_declaration(d):
    require(d[0] in ('fn', 'pub') and len(d) == 6 and d[4] == 'u64', 'plain u64 function required')
    require(len(d[3]) <= 8 and all(mode == 'read' and t == 'u64' for mode, _, t in d[3]), 'at most eight u64 register arguments')
    params = tuple(n for _, n, _ in d[3])
    require(len(set(params)) == len(params) and '_' not in params, 'distinct named arguments required')
    require(len(d[5]) == 1 and d[5][0][0] == 'return' and len(d[5][0]) == 3, 'one unconditional value return required')
    e = d[5][0][2]
    return Source(d[2], params, e, expression(e, params))


def source(path, name):
    # The production front end checks spelling, resolution and types first. Its
    # generated C/IR is deliberately never read to derive the specification.
    sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'r'))
    import laser
    from syntax import Wrong
    try:
        g = laser.program(path.resolve())
        require(name in g.decls, 'missing S function')
        d = g.decls[name]
        require(d[1] >> 16 == 0, 'root-file declaration required')
        g.function(d)
        laser.check(g)
    except (laser.Mistakes, Wrong) as e:
        raise Unsupported(f'S front end rejected source: {e}') from e
    return admit_declaration(d)


def symbol_image(path, name):
    """Read one exact Mach-O MH_OBJECT symbol interval, including any padding.

    Returns (section address, words, relocation ranges). The next symbol or section end
    bounds the interval. Returns relocation ranges rather than resolving them.
    Same-address
    labels (including the assembler's ltmp0 section label) share that interval.
    This trusts Mach-O symbol metadata to describe the intended function.
    """
    data = Path(path).read_bytes()
    def unpack(fmt, offset):
        require(0 <= offset and offset + struct.calcsize(fmt) <= len(data), 'truncated Mach-O')
        return struct.unpack_from(fmt, data, offset)
    magic, cpu, _, kind, count, size, _, _ = unpack('<8I', 0)
    require((magic, cpu, kind) == (0xfeedfacf, 0x100000c, 1), 'little-endian ARM64 Mach-O object required')
    require(32 + size <= len(data), 'load commands outside object')
    sections, table, at = [], None, 32
    for _ in range(count):
        cmd, length = unpack('<II', at)
        require(length >= 8 and at + length <= 32 + size, 'bad load command')
        if cmd == 0x19:
            nsect = unpack('<I', at + 64)[0]
            require(length == 72 + 80 * nsect, 'bad segment sections')
            for i in range(nsect):
                s = unpack('<16s16sQQ8I', at + 72 + 80 * i)
                sections.append(s)
        elif cmd == 2:
            require(length == 24 and table is None, 'bad symbol table command')
            table = unpack('<4I', at + 8)
        at += length
    require(at == 32 + size and table is not None, 'incomplete load commands or symbols')
    symoff, nsyms, stroff, strsize = table
    require(stroff + strsize <= len(data), 'bad string table')
    symbols = []
    for i in range(nsyms):
        ix, typ, sect, desc, value = unpack('<IBBHQ', symoff + i * 16)
        require(ix < strsize, 'bad symbol name')
        end = data.find(b'\0', stroff + ix, stroff + strsize)
        require(end != -1, 'unterminated symbol name')
        label = data[stroff + ix:end].decode('utf8')
        if typ & 0xe0 == 0 and typ & 0x0e == 0x0e:
            symbols.append((label, sect, value))
    found = [s for s in symbols if s[0] == '_' + name]
    require(len(found) == 1, 'missing or duplicate exact symbol')
    _, sect, start = found[0]
    require(1 <= sect <= len(sections), 'bad symbol section')
    s = sections[sect - 1]
    _, _, base, extent, offset, align, reloff, nreloc, flags, _, _, _ = s
    # Only S_REGULAR is file-backed code in this trial. In particular
    # S_ZEROFILL has no instruction bytes at its nominal file offset.
    require(flags & 0xff == 0, 'expected regular file-backed code')
    require(flags & 0x80000000 and s[0].rstrip(b'\0') == b'__text', 'not an instruction section')
    require(base <= start < base + extent and offset + extent <= len(data), 'symbol outside section')
    stop = min([b for _, a, b in symbols if a == sect and start < b <= base + extent] + [base + extent])
    require(start % 4 == 0 and (stop - start) % 4 == 0 and stop > start, 'unaligned or empty symbol')
    relocations = []
    for i in range(nreloc):
        address, info = unpack('<II', reloff + 8 * i)
        require(not address & 0x80000000, 'scattered relocation unsupported')
        width = 1 << (info >> 25 & 3)
        require(address + width <= extent, 'relocation outside section')
        if address < stop - base and address + width > start - base:
            relocations.append((address - (start - base), width))
    raw = data[offset + start - base:offset + stop - base]
    return start, struct.unpack('<' + 'I' * (len(raw) // 4), raw), tuple(relocations)


def symbol(path, name):
    start, words, relocations = symbol_image(path, name)
    require(not relocations, 'relocation intersects symbol')
    return start, words


def read_symbol(path, name):
    return symbol(path, name)[1]


def machine(words):
    """Linear wrapping semantics, independently decoded from architecture bits.

    All 31 initial registers are independent variables. x18..x30, SP, NZCV,
    vectors and memory remain unchanged because every writing instruction is
    rejected unless its only destination is x0..x17. RET must use unchanged LR.
    """
    require(words and len(words) <= 1024, 'empty or excessive function')
    require(words[-1] == RET, 'exact final ret x30 required')
    regs = [form(i) for i in range(31)]
    def read(r):
        return form() if r == 31 else regs[r]
    for pc, w in enumerate(words[:-1]):
        require(type(w) is int and 0 <= w <= 0xffffffff, 'invalid word')
        rd, rn, rm = w & 31, w >> 5 & 31, w >> 16 & 31
        require(rd < 18, f'forbidden destination at word {pc}')
        if w & 0xff200000 in (0x8b000000, 0xcb000000):
            require(w >> 22 & 3 == 0, 'only LSL add/sub supported')
            shift = w >> 10 & 63
            factor = (1 << shift) * (-1 if w & 0x40000000 else 1)
            regs[rd] = combine(read(rn), read(rm), factor)
        elif w & 0xff800000 in (0x91000000, 0xd1000000):
            require(rn != 31, 'SP operand unsupported')
            value = (w >> 10 & 4095) << (12 if w & (1 << 22) else 0)
            regs[rd] = combine(read(rn), form(value=value), -1 if w & 0x40000000 else 1)
        elif w & 0xffe0ffe0 == 0xaa0003e0:
            regs[rd] = read(rm)
        elif w & 0xff800000 in (0xd2800000, 0x92800000, 0xf2800000):
            kind, shift = w & 0xff800000, (w >> 21 & 3) * 16
            value = (w >> 5 & 65535) << shift
            if kind == 0xf2800000:
                require(not any(regs[rd][:31]), 'MOVK of symbolic register unsupported')
                value |= regs[rd][31] & ~(65535 << shift)
            regs[rd] = form(value=~value if kind == 0x92800000 else value)
        else:
            raise Unsupported(f'unmodeled instruction {w:08x} at word {pc}')
    return regs[0]


def validate(spec, words):
    got = machine(words)
    # Equality of canonical coefficients is exact for affine functions over
    # Z/(2^64), including arbitrary unused/scratch input register contents.
    return 'equivalent' if got == spec.meaning else 'different'


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('source', type=Path)
    p.add_argument('object', type=Path)
    p.add_argument('name')
    a = p.parse_args()
    try:
        answer = validate(source(a.source, a.name), read_symbol(a.object, a.name))
        print(answer)
        return 0 if answer == 'equivalent' else 1
    except (ValueError, OSError, struct.error) as e:
        print(f'inconclusive: {e}', file=sys.stderr)
        return 2


if __name__ == '__main__':
    sys.exit(main())
