"""Lossless packing for private geometry fixtures, with a call index per test."""
import collections
import struct
from pathlib import Path

HERE = Path(__file__).resolve().parent


def windows(output):
    for line in output.splitlines():
        if line.startswith('WINDOW '):
            _, case, fields = line.split(' ', 2)
            args, reply = fields.split(' | ')
            yield case, tuple(map(int, args.split())), tuple(map(int, reply.split()))


def encode(args, reply):
    base, head, n, leading, trailing, gap, *rest = args
    assert base > 0 and base & (base - 1) == 0 and head + n <= base
    tree = bytearray(struct.pack('<IIIQQQ', *args[:6]))
    i = 0
    for j in range(6, len(rest), 3):
        stop, bits, measured = rest[j:j+3]
        assert i < stop <= n and measured in (0, 1)
        tree.extend(struct.pack('<IQB', stop, bits, measured))
        i = stop
    assert i == n
    frame = struct.pack('<8QI', *rest[:6], *reply[:3])
    if reply[2] == 0:
        frame += struct.pack('<4Q', *reply[3:6], len(reply)-6)
        frame += struct.pack(f'<{len(reply)-6}Q', *reply[6:])
    else:
        assert reply[2] == 2 and len(reply) == 3
    return bytes(tree), frame


def batches(cases):
    groups = collections.defaultdict(dict)
    for name, args, reply in cases:
        tree, frame = encode(args, reply)
        groups[tree][frame] = None
    return [tree + b''.join(frames) for tree, frames in groups.items()]


def suite(blocks):
    source = (HERE / 'replay.lsrk').read_text()
    for i, block in enumerate(blocks):
        data = ''.join(f'\\x{x:02x}' for x in block)
        source += f'\n@export_abi\npub fn test_cp_window_cases_{i}() -> u32:\n\tfacets no_gc, fuel\n'
        source += f'\treturn cp_window_cases_replay(b"{data}")\n'
    return source
