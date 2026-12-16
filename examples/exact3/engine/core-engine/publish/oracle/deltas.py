"""Replay the eight Host::delta calls in publisher::tests against Rust headers."""
from pathlib import Path as P

def tests():
    # Root count is one on each call. Each row has child counts in
    # preorder, side table lengths in visit order, and removal tables.
    inputs=[([2,0],[(6,2)],[]),([],[(2,6)],[]),([1],[],[0,6]),
            ([0],[],[]),([0],[],[0]),([1,0],[],[]),([0],[(6,2)],[0,6]),([0],[],[])]
    vectors=P('oracle/deltas.txt').read_text().splitlines()
    assert len(inputs)==len(vectors)
    tests=''
    for i,(data,observed) in enumerate(zip(inputs,vectors)):
        nodes,sides,gone=data
        base,revision,mask,roots,n,children,bytes_,removals=map(int,observed.split())
        tags=[0]*len(nodes)+[t for t,_ in sides]+gone
        sizes=nodes+[v for _,v in sides]
        assert len(nodes)==n and len(gone)==removals
        lines=['@export_abi',f'fn test_ce_publish_delta_{i}() -> bool:',
               '\tvar h: FixedArray[u64,6]=fixed_new()',
               '\tvar c: FixedArray[u64,5]=fixed_new()',
               '\tvar result: FixedArray[u64,8]=fixed_new()',
               f'\tvar tables: FixedArray[u32,{len(tags)}]=fixed_new()',
               f'\tvar counts: FixedArray[u64,{len(sizes)}]=fixed_new()',
               '\tif not ce_publish_new(edit state:h.as_mut_slice(),session:1,generation:1): return false',
               f'\th[2]={i+1}',f'\th[3]={i+1}']
        lines.extend(f'\ttables[{j}]={t}' for j,t in enumerate(tags))
        lines.extend(f'\tcounts[{j}]={v}' for j,v in enumerate(sizes))
        lines.extend(['\tif not ce_publish_prepare(edit state:h.as_mut_slice(),whole:false,edit candidate:c.as_mut_slice()): return false',
                      f'\tif c[2]!={revision} or c[3]!={base}: return false',
                      f'\tif ce_publish_encode(roots:1,nodes:{n},tables:tables.as_slice(),counts:counts.as_slice(),edit result:result.as_mut_slice())!=0: return false',
                      f'\treturn result[0]=={roots} and result[1]=={mask} and result[2]=={children} and result[3]=={bytes_}'])
        tests+='\n'+'\n'.join(lines)+'\n'
    return tests
