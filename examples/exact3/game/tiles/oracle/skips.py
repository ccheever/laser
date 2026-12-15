"""R9. Disable one ABI entry at a time, in a second scratch build only."""
import os,re,shutil,subprocess
from pathlib import Path

def skips(s,game,examples,stock,compile_drivers=None):
    bindings=Path(os.environ['TILES_ABI']).read_text()
    used=set()
    for path in [*Path('oracle/adapter').glob('*.rs'),Path('oracle/arrival.rs'),Path('oracle/format.rs')]:
        used.update(re.findall(r'k::(g[ta]_\w+)\(',path.read_text()))
    # Keep a committed inventory so that replacing the last call with a
    # Rust body cannot silently remove that check.
    inventory={name:(target,value) for name,target,value in
               (line.split() for line in Path('oracle/skips.tsv').read_text().splitlines())}
    assert used==set(inventory),used.symmetric_difference(inventory)
    for name,(_,value) in inventory.items():
        marker='pub fn '+name+'('
        at=bindings.index('{',bindings.index(marker))+1
        bindings=bindings[:at]+f'''
    if std::env::var("GT_SKIP").as_deref()==Ok("{name}") {{
        eprintln!("skipped {name}");
        return Ok({value});
    }}
''' + bindings[at:]
    altered=s/'skipped.rs'
    altered.write_text(bindings)
    witness=game/'tiles/examples/witness'
    witness.mkdir(exist_ok=True)
    for src,dst in [('witness','main'),('picture','picture'),('examples','examples')]:
        shutil.copyfile('oracle/'+src+'.rs',witness/(dst+'.rs'))
    env=dict(os.environ,TILES_ABI=str(altered))
    env.pop('GT_SKIP',None)
    command=['cargo','build','--offline','--locked','-p','exact-game-tiles',
             '--example','witness','--example','arrival','--example','formatted']
    if compile_drivers is None:
        subprocess.run(command,env=env,cwd=game,check=True)
    else:
        compile_drivers(game,examples,env)
        command=['./check.sh','skips']
    expected={'witness':stock,'formatted':os.environ['GT_FIXTURE'].encode(),
              'arrival':b'arrival modes passed 2\n'}
    for binary,output in expected.items():
        p=subprocess.run([examples/binary],cwd=game,env=env,capture_output=True)
        if p.returncode or p.stdout!=output:
            (s/(binary+'-observed')).write_bytes(p.stdout)
            (s/(binary+'-expected')).write_bytes(output)
            raise RuntimeError(f'{binary} differs before a skip: {p.stderr[-1200:]}')
    refused={}
    for name,(binary,value) in inventory.items():
        p=subprocess.run([examples/binary],cwd=game,env=dict(env,GT_SKIP=name),
                         capture_output=True,timeout=90)
        if ('skipped '+name).encode() not in p.stderr:
            raise RuntimeError(name+' was not reached by '+binary)
        if p.returncode or p.stdout!=expected[binary]:
            refused[name]='failed' if p.returncode else 'different'
    missed=sorted(used-refused.keys())
    print('Adapter skips refused',len(refused),'survived',missed,flush=True)
    return dict(command=' '.join(command),refused=refused,survived=missed,
                attempted=len(used),passed=not missed)
