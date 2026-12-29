"""Opt-in exact bit-function comparison. No emitter, solver, or build hook.

@ref LLP 0068.032.002#trial — real leaves, independently constructed bit functions.
"""
import argparse
from pathlib import Path
import struct
import sys

from verify import RET, Unsupported, read_symbol, require


class Diagram:
    """Canonical reduced ordered BDDs, shared by both meanings of one query."""
    def __init__(self, limit=50000, work=500000):
        self.nodes = [(4096, 0, 0), (4096, 1, 1)]
        self.unique, self.cache = {}, {}
        self.limit, self.remaining = limit, work

    def node(self, var, low, high):
        if low == high:
            return low
        key = var, low, high
        if key not in self.unique:
            require(len(self.nodes) < self.limit, 'diagram node limit exhausted')
            self.unique[key] = len(self.nodes)
            self.nodes.append(key)
        return self.unique[key]

    def op(self, kind, a, b):
        self.remaining -= 1
        require(self.remaining >= 0, 'diagram work limit exhausted')
        a, b = sorted((a, b))
        key = kind, a, b
        if key in self.cache:
            return self.cache[key]
        if b < 2:
            out = {'and': a & b, 'or': a | b, 'xor': a ^ b}[kind]
        else:
            av, al, ah = self.nodes[a]
            bv, bl, bh = self.nodes[b]
            var = min(av, bv)
            out = self.node(var, self.op(kind, al if av == var else a, bl if bv == var else b),
                            self.op(kind, ah if av == var else a, bh if bv == var else b))
        self.cache[key] = out
        return out

    def constant(self, value, width=64):
        return tuple(value >> i & 1 for i in range(width))

    def register(self, number):
        return tuple(self.node(bit * 31 + number, 0, 1) for bit in range(64))

    def bits(self, kind, a, b):
        require(len(a) == len(b), 'word width mismatch')
        return tuple(self.op(kind, x, y) for x, y in zip(a, b))

    def add(self, a, b, subtract=False):
        carry, out = int(subtract), []
        for x, y in zip(a, b):
            y = self.op('xor', y, 1) if subtract else y
            xy = self.op('xor', x, y)
            out.append(self.op('xor', xy, carry))
            carry = self.op('or', self.op('and', x, y), self.op('and', xy, carry))
        return tuple(out)


def expression(e, params, constants, graph):
    """Closed u64 expression rules; casts must be total for all input states."""
    if e[0] == 'name' and e[2] in params:
        return graph.register(params.index(e[2]))
    if e[0] == 'name':
        require(e[2] in constants, 'only parameters and literal u64 constants supported')
        return graph.constant(constants[e[2]])
    if e[0] == 'num':
        require(type(e[2]) is int and 0 <= e[2] < 1 << 64, 'literal outside u64')
        return graph.constant(e[2])
    if e[0] == 'call':
        require(e[2][:1] == ('name',) and e[2][2] in ('u32', 'u64') and len(e[3]) == 1, 'only checked word casts supported')
        bits = expression(e[3][0], params, constants, graph)
        if e[2][2] == 'u32':
            require(not any(bits[32:]), 'u32 conversion can fail')
        return bits
    require(e[0] == 'bin' and e[2] in ('+%', '-%', '&', '|', '^'), 'unsupported source expression')
    # No inferred narrow intermediate arithmetic: every arithmetic subtree
    # contains a u64 argument or a literal explicitly declared u64.
    def anchored(x):
        return x[0] == 'name' and x[2] in (*params, *constants) or x[0] == 'bin' and (anchored(x[3]) or anchored(x[4]))
    if e[2] in ('+%', '-%'):
        require(anchored(e), 'untyped arithmetic width unsupported')
    a = expression(e[3], params, constants, graph)
    b = expression(e[4], params, constants, graph)
    return graph.add(a, b, e[2] == '-%') if e[2] in ('+%', '-%') else graph.bits({'&':'and', '|':'or', '^':'xor'}[e[2]], a, b)


def declaration(g, d, graph):
    require(d[0] in ('fn', 'pub') and (len(d) == 6 or d[6:] == ('inline',)), 'ordinary or inline function required')
    require(d[4] in ('u64', 'u32'), 'only u64/u32 result admitted')
    require(len(d[3]) <= 8 and all(mode == 'read' and t == 'u64' for mode, _, t in d[3]), 'only u64 register arguments admitted')
    params = tuple(n for _, n, _ in d[3])
    require(len(set(params)) == len(params) and '_' not in params, 'distinct arguments required')
    require(len(d[5]) == 1 and d[5][0][0] == 'return', 'one unconditional return required')
    constants = {}
    for name, decl in g.decls.items():
        if decl[0] == 'const' and decl[3] == 'u64' and decl[4][0] == 'num' and type(decl[4][2]) is int and 0 <= decl[4][2] < 1 << 64:
            constants[name] = decl[4][2]
    expr = d[5][0][2]
    # Narrowing is permitted only at the outermost expression. Its totality
    # is checked above; no later operation can accidentally use u64 semantics
    # for an operation that the front end performs at u32.
    def no_inner_cast(e, root=True):
        if e[0] == 'call':
            require(root, 'nested/intermediate casts unsupported')
            for arg in e[3]:
                no_inner_cast(arg, False)
        elif e[0] == 'bin':
            no_inner_cast(e[3], False)
            no_inner_cast(e[4], False)
    no_inner_cast(expr)
    result = expression(expr, params, constants, graph)
    if d[4] == 'u32':
        require(expr[0] == 'call' and expr[2][2] == 'u32', 'explicit total u32 result cast required')
    return result[:32] if d[4] == 'u32' else result


