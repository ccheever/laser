"""Smaller schedule checks every byte of the plain and compact frames."""
from pathlib import Path
src = Path('wire.lsrk').read_text()
for tick in (4, 8):
    for compact in (False, True):
        raw = Path(f'save-8-1-{tick}' + ('' if compact else '.raw')).read_bytes()
        encoded = ''.join('\\x%02x' % byte for byte in raw)
        src += f'''
pub fn test_gc_wire_{tick}_{int(compact)}() -> bool:
	facets fuel
	var rows: FixedArray[u32, 249]=fixed_new()
	var values: FixedArray[u8, 512]=fixed_new()
	var frame: FixedArray[u8, 1024]=fixed_new()
	let want=b"{encoded}"
	let r=gc_twin_export(n: 1, ticks: {tick}, compact: {str(compact).lower()}, edit rows: rows.as_mut_slice(), edit values: values.as_mut_slice(), edit dst: frame.as_mut_slice())
	if r.status!=0 or r.length!=want.len: return false
	for i in 0..<want.len:
		if frame[i]!=want[i]: return false
	return true
'''
Path('wire_tests.lsrk').write_text(src)
