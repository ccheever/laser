"""Literal byte budget and absence of SP operands for a bounded ARM64 leaf.

@ref LLP 0068.031.004#trial — no spill, alias, termination or whole-program stack claim.
"""
import argparse
import sys
from pathlib import Path


def inspect(words, budget):
    if type(budget) is not int or budget < 0 or not words:
        raise ValueError('nonempty routine and nonnegative byte budget required')
    if 4 * len(words) > budget:
        raise ValueError(f'{4 * len(words)} bytes exceed {budget}-byte budget')
    # No memory instructions or transfers are admitted in this first bounded trial.
    # Register 31 means ZR for shifted-register arithmetic/logical operations, never SP.
    for i, word in enumerate(words):
        if type(word) is not int or not 0 <= word <= 0xffffffff:
            raise ValueError('instruction must be one 32-bit word')
        # A syntactic RET can still be an arbitrary transfer if an earlier
        # instruction wrote x30. Keep the link and all saved registers intact.
        if word != 0xd65f03c0 and 18 <= (word & 31) <= 30:
            raise ValueError('reserved, saved or link register destination')
        if word == 0xd65f03c0:
            if i != len(words) - 1:
                raise ValueError('return before end of exact symbol interval (padding/split body unsupported)')
        elif word & 0x1f200000 == 0x0b000000:  # ADD/SUB shifted register, no extended-register form
            if (word >> 22 & 3) == 3 or (not word >> 31 and word >> 10 & 63 >= 32):
                raise ValueError('reserved arithmetic encoding')
        elif word & 0x1f000000 == 0x0a000000:  # logical shifted register
            if not word >> 31 and word >> 10 & 63 >= 32:
                raise ValueError('reserved logical encoding')
        else:
            raise ValueError(f'unsupported instruction at +{4*i}: {word:08x}; calls, SP, memory and transfers refused')
    if words[-1] != 0xd65f03c0:
        raise ValueError('routine must end in ordinary RET x30')
    return 4 * len(words)


def artifact(path, symbol, budget):
    sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'leaf'))
    from verify import read_symbol
    words = read_symbol(path, symbol)
    return inspect(words, budget)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('artifact', type=Path)
    p.add_argument('symbol')
    p.add_argument('--bytes', required=True, type=int)
    a = p.parse_args()
    try:
        size = artifact(a.artifact, a.symbol, a.bytes)
        print(f'{a.symbol}: exact symbol interval {size} bytes, no SP operands in supported straight-line leaf; wrapper included if named, no callees')
        return 0
    except (ValueError, OSError) as e:
        print(str(e), file=sys.stderr)
        return 1


if __name__ == '__main__':
    sys.exit(main())
