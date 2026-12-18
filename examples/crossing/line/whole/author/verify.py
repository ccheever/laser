"""Read-only comparisons of inspected words, linked extents and renamed operands."""
import json
from pathlib import Path
import struct

image = Path('target').read_bytes()
def load(name):
    report = json.loads(Path(name + '.json').read_text())
    assert len(report['words']) == len(report['rows'])
    assert set(report['clobbers']) == {r for row in report['rows'] for r in row['writes']}
    return report

fit, hit, alt = map(load, ['fit', 'hit', 'fit-registers'])
for report, start, end in [(fit, 0x1000, 0x1200), (hit, 0x1200, 0x141c)]:
    assert report['linked']['file_offset'] == start
    assert int(report['linked']['address'],16) == 0x100000000 + start
    serialized = b''.join(struct.pack('<I',w) for w in report['words'])
    assert serialized == image[start:end]
    print(report['symbol'],len(serialized),'bytes match, clobbers exact')
assert [i for i,r in enumerate(fit['rows']) if r['instruction']=='nop'] == [*range(17,24),127]
assert hit['rows'][17]['edges'] == list(range(18,87,4))
assert len(fit['words']) == len(alt['words'])
assert [i for i,(a,b) in enumerate(zip(fit['words'],alt['words'])) if a!=b] == [68,69,70,71]
def rename(rows):
    return json.loads(json.dumps(rows).replace('v28','v18').replace('v29','v19'))
assert not {'v18','v19'}.intersection(fit['clobbers'])
assert rename(fit['rows']) == alt['rows']
assert rename(fit['clobbers']) == alt['clobbers']
print('register change affects words 68 through 71 only, all rows match modulo the rename')
