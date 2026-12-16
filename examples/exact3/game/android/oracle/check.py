"""Rebuild from the portable sources and compare with the pinned workspace."""
import json
import os
import platform
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

root = Path.cwd()
oracle = root / 'oracle'
env = os.environ
work = Path(tempfile.mkdtemp(prefix='android-'))
mode = sys.argv[1] if len(sys.argv)>1 else 'all'
laser = env['LASER']
evidence = {'host': platform.platform(), 'commands': []}
dependencies = {'hosted':['vendor/base/text','vendor/game/data/types','vendor/game/data/text','vendor/game/data/digest','vendor/game/session/data'],'input':['vendor/base/libm/roots','vendor/android/shell/view','vendor/android/shell/input'],'save':['vendor/base/fields','vendor/base/number'],'facts':['vendor/game/host/types','vendor/game/host/view']}
dependencies['hosted']+=dependencies['save']
dependencies['readings']=dependencies['save']+['vendor/base/text','vendor/game/data/text']
dependencies['pump']=['carrier']
dependencies['carrier']=['pump']
dependencies['ring']=['hosted-ring']
dependencies['dispatch']=['pump','carrier']
dependencies['lifecycle']=dependencies['input']+['input','pump','carrier','pressure','dispatch']
dependencies['target']=['vulkan']
dependencies['outputs']=['host']
dependencies['files']=dependencies['readings']+['readings']
dependencies['contacts']=dependencies['input']+['input']
def parts(name):
    return dependencies.get(name,[])+['types',name]
modules = dependencies['hosted']+dependencies['input']+dependencies['facts']+['types','pressure','facts','keys','audio','vulkan','save','pump','carrier','dispatch','contacts','ring','files','host','outputs','input','hosted','readings','target','product','lifecycle','bake']
vectors = {'pressure':13,'keys':17,'facts':60,'audio':23,'vulkan':8,'save':73,'pump':30,'host':12,'input':36,'hosted':94,'readings':386,'bake':212,'dispatch':4,'contacts':12,'ring':21,'files':256}

def run(*args, cwd=work, refusal=False):
    cmd = [str(x) for x in args]
    display = ' '.join(cmd).replace(laser,'$LASER').replace(str(root),'.').replace(str(work),'$WORK')
    evidence['commands'].append(display)
    p = subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE, text=True)
    if (p.returncode != 0) != refusal:
        print(p.stdout[-3000:])
        raise RuntimeError(display + ' exited ' + str(p.returncode))
    return p.stdout

def available(name):
    # The Rust crate does not export the Vulkan module on macOS.
    return name!='vulkan' or platform.system() in ('Linux','Android')

def rust(mixed=False):
    tree = Path(env['RUST_TREE']).resolve()
    if mixed:
        target=Path(env['CARGO_TARGET_DIR']).resolve()
        game=target/'ga-overlay/game'
        directory=work/'mixed'
        directory.mkdir()
        evidence['commands'].append('Run the same Rust oracle in the mixed workspace and compare all library vector bytes')
    else:
        directory=work
        game=tree/'game'
    artifacts = run('cargo','build','--offline','--locked',*(['--release'] if mode=='bench' else ['--features','readings']),'-p','exact-game-android',
                    '--message-format=json', cwd=game)
    libs = {}
    for line in artifacts.splitlines():
        msg = json.loads(line)
        if msg['reason']=='compiler-artifact':
            for path in msg['filenames']:
                if path.endswith(('.rlib','.so','.dylib')):
                    libs[msg['target']['name']]=Path(path)
    options = ['rustc','--edition=2021','-O','-C','overflow-checks=yes']
    if mixed: options.extend(['--cfg','ga_mixed'])
    for name,path in libs.items():
        options.extend(['-L','dependency='+str(path.parent),'--extern',f'{name}={path}'])
    if mode not in ['bench','math'] and not mixed:
        from probes import check_calls
        check_calls(work,oracle,options,evidence)
    env['GA_API']=str(work/'abi/api.rs')
    if mode!='bench' and not mixed:
        assert 'libm' in libs
        subprocess.run(options+['-L','native='+str(work),'-l','static=ga',oracle/'hypot.rs','-o','hypot'],cwd=directory,check=True)
        evidence['commands'].append('rustc -O -C overflow-checks=yes oracle/hypot.rs with Cargo libm and libga.a')
        evidence['hypot']=run('./hypot').strip()
        print(evidence['hypot'],flush=True)
        if mode=='math': sys.exit()
    for key,file,start,end in [('GA_HEADER','src/save.rs','const MAGIC:', 'fn missing<'),('GA_RING','src/hosted.rs','pub struct Readings<T', 'impl Readings {'),('GA_FRAME_HOST','tests/android_host.rs','struct Clocks','#[test]'),('GA_PICTURES','src/pump.rs','    fn picture(id:', '    /// The readings of one turn')]:
        code=(tree/'game/android'/file).read_text()
        a=code.index(start)
        (work/key).write_text(code[a:code.index(end,a)])
        env[key]=str(work/key)
    if not mixed and mode!='bench':
        audio_source=(tree/'game/android/src/audio.rs').read_text()
        (work/'audio-source.rs').write_text(audio_source[audio_source.index('use exact_game_host'):])
        env['GA_AUDIO']=str(work/'audio-source.rs')
        from overflow import overflow
        overflow(work,oracle,options,evidence)
    env['TMPDIR']=str(directory)
    program='bench' if mode=='bench' else 'answers'
    subprocess.run(options+['-L','native='+str(work),'-l','static=ga',oracle/(program+'.rs'),'-o',program],cwd=directory,check=True)
    evidence['commands'].append('rustc -O -C overflow-checks=yes oracle/'+program+'.rs with Cargo artifacts and libga.a')
    answers=run('./'+program,cwd=directory)
    print(answers)
    if mixed:
        for name in vectors:
            if name=='bake' or not available(name): continue
            assert (directory/(name+'.bin')).read_bytes()==(work/(name+'.bin')).read_bytes(),name
        evidence['mixed_library_vectors']=sum(v for k,v in evidence['vectors'].items() if k!='bake' and available(k))
    else:
        evidence['native_oracle']=answers.splitlines()

