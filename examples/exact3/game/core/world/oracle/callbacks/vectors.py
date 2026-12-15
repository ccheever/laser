"""Put the Rust run arguments before each list of observations."""
from pathlib import Path
import struct

rows = []
pending = []
for line in Path('callbacks/callbacks.txt').read_text().splitlines():
    event = list(map(int, line.split()))
    if event[0] == 1:
        pending.append(event)
    else:
        rows.append(event)
        if event[0] == 0:
            rows.extend(pending)
            pending.clear()
assert not pending and len(rows) == 189
Path('callbacks.bin').write_bytes(b''.join(struct.pack('<IIIIQ', *row) for row in rows))
here = Path(__file__).resolve().parent
source = (here.parents[1]/'scratch.lsrk').read_text() + (here/'replay.lsrk').read_text()
Path('callbacks.lsrk').write_text(source)
escaped = ''.join('\\x%02x' % byte for byte in Path('callbacks.bin').read_bytes())
Path('callback_tests.lsrk').write_text(source + (here/'private.lsrk').read_text() + f'''
pub fn test_gc_callback_replay() -> bool:
	facets no_gc, fuel
	return gc_callback_replay(b"{escaped}")==0
''')
