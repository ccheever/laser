"""Re-encode the declaration segment of each successful Rust collection call."""
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import re
import projections

src = Path(__file__).resolve().parents[1]
release = Path(os.environ['CARGO_TARGET_DIR'])/'release/build/exact-plan'
generated = {p.read_text() for p in release.glob('*/out/collection.rs')}
assert len(generated)==1
names = ['DIGEST','ORIGIN_ORDER_DIGEST','SERVED_DIGEST','SERVED_EXTENDED_DIGEST']
kinds = {}
for k,v in re.findall(r'pub const (\w+): u64 = (0x\w+);',generated.pop()):
    if k in names:
        kinds[int(v,16).to_bytes(8,'little')] = names.index(k)
assert len(kinds)==4
Path('projections.json').write_text(json.dumps(projections.verify(kinds),indent=2)+'\n')
blocks = Counter()
for group in ('collection','served_extended','collection_add_id','collection_allocation'):
    for path in sorted((Path('format-inputs')/group).glob('*.bin')):
        data = path.read_bytes()
        pos = 0
        while pos<len(data):
            mode = data[pos]
            pos += 17
            fields = []
            for _ in range(3):
                n = int.from_bytes(data[pos:pos+4],'little')
                pos += 4
                fields.append(data[pos:pos+n])
                pos += n
            assert pos<=len(data)
            if mode not in (7,8,9,10) or fields[2]:
                continue
            wire = fields[1] if mode==10 else fields[0]
            kind = kinds[wire[4:12]]
            n = int.from_bytes(wire[12:16],'little')
            assert 0<n<=len(wire)-20
            blocks[kind,wire[16:16+n]] += 1
sources = ['vendor/base/text','types','reader','writer','envelopes/fields','oracle/collection_blocks']
digest = hashlib.sha256()
counts = Counter()
source='\n'.join((src/(s+'.lsrk')).read_text() for s in sources)
Path('blocks.lsrk').write_text(source)
with Path('declarations.lsrk').open('w') as f, Path('blocks.bin').open('wb') as stream:
    print(source,file=f)
    for i,((kind,data),count) in enumerate(sorted(blocks.items())):
        record=bytes([kind])+count.to_bytes(4,'little')+len(data).to_bytes(4,'little')+data
        digest.update(record)
        stream.write(record)
        counts[names[kind]] += count
        literal = ''.join(f'\\x{b:02x}' for b in data)
        print(f'''pub fn test_plan_env_block_{i}() -> bool:
	facets no_gc, fuel
	return plan_env_blocks(data: b"{literal}", kind: {kind}, count: {count})''',file=f)
print(json.dumps(dict(distinct=len(blocks),total=sum(counts.values()),counts=counts,sha256=digest.hexdigest())))
