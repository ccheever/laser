from pathlib import Path
import json,shutil

def generated(cargo,ex,stage,env):
    p=ex/'grid_generated.rs'
    shutil.copy(Path(__file__).with_name('grammar.rs'),p)
    try:
        data=cargo("stock","run","-p","exact-kernel-style","--example",p.stem,env=env)
    finally:
        p.unlink(missing_ok=True)
    result,pow_info,bits=data.splitlines()
    tested,different,ulps=map(int,pow_info.split())
    stage['grid_power']=dict(tested=tested,platform_different=different,max_ulps=ulps)
    count,counts=result.split(' ',1)
    n=int(count)
    good=json.loads(counts)
    names=['placement','flow','justify','none','identifier','tracks','tracks_wire']
    assert n>=1000000 and len(good)==len(names) and all(0<x<n for x in good)
    stage['grid_generated']=dict(per_entry=n,seed='8868759',accepted=dict(zip(names,good)))
    stage['grid_generated'].update(wire_decode=n,wire_encode=n,typed=n+72)
    print('grid',n,good,flush=True)
    powers=json.loads(bits)
    assert len(powers)==tested==801
    return b"".join(x.to_bytes(8,"little") for x in powers)
