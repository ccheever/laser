from index import rows,s
import json
from collections import Counter

def literal(data):
    return 'b"'+''.join(chr(x) if 32<=x<=126 and x not in [34,92] else '\\x%02x'%x for x in data)+'"'

counts=Counter()
with (s/'lexemes.lsrk').open('w') as f:
    f.write((s/'collection.lsrk').read_text())
    for i,(op,b) in enumerate(rows()):
        if op==32 and 1048576<len(b)<1100000:
            f.write(f'\npub fn test_ca_lexeme_{i}() -> bool:\n\treturn ca_vector_test({literal(b)})\n')
            counts[op]+=1
(s/'lexemes.json').write_text(json.dumps(counts))
print('Long lexemes',dict(counts))
