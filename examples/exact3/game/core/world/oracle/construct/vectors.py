"""Keep constructor inputs apart from the observed EngineKey values."""
from pathlib import Path
import re
import struct
import json

rows = iter(Path('factories.txt').read_text().splitlines())
trace = bytearray()
opens = refused = calls = 0
for row in rows:
    n, listed, ident, pose, seed, fail, tick, count = map(int, row.split())
    trace.extend(struct.pack('<4B4Q', n, listed, fail, count, ident, pose, seed, tick))
    opens += 1
    refused += tick == (1 << 64)-1
    calls += count
    for _ in range(count):
        raw = next(rows)
        match = re.fullmatch(r'(\d+) EngineKey \{ list: (?:None|Some\(ListId\((\d+)\)\)) \}', raw)
        assert match, raw
        trace.extend(struct.pack('<BBQ', int(match[1]), int(match[2] is not None), int(match[2] or 0)))
Path('counts.json').write_text(json.dumps(dict(opens=opens, refused=refused, calls=calls)))
Path('construct.bin').write_bytes(trace)
here = Path(__file__).resolve().parent
src = (here.parents[1]/'construct.lsrk').read_text() + (here/'replay.lsrk').read_text()
Path('driver.lsrk').write_text(src)
raw = ''.join('\\x%02x' % byte for byte in trace)
Path('construct_tests.lsrk').write_text(src + (here/'private.lsrk').read_text() + f'''
pub fn test_gc_construct_trace() -> bool:
	facets no_gc, fuel
	return gc_construct_replay(b"{raw}")==0
''')