def join(names):
    out=[]
    if 'types' in names:
        types=(root/'types.lsrk').read_text()
        (work/'types.lsrk').write_text(types)
    for name in names:
        if name=='types': continue
        if name=='hosted-ring':
            text=(root/'hosted.lsrk').read_text()
            a=text.index('pub fn ga_ring(')
            out.append(text[a:text.index('@export_abi',a)])
            continue
        text=(root/(name+'.lsrk')).read_text()
        out.append(re.sub(r'^from "(fields|types)\.lsrk" import .*','',text,flags=re.M))
    if 'types' in names:
        used=set(re.findall(r'\bGa\w+', '\n'.join(out)))
        if 'GaDispatch' in used: used.add('GaQueue')
        if 'GaNotice' in used: used.add('GaEvent')
        if used: out.insert(0,'from "types.lsrk" import '+', '.join(sorted(used)))
    return '\n'.join(out)+'\n'

def replay(names):
    src=join(names)
    counts={}
    for name,width in vectors.items():
        if name not in names: continue
        if names==parts("lifecycle") and name!="dispatch": continue
        data=(oracle/(name+'.bin')).read_bytes()
        assert len(data)>0 and not len(data)%width
        counts[name]=len(data)//width
        src+='const ga_'+name+'_data: Slice[u8]=b"'+''.join('\\x%02x'%i for i in data)+'"\n'
        tests=join(['oracle/'+name])
        if names==parts('lifecycle'): tests=tests.split('pub fn test_ga_dispatch()')[0]
        src+=tests
    if 'lifecycle' in names: src+=join(['oracle/lifecycle'])
    if 'target' in names: src+=join(['oracle/target'])
    if 'product' in names: src+=join(['oracle/product'])
    if 'outputs' in names: src+=join(['oracle/outputs'])
    if names==modules: evidence['vectors']=counts
    return src

def test(src,refusal=False):
    (work/'test.lsrk').write_text(src)
    j=json.loads(run(laser,'test','test.lsrk','--native-timeout-ms','30000','--json',refusal=refusal))
    assert j['test_report_version']==2 and j['entry_errors']==0
    assert [entry['path'] for entry in j['entries']]==['test.lsrk']
    assert all(entry['status']=='complete' for entry in j['entries']),j['entries']
    if refusal:
        assert j['failed'] and not j['entry_errors'], j
    else:
        assert j['passed'] and j['ok'], j
    return j['passed']

def negative_contacts(name='contacts'):
    source=join(parts(name))+join(['oracle/'+name+'-invalid'])
    (work/'test.lsrk').write_text(source)
    j=json.loads(run(laser,'test','test.lsrk','--json',refusal=True))
    assert j['entry_errors']==0 and len(j['entries'])==1 and j['entries'][0]['status']=='complete',j
    assert j['failed']==len(j['entries'][0]['tests']) and j['failed']>0,j
    evidence[name+'_preconditions']=j['failed']

