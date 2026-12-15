"""Feed recorded Rust results to laser test as ROM byte slices."""
import json
import os
from pathlib import Path
import struct
import subprocess
import sys

g = Path(__file__).resolve().parents[2]


def sources(paths):
    return ''.join((g / p).read_text() + '\n' for p in paths.split())


names = json.loads(Path('imports.json').read_text())['used']
imports = ', '.join(n for n in names if n != 'GcBlockResult')
draws = f'from "fields.lsrk" import {imports}\n' + sources(
    'vendor/game/data/text.lsrk vendor/game/data/digest.lsrk '
    'base/chance.lsrk base/world_chance.lsrk oracle/base/growth.lsrk')
Path('draws.lsrk').write_text(draws)
roll, addresses = sources('oracle/base/replay.lsrk').split('fn gc_replay_addresses(')
statuses = ''.join(line for line in sources('types.lsrk').splitlines(True)
                   if line.startswith('const GC_BLOCK_'))
assert len(statuses.splitlines()) == 4
drivers = {
    'roll': draws + roll,
    'addresses': ('from "fields.lsrk" import GcDraw\n'
                  'from "draws.lsrk" import gc_draw, gc_chance_id, gc_growth\n'
                  'fn gc_replay_addresses(' + addresses),
    'block': ('from "fields.lsrk" import GcBlockResult\n'
              + statuses + sources('base/lz.lsrk base/lz_decode.lsrk oracle/base/blocks.lsrk')),
}
escapes = [f'\\x{x:02x}' for x in range(256)]
counts = {}


def run(kind, raw, size, number):
    name = f'{kind}{counts.get(kind, 0)}'
    test = Path(name + '.lsrk')
    log = test.with_suffix('.log')
    code = drivers[kind]
    data = ''.join(map(escapes.__getitem__, raw))
    if kind != 'block':
        body = f'\treturn gc_replay_{kind}(GC_VECTORS)'
    elif size <= 1048576:
        body = (f'\tvar buf: FixedArray[u8, {max(1, size)}]=fixed_new()\n'
                '\treturn gc_replay_blocks(data: GC_VECTORS, edit dst: buf.as_mut_slice())')
    else:
        # One resource is five bytes beyond the fixed array ceiling.
        # Instantiate the same decoder over owned K storage for laser test.
        assert raw[0] == 100 and number == 1
        code = code.replace('@export_abi\npub fn gc_lz_decompress', 'fn gc_lz_decompress')
        pos = code.index('fn gc_lz_decompress')
        code = code[:pos] + code[pos:].replace('edit dst: Slice[u8]', 'edit dst: Arena[u8]')
        code = code.replace('result=gc_lz_compress(src:, edit dst:)', 'return false')
        body = (f'\tvar buf: Arena[u8]=arena_new(0)\n\tif not buf.fill({size}, 0): return false\n'
                '\treturn gc_replay_blocks(data: GC_VECTORS, edit dst: buf)')
    test.write_text(f'{code}\nconst GC_VECTORS: Slice[u8]=b"{data}"\n'
                    f'pub fn test_gc_replay_{name}() -> bool:\n\tfacets no_gc, fuel\n{body}\n')
    with log.open('w') as stream:
        r = subprocess.run([os.environ['LASER'], 'test', str(test), '--target=native64'],
                           stdout=stream, stderr=subprocess.STDOUT)
    print(name, number, 'vectors,', size, 'output bytes,', log.read_text()[:250], flush=True)
    if r.returncode:
        sys.exit(f'failed {name} (see {log})')
    counts[kind] = counts.get(kind, 0) + number
    test.unlink()


def replay(kind, records):
    buf, size, count = bytearray(), 0, 0
    for raw, need in records:
        if buf and len(raw) + len(buf) > 680000:
            run(kind, buf, size, count)
            buf, size, count = bytearray(), 0, 0
        buf.extend(raw)
        size = max(size, need)
        count += 1
    if buf:
        run(kind, buf, size, count)


def groups():
    data = Path('vectors.bin').read_bytes()
    i = 0
    parts = {'roll': [], 'block': []}
    while i < len(data):
        if data[i] == 114:
            size, = struct.unpack_from('<I', data, i+37)
            end = i + 49 + size
            parts['roll'].append((data[i:end], 0))
        else:
            assert data[i] in (99, 100)
            n, status, at, length = struct.unpack_from('<IIII', data, i+1)
            end = i + 17 + n + length
            need = n if data[i] == 99 and status != 0 else length
            parts['block'].append((data[i:end], need))
        i = end
    assert i == len(data)
    parts['addresses'] = []
    for line in Path('reference.txt').read_text().splitlines():
        op, *args = line.split(' ')
        if op == 'i':
            row = b'i' + struct.pack('<Q', int(args[0]))
        elif op == 'g':
            row = b'g' + struct.pack('<QQQIQ', *map(int, args))
        else:
            assert op == 'a'
            a, b = map(bytes.fromhex, args[6:8])
            row = b'a' + struct.pack('<QQIIQQIIQQQ', *map(int, args[:6]), len(a),
                                     len(b), *map(int, args[8:])) + a + b
        parts['addresses'].append((row, 0))
    return parts


for kind, records in groups().items():
    if len(sys.argv) == 1 or kind in sys.argv[1:]:
        replay(kind, records)
Path('replays.json').write_text(json.dumps(counts))
