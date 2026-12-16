from extra import Packet
def tests(oracle,literal):
    body='\n@export_abi\npub fn test_cli_fp_flow() -> bool:\n\tvar w: FixedArray[u32,64]=fixed_new()\n\tvar h: FixedArray[u8,6]=fixed_new()\n'
    # Later stores seed cycles, invalid indices don't seed a neighbouring table.
    def arr(seq):
        return ''.join(f'\tw[{i}]={v}\n' for i,v in enumerate(seq))
    for words,split,expected in [
        ([2,1,0,0],3,[0,0,1,0,0,0]),([],7,None),([],0,[0]*6),
        ([0,0,0],2,None),([0,0,1,0],2,None),([0,0,1,2,0,0],2,None),
        ([6,1,0,0,0,0,1,1,3,3],3,[0]*6),
        ([1,0,1,0,0,0,0,0,1,1,4,0,1,0,1,4,1,0,0,5,0,2,0,3,4,2,0,0,1,3],3,[1,1,0,0,1,0]),
        ([0,0,0,1,1,1,0,1,0,1,2,1,0,0,4,0,1,0,2,3,0,1,0,0],3,[1,0,1,1,1,0]),
        ([0,0,1,0,1,1,0,1,0,0],6,[0]*6)]:
        body+=arr(words)+f'\tif cli_sites(rows: w.as_slice().take({len(words)}),split: {split},edit holds: h.as_mut_slice())=={str(expected==None).lower()}: return false\n'
        if expected:body+=f'\tif not h.as_slice().eq_at(0,{literal(bytes(expected))}): return false\n'
    body+='\th[0]=1\n\th[2]=1\n\th[5]=1\n'
    for s,d,k,y in [([1,2,0],[2],3,3),([2,0],[2],3,3),([3,1],[3,2],3,6),([],[0],0,1),([0],[],7,0),([0],[],0,0),([5],[],6,6),([6],[3],3,0)]:
        body+=arr(s+d)+f'\tif cli_fp_origin(slots: w.as_slice().take({len(s)}),derives: w.as_slice().tail({len(s)}).take({len(d)}),split: {k},holds: h.as_slice())!={y}: return false\n'
    p=Packet(1)
    b=p.finish(p.strings(['a','b']))
    for text,role,y in [('t',False,-1),('b a',False,0),('x',True,-1),('b',False,1),('#a b.b',False,-2)]:
        body+=f'\tif cli_fp_via(text: b"{text}",token: b"t",b: {literal(b)},same_role: {str(role).lower()})!={y}: return false\n'
    return body+'\treturn true\n'
