from collections import Counter
import json
from pathlib import Path

here = Path(__file__).resolve().parent
trace = bytearray()
counts = Counter()
ids = {}
def token(name):
    return ids.setdefault(name, len(ids))

reasons = iter(Path('capability_reasons.txt').read_text().splitlines())
for row in Path('capabilities.txt').read_text().splitlines():
    registration, target, write, found, *calls = row.split()
    entries = [] if registration == '-' else registration.split(',')
    counts['searches'] += 1
    counts['refused'] += int(found == '0')
    trace.extend([len(entries), token(target), int(write), int(found), len(calls)])
    trace.extend(map(token, entries))
    for call in calls:
        counts[call[0]] += 1
        trace.extend([token(call[1:]), int(call[0]=='w')])
    if found == '0':
        name, reason = next(reasons).split('\t')
        assert name == 'lookup::'+target
        for field in (name, reason):
            data = field.encode()
            trace.append(len(data))
            trace.extend(data)
assert next(reasons, None) is None
print(counts)
Path('counts.json').write_text(json.dumps(counts, sort_keys=True))
Path('capabilities.bin').write_bytes(trace)
driver = (here.parents[2]/'vendor/game/data/text.lsrk').read_text() + (here.parents[1]/'capabilities.lsrk').read_text() + (here/'replay.lsrk').read_text()
Path('capabilities_driver.lsrk').write_text(driver)
encoded = ''.join('\\x%02x' % byte for byte in trace)
Path('capabilities_test.lsrk').write_text(driver + (here/'tests.lsrk').read_text() + f'''
pub fn test_gc_capabilities_trace() -> bool:
	facets no_gc, fuel
	return gc_capabilities_replay(b"{encoded}")==0
''')
