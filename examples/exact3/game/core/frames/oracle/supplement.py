"""Check read-index and typed fold traces after the main adapter tests."""
import hashlib
import json
import os
from pathlib import Path
import re
import struct
import subprocess as sp
import sys
from extra import literals

here=Path(__file__).resolve().parent
home=here.parent
laser=os.environ['LASER']
work=Path.cwd()
bridge=work/'bridge'
game=Path(os.environ['RUST_TREE'])/'game'
commands=[]


def run(*cmd,cwd=work,env=None):
    line=' '.join(map(str,cmd))
    for value,name in [(laser,'laser'),(str(work),'$work'),(str(here),'oracle')]:
        line=line.replace(value,name)
    line=re.sub(r'(-Ldependency=\S+ )+','[Cargo paths] ',line)
    line=re.sub(r'--extern (\w+)=\S+',r'--extern \1=[Cargo artifact]',line)
    commands.append(line)
    return sp.check_output(cmd,cwd=cwd,env=env,text=True)


def compile_fixture(tree,env,package,src,exe,release):
    flags=['--release'] if release else []
    cargo=run('cargo','build','--offline','--locked',*flags,'-p',package,'--message-format=json',cwd=tree,env=env)
    files=[f for row in cargo.splitlines() for f in json.loads(row).get('filenames',[])]
    paths=sorted({f'-Ldependency={Path(f).parent}' for f in files})
    name=package.replace('-','_')
    lib,=[f for f in files if Path(f).name.startswith('lib'+name) and f.endswith('.rlib')]
    run('rustc','--edition=2021','-O','-Coverflow-checks=yes','--extern',f'{name}={lib}',
        *paths,f'-Lnative={bridge}',src,'-o',exe,env=env)
    return run('./'+exe)


def vectors():
    inputs=(game/'core/src/tests/present_reads.rs').read_text()
    seeds=re.search(r'for \(depart, arrive\) in (\[.*\]) \{',inputs)[1]
    src=(here/'settle.rs').read_text().replace('SEEDS',seeds)
    Path('settle.rs').write_text(src)
    actual=compile_fixture(game,os.environ,'exact-game-store','settle.rs','settle',False)
    path=here/'settle.txt'
    if sys.argv[1]=='harvest': path.write_text(actual)
    assert actual and actual==path.read_text()
    return actual


def replay(actual):
    publish=(home/'publish.lsrk').read_text().split('// Pool layout')[0]
    body=[publish,(here/'settle.lsrk').read_text()]
    for i,line in enumerate(actual.splitlines()):
        n,initial,replayed,depart,arrive,equal,edits,keys=line.split(' ',7)
        data=literals(b''.join(struct.pack('<H',x) for x in json.loads(keys)))
        body+=[f'pub fn test_gc_frames_settle_{i}() -> bool:',
               f'\treturn gc_frames_settle_test(n: {n}, initial: {initial}, replayed: {replayed}, depart: {depart}, arrive: {arrive}, equal: {equal}, edits: {edits}, keys: {data})']
    src='\n'.join(body)+'\n'
    Path('settle.lsrk').write_text(src)
    result=run(laser,'test','settle.lsrk')
    passed,total=map(int,re.search(r'(\d+)/(\d+) passed',result).groups())
    assert passed==total==len(actual.splitlines()) and total
    Path('settle_wasm.lsrk').write_text(src.replace('pub fn test_gc_', '@export_abi\npub fn test_gc_'))
    directory=work/'settle-wasm'
    directory.mkdir(exist_ok=True)
    run(laser,'build','settle_wasm.lsrk','--target=wasm32','--release','--lean','-o','settle-wasm/tests.wasm')
    print(run('node',here/'wasm.mjs',str(total),cwd=directory))
    changed=src.replace('not trim or d.j==d.right','trim or d.j==d.right')
    assert changed!=src
    Path('settle_mutant.lsrk').write_text(changed)
    commands.append('laser test settle_mutant.lsrk')
    mutant=sp.run([laser,'test','settle_mutant.lsrk'],capture_output=True,text=True)
    fail=re.findall(r'FAIL (test_gc_frames_settle_\d+):',mutant.stdout+mutant.stderr)
    assert mutant.returncode and fail
    return dict(tests=passed,sha256=hashlib.sha256(src.encode()).hexdigest(),witness=fail[0])


def typed():
    env=dict(os.environ,CARGO_PKG_NAME='exact-game-core')
    src=here/'adapter/typed.rs'
    stock=compile_fixture(game,env,'exact-game-core',src,'stock',True)
    env.update(CARGO_TARGET_DIR=str(bridge/'adapter-target'),FRAME_ABI=str(bridge/'abi/frames.rs'),
               RUSTFLAGS=f'-Lnative={bridge}')
    adapted=compile_fixture(bridge/'integrated/game',env,'exact-game-core',src,'adapted',True)
    assert stock and adapted==stock,(stock,adapted)
    path=here/'typed.txt'
    if sys.argv[1]=='harvest': path.write_text(stock)
    assert stock==path.read_text()
    return stock.splitlines()


if __name__=='__main__':
    settle=replay(vectors())
    if 'only' in sys.argv: sys.exit()
    rows=typed()
    path=home/'evidence.json'
    result=json.loads(path.read_text())
    r=result['rungs']['2']
    assert hashlib.sha256(Path('tests.lsrk').read_bytes()).hexdigest()==r['replay_sha256']
    assert hashlib.sha256(Path('frames.lsrk').read_bytes()).hexdigest()==result['library_sha256']
    assert 'settle' not in r
    r['settle']=settle
    r['vectors']['settle']=settle['tests']
    r['tests']+=settle['tests']
    r['mutations_refused']+=1
    r['witnesses'].append(dict(file='publish.lsrk',line=61,witness=settle['witness']))
    result['rungs']['3']['typed_retry']=rows
    result['supplement']=commands
    path.write_text(json.dumps(result,indent=2)+'\n')
    print('settled',settle['tests'],'typed calls',rows)
