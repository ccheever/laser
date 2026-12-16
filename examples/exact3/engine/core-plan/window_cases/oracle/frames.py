"""Lossless packing for private geometry fixtures, with a call index per test."""
import collections
import struct
import zlib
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


def changes(old, new):
    # Both RLE streams include padding. A move of the physical head
    # consequently clears vacated leaves even for a shorter new tree.
    i = j = first = 0
    while i < len(old):
        end = min(old[i][0], new[j][0])
        if old[i][1:] != new[j][1:]:
            yield first, end, *new[j][1:]
        first = end
        i += old[i][0] == end
        j += new[j][0] == end
    assert j == len(new)


def physical(tree):
    base, head, n = struct.unpack_from('<III', tree)
    runs = [(head, 0, 2)] if head else []
    runs.extend((head + stop, bits, measured) for stop, bits, measured
                in struct.iter_unpack('<IQB', tree[36:]))
    if head + n < base:
        runs.append((base, 0, 2))
    return runs


def batches(cases):
    groups = collections.defaultdict(dict)
    for name, args, reply in cases:
        tree, frame = encode(args, reply)
        groups[tree][frame] = None
    # One physical allocation per capacity. Retain every distinct
    # input/output pair, with the original call order in cases.z.
    sizes = collections.defaultdict(list)
    for tree in groups:
        base, = struct.unpack_from('<I', tree)
        sizes[base].append(tree)
    blocks = []
    for base, trees in sorted(sizes.items()):
        block = bytearray(struct.pack('<I', base))
        old = [(base, 0, 2)]
        for tree in sorted(trees, key=physical):
            runs = physical(tree)
            edits = list(changes(old, runs))
            block.extend(tree[4:36])
            block.extend(struct.pack('<II', len(edits), len(groups[tree])))
            for edit in edits:
                block.extend(struct.pack('<IIQB', *edit))
            block.extend(b''.join(groups[tree]))
            old = runs
        blocks.append(bytes(block))
    return blocks


def keyed():
    data = zlib.decompress((HERE / 'keyed.z').read_bytes())
    pos = 0
    while pos < len(data):
        size, = struct.unpack_from('<I', data, pos)
        pos += 4
        block = data[pos:pos+size]
        assert len(block) == size
        tag, estimate, gap, n = struct.unpack_from('<IQQI', block)
        assert tag == 0 and n <= 8
        header = 24 + n * 4
        key_size = struct.unpack_from('<I', block, header - 4)[0] if n else 0
        calls, = struct.unpack_from('<I', block, header + key_size)
        yield block, gap, calls
        pos += size
    assert pos == len(data)


def suite(blocks):
    source = (HERE / 'replay.lsrk').read_text()
    for i, block in enumerate(blocks):
        data = ''.join(f'\\x{x:02x}' for x in block)
        source += f'\n@export_abi\npub fn test_cp_window_cases_{i}() -> u32:\n\tfacets no_gc, fuel\n'
        source += f'\treturn cp_window_cases_replay(b"{data}")\n'
    return source
