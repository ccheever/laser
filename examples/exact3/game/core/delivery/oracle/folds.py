"""Replay unique (previous digest, tag, canonical row) vectors through all arms."""
import hashlib
import json
import os
from pathlib import Path
import re
import struct
import subprocess

here = Path(__file__).resolve().parent
result = {}
unique = {}
for path in sorted(Path('stock-trace').iterdir()):
    data = path.read_bytes()
    pos = 0
    counts = [0] * 5
    while pos < len(data):
        tag, before, digest, steps, size = struct.unpack_from('<BQQQI', data, pos)
        end = pos + 29 + size
        counts[tag] += 1
        if tag in (1, 2):
            key = tag, before, data[pos + 29:end]
            assert unique.setdefault(key, data[pos:end])[9:17] == data[pos + 9:pos + 17]
        pos = end
    assert pos == len(data) and counts[3] == counts[4]
    result[path.name] = dict(sha256=hashlib.sha256(data).hexdigest(),
                             messages=counts[1], cues=counts[2], takes=counts[3])
# Garden has no outbox, and this capability fails before the first tick.
cases = re.findall(r'^test ((?:cues|hash)::\S+) \.\.\. ok$', Path('stock.log').read_text(), re.M)
expected = {name.replace('::', '_') for name in cases
            if name != 'hash::seeded_a_capability_that_saves_something_is_refused'}
assert expected and set(result) == expected, set(result) ^ expected
print(len(unique), 'unique folds', flush=True)
Path('folds.bin').write_bytes(b''.join(unique.values()))
common = (here.parents[1] / 'vendor/game/data')
source = ''.join((common / name).read_text() for name in ['text.lsrk', 'digest.lsrk'])
state = (here.parent / 'state.lsrk').read_text()
source += state[state.index('fn gc_delivery_fold'):state.index('@export_abi\npub fn gc_outbox_message')]
source += (here / 'folds.lsrk').read_text()
esc = [f'\\x{x:02x}' for x in range(256)]
records = list(unique.values())
tests = 0
for start in range(0, len(records), 9000):
    text = source
    for at in range(start, min(start + 9000, len(records)), 750):
        data = b''.join(records[at:at+750])
        blob = ''.join(map(esc.__getitem__, data))
        text += (f'pub fn test_gc_delivery_fold_{at}() -> bool:\n'
                 f'\treturn gc_delivery_folds(b"{blob}")\n')
        tests += 1
    path = Path(f'fold{start}.lsrk')
    path.write_text(text)
    subprocess.run([os.environ['LASER'], 'test', path.name, '--target=native64'], check=True)
    path.unlink()
Path('fixtures.json').write_text(json.dumps(dict(traces=result, unique_folds=len(unique), tests=tests)))
