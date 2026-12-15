from pathlib import Path
from struct import pack

here = Path(__file__).parent
world = here.parents[1]
src = ''.join((world/name).read_text() for name in (
    '../vendor/game/data/text.lsrk','scratch.lsrk','epochs.lsrk'))
driver = src + (here/'replay.lsrk').read_text()
Path('driver.lsrk').write_text(driver)
rows = Path('observed.txt').read_text().splitlines()
assert len(rows) == 21
wire = bytearray()
messages = []
for line in rows:
    before, after, payload = line.split(' ',2)
    if payload != '-':
        assert payload.startswith('s')
        messages.append(payload[1:])
    wire.extend(pack('<QQB',int(before),int(after),int(payload!='-')))
assert len(messages)==6 and len(set(messages))==1
wire.extend(messages[0].encode())
Path('requests.bin').write_bytes(wire)
raw = ''.join('\\x%02x'%i for i in wire)
Path('tests.lsrk').write_text(driver + (here/'limits.lsrk').read_text()+f'''
pub fn test_gc_epoch_trace() -> bool:
	facets no_gc, fuel
	return gc_epoch_replay(b"{raw}")==0
''')
