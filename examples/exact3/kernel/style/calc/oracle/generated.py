from pathlib import Path
import json,shutil
def generated(cargo,ex,stage,env):
    p=ex/'calc_generated.rs'
    shutil.copy(Path(__file__).with_name('grammar.rs'),p)
    try:
        data=cargo("stock","run","-p","exact-kernel-style","--example",p.stem,env=env)
    finally:
        p.unlink(missing_ok=True)
    count,counts=data.split(' ',1)
    n=int(count)
    good=json.loads(counts)
    names=['number','container','owner_candidate','node','expression','grid','font','line_height']
    assert n>=1000000 and len(good)==len(names) and all(0<x<n for x in good)
    stage['calc_generated']=dict(per_entry=n,seed='497053',expression_seed='0x51379',accepted=dict(zip(names,good)))
    print('calc',n,good,flush=True)
