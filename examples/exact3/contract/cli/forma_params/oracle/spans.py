from extra import Packet
none=4294967295

def pair(x):return (x&none,x>>32)

def tests(oracle,literal):
    body="""
@export_abi
pub fn test_cli_fp_paths() -> bool:
	var dst: FixedArray[u8,64]=fixed_new()
	if not cli_relative_files(key: b"file",string: true): return false
	if cli_relative_files(key: b"file",string: false): return false
	if cli_relative_files(key: b"file2",string: true): return false
	if cli_relative_files(key: b"File",string: true): return false
"""
    styles=[]
    for line in (oracle/'spans.tsv').read_text().splitlines():
        kind,*xs=line.split('\t')
        assert xs[-1].startswith("=")
        xs[-1]=xs[-1][1:]
        if kind=='style':
            styles.append((int(xs[0]),[int(i) for i in xs[1].split(',') if i]))
            continue
        mode,name,package,expected=xs
        for i in range(3 if mode=='0' else 1):
            p=Packet(3)
            ids=[none]*3
            if mode=='1':ids[:2]=[p.string(package),p.string(name)]
            else:
                for j in range(i,3):ids[j]=p.string(name if j==i else 'wrong')
            n=len(expected)
            call=f'cli_shown(b: {literal(p.finish(*ids))},mode: {mode},edit dst: dst.as_mut_slice()'
            body+=f'\tif {call}.take_mut({n}))!={n}: return false\n'
            body+=f'\tif not dst.as_slice().eq_at(0,{literal(expected.encode())}): return false\n'
            if n:body+=f'\tif {call}.take_mut({n-1}))!=-1: return false\n'
    for m,y in [(0,-4),(1,-4),(3,-2)]:
        body+=f'\tif cli_shown(b: {literal(bytes([255])*12)},mode: {m},edit dst: dst.as_mut_slice())!={y}: return false\n'
    body+="""
	return true

@export_abi
pub fn test_cli_fp_motion_spans() -> bool:
	var dst: FixedArray[u32,10]=fixed_new()
"""
    p=Packet(2)
    paths=p.strings(['first','a','third'])
    row=p.string('transition_delay')
    def bind(name,attr='transition-delay',file='a',line=900,col=4):
        def opt(x):return p.string(x) if x!=None else none
        return p.row(opt(name),opt(attr),opt(file),*pair(line),*pair(col))
    def node(file,line,col,bs):
        return p.row(p.string(file) if file else none,*pair(line),*pair(col),p.ids(bs))
    nodes=[]
    for f,l,c,a in [('a',900,4,'transition-delay'),('b',900,1,'transition-delay'),
                    ('a',901,3,'transition-delay'),('a',900,1,'transition-ease'),
                    ('a',900,4294967297,'transition-delay'),('a',900,4,'transition-delay')]:
        v=bind(None,a,f,l,c)
        nodes.append(node(None,0,0,[v,v]))
    nodes+= [node('src',10,25,[bind(n,None)]) for n in ['transition_ease','transition','transitions','transit',None]]
    nodes+= [node('src',10,26,[bind('transition',None)]),node('src',11,25,[bind('transition',None)]),
             node('other',10,25,[bind('transition',None)]),node('src',10,25,[bind(None,'transition_delay'),bind('transition_delay',None)])]
    held=[p.row(p.string(f),100,5,12,p.string('src'),10,k) for f,k in [('a',26),('b',26),('first',25),('first',26)]]
    b=p.finish(p.ids(held),p.ids(nodes))
    names=Packet(1)
    a=names.string('transition')
    c=names.string('transition_delay')
    body+=f'\tif not cli_fp_family(b: {literal(names.finish(0))},a: {a},c: {c}): return false\n'
    body+=f'\tlet b={literal(b)}\n'
    for r,line,col,expected in [(row,900,c,y) for c,y in styles]+[(none,900,5,[]),(row,101,5,[]),(row,100,4,[]),(row,100,12,[]),(row,100,5,[6,7,14]),(row,100,11,[6,7,14])]:
        n=len(expected)
        call=f'cli_motion_instances(b:,paths: {paths},row: {r},line: {line},col: {col},edit dst: dst.as_mut_slice()'
        body+=f'\tif {call}.take_mut({n}))!={n}: return false\n'
        for k,y in enumerate(expected):body+=f'\tif dst[{k}]!={y}: return false\n'
        if n:body+=f'\tif {call}.take_mut({n-1}))!=-1: return false\n'
    return body+'\treturn true\n'
