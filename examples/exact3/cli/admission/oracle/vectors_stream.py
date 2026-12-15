from replay import lit
from vectors_fmt import words,string
import json

IDS=['check.finding','lower-termination-bound','check.warning','analyze-read-after-assign',
     'lower-control-unnamed','lower-control-image-unnamed','lower-press-not-control']

def cases(oracle):
    invalid="Use exact check web <entry> --overlays-stdin with a JSON buffer set as its only input mode."
    for raw in (oracle/'stream.jsonl').read_text().splitlines():
        kind,*v=json.loads(raw)
        if kind=='id':
            name,warn,result=v
            yield ['id',name,warn,IDS.index(result)]
        if kind=='handler':
            host,bits,_=v
            # Sequence of effects for the recorded handler invocations.
            flags=[(bits>>i)&1 for i in range(6)]
            target='a.contract' if flags[5] else 'app.contract'
            alias='alias.contract'
            if flags[0]:
                mode=3 if host=='web' and bits==1 else 0
            else:mode={4:1,8:2,12:1,2:4,18:4}.get(bits,5)
            result=words(mode)
            if mode==0:result+=string(invalid)
            elif mode>=3:result+=string(alias if flags[4] else target)
            yield ['mode',host or '',target if flags[5] else '',alias,flags,list(result)]
        if kind=='read':
            data,limit,(_,error)=v
            yield ['read',data,str(limit),error]
        if kind=='overlay':
            s,result=v
            answer=b''
            if not isinstance(result,str) or not result.startswith('Invalid Contract buffer set:'):
                root=json.loads(s)
                items=root[0] if isinstance(root,list) else root['buffers']
                answer=words(len(items))
                for item in items:
                    path,src=item if isinstance(item,list) else (item['path'],item['source'])
                    answer+=string(path)+string(src)
                if len(items)==1:
                    if isinstance(result,str):
                        op=words(0)+string(result)
                    else:
                        op=words(1)+(path if path.startswith('/') else 'editor/'+path).encode()
                    yield ['path',path,0,list(op)]
                elif isinstance(result,str) and result.startswith('Duplicate Contract'):
                    yield ['path','editor/a.contract',2,list(words(0)+string(result))]
            yield ['buffers',s,list(answer)]
    yield ['path','editor/a.contract',1,list(words(2))]

def replay(oracle):
    rows=[(oracle/'stream_vectors.lsrk').read_text()]
    indices={}
    for kind,*v in cases(oracle):
        i=indices.get(kind,0)
        indices[kind]=i+1
        if kind=='id':
            name,warn,expected=v
            test=f'xcli_check_id(id: {lit(name)}, warning: {str(warn).lower()})=={expected}'
        elif kind=='mode':
            host,target,alias,flags,result=v
            test=f'xcli_a_mode_test(host: {lit(host)}, target: {lit(target)}, alias: {lit(alias)}, flags: {lit(bytes(flags))}, expected: {lit(bytes(result))})'
        elif kind=='read':
            data,limit,error=v
            test=f'xcli_a_stream_test(s: {lit(bytes(data))}, limit: {limit}, ok: {str(error is None).lower()}, expected: {lit(error or "")})'
        elif kind=='buffers':
            s,answer=v
            test=f'xcli_a_buffers_test(s: {lit(s)}, expected: {lit(bytes(answer))})'
        elif kind=='path':
            path,reply,answer=v
            test=f'xcli_a_overlay_test(path: {lit(path)}, reply: {reply}, expected: {lit(bytes(answer))})'
        rows.append(f"""pub fn test_xcli_editor_{kind}_{i}() -> bool:
	facets fuel
	return {test}""")
    return '\n'.join(rows)+'\n'

def wasm(oracle,w):
    (w/'editor.json').write_text(json.dumps(list(cases(oracle))))
