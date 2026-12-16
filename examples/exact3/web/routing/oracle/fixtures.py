import json, shutil
from pathlib import Path

def collect(w,rust,run,mode):
    src=rust/'web/src'
    log=run('cargo','test','--offline','--locked','--no-run','--message-format=json','-p',
            'exact-static-web','--test','route_requests',cwd=rust)
    paths=set()
    deps={}
    for line in log.splitlines():
        r=json.loads(line)
        for f in r.get('filenames',[]):
            if f.endswith(('.rlib','.dylib','.so')):
                paths.add(str(Path(f).parent))
                name=r['target']['name']
                if name in ['exact_static_web','exact_plan','contract','serde_json','exact_location','exact_route']:
                    deps[name]=f
    assert len(deps)==6
    args=[a for d in sorted(paths) for a in ('-L',d)]
    for name,f in deps.items():args.extend(['--extern',name+'='+f])
    (w/'args').write_text('\n'.join(args)+'\n')
    code=''
    for file,a,b in [('route_requests','fn decide(','/// The launch boot'),('routes','fn is_scheme_relative','pub(crate) fn href('),('resource','pub(crate) fn quote','pub(crate) fn link_color')]:
        s=(src/(file+'.rs')).read_text()
        code+=s[s.index(a):s.index(b,s.index(a))]
    code+=Path('oracle/adapter/terms.rs').read_text().split('    fn eval(')[0]+'}\n'
    (w/'terms_ref.rs').write_text(code)
    shutil.copy('oracle/fixture.rs',w)
    run('rustc','--edition=2021',w/'fixture.rs','@'+str(w/'args'),'-o',w/'fixture')
    vectors='\n'.join(sorted(set(run(w/'fixture').splitlines())))+'\n'
    path=Path('oracle/fixture.jsonl')
    if mode=='harvest':path.write_text(vectors)
    assert vectors==path.read_text()

def tests(literal):
    def data(raw):return literal(bytes(raw).hex())
    def array(name,words):
        return [f'var {name}: FixedArray[u32,{max(1,len(words))}]=fixed_new()']+[f'{name}[{i}]={n}' for i,n in enumerate(words) if n]
    result=[]
    for i,line in enumerate(Path('oracle/fixture.jsonl').read_text().splitlines()):
        op,*v=json.loads(line)
        body=['facets no_gc, fuel']
        if op=='path':
            body.append(f'return web_routing_path({data(v[0].encode())})=={int(v[1])}')
        else:
            words,text,*rest=v
            body+=array('words',words)
            args=f'words: words.as_slice(), text: {data(text)}'
            if op=='js':
                kind,js=rest
                raw=js.encode()
                body+=[f'var dst: FixedArray[u8,{max(1,len(raw))}]=fixed_new()',
                       f'let n=web_routing_js({args}, kind: {kind}, edit dst: dst.as_mut_slice())',
                       f'return n=={len(raw)} and dst.as_slice().eq_at(0,{data(raw)})']
            else:
                name,own,value=rest
                body+=array('own',own or [])+array('held',[])+array('tags',[0]*(len(words)//4))
                body+=[f'let n=web_routing_decide({args}, name: {data(name.encode())}, fold: {int(own!=None)}, own: own.as_slice().take({len(own or [])}), held: held.as_slice().take(0), edit tags: tags.as_mut_slice())',f'return n=={value}']
        result.append(f'pub fn test_web_routing_{op}_{i}() -> bool:\n\t'+'\n\t'.join(body))
    for i,line in enumerate(Path('oracle/manifests.jsonl').read_text().splitlines()):
        row=json.loads(line)
        raw=line.encode()
        pattern=data(row['pattern'].encode())
        dest=data(row['document'].encode())
        body=['facets no_gc, fuel',f'var dst: FixedArray[u8,{len(raw)}]=fixed_new()',
              f'let n=web_routing_manifest(redirect: 0, status: 0, pattern: {pattern}, target: {dest}, mapping: b"", edit dst: dst.as_mut_slice())',
              f'return n=={len(raw)} and dst.as_slice().eq_at(0,{data(raw)})']
        result.append(f'pub fn test_web_routing_manifest_{i}() -> bool:\n\t'+'\n\t'.join(body))
    return result
