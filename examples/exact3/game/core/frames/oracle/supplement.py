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
from owned import tool_hashes
from adapter.artifacts import artifacts

here=Path(__file__).resolve().parent
home=here.parent
laser=os.environ['LASER']
work=Path.cwd()
bridge=work/'bridge'
game=Path(os.environ['RUST_TREE'])/'game'
commands=[]


def run(*cmd,cwd=work,env=None):
    line=' '.join('[Cargo path]' if str(arg).startswith('-Ldependency=') else str(arg) for arg in cmd)
    for value,name in [(laser,'laser'),(str(work),'$work'),(str(here),'oracle')]:
        line=line.replace(value,name)
    line=re.sub(r'(\[Cargo path\] )+','[Cargo paths] ',line)
    if '--extern' in cmd:
        lib=cmd[cmd.index('--extern')+1]
        line=line.replace(lib.split('=',1)[1].replace(str(work),'$work'),'[Cargo artifact]')
    commands.append(line)
    return sp.check_output(cmd,cwd=cwd,env=env,text=True)


def compile_fixture(tree,env,package,src,exe,release):
    flags=['--release'] if release else []
    cargo=run('cargo','build','--offline','--locked',*flags,'-p',package,'--message-format=json',cwd=tree,env=env)
    lib,paths=artifacts(cargo,package)
    run('rustc','--edition=2021','-O','-Coverflow-checks=yes','--extern',lib,
        *paths,f'-Lnative={bridge}',src,'-o',exe,env=env)
    return run('./'+exe,env=env)


def vectors():
    inputs=(game/'core/src/tests/present_reads.rs').read_text()
    seeds=re.search(r'for \(depart, arrive\) in (\[.*\]) \{',inputs)[1]
    src=(here/'settle.rs').read_text().replace('SEEDS',seeds)
    Path('settle.rs').write_text(src)
    actual=compile_fixture(game,os.environ,'exact-game-store','settle.rs','settle',False)
    path=here/'settle.txt'
    assert actual and actual==path.read_text()
    return actual


def scratch_vectors():
    inputs=(game/'core/src/tests/present_prepare.rs').read_text()
    sizes=re.search(r'a_short_key_releases_a_large_writing_scratch\(\) \{\s*for n in (\[.*\])',inputs)[1]
    publish=(game/'core/src/present/publish.rs').read_text()
    release=publish[publish.index('if run.key_peak'):publish.index('contract(&mut run.keys',publish.index('if run.key_peak'))]
    src=(here/'scratch.rs').read_text().replace('SIZES',sizes).replace('RELEASE',release)
    Path('scratch.rs').write_text(src)
    actual=compile_fixture(game,os.environ,'exact-game-core','scratch.rs','scratch',True)
    path=here/'scratch.txt'
    assert actual and actual==path.read_text()
    return actual


def sparse_vectors():
    inputs=(game/'core/src/tests/present_table.rs').read_text()
    original=inputs[inputs.index('    for high in'):inputs.index('\n    }')]
    src=(here/'sparse.rs').read_text().replace('ORIGINAL',original)
    Path('sparse.rs').write_text(src)
    actual=compile_fixture(game,os.environ,'exact-game-store','sparse.rs','sparse',False)
    path=here/'sparse.txt'
    assert actual and actual==path.read_text()
    return actual


