from pathlib import Path
import struct
import sys

here = Path(__file__).parent
world = here.parents[1]
sys.path.insert(0, str(world.parent/'oracle'))
from shared import internal
parts = ('../vendor/game/data/text', '../vendor/game/data/digest', 'vendor/game/store/types',
         'vendor/game/store/query/dense', 'vendor/game/store/store/allocator',
         '../shared/look_buffer', 'dense/geometry', 'dense/twins', 'dense/digest', 'dense/ordinary', 'oracle/ordinary/replay')
src = '\n'.join(internal((world/(name+'.lsrk')).resolve()) for name in parts)
interrupt = (here.parent/'interrupt/replay.lsrk').read_text()
assert interrupt.count('gc_twin_advance(') == 4
src += interrupt.replace('gc_twin_advance(', 'gc_ordinary_advance(')
Path('driver.lsrk').write_text(src)
tests = []
for i in range(21):
    data = Path(f'../dense/dense-{i}.bin').read_bytes()
    n, _, _, ticks = struct.unpack_from('<4I',data)
    if n > 64 or ticks > 38:
        continue
    encoded = ''.join('\\x%02x' % byte for byte in data)
    tests.append(f'''
pub fn test_gc_ordinary_{i}() -> bool:
	var rows: FixedArray[u32, {240+9*n}]=fixed_new()
	return gc_ordinary_hashes(edit rows: rows.as_mut_slice(), input: b"{encoded}")==0
''')
for i in range(4):
    data = Path(f'shown-{i}.bin').read_bytes()
    n = max(1,struct.unpack_from('<I',data)[0])
    encoded = ''.join('\\x%02x' % byte for byte in data)
    for dense in ('true','false'):
        tests.append(f'''
pub fn test_gc_shown_{i}_{dense}() -> bool:
	var rows: FixedArray[u32, {240+9*n}]=fixed_new()
	var prior: FixedArray[u32, {3*n}]=fixed_new()
	var published: FixedArray[u32, {5*n}]=fixed_new()
	return gc_ordinary_shown(edit rows: rows.as_mut_slice(), edit prior: prior.as_mut_slice(), edit published: published.as_mut_slice(), input: b"{encoded}", dense: {dense})==0
''')
for tag, code in [('changes',0),('skipped',7)]:
    data = Path(f'../interrupt/{tag}-12.bin').read_bytes()
    encoded = ''.join('\\x%02x' % byte for byte in data)
    tests.append(f'''
pub fn test_gc_ordinary_{tag}() -> bool:
	var rows: FixedArray[u32, 348]=fixed_new()
	var held: FixedArray[u32, 348]=fixed_new()
	return gc_twin_interrupt(input: b"{encoded}", edit rows: rows.as_mut_slice(), edit held: held.as_mut_slice())=={code}
''')
Path('ordinary_tests.lsrk').write_text(src + ''.join(tests))
