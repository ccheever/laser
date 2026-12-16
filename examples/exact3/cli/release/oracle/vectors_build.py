"""Expected requests and results come from the stock build handler."""
import json
from replay import lit
from vectors_verify import word,field,argv
from vectors_why import compact,ordered

def cases(oracle):
    rows=list(map(json.loads,open(oracle/'build.jsonl')))
    controls={}
    for tag,fact,host,raw,sign,steps,doc,text,diags in rows:
        if isinstance(doc,list) and doc[0]=='android':
            controls[tag,raw,tuple(steps[-1][0])]=doc
    for i,(tag,fact,host,raw,sign,steps,doc,text,diags) in enumerate(rows):
        for j,(info,folder,detail,op) in enumerate(steps):
            result=word(op)
            if op in (0,1,2,3,10,14):
                d,=diags
                result+=field(d['id'])+field(d['message'])
                if op in (1,3):result+=field(d['actual'])
                if op in (2,10,14):result+=field(d['lost'])
                if op==2:result+=field(d['expected'])
                if op==3:
                    f,=d['fixes']
                    result+=field(f['title'])+argv(f['action']['argv'])
            elif op==4:
                result+=word(steps[j+1][2].startswith('true '))
            elif op in (5,6,8):
                answer=doc if op!=8 else controls[tag,raw,tuple(info)]
                result+=field(answer[1])+word(answer[2])
                if op==6:result+=word(answer[3])+field(answer[4] or '')
                if op==8:result+=field(compact(answer[3]))
            elif op in (9,12):
                order='target release '
                if doc['target']=='web':order+='flavor sdk '
                order+='profile build_mode permits_native_code_ota privacy_manifest symbol_archive'
                if doc['target']=='web':order+=' bundle'
                result+=field(compact(ordered(doc,order)))+text.encode()
            elif op==11:
                result+=field(folder if info[8] else '.exact/build/web')
            else:assert op in (7,13)
            fields=[tag,host or '',raw or '',sign or '',folder,detail]
            yield i,j,[*(s.encode() for s in fields),bytes(info),result]

def replay(oracle):
    parts=[(oracle/'build_vectors.lsrk').read_text()]
    for i,j,row in cases(oracle):
        args=', '.join(k+': '+lit(b) for k,b in zip('tag host raw identity dir detail status expected'.split(),row))
        parts.append(f'pub fn test_xcli_build_{i}_{j}() -> bool:\n\tfacets fuel\n\treturn xcli_build_test({args})')
    return '\n'.join(parts)+'\n'

def wasm(oracle,w):
    (w/'build.json').write_text(json.dumps([row for _,_,row in cases(oracle)],default=list))
