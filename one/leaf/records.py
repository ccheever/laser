"""Bounded ordinary-record observer, opt-in and independent of C expressions.

@ref LLP 0068.035.000#trial — predecessor-proved acyclic paths and returns.
@ref LLP 0068.035.001#trial — fixed-offset record reads, explicit source ABI.
"""
import argparse
from dataclasses import dataclass
from pathlib import Path
import struct
import sys

from bitcheck import Diagram
from verify import RET, Unsupported, require, symbol_image

WORD_BYTES = {'u8': 1, 'u16': 2, 'u32': 4, 'u64': 8}


@dataclass(frozen=True)
class Layout:
    size: int
    align: int
    fields: dict


@dataclass(frozen=True)
class Base:
    """The caller supplies one non-null aligned readable record, no wrapping."""
    offset: int = 0


def layout(g, t):
    """Independent native C ABI calculation for a deliberately closed shape.

    Owning records with scalar fields and list headers have natural C layout.
    Pure fixed-word records are packed by Laser and use a different ABI; this
    trial deliberately rejects them rather than silently mixing the two.
    """
    require(isinstance(t, tuple) and t[0] == 'struct' and g.size(t) is None, 'natural-layout record required')
    offset, alignment, fields, lists = 0, 1, {}, 0
    for name, kind in g.fields(t):
        if isinstance(kind, str) and kind in WORD_BYTES:
            size = align = WORD_BYTES[kind]
        elif isinstance(kind, tuple) and kind[0] == 'list':
            size, align = 16, 8
            lists += 1
        else:
            raise Unsupported('record field outside scalar/list-header ABI')
        offset = (offset + align - 1) // align * align
        fields[(name,)] = offset, size, kind
        if isinstance(kind, tuple):
            fields[(name, 'len')] = offset + 8, 4, 'u32'
        offset += size
        alignment = max(alignment, align)
    size = (offset + alignment - 1) // alignment * alignment
    require(lists and size <= 256, 'record exceeds finite ABI fragment')
    return Layout(size, alignment, fields)


def memory(graph, shape, offset, size):
    require(size in (1, 2, 4, 8) and 0 <= offset <= shape.size - size, 'read outside record')
    require(offset % size == 0, 'misaligned scalar read')
    # Register variables end below 1984. The finite record occupies 2048..4095,
    # strictly before the BDD terminal order. No address is an input value.
    return tuple(graph.node(2048 + 8 * offset + bit, 0, 1) for bit in range(8 * size))


def nonzero(graph, bits):
    result = 0
    for bit in bits:
        result = graph.op('or', result, bit)
    return result


def choose(graph, condition, yes, no):
    require(len(yes) == len(no), 'conditional width mismatch')
    inverse = graph.op('xor', condition, 1)
    return tuple(graph.op('or', graph.op('and', condition, a), graph.op('and', inverse, b)) for a, b in zip(yes, no))


def source(path, name, graph):
    sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'r'))
    import laser
    from syntax import Wrong
    try:
        g = laser.program(Path(path).resolve())
        require(name in g.decls, 'missing source declaration')
        d = g.decls[name]
        require(d[0] == 'pub' and len(d) == 6 and d[4] in ('u32', 'u64'), 'plain public u32/u64 observer required')
        require(d[1] >> 16 == 0, 'root-file declaration required')
        require(len(d[3]) == 1 and d[3][0][0] == 'read', 'one read-only record argument required')
        params = g.params(d)
        t = params[0][2]
        require(isinstance(t, tuple) and t[0] == 'struct' and not g.small(t), 'record must use the pointer ABI')
        g.function(d)
        laser.check(g)
        shape = layout(g, t)
        require(len(d[5]) == 1 and d[5][0][0] == 'return', 'one unconditional source return required')
        used = set()
        result_width = WORD_BYTES[d[4]] * 8

        def access(e):
            parts = []
            while e[0] == 'dot':
                parts.insert(0, e[3])
                e = e[2]
            require(e[0] == 'name' and e[2] == params[0][1], 'field must belong to the original record')
            require(tuple(parts) in shape.fields, 'unsupported field path')
            offset, size, kind = shape.fields[tuple(parts)]
            require(isinstance(kind, str) and kind in WORD_BYTES, 'source may observe scalar fields and list length only')
            used.add(tuple(parts))
            return memory(graph, shape, offset, size)

        def expr(e, width):
            if e[0] == 'dot':
                bits = access(e)
                require(len(bits) == width, 'source field width mismatch')
                return bits
            if e[0] in ('num', 'name'):
                if e[0] == 'num':
                    value = e[2]
                else:
                    const = g.decls.get(e[2], ())
                    require(const and const[0] == 'const' and const[4][0] == 'num', 'only literal source constants admitted')
                    require(const[3] in (None, d[4]), 'constant has a different word type')
                    value = const[4][2]
                require(type(value) is int and 0 <= value < 1 << width, 'constant outside contextual word')
                return graph.constant(value, width)
            if e[0] == 'pick':
                return choose(graph, condition(e[2]), expr(e[3], width), expr(e[4], width))
            raise Unsupported('unsupported source expression')

        def condition(e):
            # The first qualified ordinary observer tests a stored unsigned
            # field against zero; avoid general comparison/flag rules here.
            require(e[0] == 'bin' and e[2] in ('>', '!=', '==') and e[4][:1] == ('num',) and e[4][2] == 0, 'only scalar field/zero condition admitted')
            bits = access(e[3])
            value = nonzero(graph, bits)
            return graph.op('xor', value, 1) if e[2] == '==' else value

        expected = expr(d[5][0][2], result_width)
        return dict(expected=expected, shape=shape, fields=used, g=g, declaration=d)
    except (laser.Mistakes, Wrong) as e:
        raise Unsupported('source front end rejected the declaration') from e


