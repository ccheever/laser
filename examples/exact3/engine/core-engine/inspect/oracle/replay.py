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
    return text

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
        text+='\treturn dst[0]==99 and r[0]==0\n'
    return text
