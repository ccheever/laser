"""Emit private test functions only. All producer logic lives in K."""
from pathlib import Path
import json,struct,zlib,re
import providers

def lit(s):
    if isinstance(s,str): s=s.encode()
    return 'b"'+''.join('\\x%02x'%v for v in s)+'"'

def pack(words,width='I'):
    return lit(struct.pack('<'+str(len(words))+width,*words))

def test(name,body):
    return f'\n@export_abi\npub fn test_cli_runtime_cases_{name}() -> bool:\n\t'+'\n\t'.join(body)+'\n'

def preorder(roots,tree):
    # Reverse the storage order to force the walk to follow child links.
    ix={node:i for i,(node,_) in enumerate(reversed(tree))}
    def index(node): return ix.get(node,4294967295)
    links=[]
    edges=[]
    for _,children in reversed(tree):
        links.extend([len(edges),len(children)])
        edges.extend(map(index,children))
    expected=[ix[node] for node,_ in tree]
    return [f'return cli_runtime_walk(r: {pack(list(map(index,roots)))}, l: {pack(links)}, e: {pack(edges)}, want: {pack(expected)})']

def lookup(key,nodes,answer,want,*topology):
    pool=bytearray()
    rows=[]
    for node,tid,value in nodes:
        rows.append(node)
        for text in [tid,value]:
            if text is None:
                rows.extend([4294967295,0])
            else:
                data=text.encode()
                rows.extend([len(pool),len(data)])
                pool.extend(data)
    return [f'return cli_runtime_query(raw: {pack(rows)}, pool: {lit(pool)}, key: {lit(key)}, ids: {pack(answer)}, present: {str(want is not None).lower()}, text: {lit(want or "")})']

def graph(words,names,site,message):
    return [f'return cli_runtime_graph(raw: {pack(words)}, names: {lit(names)}, site: {site}, message: {lit(message)})']

def device(src,root,pool,edges,rows,cells,want):
    return [f'return cli_runtime_device(root: {root}, pool: {lit(pool)}, edges: {pack(edges)}, rows: {pack(rows)}, cells: {pack(cells,"Q")}, want: {lit(want)})']

def table(plan_size,size,digest,version,offset,document,original,expected):
    return [f'return cli_runtime_selection(table: {lit(original)}, document: {lit(document)}, expected: {lit(expected)})']

def named(key,val,names,idx,roots=True):
    raw=[]
    pool=bytearray()
    for owned,name in names:
        raw.extend([int(owned),len(pool),len(name.encode())])
        pool.extend(name.encode())
    return [f'return cli_runtime_action(raw: {pack(raw)}, pool: {lit(pool)}, key: {lit(key)}, roots: {str(roots).lower()})=={idx+1 if idx!=None else 0}']

def act(names,key,idx,args):
    return named(key,args,[(False,n) for n in names],idx,False)

def sample(width,height,font,expected):
    w,h,f=struct.unpack('<III',struct.pack('<fff',width,height,font))
    a,b,body,original=expected
    assert f==original
    return [f'return cli_runtime_viewport(width:{w},height:{h},font:{f},w:{a},h:{b},body:{body})']

def boot(url,width,height,font,actions,expected):
    return sample(width,height,font,expected)

def drain(commands):
    assert commands
    return ['return ce_drain_session_commands(true)==1']

def dispatch(view,node,kind,payload,error,pairs):
    assert error is None
    return [f'return cli_runtime_dispatch(raw: {pack(pairs)}, view: {view}, node: {node})']

def cases(trace,scene,groups):
    tests={'preorder':'','scene':'','lookup':'','cycles':'','projection':'','selection':'','engine':''}
    engine={'act':act,'dispatch':dispatch,'boot':boot,'viewport':sample,'slot':named,'derive':named,'drain':drain}
    handlers=dict(scene=scene,lookup=lookup,graph=graph,device=device,table=table,**engine)
    for i,line in enumerate(trace.splitlines()):
        name,(kind,*args)=json.loads(line)
        if kind=='lookup' and len(args)==6 and (not groups or 'preorder' in groups):
            tests['preorder']+=test(f'walk_{i}',preorder(*args[4:]))
        if kind not in handlers:continue
        fn=handlers[kind]
        group='engine' if kind in engine else dict(graph='cycles',device='projection',table='selection').get(kind,kind)
        if groups and group not in groups: continue
        tests[group]+=test(f'{kind}_{i}',fn(*args))
    return tests

def sources(trace):
    for row in trace.splitlines():
        name,(kind,*args)=json.loads(row)
        if kind in ('path','all','mapped','selection'):
            for f,value in args[0].items():
                if f.endswith('.contract'): yield value
        elif kind in ('compile','snapshot','device','invalid','lean','lean_components','lean_plain'):
            yield args[0]

def lexical(blob):
    items=[]
    p=0
    while p<len(blob):
        size=struct.unpack_from('<I',blob,p)[0]
        p+=4
        items.append(blob[p:p+size])
        p+=size
    assert p==len(blob)
    code=Path('../../syntax/oracle/replay.lsrk').read_text()
    # Size the reusable fixture scratch from actual token and source extents.
    dims=list(zip(*(struct.unpack_from('<8I',x) for x in items)))
    for old,n in [('1720',5*max(dims[4])),('1024',1+max(dims[0])),('4096',11*max(dims[5])),
                  ('140',max(140,7*max(dims[6]))),('2048',max(dims[7])+8192)]:
        code=code.replace(', '+old+']',', '+str(n)+']')
    for i,item in enumerate(items):
        code+=test('source_'+str(i),['return cs_verify_vector('+lit(item)+')']).expandtabs(2)
    return code

def harvest_lex(trace,work,run,lib,mode):
    src=Path('../../syntax/oracle/vectors.rs').read_text()
    src=src[:src.index('fn collect(')]+src[src.index('fn push('):src.index('fn main()')]
    (work/'sources.json').write_text(json.dumps(list(sources(trace))))
    src+="""
fn main(){
    let mut file=BufWriter::new(std::fs::File::create("lex.bin").unwrap());
    let cases:Vec<String>=serde_json::from_str(include_str!("sources.json")).unwrap();
    for text in cases{
        let mut bytes=Vec::new();
        record(&text,Span::point(1,1),&mut bytes);
        push_to(&mut file,&bytes);
    }
}
fn push_to(f:&mut impl Write,b:&[u8]){
    f.write_all(&(u32::try_from(b.len()).unwrap()).to_le_bytes()).unwrap();
    f.write_all(b).unwrap();
}
"""
    (work/'lex.rs').write_text(src)
    run('link_lex',['rustc','--edition=2024','lex.rs','-Ldependency=deps','--extern',
         'contract_syntax=deps/'+lib['contract_syntax'].name,'--extern','serde_json=deps/'+lib['serde_json'].name])
    run('harvest_lex',['./lex'])
    out=work/'lex.zlib' if mode=='capture' else Path('oracle/lex.zlib')
    if mode=='capture': out.write_bytes(zlib.compress((work/'lex.bin').read_bytes(),9))
    assert zlib.decompress(out.read_bytes())==(work/'lex.bin').read_bytes()
