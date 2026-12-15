"""Use the unmodified game's ordinary hashes and check all repeated observations."""
from pathlib import Path
import struct

code = Path('reload.lsrk').read_text()
for ticks, n in [(8, 1), (600, 1), (600, 513), (600, 1600)]:
    stream = Path(f'{ticks}-{n}-ordinary.bin').read_bytes()
    observed = {}
    for _, tick, digest in struct.iter_unpack('<IIQ', stream[24:]):
        assert observed.setdefault(tick, digest) == digest
    assert len(observed) == ticks
    hashes = b''.join(struct.pack('<Q', observed[i]) for i in range(ticks))
    Path(f'hashes-{ticks}-{n}').write_bytes(hashes)
    if ticks != 8:
        continue
    for tick in (4, 8):
        for compact in (False, True):
            raw = Path(f'save-8-1-{tick}' + ('' if compact else '.raw')).read_bytes()
            src = ''.join('\\x%02x' % byte for byte in raw)
            want = ''.join('\\x%02x' % byte for byte in hashes)
            code += f'''
pub fn test_gc_recover_{tick}_{int(compact)}() -> bool:
	facets fuel
	var rows: FixedArray[u32, 249]=fixed_new()
	var buf: FixedArray[u8, 512]=fixed_new()
	return gc_twin_reload(src: b"{src}", hashes: b"{want}", edit rows: rows.as_mut_slice(), edit buf: buf.as_mut_slice())==0
'''
Path('reload_tests.lsrk').write_text(code)
