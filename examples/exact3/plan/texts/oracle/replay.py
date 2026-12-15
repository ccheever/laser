"""Build the standalone join and K replay cases from a binary capture."""
from pathlib import Path
import struct

src = Path(__file__).resolve().parents[1]
parts = ('../types ../entry vendor/base/002/text ../reader ../writer ../debug ../pool '
         'vendor/base/002/number hour requests common strings locales plural message audit surface api').split()


def joined():
    return '\n'.join((src/(s+'.lsrk')).read_text() for s in parts)


def replay(blob):
    counts, batches = {}, {}
    pos = 0
    while pos < len(blob):
        start = pos
        op = blob[pos]
        pos += 1
        for _ in range(2):
            n = struct.unpack_from('<I', blob, pos)[0]
            pos += 4+n
        counts[op] = counts.get(op, 0)+1
        key = op, (counts[op]-1)//24
        batches[key] = batches.get(key, b'') + blob[start:pos]
    assert counts and pos == len(blob)
    tests = [(src/'oracle/replay.lsrk').read_text()]
    for (op,k),block in sorted(batches.items()):
        data = ''.join(f'\\x{x:02x}' for x in block)
        tests.append(f'pub fn test_plan_texts_{op}_{k}() -> bool:\n\tfacets no_gc, fuel\n\treturn plan_texts_replay(b"{data}")\n')
    return counts, '\n'.join(tests)
