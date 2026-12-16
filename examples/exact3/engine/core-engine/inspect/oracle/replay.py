from pathlib import Path

def literal(s):
    if isinstance(s,str):
        s=s.encode()
    return 'b"'+''.join('\\x%02x'%x for x in s)+'"'

def tests():
    text=Path("oracle/private.lsrk").read_text()
    for i,line in enumerate(Path("oracle/vectors.tsv").read_text().splitlines()):
        kind,*args=line.split('\t')
        text+=f'\n@export_abi\npub fn test_ce_inspect_{kind}_{i}() -> bool:\n'
        if kind=="place":
            file,row,col,expected=args
            size=len(expected.encode())
            text+=f"""	var dst: FixedArray[u8,{size}]=fixed_new()
	let n=ce_place_fmt(file:{literal(file)},line:{row},col:{col},edit dst:dst.as_mut_slice())
	return n=={size} and dst.as_slice().eq_at(0,{literal(expected)})
"""
        elif kind=="image": text+=image(args,i)
        else:
            raise ValueError(kind)
    return text+parse_tests()+Path('oracle/runtime.lsrk').read_text()+Path('oracle/publication.lsrk').read_text()+Path('oracle/selection.lsrk').read_text()+Path('oracle/compile.lsrk').read_text()+Path('oracle/ledger.lsrk').read_text()+Path('oracle/catalog.lsrk').read_text()+Path('oracle/walk.lsrk').read_text()+''.join(Path('oracle',name+'.lsrk').read_text() for name in ('loans','styles','subjects'))

def image(args,i):
    data,plan,hexdata,items,size,violations,opaque=args
    names='seeds width height font url posture cols rows separating present keyboard rooted back opened session work generation turn native acked flight stamp queue intents messages'.split()
    values=data.split(' ')
    assert len(names)==len(values)
    events={'':0,'Host.flight':1,'Ledger.queue':2,'Host.flight,Ledger.queue':513}[violations]
    events+= {'':0,'CoreEngine.native':196608}[opaque]
    for j in (4,14):
        values[j]=literal(bytes.fromhex(values[j]))
    args=', '.join(f'{k}:{v}' for k,v in zip(names,values))
    op=f'ce_canonical({args}, edit dst:dst.as_mut_slice(), edit result:r.as_mut_slice())'
    text=f"""	var dst: FixedArray[u8,{size}]=fixed_new()
	var r: FixedArray[u64,3]=fixed_new()
	if ce_inspect_plan_options(seeds:{values[0]},opened:{values[13]})!={plan}: return false
	if {op}!=0: return false
	if r[0]!={size} or r[1]!={items} or r[2]!={events}: return false
	return dst.as_slice().eq_at(0,{literal(bytes.fromhex(hexdata))})
"""
    if i==20:
        text+="\n@export_abi\npub fn test_ce_inspect_canonical_refuse() -> bool:\n"
        text+=f'\tvar dst: FixedArray[u8,{size}]=fixed_new()\n\tvar r: FixedArray[u64,3]=fixed_new()\n\tdst[0]=99\n'
        for a,b,status in [('dst.as_mut_slice()',f'dst.as_mut_slice().take_mut({int(size)-1})',1),
                           ('r.as_mut_slice()','r.as_mut_slice().take_mut(2)',1),
                           ('url:b""','url:b"\\xff"',2), ('opened:true','opened:false',2),
                           ('work:17','work:18446744073709551615',2)]:
            assert a in op
            text+=f'\tif {op.replace(a,b)}!={status}: return false\n'
        closed=op.replace("opened:true","opened:false")
        text+=f'\tif {closed.replace("work:17","work:0")}!=2: return false\n'
        raw=op.replace('seeds:0','seeds:1')
        text+=f'\tif {raw}!=1: return false\n'
        text+='\treturn dst[0]==99 and r[0]==0\n'
    return text

def parse_tests():
    text=''
    for i,line in enumerate(Path('oracle/parser.tsv').read_text().splitlines()):
        kind,data,*vals=line.split('\t')
        text+=f'\n@export_abi\npub fn test_ce_inspect_{kind}_{i}() -> bool:\n'
        if kind=='event':
            text+=f'\treturn ce_inspect_event(tag:{data})=={vals[0]}\n'
            continue
        src=literal(bytes.fromhex(data))
        if kind=='decl':
            tag,file,row,col=vals
            expected=bytes.fromhex(file) if file!='-' else b''
            n=len(expected) if file!='-' else -2
            text+=f"""	var dst: FixedArray[u8,128]=fixed_new()
	var loc: FixedArray[u32,2]=fixed_new()
	if ce_declared(json:{src},kind:{tag},name:b"x",edit file:dst.as_mut_slice(),edit place:loc.as_mut_slice())!={n}: return false
	return loc[0]=={row} and loc[1]=={col} and dst.as_slice().eq_at(0,{literal(expected)})
"""
        elif kind=='keys':
            caller,count,files=vals
            text+=f"""	var dst: FixedArray[u8,128]=fixed_new()
	var ends: FixedArray[u32,16]=fixed_new()
	var id: FixedArray[u64,1]=fixed_new()
	if ce_inspect_keys(address:{src},edit keys:dst.as_mut_slice(),edit ends:ends.as_mut_slice(),edit instance:id.as_mut_slice())!={count}: return false
"""
            pos=0
            if int(count)>0:
                assert len(files.split(','))==int(count)
                for j,f in enumerate(files.split(',')):
                    word=bytes.fromhex(f)
                    text+=f'\tif ends[{j}]!={pos+len(word)} or not dst.as_slice().eq_at({pos},{literal(word)}): return false\n'
                    pos+=len(word)
            text+=f'\treturn id[0]=={caller}\n'
        else:
            raise ValueError(kind)
    return text

def captured():
    import json
    text=''
    rows=[line.split('\t') for line in Path('oracle/capture.tsv').read_text().splitlines() if line.split('\t')[0] not in ('decl','detail','schema')]
    inputs=Path('oracle/inputs.tsv').read_text().splitlines()
    assert len(rows)==len(inputs)
    for i,(r,data) in enumerate(zip(rows,inputs)):
        case,phase,seeds,hexdata,opaque,events,items,size=r
        args=data.split(' ')
        assert args[0]==seeds
        plan=(32|(int(seeds)&1)|((int(seeds)&60)>>1)) if args[13]=='true' else 0
        assert json.loads(opaque)==(['Core.seed_opaque'] if plan&8 else [])
        text+=f'\n@export_abi\npub fn test_ce_inspect_live_{phase}_{i}() -> bool:\n'
        text+=image((data,plan,hexdata,items,size,','.join(json.loads(events)),''),-1)
    return text
