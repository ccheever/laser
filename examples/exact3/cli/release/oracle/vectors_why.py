import json
from replay import lit
from vectors_verify import word,field

def compact(v):return json.dumps(v,separators=(',',':'),ensure_ascii=False)
def ordered(row,names):
    keys=names.split()
    assert set(row)==set(keys)
    return {key:row[key] for key in keys}

def cases(oracle):
    for kind,*v in map(json.loads,(oracle/'why.jsonl').read_text().splitlines()):
        if kind=='revision':
            root,source,data,err,reads,result=v
            args=[root or [],source or '',root is not None,source is not None]
            phase=0
            if reads:
                assert reads==1
                yield [kind,*args,[],0,list(word(3))]
                phase=2 if err else 1
            k,=result
            yield [kind,*args,data,phase,list(word(1 if k=='Ok' else 2)+result[k].encode())]
        if kind=='route':
            s,h,p,route=v
            yield [kind,s,h,p,list(b''.join(map(field,route)) if route else b'')]
        if kind=='answer':
            subject,reply,value,text,findings=v
            if 'Ok' in reply:
                raw=reply['Ok']
                assert value==dict(subject=subject,why=dict(build=json.loads(raw)),text=text) and not findings
                doc='{"subject":'+compact(subject)+',"why":{"build":'+raw+'},"text":'+compact(text)+'}'
                yield [kind,subject,raw,True,list(field(text)+doc.encode())]
            else:
                d,=findings
                d=ordered(d,'id class severity message range lost expected actual related host_fact fixes doc consequences')
                fix,=d['fixes']
                fix=ordered(fix,'title applicability action')
                fix['action']=ordered(fix['action'],'kind argv')
                d['fixes']=[fix]
                yield [kind,subject,reply['Err'],False,list(compact(d).encode())]

def replay(oracle):
    parts=[(oracle/'why_vectors.lsrk').read_text()]
    keys={'revision':'root source installed compiled data reply expected','route':'subject host property expected','answer':'subject answer ok expected'}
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
        parts.append(f"""pub fn test_xcli_why_{kind}_{i}() -> bool:
	facets fuel
	return xcli_w_{kind}_test({arguments})""")
    return '\n'.join(parts)+'\n'

def wasm(oracle,w):
    (w/'why.json').write_text(json.dumps(list(cases(oracle))))