def machine(words, relocations, graph, shape, expected, path_limit=64, step_limit=1024, target_first=False):
    require(words and len(words) <= 1024, 'empty/excessive symbol')
    registers = [graph.register(i) for i in range(31)]
    registers[0] = Base()
    todo = [(0, tuple(registers), 1)]
    coverage, visits, paths, different = 0, 0, 0, False
    reachable, excluded, loads, data_branches, pointer_guards = set(), set(), set(), set(), set()
    while todo:
        pc, before, predicate = todo.pop()
        if predicate == 0:
            excluded.add(pc)
            continue
        visits += 1
        require(visits <= step_limit and len(todo) + paths + 1 <= path_limit, 'path/step limit exhausted')
        require(0 <= pc < len(words), 'reachable control escapes symbol')
        require(not any(at < 4 * pc + 4 and at + width > 4 * pc for at, width in relocations), 'reachable unresolved relocation')
        reachable.add(pc)
        word = words[pc]
        require(type(word) is int and 0 <= word <= 0xffffffff, 'invalid instruction word')
        regs = list(before)
        if word == RET:
            require(not isinstance(regs[0], Base), 'pointer returned as scalar')
            for actual, want in zip(regs[0][:len(expected)], expected):
                # Separate bit obligations avoid constructing a whole-word
                # disequality with an exponential grouped variable order.
                if graph.op('and', predicate, graph.op('xor', actual, want)) != 0:
                    different = True
                    break
            require(graph.op('and', coverage, predicate) == 0, 'overlapping returning paths')
            coverage = graph.op('or', coverage, predicate)
            paths += 1
            require(paths <= path_limit, 'return path limit exhausted')
            continue
        if word & 0x7e000000 == 0x34000000:
            rn, width = word & 31, 64 if word >> 31 else 32
            require(rn < 31 and rn not in (18, 30), 'reserved/LR branch operand')
            value = regs[rn]
            if isinstance(value, Base):
                require(width == 64 and value.offset == 0, 'pointer condition not proved by non-null ABI')
                truth = 1
                pointer_guards.add(pc)
            else:
                truth = nonzero(graph, value[:width])
                data_branches.add(pc)
            take = truth if word & (1 << 24) else graph.op('xor', truth, 1)
            displacement = word >> 5 & 0x7ffff
            displacement = (displacement ^ (1 << 18)) - (1 << 18)
            target = pc + displacement
            require(pc < target < len(words), 'branch must stay forward within symbol')
            successors = [(target, tuple(regs), graph.op('and', predicate, take)),
                          (pc + 1, tuple(regs), graph.op('and', predicate, graph.op('xor', take, 1)))]
            if target_first:
                successors.reverse()
            for successor in successors:
                if successor[2] == 0:
                    excluded.add(successor[0])
                else:
                    todo.append(successor)
            continue
        rd, rn = word & 31, word >> 5 & 31
        require(rd < 18, 'reserved/saved register destination')
        kind = word & 0xffc00000
        if kind in (0x39400000, 0x79400000, 0xb9400000, 0xf9400000):
            require(rn < 31 and rn != 18 and isinstance(regs[rn], Base), 'read must use original record provenance')
            size = {0x39400000:1, 0x79400000:2, 0xb9400000:4, 0xf9400000:8}[kind]
            offset = regs[rn].offset + (word >> 10 & 4095) * size
            bits = memory(graph, shape, offset, size)
            regs[rd] = bits + (0,) * (64 - len(bits))
            loads.add((pc, offset, size, rn))
        elif word & 0x7f800000 in (0x52800000, 0x12800000):
            width = 64 if word >> 31 else 32
            shift = (word >> 21 & 3) * 16
            require(shift < width, 'reserved wide move shift')
            value = (word >> 5 & 65535) << shift
            bits = graph.constant(~value if word & 0x7f800000 == 0x12800000 else value, width)
            regs[rd] = bits + (0,) * (64 - width)
        else:
            raise Unsupported('reachable instruction outside read/CBZ/constant/return fragment')
        todo.append((pc + 1, tuple(regs), predicate))
    require(coverage == 1 and paths, 'return paths do not cover admitted input')
    require(not (set(pc for pc in excluded) & reachable), 'excluded state also has a reachable predecessor')
    return dict(answer='different' if different else 'equivalent', returning_paths=paths, reachable=sorted(reachable),
                excluded_entries=sorted(excluded), unreachable_words=sorted(set(range(len(words))) - reachable),
                loads=sorted(loads), data_branches=sorted(data_branches), pointer_guards=sorted(pointer_guards))


def validate(path, name, object_, symbol=None, nodes=50000, work=500000, paths=64, steps=1024):
    graph = Diagram(nodes, work)
    spec = source(path, name, graph)
    address, words, relocations = symbol_image(object_, symbol or name)
    result = machine(words, relocations, graph, spec['shape'], spec['expected'], paths, steps)
    result.update(nodes=len(graph.nodes), symbol_address=address, symbol_words=len(words),
                  record_bytes=spec['shape'].size, record_alignment=spec['shape'].align,
                  source_fields=['.'.join(field) for field in sorted(spec['fields'])],
                  relocation_ranges=relocations)
    return result


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('source', type=Path)
    p.add_argument('object', type=Path)
    p.add_argument('name')
    a = p.parse_args()
    try:
        result = validate(a.source, a.name, a.object)
        print(result['answer'])
        return 0 if result['answer'] == 'equivalent' else 1
    except (ValueError, OSError, struct.error, RecursionError) as e:
        print(f'inconclusive: {e}', file=sys.stderr)
        return 2


if __name__ == '__main__':
    sys.exit(main())
