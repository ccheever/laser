import shutil
"""Rebuild, compare with stock, replay committed inputs and check the adapter."""
import hashlib
import extra
import owned
import warm
import field
import delta
from receipt import finish
from adapter.receipt import bridge
from adapter.artifacts import artifacts
import json
import os
from pathlib import Path
import platform
import re
import subprocess as sp
import sys

oracle = Path(__file__).resolve().parent
home = oracle.parent
env = os.environ
laser = env['LASER']
mode = sys.argv[1]
output = Path.cwd()
target = Path(env['CARGO_TARGET_DIR'])
commands = {str(n): [] for n in range(1,4)}


def run(rung, *cmd, cwd=None):
    line = ' '.join('[Cargo path]' if str(arg).startswith('-Ldependency=') else str(arg) for arg in cmd)
    for value, name in [(laser,'laser'), (str(oracle),'oracle'), (str(output),'$work'),
                        (str(target),'$CARGO_TARGET_DIR')]:
        line = line.replace(value,name)
    if Path.cwd().parent==output and Path.cwd().name in ['extra','warm',*owned.subjects]:
        line='(cd '+Path.cwd().name+' && '+line+')'
    commands[str(rung)].append(line)
    if cmd[0]=='rustc' and '-O' in cmd:
        line=re.sub(r'(\[Cargo path\] )+', '[Cargo dependency paths] ',line)
        commands[str(rung)][-1]=line
    p = sp.run(cmd, text=True, cwd=cwd, stdout=sp.PIPE)
    if p.returncode:
        print(p.stdout[-3000:])
        p.check_returncode()
    return p.stdout


def pin():
    value=env['K_PIN']
    assert re.fullmatch('[0-9a-f]{40}',value)
    return value


def library(full=True):
    files = [home / f for f in (home/'join').read_text().splitlines()]
    core = Path(env.get("FRAMES_CORE",home.parent))
    files[:0] = [core/f for f in ["types.lsrk","vendor/game/data/text.lsrk","reads/recorder.lsrk","looks/decisions.lsrk","looks/rows.lsrk","looks/transaction.lsrk"]]
    if full:
        files[2:2]=[core/f for f in extra.codec]
    else:
        assert files.pop()==home/'keys.lsrk'
    return '\n'.join(f.read_text() for f in files)


def build():
    Path('frames.lsrk').write_text(library())
    stats = {}
    for arch in ['native64','wasm32']:
        flag = '--target=' + arch
        result = json.loads(run(1,laser,'verify','frames.lsrk','--lean',flag,'--json'))
        assert result['ok'] and result['lean_certify_ok'] and result['verification_mode']=='lean4'
        n = result['lean_approved_sites']
        stats[arch] = dict(approved=n,residual=result['lean_total_sites']-n)
        args = ['--emit-abi','abi','--static-lib','libframes.a'] if arch=='native64' else ['-o','frames.wasm']
        run(1,laser,'build','frames.lsrk','--release','--lean',flag,*args)
    print(stats,flush=True)
    return stats


