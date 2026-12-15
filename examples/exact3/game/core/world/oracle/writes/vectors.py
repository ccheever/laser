from collections import Counter
import json
from pathlib import Path
from struct import pack

here = Path(__file__).resolve().parent
trace = bytearray()
counts = Counter()
for line in Path('writes.txt').read_text().splitlines():
    row = list(map(int, line.split()))
    assert len(row) == 11
    if row[0] == 1:
        counts['early' if row[7] else 'replace'] += 1
    elif row[0] == 2:
        counts['clone' if row[7] else 'repeat' if row[1] else 'unique'] += 1
    else:
        assert row[0] == 3
        counts['marked'] += 1
    trace += pack('<11Q', *row)
print(counts)
assert all(counts[k] for k in ['early', 'replace', 'clone', 'repeat', 'unique'])
Path('writes-counts.json').write_text(json.dumps(counts, sort_keys=True))
Path('writes.bin').write_bytes(trace)
driver = (here.parents[1]/'writes.lsrk').read_text() + (here/'replay.lsrk').read_text()
Path('writes_driver.lsrk').write_text(driver)
encoded = ''.join('\\x%02x' % b for b in trace)
Path('writes_test.lsrk').write_text(driver + (here/'tests.lsrk').read_text() + f'''
pub fn test_gc_write_events() -> bool:
	facets no_gc, fuel
	return gc_resource_write_replay(b"{encoded}")==0
''')
