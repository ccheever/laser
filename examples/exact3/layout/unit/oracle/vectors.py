"""Coalesce identical pure calls. Keep all columns, answers, orders and diagnostics."""
from pathlib import Path
import os, struct, json
d=Path(os.environ["OUT_DIR"])
data=(d/"arithmetic.bin").read_bytes()
rows={}
p=0
while p<len(data):
    op,n=struct.unpack_from("<BI",data,p)
    end=p+5+8*n
    assert end<=len(data) and 1<=op<=24
    key=data[p:end]
    rows[key]=rows.get(key,0)+1
    p=end
assert set(x[0] for x in rows)==set(range(1,25))
blocks=[bytearray()]
for row in rows:
    if len(blocks[-1])+len(row)>60000: blocks.append(bytearray())
    blocks[-1].extend(row)
with (d/"vectors.lsrk").open("w") as f:
    for j,b in enumerate(blocks):
        f.write(f'fn test_lu_vector_{j}() -> bool:\n\tfacets no_gc, fuel\n\treturn lu_replay(b"')
        f.write(''.join('\\x%02x'%x for x in b))
        f.write('")\n')
    a,b,total,ok,far,count=(d/"seed.txt").read_text().split()
    f.write(f'''fn test_lu_seed_vector() -> bool:
	let first=LuStored(width: f32_from_bits({a}))
	let second=LuStored(width: f32_from_bits({b}))
	let total=f64_to_i32_sat(f32_to_f64(first.width+second.width))
	let gaps=lu_gaps(gap: f32_to_f64(f32_from_bits({far})),count: 2)
	return total=={total} and lu_inferred(first)=={ok} and gaps=={count}
''')
print(json.dumps(dict(calls=sum(rows.values()),distinct=len(rows),blocks=len(blocks),seed=1)))

# Commit the independent review cases as a small Rust-free K smoke test.
edges=(d/"edges.bin").read_bytes()
with (d/"edges.lsrk").open("w") as f:
    f.write('// Generated from review_edges in oracle/record.rs by oracle/vectors.py.\n')
    f.write('fn test_lu_review_edges() -> bool:\n\tfacets no_gc, fuel\n\treturn lu_replay(b"')
    f.write(''.join('\\x%02x'%x for x in edges))
    f.write('")\n')
