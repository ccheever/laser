from pathlib import Path
from struct import pack

here = Path(__file__).parent
world = here.parents[1]
src = (world/'../vendor/game/data/text.lsrk').read_text() + (world/'staging_keys.lsrk').read_text()
driver = src + (here/'replay.lsrk').read_text()
Path('driver.lsrk').write_text(driver)
rows = Path('observed.txt').read_text().splitlines()
assert len(rows) == 704
wire = bytearray()
reasons = set()
for line in rows:
    turn, col, k, valid, reply = line.split(' ',4)
    if reply in ('ok','end'):
        result = int(reply=='ok')
    else:
        reason, display = reply.split('|')
        assert display == 'offset 0 does not hold ' + reason
        reasons.add(reason)
        result = 2
    wire.extend(pack('<BBHBB',int(turn),int(col),int(k),int(valid),result))
reason, = reasons
wire.extend(reason.encode())
Path('requests.bin').write_bytes(wire)
raw = ''.join('\\x%02x'%i for i in wire)
Path('tests.lsrk').write_text(driver + (here/'limits.lsrk').read_text()+f'''
pub fn test_gc_stage_keys_trace() -> bool:
	facets no_gc, fuel
	return gc_stage_keys_replay(b"{raw}")==0
''')
