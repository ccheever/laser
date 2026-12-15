import json
from replay import lit
from vectors_verify import word,field
from vectors_why import compact,ordered

def cases(oracle):
    with (oracle/'symbols.jsonl').open() as f:
        for i,(target,archive,steps,traces,doc,text,errors) in enumerate(map(json.loads,f)):
            if errors:
                diagnostic,=errors
                answer=word(0)+field(diagnostic['id'])+field(diagnostic['message'])
            else:
                result=ordered(doc,'release_id summary frames')
                result['frames']=[ordered(row,'file line column symbol') for row in doc['frames']]
                answer=word(3)+field(compact(result))+text.encode()
            plan=[0]
            if target is not None and archive is not None:
                plan=[1,2] if traces else [1,0] if steps[-1][0]==1 else [1,2,0]
            assert [s[2] for s in steps]==plan
            for j,(phase,error,op) in enumerate(steps):
                yield ['read',f'{i}_{j}',target or '',archive or '',error,target is not None,
                       archive is not None,phase,list(word(op) if op else answer)]
            for j,(*args,op) in enumerate(traces):
                info,ids,_,_,_,bundle,binary,want_b,want_bin,keys,places=args
                kind=info[0]
                wanted=0 if bundle!=want_b or binary!=want_bin or kind==4 else kind+1
                assert info[4]==(wanted if j else 0)
                assert op==(10+wanted if wanted and not j else answer[0])
                assert (j==len(traces)-1)==(op in [0,3])
                yield ['lookup',f'{i}_{j}',*args,list(word(op) if op>3 else answer)]

def replay(oracle):
    parts=[(oracle/'symbol_vectors.lsrk').read_text()]
    for kind,label,*args in cases(oracle):
        if kind=='read':
            names='fault symbols error target archive phase expected'
        else:
            names='info ids number release code bundle binary want_bundle want_binary keys places expected'
        def encode(k,x):
            if k in ('info','ids'):return lit(b''.join(map(word,x)))
            if k in ('number','phase','target','archive'):return str(x).lower()
            return lit(bytes(x) if isinstance(x,list) else x)
        params=', '.join(k+': '+encode(k,v) for k,v in zip(names.split(),args))
        parts.append(f"""pub fn test_xcli_symbol_{kind}_{label}() -> bool:
	facets fuel
	return xcli_symbol_{kind}_test({params})""")
    return '\n'.join(parts)+'\n'

def wasm(oracle,w):
    (w/'symbols.json').write_text(json.dumps(list(cases(oracle))))
