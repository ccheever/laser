import json
import struct
from replay import lit
from vectors_verify import word,field
from vectors_catalog_writer import prefix


def events(r):
    yield 0, [r['target'],r['key'],r['previous_key'] or ''], int(r['previous_key'] is not None), []
    for s in r['steps']:
        yield 1,[s['name']],int(s['status']=='reused'),[]
        for f in s['inputs']:
            yield 2,[f['file']],int(f['range'] is not None),f['range'] or []
        yield 3,[s.get('reason','')],int('reason' in s)+2*int('elapsed_ms' in s),[s.get('elapsed_ms',0)]
    if 'publication' in r:
        p=r['publication']
        yield 4,[],0,[]
        for k,v in p['selection'].items():
            yield 5,[k,v],0,[]
        flags=int('open_reused' in p)+2*int(p.get('open_reused',False))+4*int(p['reinstalled'])
        yield 6,[p['cache_key']],flags,[p['executable_bytes'],p['bundle_bytes']]
        if 'plan_replaced_in_place' in p:
            f=p['plan_replaced_in_place']
            yield 7,[f['file']],int(f['range'] is not None),f['range'] or []
        yield 8,[],1+int('live_plan_revision' in p),[p.get('live_plan_revision',0)]
    else:
        yield 8,[],0,[]


def cases(oracle):
    for row in (oracle/'records.jsonl').read_text().splitlines():
        yield row
    for kind,*args in map(json.loads,(oracle/'why.jsonl').read_text().splitlines()):
        if kind=='answer' and 'Ok' in args[1]:
            yield args[1]['Ok']


def replay(oracle):
    tests=[(oracle/'record_private.lsrk').read_text()]
    for i,doc in enumerate(cases(oracle)):
        data=b''
        for op,fields,flags,values in events(json.loads(doc)):
            data+=word(op)+word(flags)
            data+=b''.join(struct.pack('<Q',v) for v in values+[0]*(4-len(values)))
            data+=b''.join(field(x) for x in fields+['']*(3-len(fields)))
        tests.append(f'pub fn test_xcli_record_{i}() -> bool:\n\tfacets fuel\n\treturn xcli_record_trial(data: {lit(data)},expected: {lit(doc)})')
    return '\n'.join(tests)+'\n'
