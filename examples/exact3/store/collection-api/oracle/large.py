from index import rows,s
import json,re
from collections import Counter

def literal(data):
    return 'b"'+''.join(chr(x) if 32<=x<=126 and x not in [34,92] else '\\x%02x'%x for x in data)+'"'

counts=Counter()
with (s/'expanded.lsrk').open('w') as f:
    f.write((s/'collection.lsrk').read_text())
    for i,(op,b) in enumerate(rows()):
        if op==62 or (op==61 and len(b)<8192):
            f.write(f'\npub fn test_ca_extra_{i}() -> bool:\n\treturn ca_vector_test({literal(b)})\n')
            counts[op]+=1
            continue
        if op not in [32,59,61] or not 8192<len(b)<=1048576:continue
        # Expand long byte runs inside K, in a single fixture buffer.
        runs=list(re.finditer(rb'(.)\1{255,}',b,re.S))
        if not runs:continue
        counts[op]+=1
        f.write(f'\npub fn test_ca_expanded_{i}() -> bool:\n\tvar v: FixedArray[u8, {len(b)}]=fixed_new()\n')
        p=0
        for j,m in enumerate([*runs,None]):
            q=m.start() if m else len(b)
            if q>p:
                f.write(f'\tlet data{j}={literal(b[p:q])}\n\tfor k in 0..<{q-p}: v[{p}+k]=data{j}[k]\n')
            if m:
                p=m.end()
                if b[q]!=0:f.write(f'\tfor k in {q}..<{p}: v[k]={b[q]}\n')
        f.write('\treturn ca_vector_test(v.as_slice())\n')
(s/'expanded.json').write_text(json.dumps(counts))
print('Additional vectors',dict(counts))
