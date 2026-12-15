import json
from replay import lit
from vectors_verify import word,field,argv
from vectors_why import compact,ordered

def diagnosis(d):
    value=field(d['id'])+field(d['message'])
    value+=word(d['actual'] is not None)
    if d['actual'] is not None:value+=field(d['actual'])
    if not d['fixes']:return value+word(0)
    f,=d['fixes']
    level={'none':1,'possibly-wrong':2}[f['applicability']]
    return value+word(level)+field(f['title'])+argv(f['action']['argv'])

def cases(oracle):
    for i,(inputs,steps,doc,text,findings) in enumerate(map(json.loads,(oracle/'push.jsonl').read_text().splitlines())):
        raw,left,right=inputs
        expected=word(0)
        if doc is not None:
            expected=word(6 if findings else 5)+field(compact(ordered(doc,'profile admitted published verdict')))+field(text)
        if findings:
            d,=findings
            expected+=diagnosis(d)
        last=steps[-1][0]
        expected_ops=[]
        if left and right and not (findings and findings[0]['actual'] is not None):
            expected_ops=[1,2]
            if last[4]==last[5] and last[4] in (2,3):expected_ops.append(last[4]+1)
        assert [s[-1] for s in steps[:-1]]==expected_ops,(i,steps)
        assert steps[-1][-1]==expected[0]
        for j,(info,errors,packet,op) in enumerate(steps):
            answer=word(op) if j<len(steps)-1 else expected
            yield [f'{i}_{j}',info,raw or '',left or '',right or '',*errors,packet,list(answer)]

def replay(oracle):
    parts=[(oracle/'push_vectors.lsrk').read_text()]
    for label,*values in cases(oracle):
        keys='info raw left right a b packet expected'.split()
        args=', '.join(k+': '+lit(bytes(x) if isinstance(x,list) else x) for k,x in zip(keys,values))
        parts.append(f"""pub fn test_xcli_push_{label}() -> bool:
	facets fuel
	return xcli_push_test({args})""")
    return '\n'.join(parts)+'\n'

def wasm(oracle,w):
    (w/'push.json').write_text(json.dumps(list(cases(oracle))))
