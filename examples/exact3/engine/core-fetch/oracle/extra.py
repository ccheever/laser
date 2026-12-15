"""Generate K assertions from Rust results at the other ABI entries."""
from fixtures import verify
from replay import work, Path, cases, blob, json, re

def lit(s):
    return blob(s.encode())

def test(name,body):
    return f'\n@export_abi\npub fn test_fetch_{name}() -> bool:\n\t'+'\n\t'.join(body)+'\n'

def array(name,n,ty='u8'):
    return f'var {name}: FixedArray[{ty},{max(n,1)}]=fixed_new()'

def words(name,data):
    return [array(name,len(data),'u32')]+[f'{name}[{i}]={x}' for i,x in enumerate(data) if x]

def matches(var,start,length,value):
    return f'{length}=={len(value.encode())} and {var}.as_slice().eq_at({start},{lit(value)})'

def generate():
    other=''
    diagnostics=''
    for i,(_,m,s,w,b,e) in enumerate(cases()):
        x=m['extra'] or {}
        if x.get('message') and x['report']:
            maximum=1 if 'List' in x['left'] else 0
            msg=x['message']
            offset=5 if 'offline' in msg or 'not JSON' in msg else 1
            tag=2 if offset==5 else 1
            diagnostics+=test(f'diagnostic_{i}',[array('output',256),
                f'let n=fetch_failure(spec: b"", name: b"Page", source: b"read", path: b"/data", body: {blob(s)}, ty: 0, graphql: true, page: true, maximum: {maximum}, edit dst: output.as_mut_slice())',
                f'return output[0]=={tag} and '+matches('output',offset,f'n-{offset}',msg)])
        if 'link' not in x: continue
        if x['cursor']:
            if x.get('next'):
                token,url=x['next']
                other+=test(f'cursor_{i}',[array('output',len(url.encode())+16),
                    f'let n=fetch_cursor(base: {lit(x["first"])}, key: {lit(x["cursor"][1])}, token: {lit(token)}, edit dst: output.as_mut_slice())',
                    'return '+matches('output',0,'n',url)])
            continue
        data=b''
        spans=[]
        for pair in x['headers']:
            for part in pair:
                spans.extend([len(data),len(part.encode())])
                data+=part.encode()
        checks=[f't[0]=={x["link"][0]}',f't[1]=={x["link"][1]}']
        code=0
        if x.get('next'):
            code=6
            checks.append(matches('output',0,'t[2]',x['next'][1]))
        if 'error' in x:
            why=x['error']
            names=['MalformedLink','MultipleNextLinks','FragmentNext','CrossOriginNext','InvalidRequestUrl']
            code=next(j for j,name in enumerate(names,1) if name in why)
            if code==4:
                a,z=re.findall('"([^"]+)"',why)[:2]
                checks.extend([matches('buf',0,'t[2]',a),matches('output',0,'t[3]',z)])
        # K asks for 32 bytes per host byte before an IDNA or percent-encoded host.
        refs=[u.encode() for u in (x['first'],x['current'])]+re.findall(rb'<([^>]*)>',data)+re.findall(rb'anchor="([^"]*)"',data)
        widest=max(map(len,refs))
        room=max(len(data)+256,33*widest+len(x['current'].encode())+128)
        body=words('spans',spans)+[array('t',4,'u32')]+[array(k,room) for k in ('clean','normalized','buf','base','output')]
        body+=[f'let code=fetch_link(first: {lit(x["first"])}, current: {lit(x["current"])}, data: {blob(data)}, spans: spans.as_slice(), repeat: false, edit buf: buf.as_mut_slice(), edit base: base.as_mut_slice(), edit clean: clean.as_mut_slice(), edit normalized: normalized.as_mut_slice(), edit dst: output.as_mut_slice(), edit t: t.as_mut_slice())',
               f'return code=={code} and '+' and '.join(checks)]
        other+=test(f'link_{i}',body)
    path=Path('oracle/requests.jsonl')
    path=verify(path,(work/'requests.jsonl').read_bytes())
    for i,line in enumerate(path.read_text().splitlines()):
        x=json.loads(line)
        r=x['result']
        body=words('w',x['words'])+[array('output',512),array('tmp',512),array('t',32,'u32'),array('order',64,'u32'),
            f'let code=fetch_request(w: w.as_slice(), b: {lit(x["text"])}, edit dst: output.as_mut_slice(), edit tmp: tmp.as_mut_slice(), edit order: order.as_mut_slice(), edit t: t.as_mut_slice())']
        if 'error' in r:
            checks=['code>1',matches('output',0,'t[0]',r['error'])]
        else:
            checks=['code==0',matches('output',0,'t[0]',r['url']),f't[5]=={len(r["headers"])}',matches('output','t[1]','t[2]-t[1]',r['body'])]
            for j,text in enumerate(v for h in r['headers'] for v in h):
                checks.append(matches('output',f't[{10+j*2}]',f't[{11+j*2}]',text))
        other+=test(f'request_{i}',body+['return '+' and '.join(checks)])
    path=Path('oracle/failures.jsonl')
    path=verify(path,(work/'failures.jsonl').read_bytes())
    for i,line in enumerate(path.read_text().splitlines()):
        x=json.loads(line)
        check='n>0 and output[0]==0'
        if x['message']!='it failed':
            tag=1 if x['code']=='shape' else 2
            prefix=bytes([tag])+(bytes(4) if tag==2 else b'')
            data=prefix+x['message'].encode()
            check=f'n=={len(data)} and output.as_slice().eq_at(0,{blob(data)})'
        diagnostics+=test(f'failure_{i}',[array('output',256),
            f'let n=fetch_failure(spec: {blob(bytes([3]))}, name: {lit(x["name"])}, source: b"load", path: b"", body: {lit(x["body"])}, ty: 0, graphql: false, page: false, maximum: 0, edit dst: output.as_mut_slice())',
            'return '+check])
    return other,diagnostics

if __name__=='__main__':
    from join import joined
    other,diag=generate()
    (work/'other.lsrk').write_text(joined()+other)
    (work/'messages.lsrk').write_text((work/'diagnose.lsrk').read_text()+diag)
    print(other.count('@export_abi'),diag.count('@export_abi'))
