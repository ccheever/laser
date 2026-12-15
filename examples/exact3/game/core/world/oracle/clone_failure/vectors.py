from pathlib import Path
from struct import pack

here = Path(__file__).parent
world = here.parents[1]
src = ''.join((world/name).read_text() for name in (
    '../vendor/game/data/text.lsrk','writes.lsrk','clone_failure.lsrk'))
driver = src + (here/'replay.lsrk').read_text()
Path('driver.lsrk').write_text(driver)
rows = Path('observed.txt').read_text().splitlines()
assert len(rows) == 18
wire = bytearray()
errors = []
for line in rows:
    phase, i, start, replacement, result, copies, message = line.split(' ',6)
    if message.startswith('s'):
        errors.append(message[1:])
        status = 2
    else:
        assert message in ('-', 'bclone cancelled')
        status = int(message!='-')
    wire.extend(pack('<7B',*[int(x) for x in (phase,i,start,replacement,result,copies,status)]))
assert len(errors) == 6 and len(set(errors)) == 1
wire.extend(errors[0].encode())
Path('requests.bin').write_bytes(wire)
raw = ''.join('\\x%02x'%i for i in wire)
Path('tests.lsrk').write_text(driver + (here/'limits.lsrk').read_text()+f'''
pub fn test_gc_clone_trace() -> bool:
	facets no_gc, fuel
	return gc_clone_failure_replay(b"{raw}")==0
''')
