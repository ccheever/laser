from replay import lit
import json,struct

def words(*v):
    return struct.pack('<'+'I'*len(v),*v)

def string(s):
    b=s.encode()
    return words(len(b))+b

def transfer(row):
    args,(result,text,findings,_,_,after)=row
    if result is None:
        assert findings[0]['id']=='cli.internal'
        return words(4)+string(findings[0]['message'])
    tag=0
    tail=b''
    if findings:
        d,=findings
        r=d['range']
        loc=words(r['start'],r['end'],r['line'],r['column']) if r else b''
        tail=string(d['message'])
        if d['id']=='check.finding':
            tag=5
            tail+=string(d['actual'])+words(int(bool(r)))+loc
        else:
            assert d['id']=='fmt.unformatted'
            tag=6
            f,=d['fixes']
            e,=f['action']['files']
            edit,=e['replacements']
            assert [edit['start'],edit['end']]==[r['start'],r['end']]
            tail+=loc+string(f['title'])+string(e['revision'])+string(edit['text'])
    return words(tag)+string(json.dumps(result,separators=(',',':'),ensure_ascii=False))+string(text)+tail

def cases(oracle):
    data=list(map(json.loads,(oracle/'fmt.jsonl').read_text().splitlines()))
    for args,result in data:
        v=args[-1]
        if v[0]==2 and not v[3] and not v[4] and result[0]['changed']:
            assert result[-1]==args[2]
            yield args[:-1]+[[5]+v[1:]],transfer((args,result))
        else:
            yield args,transfer((args,result))
    for i in [0,1,88,89]:
        args=data[i][0]
        v=args[-1]
        yield args[:-1]+[[0]+v[1:]],words(1)+string(args[0])
    for i in [88,92]:
        args=data[i][0]
        v=args[-1]
        yield args[:-1]+[[1]+v[1:]],words(2,v[2])
        yield args,words(3)
        args[4]='write failed'
        yield args[:-1]+[[6]+v[1:]],words(4)+string('cannot write `'+args[0]+'`: write failed')

    # Inject private formatter completions outside the parser's usual
    # output. A foreign file or absent line cannot identify a local span.
    args,result=data[57]
    assert args[-1][0]==3 and result[2][0]['range']
    yield args[:7]+[args[6],args[-1][:5]+[1]+args[-1][6:]],transfer((args,result))
    result[2][0]['range']=None
    for name,line in [('foreign.contract',1),(args[6],0),(args[6],5)]:
        yield args[:7]+[name,args[-1][:5]+[1,line]+args[-1][7:]],transfer((args,result))

def traces():
    # Pairs below describe host replies. The exact request list includes
    # the terminal return and must have no extra write, rename or unlink.
    normal=[1,2,3,4,5,6,7,0]
    def trace(steps,failed=0,counts=None,replies=None,taken=0,n=5,status=0,msg=''):
        pairs=iter(counts if counts is not None else [n])
        sizes=[next(pairs) if op==3 else 0 for op in steps]
        if replies is None:replies=[3 if op in (failed,8) and op else 0 for op in steps]
        return n,bytes(steps),bytes(replies),bytes(sizes),f'.a.exact-fmt.19.{taken}',msg,status,failed,taken
    yield trace(normal)
    yield trace([1,2,4,5,6,7,0],n=0)
    yield trace([1,2,2,3,4,5,6,7,0],replies=[0,1]+[0]*7,taken=1)
    yield trace([1,2,3,3,3,4,5,6,7,0],counts=[0,2,3],replies=[0,0,2]+[0]*7)
    yield trace([1,2,3,6,8,0],counts=[0],msg='failed to write whole buffer',status=3)
    for op in (1,2,3,4,5,7):
        steps=normal[:op]+([] if op<=2 else [8] if op==7 else [6,8])+[0]
        yield trace(steps,op,[0 if op==3 else 5],status=1)
    yield trace([1]+[2]*1000+[0],replies=[0]+[1]*1000+[0],taken=999,status=2,
                msg='every temporary name beside target is taken')
    yield trace([1]+[2]*1000+normal[2:],replies=[0]+[1]*999+[0]*7,taken=999)

def replay(oracle):
    out=[(oracle/'fmt.lsrk').read_text()]
    for i,(args,expected) in enumerate(cases(oracle)):
        vals=args[:-1]+[words(*args[-1]),expected]
        fields='target src formatted id detail display path file meta expected'.split()
        call=', '.join(f'{k}: {lit(v)}' for k,v in zip(fields,vals))
        out.append(f"""pub fn test_xcli_fmt_{i}() -> bool:
	facets fuel
	return xcli_a_test_format({call})""")
    for i,(n,steps,replies,counts,sib,msg,status,fail,taken) in enumerate(traces()):
        out.append(f"""pub fn test_xcli_atomic_{i}() -> bool:
	facets fuel
	return xcli_a_test_atomic(length: {n}, steps: {lit(steps)}, replies: {lit(replies)}, counts: {lit(counts)}, sibling: {lit(sib)}, message: {lit(msg)}, status: {status}, failure: {fail}, taken: {taken})""")
    return '\n'.join(out)+'\n'

def wasm(oracle,w):
    inputs=[[args,list(expected)] for args,expected in cases(oracle)]
    streams=[[n,list(s),list(r),list(c),sib,msg,status,f,t] for n,s,r,c,sib,msg,status,f,t in traces()]
    (w/'formatted.json').write_text(json.dumps([inputs,streams]))
