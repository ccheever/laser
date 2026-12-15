"""Frame the Rust rows as small immutable blocks for the three K arms."""
from pathlib import Path
import collections
import json
import os

d = Path(os.environ["LANE_ROOT"]) / "scratch"
data = (d/"vectors.bin").read_bytes()
pos = 0
groups, ops, blocks = {}, collections.Counter(), []
rows = []
while pos < len(data):
    size = int.from_bytes(data[pos:pos+4], 'little')
    row = data[pos+4:pos+4+size]
    assert len(row) == size
    if row[0] == 0:
        assert rows
        groups[row[5:].decode()] = len(rows)
        blocks.extend(rows[i:i+32] for i in range(0,len(rows),32))
        rows = []
    else:
        ops[row[0]] += 1
        rows.append(data[pos:pos+4+size])
    pos += 4+size
blocks.extend(rows[i:i+32] for i in range(0,len(rows),32))
assert len(groups) == 22 and set(ops) == set(range(1,26))
with (d/"cases.lsrk").open('w') as out:
    for i,block in enumerate(blocks):
        blob = ''.join(f'\\x{b:02x}' for b in b''.join(block))
        print(f'\n@export_abi\nfn test_color_vectors_{i}() -> bool:',file=out)
        print(f'\treturn color_rows(s: b"{blob}",count: {len(block)})',file=out)
counts = dict(groups=groups, operations=ops, cases=sum(groups.values()),
              vectors=sum(ops.values()), blocks=len(blocks))
(d/'counts.json').write_text(json.dumps(counts,indent=2))
print(counts)