def fast_lock(name):
    from sweep_hash import replay_signature
    import inspect
    driver=''.join(inspect.getsource(f) for f in (parts,join,replay,test,negative_contacts,run))
    invalid=join(['oracle/'+name+'-invalid']) if name in ['contacts','outputs'] else ''
    return replay_signature(name,replay(parts(name)),invalid,driver)

print(work,flush=True)
if mode=='lock-replays':
    from sweep_hash import index, verify
    rows=json.loads(index.read_text())
    for name in rows: verify(name,env['LASER_PIN'])
    (oracle/'sweeps/replays.json').write_text(json.dumps({name:fast_lock(name) for name in rows},indent=2,sort_keys=True)+'\n')
    sys.exit()
if mode=='joined':
    print(test(replay(modules)))
    sys.exit()
if mode=='replay':
    if sys.argv[2] in ['contacts','outputs']: negative_contacts(sys.argv[2])
    print(test(replay(parts(sys.argv[2]))))
    sys.exit()
def vendor():
    seen=[]
    latest=max((root.parents[1]/'base/snapshot').glob('[0-9][0-9][0-9]'))
    evidence['base_snapshot']=latest.name
    for path in sorted((root/'vendor').rglob('*')):
        if not path.is_file(): continue
        rel=path.relative_to(root/'vendor')
        source=root.parents[1]/rel
        if rel.parent==Path('base'):
            source=latest/source.name
            print(rel,'checking snapshot',latest.name)
        assert source.read_bytes()==path.read_bytes(),rel
        seen.append(str(rel))
    return seen

evidence['vendor']=vendor()

api=join(modules)
(work/'api.lsrk').write_text(api)
evidence['laser']=run(laser,'--version').strip()
assert env['LASER_PIN'] in evidence['laser']
run(laser,'build','api.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libga.a')
if mode not in ['k','integrate']:
    evidence.update(exact3=env['EXACT3_PIN'],rustc=run('rustc','--version').strip())
    assert evidence['rustc'].startswith('rustc 1.100.1 '),evidence['rustc']
    rust()
    if mode!='bench':
        from cli import capture, generated
        from alsa import audio
        if platform.system()=='Linux': audio(Path(env['CARGO_TARGET_DIR'])/'alsa')
        generated(work,oracle,run,evidence,1000000)
        run('cargo','build','--offline','--locked','--example','bake_shaders','-p','exact-game-android','--features','readings',cwd=Path(env['RUST_TREE']).resolve()/'game')
        (work/'bake.bin').write_bytes(capture(work,'reference'))
        evidence['example_successful_write']=(work/'reference/drift.meta').is_file()
    if mode=='bench': sys.exit()
    for name in vectors:
        if not available(name):
            evidence.setdefault('not_run',[]).append('Rust '+name+' reference and mixed comparison (target gated)')
            continue
        path=name+'.bin'
        if mode=='record': (oracle/path).write_bytes((work/path).read_bytes())
        assert (oracle/path).read_bytes()==(work/path).read_bytes(),path
negative_contacts()
negative_contacts('outputs')
negative_contacts('lifecycle')
suite=replay(modules)
evidence['three_arm_tests']=test(suite)
for target in ['native64','wasm32']:
    j=json.loads(run(laser,'verify','api.lsrk','--target='+target,'--lean','--json'))
    assert j['ok'] and j['lean_certify_ok']
    evidence[target]=dict(approved=j['lean_approved_sites'], residual=j['lean_total_sites']-j['lean_approved_sites'],functions=j['total_fns'])
exports=[]
for name in re.findall(r'^pub fn (test_\w+)\(',suite,re.M):
    exports.extend(['--wasm-export','laser_'+name])
if platform.system()=='Darwin' and not shutil.which('wasm-ld') and not env.get('LASER_WASM_CC'):
    evidence.setdefault('not_run',[]).append('Wasm link and execution (no wasm-ld on macOS)')
else:
    # Clang 18 otherwise emits an unresolved memmove for nested row copies.
    if env.get('LASER_WASM_CC'): env.setdefault('LA_WASM_CLANG',env['LASER_WASM_CC'])
    env['LASER_WASM_CC']=str(oracle/'wasm-cc.py')
    evidence['commands'].append('LASER_WASM_CC=oracle/wasm-cc.py (Clang -mbulk-memory)')
    run(laser,'build','test.lsrk','--target=wasm32','--release','--lean','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=4194304',*exports,'-o','test.wasm')
    evidence['wasm_tests']=int(run('node',oracle/'run.mjs'))
    assert evidence['wasm_tests']==evidence['three_arm_tests']
