"""Give every group entry a wrong decision on a known Rust observation."""
from pathlib import Path

# Entry name, operand, replacement, observation family.
FAULTS=[
    ('cadence','times.len!=20','times.len<21','cadence'),
    ('qualify','paths.len!=4','paths.len==4','walk'),
    ('counts','calls[0]>6','calls[0]>=6','counts'),
    ('sessions','s[2]>4096','s[2]>=4096','sessions'),
    ('corpus','x[17]>2048','x[17]>=2048','corpus'),
    ('parenting','parented>as_u64','parented>=as_u64','parent'),
    ('requests','bv[b[j+1]+k]','bv[b[j+1]]','requests'),
    ('trees','if x!=y','if x==y','trees'),
    ('width','0x3f000000','0x3f800000','width'),
    ('chrome','retained==rebuilt','retained!=rebuilt','chrome'),
    ('scroll','Test Case','Test case','scroll'),
    ('child','if not ok','if ok','child'),
    ('wake','not armed or stalled','not armed and stalled','wake'),
    ('symbol','UIRefreshControl','UIRefreshControls','symbol'),
    ('probe','if ok: return false','if not ok: return false','probe'),
]

def verify(source,rows,case,build,run,work,root):
    assert source.count('@export_abi')==len(FAULTS)+1
    # The patch writer has its own sweep on the actual Swift byte loans.
    mutations=[]
    for fn,old,new,kind in FAULTS:
        name='at_lists_'+fn
        part=source.split('pub fn '+name+'(',1)[1].split('\n\n')[0]
        assert part.count(old)==1,(name,old)
        body='fn seeded_'+name+'('+part.replace(old,new)
        tests=[]
        for i,row in enumerate(rows):
            if row[0]!=kind: continue
            code=case(kind,row[1:]).replace(name+'(','seeded_'+name+'(')
            tests.append(f'@export_abi\npub fn test_at_lists_{fn}_{i}() -> bool:\n\tfacets fuel\n\t{code}\n')
        assert tests
        mutations.append(body+'\n'+'\n'.join(tests))
    (work/'faults.lsrk').write_text(source+'\n'+'\n'.join(mutations))
    data=build(['faults.lsrk','--dev','--lean','--target=wasm32','-o','faults.wasm'])
    names=[f[0] for f in FAULTS]
    raw=run(['node',str(root/'oracle/faults.js'),*names])
    import json
    refused=json.loads(raw)
    assert sorted(refused)==sorted(names)
    print('Seeded faults refused', len(refused),flush=True)
    return dict(build=data,refused=refused)
