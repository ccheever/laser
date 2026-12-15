import json,struct
from replay import lit

def word(n):return struct.pack('<I',n)
def field(s):
    b=s.encode()
    return word(len(b))+b
def argv(v):return word(len(v))+b''.join(map(field,v))

def cases(oracle):
    for kind,source,expected in map(json.loads,(oracle/'verify.jsonl').read_text().splitlines()):
        if kind=='argv':
            yield ['argv',source,list(argv(expected) if expected else b'')]
            continue
        raw=b''
        # Only the mixed document emits more than one group. It
        # repeats the same five-input witness twice and once more
        # under properties. No other fixture joins multiple witnesses.
        groups=[expected] if expected else []
        if isinstance(source,dict) and 'claims' in source and 'properties' in source:
            assert len(expected)==15 and expected[:5]==expected[5:10]==expected[10:]
            groups=[expected[:5]]*3
        for group in groups:
            why=group[0]['why']
            assert all(row['why']==why and row['applicability']=='none' for row in group)
            raw+=field(why)+word(len(group))+b''.join(argv(row['argv']) for row in group)
        doc=json.dumps(source,ensure_ascii=False,separators=(',',':'))
        yield ['replays',doc,list(raw)]

def replay(oracle):
    parts=[(oracle/'verify_vectors.lsrk').read_text()]
    indices={}
    for kind,s,expected in cases(oracle):
        i=indices.get(kind,0)
        indices[kind]=i+1
        parts.append(f"""pub fn test_xcli_verify_{kind}_{i}() -> bool:
	facets fuel
	return xcli_v_{kind}_test(s: {lit(s)},expected: {lit(bytes(expected))})""")
    return '\n'.join(parts)+'\n'

def wasm(oracle,w):
    (w/'verify.json').write_text(json.dumps(list(cases(oracle))))
