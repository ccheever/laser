from pathlib import Path
from struct import pack

here = Path(__file__).resolve().parent
core = here.parents[2]
pages = core/'pages'
parts = [core/'vendor/game/data'/name for name in ('text.lsrk', 'digest.lsrk')]
parts += [pages/name for name in (pages/'join').read_text().splitlines()]
parts += [here/'wide.lsrk', here/'callbacks.lsrk']
body = '\n'.join(path.read_text() for path in parts)
rows = Path('ergonomics.txt').read_text().splitlines()
assert len(rows) == 29

def encode(batch):
    words = [int(w) for line in batch for w in line.split()]
    return pack(f'<{len(words)}Q', *words)

full, callbacks, short = encode(rows[:13]), encode(rows[13:16]), encode(rows[16:])
assert len(full) == len(short) == 272 and len(callbacks) == 112
body = body.replace('fn gc_wide_case(', '@export_abi\npub fn gc_wide_case(')
Path('wide_driver.lsrk').write_text(body)
for name, data in [('full', full), ('short', short)]:
    Path(name+'.bin').write_bytes(data)
    raw = ''.join('\\x%02x' % byte for byte in data)
    body += f'''
pub fn test_gc_wide_{name}() -> bool:
	facets fuel
	var p: FixedArray[u64, 43000]=fixed_new()
	return gc_wide_case(input: b"{raw}", edit p: p.as_mut_slice())==0
'''
Path('map_callbacks.bin').write_bytes(callbacks)
raw = ''.join('\\x%02x' % byte for byte in callbacks)
body += f'''
pub fn test_gc_map_callbacks() -> bool:
	facets fuel
	return gc_map_callbacks(b"{raw}")==0
'''
Path('wide_tests.lsrk').write_text(body)
