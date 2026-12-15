import json
from replay import lit
from vectors_verify import word,field,argv
from vectors_why import compact,ordered

def cases(oracle):
    for kind,*v in map(json.loads,(oracle/'setup.jsonl').read_text().splitlines()):
        if kind=='signing':
            h,d=v
            fix,=d['fixes']
            yield [kind,h,list(field(d['message'])+field(d['lost'])+field(fix['title'])+argv(fix['action']['argv']))]
        elif kind=='setup':
            tag,check,bits,row,text=v
            data=ordered(row,'host check_only targets')
            targets=ordered(data['targets'],'web ios macos android')
            data['targets']={k:ordered(r,'ready mode remedy') for k,r in targets.items()}
            yield [kind,tag,check,bits,list(field(compact(data))+text.encode())]
        else:
            assert kind=='probe'
            mac,bits,trace=v
            flags=[mac and bits&2,mac and bits&96,bits&128,bits&4]
            answer=b''.join(word(op)+word(root)+field(path)+word(found) for op,root,path,found in trace)
            yield [kind,mac,bits,list(answer+b''.join(word(bool(b)) for b in flags))]

def replay(oracle):
    parts=[(oracle/'setup_vectors.lsrk').read_text()]
    keys={'signing':'host expected','setup':'tag check bits expected','probe':'apple bits expected'}
    def value(v):
        if isinstance(v,str):return lit(v)
        if isinstance(v,list):return lit(bytes(v))
        return str(v).lower()
    indices={}
    for kind,*v in cases(oracle):
        i=indices.get(kind,0)
        indices[kind]=i+1
        assert len(keys[kind].split())==len(v)
        arguments=', '.join(k+': '+value(x) for k,x in zip(keys[kind].split(),v))
        parts.append(f"""pub fn test_xcli_setup_{kind}_{i}() -> bool:
	facets fuel
	return xcli_s_{kind}_test({arguments})""")
    return '\n'.join(parts)+'\n'

def wasm(oracle,w):
    (w/'setup.json').write_text(json.dumps(list(cases(oracle))))