def replay(actual,keysizes,sparse):
    publish=(home/'publish.lsrk').read_text().split('// Pool layout')[0]
    body=[publish,(here/'settle.lsrk').read_text()]
    for i,line in enumerate(actual.splitlines()):
        n,initial,replayed,depart,arrive,equal,edits,keys=line.split(' ',7)
        data=literals(b''.join(struct.pack('<H',x) for x in json.loads(keys)))
        body+=[f'pub fn test_gc_frames_settle_{i}() -> bool:',
               f'\treturn gc_frames_settle_test(n: {n}, initial: {initial}, replayed: {replayed}, depart: {depart}, arrive: {arrive}, equal: {equal}, edits: {edits}, keys: {data})']
    body.append((here/'scratch.lsrk').read_text())
    for i,line in enumerate(keysizes.splitlines()):
        n,retain,released,small=line.split()
        body+=[f'pub fn test_gc_frames_scratch_{i}() -> bool:',
               f'\treturn gc_frames_test_scratch(n: {n}, retain: {retain}, released: {released}, small: {small})']
    body.append((here/'sparse.lsrk').read_text())
    for i,line in enumerate(sparse.splitlines()):
        high,a,b,present,reads=line.split()
        body+=[f'pub fn test_gc_frames_pages_{i}() -> bool:',
               f'\treturn gc_frames_test_pages(high: {high}, first: {a}, second: {b}, present: {present}, reads: {reads})']
    src='\n'.join(body)+'\n'
    Path('settle.lsrk').write_text(src)
    from parity import checked
    result=run(laser,'test','settle.lsrk','--json','--native-timeout-ms','3600000')
    Path('settle.json').write_text(result)
    passed=total=checked(result,'settle.lsrk')
    assert passed==total==len(actual.splitlines())+len(keysizes.splitlines())+len(sparse.splitlines()) and total
    Path('settle_wasm.lsrk').write_text(src.replace('pub fn test_gc_', '@export_abi\npub fn test_gc_'))
    directory=work/'settle-wasm'
    directory.mkdir(exist_ok=True)
    run(laser,'build','settle_wasm.lsrk','--target=wasm32','--release','--lean','-o','settle-wasm/tests.wasm')
    print(run('node',here/'wasm.mjs',str(total),cwd=directory))
    witnesses=[]
    for file,line,old,new,name in [('publish.lsrk',71,'not trim or d.j==d.right','trim or d.j==d.right','settle'),
                              ('publish.lsrk',11,'(peak-1)/4>=bound','(peak-1)/4==bound','scratch'),
                              ('oracle/sparse.lsrk',7,'index%512','index%511','pages')]:
        assert old in (home/file).read_text().splitlines()[line-1] and src.count(old)==1
        path=name+'_mutant.lsrk'
        Path(path).write_text(src.replace(old,new))
        commands.append('laser test '+path)
        mutant=sp.run([laser,'test',path],capture_output=True,text=True)
        fail=re.findall(r'FAIL (test_gc_frames_'+name+r'_\d+):',mutant.stdout+mutant.stderr)
        assert mutant.returncode and fail,(path,mutant.stdout,mutant.stderr)
        witnesses.append(dict(file=file,line=line,witness=fail[0]))
    return dict(tests=passed,sha256=hashlib.sha256(src.encode()).hexdigest(),witnesses=witnesses)


def typed(name='typed'):
    env=dict(os.environ,CARGO_PKG_NAME='exact-game-core')
    src=here/'adapter'/(name+'.rs')
    stock=compile_fixture(game,env,'exact-game-core',src,'stock_'+name,True)
    env.update(PAGES_ABI=str(bridge/'pages/live_pages.rs'),
               USERS_ABI=str(bridge/'users/live_users.rs'),
               RUN_ABI=str(bridge/'runs/live_run.rs'),
               NOTIFICATIONS_ABI=str(bridge/'notify/notifications.rs'),CARGO_TARGET_DIR=str(bridge/'adapter-target'),FRAME_ABI=str(bridge/'abi/frames.rs'),
               CARGO_ENCODED_RUSTFLAGS=f'-Lnative={bridge}')
    if name=='retained':
        marker=work/'retained-completion'
        assert not marker.exists()
        env['FRAME_RETAINED']=str(marker)
    adapted=compile_fixture(bridge/'integrated/game',env,'exact-game-core',src,'adapted_'+name,True)
    assert stock and adapted==stock,(stock,adapted)
    if name=='retained': assert marker.read_bytes()==bytes([7])
    path=here/(name+'.txt')
    assert stock==path.read_text()
    return stock.splitlines()


if __name__=='__main__':
    index=vectors()
    sizes=scratch_vectors()
    sparse=sparse_vectors()
    settle=replay(index,sizes,sparse)
    if 'only' in sys.argv: sys.exit()
    rows=typed()
    retained=typed("retained")
    path=work/'evidence.json'
    result=json.loads((work/'main.json').read_text())
    assert result['compiler_pin']==os.environ['K_PIN']
    r=result['rungs']['2']
    assert hashlib.sha256(Path('tests.lsrk').read_bytes()).hexdigest()==r['replay_sha256']
    assert hashlib.sha256(Path('frames.lsrk').read_bytes()).hexdigest()==result['library_sha256']
    assert 'settle' not in r
    r['settle']=settle
    r['vectors'].update(settle=len(index.splitlines()),scratch=len(sizes.splitlines()),sparse=len(sparse.splitlines()))
    r['tests']+=settle['tests']
    r['mutations_refused']+=len(settle['witnesses'])
    r['witnesses'].extend(settle['witnesses'])
    result['rungs']['3']['typed_retry']=rows
    result['rungs']['3']['retained_dependency']=retained
    result['supplement']=commands
    for key,value in tool_hashes().items(): assert result[key]==value
    if os.environ.get('KPORT'):
        pin=Path(os.environ['KPORT'])/'compiler-pin'
        if pin.exists(): assert result['compiler_pin']==pin.read_text().strip()
    path.write_text(json.dumps(result,indent=2)+'\n')
    print('settled',settle['tests'],'typed calls',rows)
