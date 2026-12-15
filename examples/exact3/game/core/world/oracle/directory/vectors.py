from collections import Counter
import json
from pathlib import Path
from struct import pack

here = Path(__file__).resolve().parent
trace = bytearray()
counts = Counter()
for line in Path('directory.txt').read_text().splitlines():
    kind, a, b, n, m, x, y, *words = map(int, line.split())
    assert n+m == len(words) <= 64
    if kind == 1:
        counts['binding'] += 1
        counts['content'] += x
        counts['paged'] += y != 0xffffffff
    else:
        assert kind == 2 and m == 0 and n%2 == 0
        counts['lookup'] += 1
    trace += pack('<7Q', kind, a, b, n, m, x, y)
    for v in words:
        trace += pack('<Q', v)
print(counts)
Path('directory-counts.json').write_text(json.dumps(counts, sort_keys=True))
Path('directory.bin').write_bytes(trace)
root = here.parents[1]
driver = ''.join(p.read_text() for p in [
    root/'vendor/game/store/base/listed_slot.lsrk', root/'directory.lsrk', here/'replay.lsrk'])
Path('directory_driver.lsrk').write_text(driver)
encoded = ''.join('\\x%02x' % b for b in trace)
Path('directory_test.lsrk').write_text(driver + (here/'tests.lsrk').read_text() + f'''
pub fn test_gc_directory_trace() -> bool:
	facets no_gc, fuel
	return gc_resource_directory_replay(b"{encoded}")==0
''')
