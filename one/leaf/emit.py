"""Static word emitter for the admitted leaf experiment. No executable mapping.

@ref LLP 0068.031.008#trial — opt-in static artifact, independently validated.
"""
import argparse
from pathlib import Path
import struct
import sys
from verify import Unsupported, require, source, validate


def emit(spec):
    words, free = [], list(range(8, 18))
    def tree(e):
        require(free, 'expression needs too many scratch registers')
        out = free.pop(0)
        if e[0] == 'name':
            words.append(0xaa0003e0 | spec.params.index(e[2]) << 16 | out)
        elif e[0] == 'num':
            value = e[2]
            words.append(0xd2800000 | (value & 65535) << 5 | out)
            for shift in range(1, 4):
                part = value >> (16 * shift) & 65535
                if part:
                    words.append(0xf2800000 | shift << 21 | part << 5 | out)
        else:
            left, right = tree(e[3]), tree(e[4])
            words.append((0x8b000000 if e[2] == '+%' else 0xcb000000) | right << 16 | left << 5 | out)
            free.extend((left, right))
        return out
    result = tree(spec.expr)
    words.extend((0xaa0003e0 | result << 16, 0xd65f03c0))
    require(validate(spec, words) == 'equivalent', 'emitter failed independent validation')
    return tuple(words)


def assembly(name, words):
    require(name.isidentifier() and name.isascii(), 'invalid artifact name')
    return '.text\n.p2align 2\n.globl _' + name + '\n_' + name + ':\n' + ''.join(f'.long 0x{w:08x}\n' for w in words)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('source', type=Path)
    p.add_argument('name')
    p.add_argument('-o', type=Path, required=True)
    a = p.parse_args()
    try:
        spec = source(a.source, a.name)
        a.o.write_text(assembly(a.name, emit(spec)))
    except (ValueError, OSError) as e:
        p.exit(2, f'inconclusive: {e}\n')


if __name__ == '__main__':
    main()
