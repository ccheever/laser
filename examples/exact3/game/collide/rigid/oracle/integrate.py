"""The generated bindings and scratch overlay are build outputs."""
from pathlib import Path
import re

def stage(run,s,here):
    run('llvm-ar','rcs',s/'librigid.a',s/'rigid.o')
    run('python3',here/'oracle/adapter/stage.py')
def integrate(run,s,here,game,e):
    counts={}
    for profile in ['debug','release']:
        args=['--release'] if profile=='release' else []
        output=run('cargo','test','--offline','--locked',*args,'--target-dir',s/'target',
                   '-p','exact-game-rigid-source','-p','exact-game-physics-sources','--no-fail-fast',
                   cwd=s/'overlay/game')
        (s/f'{profile}.log').write_text(output)
        blocks=re.split(r'(?=^ +(?:Running |Doc-tests ))',output,flags=re.M)
        counts[profile]={'rigid':0,'physics-sources':0}
        for block in blocks:
            m=re.search(r'test result: ok\. (\d+) passed; 0 failed; 0 ignored;',block)
            if not m:continue
            name='physics-sources' if 'exact_game_physics_sources' in block.splitlines()[0] else 'rigid'
            counts[profile][name]+=int(m[1])
        print(profile,counts[profile],flush=True)
        assert counts[profile]['physics-sources']==2
        assert counts[profile]['rigid']==116 if profile=='debug' else counts[profile]["rigid"]==59
    e['integration']=counts
