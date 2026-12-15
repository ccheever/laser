from pathlib import Path
import struct

here = Path(__file__).parent
world = here.parents[1]
parts = ('../vendor/game/data/text', '../vendor/game/data/digest', 'vendor/game/store/types',
         'vendor/game/store/query/dense', 'vendor/game/store/query/mask',
         'vendor/game/store/store/allocator', 'dense/geometry', 'dense/twins', 'dense/digest',
         'dense/order', 'oracle/permuted/replay')
body = '\n'.join((world/(name+'.lsrk')).read_text() for name in parts)
Path('driver.lsrk').write_text(body)
lines = iter(Path('visits.txt').read_text().splitlines())
for ordinal, seed in enumerate([29,1,2,3,4,5]):
    n, actual, ticks, first = map(int, next(lines).split())
    assert (actual, ticks, first) == (seed,4,0)
    assert n == (12 if ordinal == 0 else 1600)
    binary = bytearray(struct.pack('<IIQI', n, ticks, seed, first))
    for tick in range(ticks):
        ordered, shuffled = [tuple(map(int, next(lines).split())) for _ in range(2)]
        assert ordered[:3] == shuffled[:3] and ordered[0] == tick and ordered[3] != shuffled[3]
        for record in (ordered, shuffled):
            binary.extend(struct.pack('<IIIQ', *record))
    Path(f'seed-{seed}.bin').write_bytes(binary)
    if n == 12:
        raw = ''.join('\\x%02x' % byte for byte in binary)
        body += f'''
pub fn test_gc_twin_permuted() -> bool:
	facets fuel
	var rows: FixedArray[u32, 348]=fixed_new()
	var indices: FixedArray[u32, 12]=fixed_new()
	var banks: FixedArray[u32, 24]=fixed_new()
	return gc_twin_permuted(input: b"{raw}", edit rows: rows.as_mut_slice(), edit indices: indices.as_mut_slice(), edit banks: banks.as_mut_slice())==0
'''
assert next(lines, None) is None
Path('tests.lsrk').write_text(body)