if mode=='k':
    print(evidence['three_arm_tests'],'tests',evidence['native64'],evidence.get('wasm_tests',evidence.get('not_run')))
    sys.exit()
if mode in ['integrate','all']:
    from integrate import integrated
    integrated(work,evidence)
    if mode=='integrate': sys.exit()
    rust(mixed=True)
mutants={'lifecycle':('if kind==1: row.op=4','if kind==1: row.op=3'),'product':('if opening: return 5','if opening: return 4'),'target':('if resize: op=3','if resize: op=2'),'outputs':('order.start+1','order.start+2'),'pressure':('api>=34','api>34'),'keys':('==code','!=code'),'facts':('w>8192','w>=8192'),'audio':('a.backoff*2','a.backoff*3'),'vulkan':('if failed: return 5','if failed: return 2'),'save':('left.serial>right.serial','left.serial>=right.serial'),'pump':('id<first.id','id<=first.id'),'host':('count==ga_outputs','count!=ga_outputs'),'input':('a.id>=32','a.id>32'),'hosted':('axis==3','axis==2'),'readings':('n>64','n>=64'),'bake':('i+1<total','i+1<=total'),'carrier':('if ended: return 1','if ended: return 2'),'dispatch':('if n<8','if n<0'),'contacts':('if first and ga_spare(s)<2','if first and ga_spare(s)<65'),'ring':('if hashes and','if hashes or'),'files':('if op==16:\n','if op==116:\n')}
for name,(a,b) in mutants.items():
    source=replay(parts(name))
    assert source.count(a)==1
    test(source.replace(a,b),True)
evidence['mutants_refused']=list(mutants)
# Keep the independent reviewer's exact substitutions. The 2001 clamp
# (m3) is unreachable by doubling and is documented with the equivalents.
review={
    'm1':('pressure','status<=0','status<0'),
    'm2':('keys','==code: return i+1','==code: return i'),
    'm4':('facts','back>=n+1.0','back>n+1.0'),
    'm5':('audio','if reply==2: a.disabled','if reply==3: a.disabled'),
    'm6':('pressure','next.memory=0\n\treturn next','next.memory=next.thermal\n\treturn next'),
    'm7':('facts','h>8192','h>8193'),
    'm8':('audio','ga_sat(a.reconnects)','a.reconnects+1'),
    'm9':('audio','a.retry=a.backoff','a.retry=a.backoff+1'),
    'open_failure_overflow':('audio','ga_sat(a.failures)','a.failures+1'),
}
for label,(name,a,b) in review.items():
    source=replay(parts(name))
    assert source.count(a)==1,label
    test(source.replace(a,b),True)
evidence['audit_mutants_refused']=list(review)
evidence['rungs']={
    '1':dict(verified=['native64','wasm32'],functions=evidence['native64']['functions']),
    '2':dict(rows=sum(evidence['vectors'].values()),tests=evidence['three_arm_tests'],
             builds=['optimized','sanitizer with forced checks','Pilot'],mutants=len(mutants)+len(review)),
    '3':dict(achieved=False, mixed='mixed_tests' in evidence,
             reason='Android dependents have zero tests and the overlay retains Rust bodies.'),
}
if mode=='all':
    import csv
    import collections
    from sweep_hash import verify
    locks=json.loads((oracle/'sweeps/replays.json').read_text())
    assert locks.keys()==mutants.keys()
    sweeps={}
    evidence['sweep_inputs']={}
    for name in mutants:
        with (oracle/'sweeps'/(name+'.tsv')).open() as f:
            entries=list(csv.DictReader(f,delimiter='\t'))
        assert entries
        counts=collections.Counter(entry['result'] for entry in entries)
        assert not counts.keys()-{'refused','SURVIVED'},counts
        for row in entries:
            assert row['source'].strip() in (root/row['file']).read_text().splitlines()[int(row['line'])-1],row
            if row['result']=='SURVIVED':
                reason=row['file']+'\t'+row['line']+'\t'
                assert reason in (root/'mutation-survivors.tsv').read_text(),row
        evidence['sweep_inputs'][name]=verify(name,env['LASER_PIN'])
        assert locks[name]==fast_lock(name),f'Changed replay inputs for {name}'
        evidence['sweep_inputs'][name]['replay_sha256']=locks[name]
        sweeps[name]=counts
    evidence['archived_kmutate_sweeps']=sweeps
    evidence['sweep_recipe']='kmutate FILE.lsrk --root . --fast "./check.sh replay FILE" --run "./check.sh joined" --max 40 --jobs 1 --out FILE.tsv'
print(evidence['vectors'],evidence['native64'])
(root/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
