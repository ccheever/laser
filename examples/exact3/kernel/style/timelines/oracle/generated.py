from pathlib import Path
import json,shutil
def generated(cargo,ex,stage,env):
    p=ex/"timelines_generated.rs"
    shutil.copy(Path(__file__).with_name("grammar.rs"),p)
    try:
        data=cargo("stock","run","-p","exact-kernel-style","--example",p.stem,env=env)
    finally:
        p.unlink(missing_ok=True)
    count,pairs,scalars,nans,counts=data.split(' ',4)
    assert int(pairs)>0 and int(scalars)>1000000
    n=int(count)
    good=json.loads(counts)
    names=['drag','animation','scope','name','range','inset','anonymous','stored_clock','stored_name','scope_membership']
    assert n>=1000000 and len(good)==len(names) and all(0<a<n for a in good)
    stage["timelines_generated"]=dict(per_entry=n,geometry=int(pairs),nan_bit_differences=int(nans),unicode_scalars=int(scalars),seed="871965",accepted=dict(zip(names,good)))
    print('timelines',n,good,flush=True)