def harvest():
    game = Path(env['RUST_TREE'])/'game'
    built=run(2,'cargo','build','--offline','--locked','--release','-p','exact-game-core','--message-format=json',cwd=game)
    core_lib,paths=artifacts(built,'exact-game-core')
    store_lib,_=artifacts(built,'exact-game-store')
    for subject in [*owned.subjects,'fixes']:
        if subject in ('instances','field'): continue
        src=subject+'.rs'
        Path(src).write_text(owned.fixture(subject,game))
        env['CARGO_PKG_NAME']='exact-game-core'
        if subject in ('readers','declarations','fixes'):
            dev=run(2,'cargo','build','--offline','--locked','-p','exact-game-core','--message-format=json',cwd=game)
            dev_lib,dev_paths=artifacts(dev,'exact-game-core')
            cfg=['--cfg','test'] if subject=='declarations' else []
            run(2,'rustc','--edition=2021','-O',*cfg,'-Cdebug-assertions=yes','-Coverflow-checks=yes','-Adead_code',
                '--extern',dev_lib,*dev_paths,src,'-o','stock_'+subject)
        else:
            run(2,'rustc','--edition=2021','-O','-Coverflow-checks=yes','-Adead_code',
                '--extern',core_lib,'--extern',store_lib,*paths,src,'-o','stock_'+subject)
        del env['CARGO_PKG_NAME']
        stock=run(2,'./stock_'+subject)
        Path(subject+'.txt').write_text(stock)
        assert stock and stock==(oracle/(subject+'.txt')).read_text(),subject
    Path('order.rs').write_text((game/'core/tests/gather.rs').read_text()+'\n'+(oracle/'order.rs').read_text())
    with Path('order.rs').open('a') as source:
        source.write('\nmod world {\n'+(game/'core/tests/scopes_at_one_place.rs').read_text()+
                     '\n'+(oracle/'world.rs').read_text()+'\n}\n')
        shared=(game/'core/src/present/shared.rs').read_text().split('mod tests {',1)[1]
        shared=shared.split('    fn holds<',1)[0].replace('use crate::*;', 'use exact_game_core::*;')
        source.write('\nmod folds {\n'+shared+(oracle/'folds.rs').read_text()+'\n}\n')
        source.write('\nmod outside {\n'+(game/'core/tests/present_fixes.rs').read_text()+
                     '\n'+(oracle/'outside.rs').read_text()+'\n}\n')
        tests=game/'core/src/tests'
        machine=(tests/'present_machine.rs').read_text()
        headless=machine[machine.index('fn entity('):machine.index('struct Scene<')]
        headless+=machine[machine.index('struct Headless<'):machine.index('fn headless<')]
        # The fixture's private store lookup has a public equivalent for this bounded trace.
        assert headless.count('w.store.at(1)')==1
        headless=headless.replace('w.store.at(1)',
            '(0..=65).map(|generation|Entity{index:1,generation}).find(|e| w.alive(*e))')
        turns=(tests/'scope_turns.rs').read_text()
        turns=turns[turns.index('#[derive('):turns.index('fn refused(')]
        for name,scene in [('headless',headless),('turns',turns)]:
            source.write('\nmod '+name+' { use exact_game_core::*;\n'+scene+
                         (oracle/(name+'.rs')).read_text()+'\n}\n')
    env.update(FRAME_ABI=str(output/'abi/frames.rs'),CARGO_PKG_NAME='exact-game-core')
    run(2,'rustc','--edition=2021','-O','-Coverflow-checks=yes','-Adead_code','--extern',
        core_lib,*paths,
        '-Lnative=.','-lstatic=frames','order.rs')
    del env['CARGO_PKG_NAME']
    if mode=='bench':
        print('Two overlapping ranges, 2000 repetitions\nround,rust_ns,k_ns')
        import tempfile
        with tempfile.TemporaryFile() as log:
            proc=sp.Popen(['./order','bench'],stdout=log)
            _,status,usage=os.wait4(proc.pid,0)
            proc.returncode=os.waitstatus_to_exitcode(status)
            if proc.returncode: raise sp.CalledProcessError(proc.returncode,proc.args)
            log.seek(0)
            print(log.read().decode())
            rss=usage.ru_maxrss
            print('peak_rss_kib='+str(rss//1024 if sys.platform=='darwin' else rss))
        sys.exit()
    delta.harvest(game,run)
    run(2,'rustc','--edition=2021','-O','-Coverflow-checks=yes','--extern',
        core_lib,*paths,
        '-Lnative=.','-lstatic=frames',oracle/'generated.rs')
    generated=run(2,'./generated')
    Path('generated.log').write_text(generated)
    print('key inputs, valid, refused:',generated.strip(),flush=True)
    shutil.copyfile(oracle/'owners.rs','owners.rs')
    run(2,'rustc','--edition=2021','-O','-Coverflow-checks=yes','--extern',
        core_lib,*paths,'-Lnative=.','-lstatic=pair','-lstatic=staging','owners.rs')
    owners=run(2,'./owners')
    Path('owners.log').write_text(owners)
    print('owner inputs, equal, short pool refusals:',owners.strip(),flush=True)
    run(2,'rustc','--edition=2021','-O','--extern',core_lib,
        *paths,oracle/'keys.rs')
    encoded=run(2,'./keys')
    assert encoded and encoded==(oracle/'keys.txt').read_text()
    rows = run(2,'./order')
    for name in ['world','fold','outside','headless','turns']:
        trace=''.join(x[len(name)+1:] for x in rows.splitlines(True) if x.startswith(name+' '))
        assert trace and trace==(oracle/(name+'.txt')).read_text()
    rows = ''.join(x for x in rows.splitlines(True) if x.startswith('['))
    Path('order.txt').write_text(rows)
    assert rows==(oracle/'order.txt').read_text()


def fold_tests():
    tests=[(oracle/'shared.lsrk').read_text()]
    prior=0
    for i,line in enumerate((oracle/'fold.txt').read_text().splitlines()):
        n,first,second,ran,added,changed,kept,total=map(int,line.split())
        if i%4==0: prior=0
        tests += [f'pub fn test_gc_frames_fold_{i}() -> bool:',
                  f'\treturn gc_frames_test_folds(n: {n}, first: {first}, second: {second}, prior: {prior}, ran: {ran}, added: {added}, changed: {changed}, kept: {kept}, sum: {total})']
        prior=first
    return tests


def fold_replay():
    core=Path(env.get('FRAMES_CORE',home.parent))
    fixture=(oracle/'replay.lsrk').read_text()
    parts=[(core/'reads/recorder.lsrk').read_text(),(home/'shared.lsrk').read_text(),
           fixture[fixture.index('pub fn test_gc_frames_shared'):fixture.index('pub fn test_gc_frames_boundaries')],
           fixture[fixture.index('fn gc_frames_test_folds'):fixture.index('fn gc_frames_outside_step')]]
    return check_cases('\n'.join(parts+fold_tests())+'\n')


def replay_body():
    tests = []
    for i,line in enumerate((oracle/'order.txt').read_text().splitlines()):
        src, dst = map(json.loads,line.split('|'))
        n = len(src)
        body = [f'pub fn test_gc_frames_order_{i}() -> bool:',f'\tvar ids: FixedArray[u32, {max(n,1)}]=fixed_new()']
        if n>100:
            assert src==dst==list(range(n))
            body.append(f'\tfor j in 0..<{n}: ids[j]=j')
        else:
            body.extend(f'\tids[{j}]={x}' for j,x in enumerate(src))
        body += [f'\tlet result=gc_frames_order(edit ids: ids.as_mut_slice().take_mut({n}), force: false)',
                 f'\tif result.count!={len(dst)}: return false']
        if n>100:
            body += [f'\tfor j in 0..<{n}:','\t\tif ids[j]!=j: return false']
        else:
            body.extend(f'\tif ids[{j}]!={x}: return false' for j,x in enumerate(dst))
        body.append('\treturn '+('result.comparisons==0' if src==sorted(src) else 'result.comparisons>0'))
        tests.extend(body)
    trace = (oracle/'world.txt').read_text().splitlines()
    payload = ''.join('\\x%02x'%int(x) for line in trace for x in line.split())
    tests.append((oracle/'replay.lsrk').read_text().replace('WORLD_DATA',payload))
    tests.extend(fold_tests())
    tests.append((oracle/"limits.lsrk").read_text())
    tests.append((oracle/"publication.lsrk").read_text())
    rows=(oracle/'outside.txt').read_text().splitlines()
    assert rows and len(rows)%4==0
    for i in range(len(rows)//4):
        payload=''.join('\\x%02x'%int(x) for line in rows[i*4:i*4+4] for x in line.split())
        tests += [f'pub fn test_gc_frames_outside_{i}() -> bool:',
                  f'\treturn gc_frames_test_outside(b"{payload}")']
    if mode=='mutation' and env.get('FRAMES_SUBJECT') not in ('scopes','present','driver','targets'):
        return library()+'\n'+'\n'.join(tests)+'\n'+extra.cases()+'\n'+delta.cases()+'\n'
    return library(False)+'\n'+'\n'.join(tests)+'\n'


def extra_body():
    return library()+'\n'+extra.cases()+'\n'+delta.cases()+'\n'


def check_cases(body):
    Path('tests.lsrk').write_text(body)
    if mode=='mutation' or (mode in owned.subjects and env.get('KMUTATE_ROOT')):
        body=body.replace('pub fn test_gc_', '@export_abi\npub fn test_gc_')
        Path('mutate.lsrk').write_text(body)
        run(2,laser,'build','mutate.lsrk','--target=wasm32','--dev','--lean','-o','tests.wasm')
        tested=body.count('pub fn test_gc_frames_')
        assert tested
        print(run(2,'node',oracle/'wasm.mjs',str(tested)))
        return tested
    from parity import checked
    log=run(2,laser,'test','tests.lsrk','--json','--native-timeout-ms','3600000')
    Path('tests.log').write_text(log)
    n=checked(log,'tests.lsrk')
    assert n==body.count('pub fn test_gc_frames_') and n>0
    print(n,'three-arm tests passed',flush=True)
    if mode not in ('replay','extra','folds'):
        src=Path('tests.lsrk').read_text()
        Path('wasm.lsrk').write_text(src.replace('pub fn test_gc_', '@export_abi\npub fn test_gc_'))
        run(2,laser,'build','wasm.lsrk','--target=wasm32','--release','--lean','-o','tests.wasm')
        print(run(2,'node',oracle/'wasm.mjs',str(n)))
    return n


if mode in owned.subjects:
    owned.check(mode,check_cases,False)
    sys.exit()
if mode=='inputs':
    saved=json.loads((home/'evidence.json').read_text())
    r=saved['rungs']
    from adapter.receipt import adapter_digest
    mismatches=[]
    if r['3'].get('adapter_sha256') != adapter_digest():
        mismatches.append('adapter files changed')
    if r['3'].get('answer_substitutions_refused') != len(r['3']['runtime_entries']):
        mismatches.append('adapter answer control count changed')
    for name,src,digest in [
        ('library',library(),saved['library_sha256']),
        ('main',replay_body(),r['2']['replay_sha256']),
        ('extra',extra_body(),r['2']['extra_sha256']),
        ('warm',warm.body(home,home.parent),r['2'].get('warm_sha256')),
        ('adapter',bridge(),r['3']['source_sha256'])]:
        actual=hashlib.sha256(src.encode()).hexdigest()
        if actual!=digest:
            mismatches.append(f'{name} changed: {digest} -> {actual}')
    for name in owned.subjects:
        if owned.digest(name)!=r['2'].get(name,{}).get('sha256'):
            mismatches.append(name+' changed')
    for key,value in owned.tool_hashes().items():
        if saved.get(key)!=value: mismatches.append(key+' changed')
    if saved['compiler_pin']!=pin():
        mismatches.append('compiler pin changed')
    if mismatches:
        sys.exit('Stale evidence. Rerun ./check.sh and review the new receipt.\n'+'\n'.join(mismatches))
    print('Recorded compiler, library, main, extra and adapter inputs match.')
    sys.exit()
if mode=='warm' or (mode=='mutation' and env.get('FRAMES_SUBJECT')=='warm'):
    owned.link("staging")
    check_cases(warm.body(home,Path(env.get('FRAMES_CORE',home.parent))))
    sys.exit()
if mode=='folds':
    fold_replay()
    sys.exit()
if mode=='extra':
    check_cases(extra_body())
    sys.exit()
if mode=='mutation' and env.get('FRAMES_SUBJECT')=='keys':
    core=Path(env.get('FRAMES_CORE',home.parent))
    parts=[(core/p).read_text() for p in ['vendor/game/data/text.lsrk',*extra.codec,'looks/decisions.lsrk']]
    body=extra.key_cases()
    check_cases('\n'.join(parts+[(home/'keys.lsrk').read_text(),body]))
    sys.exit()
if mode in ('replay','mutation'):
    check_cases(replay_body())
    sys.exit()
compiler=pin()
tools=owned.tool_hashes()
stats=build()
stats["games"]=owned.build(run)
if mode=='build':
    sys.exit()
harvest()
field_runs=field.measure(run)
closed={}
for subject in owned.subjects:
    (output/subject).mkdir()
    os.chdir(output/subject)
    closed[subject]=owned.check(subject,check_cases,True)
    os.chdir(output)
n=check_cases(replay_body())
(output/'extra').mkdir()
os.chdir(output/'extra')
more=check_cases(extra_body())
(output/'warm').mkdir()
os.chdir(output/'warm')
instances=warm.harvest(Path(env['RUST_TREE'])/'game',commands['2'])
(output/'instances.txt').write_text(instances)
cost=field.harvest(Path('present_cost.log').read_text())
assert cost==(oracle/'field.txt').read_text()
(output/'field.txt').write_text(cost)
owned.link('staging')
Path('whole.lsrk').write_text(warm.body(home,home.parent))
run(2,laser,'build','whole.lsrk','--target=native64','--release','--lean','--emit-abi','warm_abi','--static-lib','libwhole.a')
shutil.copyfile(oracle/'warm.rs','warm.rs')
shutil.copyfile(oracle/'warm.txt','warm.txt')
run(2,'rustc','--edition=2021','-O','-Coverflow-checks=yes','-Lnative=.',
    '-lstatic=whole','warm.rs','-o','native')
assert run(2,'./native')==(oracle/'warm.txt').read_text()
retained=check_cases(warm.body(home,home.parent))
os.chdir(output)
result = dict(compiler_pin=compiler,exact3_pin=env.get('EXACT3_PIN') or
              (Path(env['KPORT'])/'exact3-pin').read_text().strip(), host=platform.platform(),
              rustc=run(1,'rustc','--version').strip(),
              library_sha256=hashlib.sha256(library().encode()).hexdigest(),
              rungs={'1':dict(**stats, commands=commands['1']),
                     '2':dict(tests=n+more+retained,main=n,additional=more,warm=retained,commands=commands['2'])})
integrated=output/'bridge'
integrated.mkdir()
for src in [*owned.providers('pair'),home.parent/'shared/meter.lsrk']:
    shutil.copyfile(src,integrated/src.name)
    assert src.read_bytes()==(integrated/src.name).read_bytes()
(integrated/'frames.lsrk').write_text(bridge())
run(3,laser,'build','frames.lsrk','--release','--lean','--target=native64',
    '--emit-abi','abi','--static-lib','libframes.a',cwd=integrated)
# Two Cargo jobs and one mutation replay at a time.
sp.run(['python3','-B',oracle/'mutate.py','extra'],cwd=output/'extra',check=True)
sp.run(['python3','-B',oracle/'mutate.py','warm'],cwd=output/'warm',check=True)
with sp.Popen(['python3','-B',oracle/'mutate.py']) as faults:
    print(run(3,'bash',oracle/'adapter/check.sh',cwd=integrated),flush=True)
    print(run(3,'python3','-B',oracle/'adapter/timings.py',cwd=integrated),flush=True)
    if faults.wait():
        raise sp.CalledProcessError(faults.returncode, faults.args)
finish(result,output,integrated)
r=result['rungs']['2']
r['vectors']['fixes']=len(Path('fixes.txt').read_text().splitlines())
r['vectors']['table']=len(Path('warm/table.txt').read_text().splitlines())
r['field_runs']=field_runs
for name,entry in closed.items():
    r[name]=dict(tests=entry['tests'],sha256=entry['sha256'])
    r[name]['sample']=owned.sample(name,entry['witnesses'])
    r['vectors'][name]=len(Path(name+'.txt').read_text().splitlines())
    r['tests']+=entry['tests']
    r['witnesses'].extend(entry['witnesses'])
    r['mutations_refused']+=len(entry['witnesses'])
    r['commands'].append(f'(cd {name} && laser test tests.lsrk) for each row in oracle/{name}.tsv')
assert tools==owned.tool_hashes()
result.update(tools)
assert compiler==pin()
if env.get('KPORT') and (Path(env['KPORT'])/'compiler-pin').exists():
    assert compiler==(Path(env['KPORT'])/'compiler-pin').read_text().strip()
(output/'main.json').write_text(json.dumps(result,indent=2)+'\n')