def source(path, name, graph):
    sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'r'))
    import laser
    from syntax import Wrong
    try:
        g = laser.program(Path(path).resolve())
        require(name in g.decls, 'missing source declaration')
        d = g.decls[name]
        require(d[1] >> 16 == 0, 'root-file declaration required')
        g.function(d)
        laser.check(g)
        return declaration(g, d, graph)
    except (laser.Mistakes, Wrong) as e:
        raise Unsupported(f'S front end rejected source: {e}') from e


def logical_mask(word, width):
    n, r, s = word >> 22 & 1, word >> 16 & 63, word >> 10 & 63
    require(width == 64 or n == 0, 'reserved logical immediate N')
    length = ((n << 6) | (~s & 63)).bit_length() - 1
    require(length >= 1, 'reserved logical immediate length')
    levels, size = (1 << length) - 1, 1 << length
    require(size <= width and s & levels != levels, 'reserved logical immediate mask')
    ones, rotate = (1 << ((s & levels) + 1)) - 1, r & levels
    element = ((ones >> rotate) | (ones << (size - rotate))) & ((1 << size) - 1)
    return sum(element << i for i in range(0, width, size))


def machine(words, graph):
    require(words and len(words) <= 1024 and words[-1] == RET, 'exact final ret x30 required')
    regs = [graph.register(i) for i in range(31)]
    def read(index, width):
        require(index != 18, 'reserved platform register source')
        return (0,) * width if index == 31 else regs[index][:width]
    for position, word in enumerate(words[:-1]):
        require(type(word) is int and 0 <= word <= 0xffffffff, 'invalid instruction word')
        rd, rn, rm = word & 31, word >> 5 & 31, word >> 16 & 31
        width = 64 if word >> 31 else 32
        require(rd < 18, 'reserved/saved register destination')
        if word & 0x7f200000 in (0x0b000000, 0x4b000000):
            shift = word >> 10 & 63
            require(word >> 22 & 3 == 0 and shift < width, 'unsupported add shift')
            b = ((0,) * shift + read(rm, width))[:width]
            result = graph.add(read(rn, width), b, bool(word & 0x40000000))
        elif word & 0x7f800000 in (0x11000000, 0x51000000):
            require(rn != 31, 'SP operand')
            value = (word >> 10 & 4095) << (12 if word & (1 << 22) else 0)
            result = graph.add(read(rn, width), graph.constant(value, width), bool(word & 0x40000000))
        elif word & 0x1f800000 == 0x12000000:
            op = word >> 29 & 3
            require(op != 3, 'flags instruction unsupported')
            result = graph.bits(('and', 'or', 'xor')[op], read(rn, width), graph.constant(logical_mask(word, width), width))
        elif word & 0x1f000000 == 0x0a000000:
            op, shift = word >> 29 & 3, word >> 10 & 63
            require(op != 3 and word >> 22 & 3 == 0 and not word & (1 << 21) and shift < width, 'unsupported logical register encoding')
            result = graph.bits(('and', 'or', 'xor')[op], read(rn, width), ((0,) * shift + read(rm, width))[:width])
        elif word & 0x7f800000 in (0x52800000, 0x12800000, 0x72800000):
            kind, shift = word & 0x7f800000, (word >> 21 & 3) * 16
            require(shift < width, 'reserved wide move shift')
            value = (word >> 5 & 65535) << shift
            result = graph.constant(~value if kind == 0x12800000 else value, width)
            if kind == 0x72800000:
                result = tuple(result[i] if shift <= i < shift + 16 else read(rd, width)[i] for i in range(width))
        elif word & 0x7f800000 == 0x53000000:
            # Only non-wrapping UBFM extracts (including LSR and UXTB/UXTH).
            require((word >> 22 & 1) == (width == 64), 'reserved UBFM N')
            r, s = word >> 16 & 63, word >> 10 & 63
            require(r <= s < width, 'wrapping UBFM unsupported')
            result = read(rn, width)[r:s + 1] + (0,) * (width - (s - r + 1))
        else:
            raise Unsupported(f'unmodeled word {word:08x} at {position}')
        regs[rd] = result + (0,) * (64 - width)
    return regs[0]


def validate(path, name, words, limit=50000, work=500000):
    graph = Diagram(limit, work)
    expected = source(path, name, graph)
    got = machine(words, graph)
    # AAPCS/Apple u32 results define w0 only. A leaf may simply ret and leave
    # arbitrary incoming upper x0 bits; a conforming caller cannot read them.
    return ('equivalent' if expected == got[:len(expected)] else 'different'), len(graph.nodes)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('source', type=Path)
    p.add_argument('object', type=Path)
    p.add_argument('name')
    p.add_argument('--symbol')
    p.add_argument('--nodes', type=int, default=50000)
    a = p.parse_args()
    try:
        answer, nodes = validate(a.source, a.name, read_symbol(a.object, a.symbol or a.name), a.nodes)
        print(f'{answer} ({nodes} diagram nodes)')
        return 0 if answer == 'equivalent' else 1
    except (ValueError, OSError, struct.error, RecursionError) as e:
        print(f'inconclusive: {e}', file=sys.stderr)
        return 2


if __name__ == '__main__':
    sys.exit(main())
