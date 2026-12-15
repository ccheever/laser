from pathlib import Path
from struct import pack

here = Path(__file__).parent
world = here.parents[1]
src = (world/'../vendor/game/data/text.lsrk').read_text() + (world/'ordinals.lsrk').read_text()
driver = src + (here/'replay.lsrk').read_text()
Path('driver.lsrk').write_text(driver)
wire = bytearray()
rows = Path('observed.txt').read_text().splitlines()
assert len(rows) == 96
for line in rows:
    a,b,c,value = line.split('\t')
    n,k,row = int(a),int(b),int(c)
    assert (value=='-') == (k<n)
    text = value[1:].encode()
    assert bool(text) == (k>=n)
    wire.extend(pack('<IIBB',n,k,row,len(text)))
    wire.extend(text)
Path('requests.bin').write_bytes(wire)
raw = ''.join('\\x%02x'%i for i in wire)
Path('tests.lsrk').write_text(driver + f'''
pub fn test_gc_ordinal_cases() -> bool:
	facets no_gc, fuel
	return gc_ordinal_replay(b"{raw}")==0

pub fn test_gc_ordinal_limits() -> bool:
	facets no_gc, fuel
	var tmp: FixedArray[u8, 72]=fixed_new()
	let buffer=tmp.as_mut_slice()
	if gc_staging_bounds(count: 4294967295, k: 4294967294, row: false, edit text: buffer)!=0: return false
	let n=gc_staging_bounds(count: 4294967295, k: 4294967295, row: false, edit text: buffer)
	return n==70 and buffer.eq_at(0, b"index out of bounds: the len is 4294967295 but the index is 4294967295")
''')
