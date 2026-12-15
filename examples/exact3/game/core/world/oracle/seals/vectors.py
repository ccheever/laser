from pathlib import Path
from struct import pack

here = Path(__file__).parent
world = here.parents[1]
parts = ('../types','../vendor/game/data/text','../vendor/game/data/digest','resources',
         'access','hash_plan','seals')
src = ''.join((world/(part+'.lsrk')).read_text() for part in parts)
driver = src + (here/'replay.lsrk').read_text()
Path('driver.lsrk').write_text(driver)
rows = Path('observed.txt').read_text().splitlines()
assert len(rows) == 60
wire = bytearray()
for line in rows:
    initial, mode, op, final, detail = line.split(' ',4)
    tag = 'nbs'.index(detail[0])
    digest = int(detail[1:]) if tag==0 else 0
    message = detail[1:].encode() if tag else b''
    wire.extend(pack('<BBBBBQB',int(initial),int(mode),int(op),int(final),tag,digest,len(message)))
    wire.extend(message)
Path('requests.bin').write_bytes(wire)
raw = ''.join('\\x%02x'%i for i in wire)
Path('tests.lsrk').write_text(driver + (here/'limits.lsrk').read_text()+f'''
pub fn test_gc_seal_trace() -> bool:
	facets no_gc, fuel
	return gc_seal_replay(b"{raw}")==0
''')
