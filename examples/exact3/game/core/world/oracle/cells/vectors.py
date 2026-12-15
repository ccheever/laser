from pathlib import Path
from struct import pack

here = Path(__file__).parent
world = here.parents[1]
parts = ('../types','../vendor/game/data/text','../vendor/game/data/digest','resources',
         'access','hash_plan','writes','cells')
src = ''.join((world/(part+'.lsrk')).read_text() for part in parts)
driver = src + (here/'replay.lsrk').read_text()
Path('driver.lsrk').write_text(driver)
rows = Path('observed.txt').read_text().splitlines()
assert len(rows) == 96
wire = bytearray()
for line in rows:
    op,value,live,digest,encoded = line.split()
    data = bytes.fromhex(encoded)
    assert len(data)==1+4*int(live)
    wire.extend(pack('<BIBQ5s',int(op),int(value),int(live),int(digest),data))
Path('requests.bin').write_bytes(wire)
raw = ''.join('\\x%02x'%i for i in wire)
Path('tests.lsrk').write_text(driver + (here/'limits.lsrk').read_text()+f'''
pub fn test_gc_cell_trace() -> bool:
	facets no_gc, fuel
	return gc_cell_replay(b"{raw}")==0
''')
