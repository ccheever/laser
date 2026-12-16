from pathlib import Path
import json,shutil
def generated(cargo,ex,stage,env):
    p=ex/"colors_generated.rs"
    shutil.copy(Path(__file__).with_name("grammar.rs"),p)
    try:
        data=cargo("stock","run","-p","exact-kernel-style","--example",p.stem,env=env)
    finally:
        p.unlink(missing_ok=True)
    count,linear,clips,counts=data.split(' ',3)
    n=int(count)
    assert int(linear)>n and int(clips)>0
    stage["segmented_trim"]=dict(unicode=n,css=n)
    stage["float_bits"]=dict(linear=int(linear),clip=int(clips))
    good=json.loads(counts)
    names=["legacy","hex","wide","written","profiled"]
    assert n>=1000000 and len(good)==len(names) and all(0<a<n for a in good)
    stage["colors_generated"]=dict(per_entry=n,seed="336587",accepted=dict(zip(names,good)))
    print('colors',n,good,flush=True)
