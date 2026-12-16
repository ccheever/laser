from results import evidence, output
from probes import bypass,forwarding
from reference import text_stress,group_stress,keys_stress,float_stress,actions_stress,admission_stress
from fixtures import wharf,bundle,launch,gates
import hashlib,json,os,platform,re,subprocess,sys,tempfile
from pathlib import Path as P
from reference import publication,command_stress,metrics,capture,reload,events,restore,screen,examples,atlas,store,script,shelf,display,turn,pointer,names,command,writer,codecs,pacing
from replay import program,joined

env=os.environ
laser=env['LASER']
target=P(env['CARGO_TARGET_DIR']).resolve()
target.mkdir(parents=True,exist_ok=True)
tmp=tempfile.TemporaryDirectory(dir=target,prefix='native_')
work=P(tmp.name)
env['TMPDIR']=str(work)
files=P('modules').read_text().split()
def run(*args,fail=False,cwd=None):
    args=list(map(str,args))
    desc=' '.join(args).replace(laser,'$LASER').replace(str(work),'$WORK')
    if env.get('RUST_TREE'): desc=desc.replace(str(P(env['RUST_TREE']).resolve()),'$RUST_TREE')
    desc=desc.replace(str(target),'$CARGO_TARGET_DIR')
    commands.append(desc if len(desc)<800 else desc.split(' -Ldependency=')[0]+' -Ldependency=<Cargo artifact directories>')
    r=subprocess.run(args,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,cwd=cwd)
    if fail:
        if r.returncode==1: return r.stdout
    elif not r.returncode: return r.stdout
    raise RuntimeError(desc+'\n'+r.stdout)

def test_entry(path,mutant=False):
    raw=run(laser,'test',path,'--json','--native-timeout-ms','3600000',fail=mutant)
    report=json.loads(raw)
    assert report['test_report_version']==2 and report['entry_errors']==0,raw
    entry,=report['entries']
    assert entry['path']==str(path) and entry['status']=='complete' and not entry['error'],raw
    assert report['arms']==['native-o3','native-asan-ubsan','pilot']
    tests=entry['tests']
    expected=re.findall(r'(?m)^(?:pub )?fn (test_\w+)\(',path.read_text())
    assert tests and sorted(expected)==sorted(t['name'] for t in tests)
    assert all(t['status'] in ('passed','failed') for t in tests),raw
    failed=[t['name'] for t in tests if t['status']=='failed']
    assert report['failed']==len(failed) and report['passed']+len(failed)==len(tests)
    if mutant:
        assert not report['ok'] and any(name.startswith('test_gn_') for name in failed),raw
    else:
        assert report['ok'] and not failed,raw
    return len(tests)

commands=[]
if 'replay' in sys.argv:
    src=work/'test.lsrk'
    src.write_text(program(sys.argv[2:] or files))
    print(test_entry(src),'tests passed on three arms')
    sys.exit()
if 'build' not in sys.argv:
    rust=P(env['RUST_TREE']).resolve()/'game/native/src'
def vectors(name,code,extra=()):
    path=work/(name+'.rs')
    path.write_text(code)
    exe=work/name
    run('rustc','--edition=2021','-C','overflow-checks=yes',path,'-o',exe,*extra)
    r=subprocess.run([exe],capture_output=True,text=True)
    if r.returncode: raise RuntimeError(r.stderr)
    data=r.stdout
    commands.append('$WORK/'+name)
    if name=='codecs':
        for f in ('png','envelope'):
            p=P('oracle',f+'.txt')
            subset=''.join(line for line in data.splitlines(True) if line.startswith('png ')==(f=='png'))
            if 'record' in sys.argv: (output/p.name).write_text(subset)
            assert p.read_text()==subset,f
        return len(data.splitlines())
    p=P('oracle',name+'.txt')
    if 'record' in sys.argv: (output/p.name).write_text(data)
    assert p.read_text()==data,name
    return len(data.splitlines())
if 'record' in sys.argv:
    if len(sys.argv)>2:
        for name in sys.argv[2:]: print(vectors(name,globals()[name](rust)))
        sys.exit()
    print(vectors('gates',gates(rust)))
    print(vectors('launch',launch(rust)))
    print(vectors('bundle',bundle(rust)))
    print(vectors('wharf',wharf(rust)))
    print(vectors('publication',publication(rust)))
    print(vectors('pacing',pacing(rust)))
    print(vectors('writer',writer(rust)))
    print(vectors('command',command(rust)))
    print(vectors('names',names(rust)))
    print(vectors('pointer',pointer(rust)))
    print(vectors('turn',turn(rust)))
    print(vectors('display',display(rust)))
    print(vectors('shelf',shelf(rust)))
    print(vectors('script',script(rust)))
    print(vectors('store',store(rust)))
    print(vectors('atlas',atlas(rust)))
    print(vectors('examples',examples(rust)))
    print(vectors('screen',screen(rust)))
    print(vectors('restore',restore(rust)))
    print(vectors('events',events(rust)))
    print(vectors('reload',reload(rust)))
    print(vectors('capture',capture(rust)))
    print(vectors('metrics',metrics(rust)))
    print(vectors('codecs',codecs(rust)))
    sys.exit()
source=joined(files)
k=work/'native.lsrk'
k.write_text(source)
run(laser,'verify',k,'--lean','--json')
b=json.loads(run(laser,'build',k,'--release','--lean','--emit-abi',work/'abi','--static-lib',work/'libgn.a','--json'))
assert b['verification_mode']=='lean4'
generated=(work/'abi/native.rs').read_text()
compiler=re.search(r'generated by laserc \(git ([a-f0-9]+)\)',generated)
assert compiler and env['K_PIN'].startswith(compiler[1]),'generated ABI compiler disagrees with K_PIN'
run(laser,'build',k,'--release','--lean','--target=wasm32','-o',work/'native.wasm')
if 'build' in sys.argv:
    print(env['K_PIN'],b['ir_hash'],b['lean_approved'],'approved',b['lean_total']-b['lean_approved'],'residual',flush=True)
    sys.exit()
proof=dict(compiler=env['K_PIN'],exact3=env['EXACT3_PIN'],
           rustc=run('rustc','--version').strip(),host=platform.platform(),
           binary=hashlib.sha256(P(laser).read_bytes()).hexdigest(),
           rung1=dict(commands=commands.copy(),approved=b['lean_approved'],residual=b['lean_total']-b['lean_approved'],
           functions=len(b['portable_k']['functions']),ir=b['ir_hash'],source=hashlib.sha256(source.encode()).hexdigest()))
print(proof['rung1'],flush=True)
commands.clear()
if 'metadata' in sys.argv:
    from adapter.overlay import overlay
    stage=overlay(rust.parents[2],work)
    run('cargo','metadata','--offline','--locked','--format-version','1','--no-deps',cwd=stage)
    print('Overlay metadata OK')
    sys.exit()

binding=work/'libnative.rlib'
def bindings():
    run('rustc','--crate-name','native','--crate-type','rlib','--edition=2021','-O',
        work/'abi/native.rs','-L',work,'-lstatic=gn','-o',binding)
if 'bench' in sys.argv:
    bindings()
    (work/'bench.rs').write_text(metrics(rust,bench=True))
    run('rustc','--edition=2021','-O','-Coverflow-checks=yes',work/'bench.rs','--extern','native='+str(binding),'-o',work/'bench')
    print(run(work/'bench'),end='')
    sys.exit()
if 'integrate' in sys.argv:
    saved=json.loads(evidence.read_text())
    for key in ('compiler','exact3','binary','rung1','rustc'):
        assert proof[key]==saved[key],key
    proof=saved
else:
    counts={'gates':vectors('gates',gates(rust)),'launch':vectors('launch',launch(rust)),'bundle':vectors('bundle',bundle(rust)),'wharf':vectors('wharf',wharf(rust)),'publication':vectors('publication',publication(rust)),'capture':vectors('capture',capture(rust)), 'reload':vectors('reload',reload(rust)), 'events':vectors('events',events(rust)), 'restore':vectors('restore',restore(rust)), 'screen':vectors('screen',screen(rust)), 'examples':vectors('examples',examples(rust)), 'atlas':vectors('atlas',atlas(rust)), 'store':vectors('store',store(rust)), 'script':vectors('script',script(rust)), 'shelf':vectors('shelf',shelf(rust)), 'display':vectors('display',display(rust)), 'turn':vectors('turn',turn(rust)), 'pointer':vectors('pointer',pointer(rust)), 'names':vectors('names',names(rust)), 'command':vectors('command',command(rust)), 'writer':vectors('writer',writer(rust)), 'pacing':vectors('pacing',pacing(rust)), 'metrics':vectors('metrics',metrics(rust)), 'codecs':vectors('codecs',codecs(rust))}
    bindings()
    # Exercise the exact adapter with overflow checks and debug assertions
    # independently enabled. Capture both the panic and the resulting state.
    scene=(rust.parent/'examples/atlas/scene.rs').read_text()
    operation='w.resource_mut::<Animation>().0'
    original=next(line.strip() for line in scene.splitlines() if operation in line)
    tick=P('oracle/advance.rs').read_text().replace('// PINNED',original.replace(operation,'*tick'))
    (work/'advance.rs').write_text(P('oracle/adapter/advance.rs').read_text()+tick)
    proof['overflow']=[]
    for debug in ('yes','no'):
        for checks in ('yes','no'):
            run('rustc','--edition=2021','-O','-Cdebug-assertions='+debug,'-Coverflow-checks='+checks,
                work/'advance.rs','--extern','gn='+str(binding),'-o',work/'advance')
            result=run(work/'advance').strip()
            assert ('overflow='+str(checks=='yes').lower()) in result,result
            proof['overflow'].append(result)
    stress=codecs(rust).split('fn main()')[0]+P('oracle/stress.rs').read_text()
    (work/'stress.rs').write_text(stress)
    run('rustc','--edition=2021','-O','-Coverflow-checks=yes',work/'stress.rs','--extern','native='+str(binding),'-o',work/'stress')
    proof['stress']=[run(work/'stress').strip()]
    for label,code in [('admission_stress',admission_stress(rust)),('actions_stress',actions_stress(rust)),('float_stress',float_stress(rust)),('keys_stress',keys_stress(rust)),('group_stress',group_stress(rust)),('text_stress',text_stress(rust)),('names_stress',names(rust).split('fn main()')[0]+P('oracle/names_stress.rs').read_text()),
                       ('command_stress',command_stress(rust))]:
        path=work/(label+'.rs')
        path.write_text(code)
        run('rustc','--edition=2021','-O','-Cdebug-assertions=yes','-Coverflow-checks=yes',
            path,'--extern','native='+str(binding),'-o',work/label)
        proof['stress'].append(run(work/label).strip())
    print(proof['stress'],flush=True)
    suite=work/'replay.lsrk'
    suite.write_text(program(files))
    total=test_entry(suite)
    print(total,'tests passed on three arms',flush=True)
    assert total>=sum(counts.values())
    mutations=[
     ('pointer','scale_bits|0x0008000000000000','scale_bits'),
     ('manifest', 'if dst.len<64', 'if dst.len<=64'),
     ('assets', 'b" (assets/"', 'b" (asset/"'),
     ('preview', 'if plan<3', 'if plan<=3'),
     ('animation', 'and not checked', 'and checked'),
     ('finish', 'if refused:', 'if not refused:'),
     ('stages', 'sec>15', 'sec>=15'),
     ('refusal', 'need=need-5', 'need=need-4'),
     ("polling","if tags[i]==2 and shown","if tags[i]!=2 and shown"),
     ('malformed', 'if gn_start_coded(cause)', 'if not gn_start_coded(cause)'),
     ('choice', 'if selection==2', 'if selection==3'),
     ('polling', 'if tags[i]==1', 'if tags[i]!=1'),
     ('admission','if status==0: return 0','if status==1: return 0'),
     ('transaction','if txn.request==5 and next==5','if txn.request==5 or next==5'),
     ('actions','if p<=255 and at>digits','if p<255 and at>digits'),
     ('timing','if position-u32_to_f64(lo)>=0.5', 'if position-u32_to_f64(lo)>0.5'),
     ('submission','if not current: return 0','if current: return 0'),
     ('notices','if dst.len<25','if dst.len<=25'),
     ('groups','if not gn_group_less(bytes:,rows:,a: x,b: ids[j]): break','if false: break'),
     ('groups','if r.start>r.mid','if r.start>=r.mid'),
     ('groups','or r.mid>r.end','or r.mid>=r.end'),
     ('groups','or r.end>bytes.len','or r.end>=bytes.len'),
     ('keys','if suspend:', 'if not suspend:'),
     ('groups','if order!=0: return order<0','if order!=0: return order>0'),
     ('groups','keys[used-1]==k','keys[used-1]!=k'),
     ('ledger','if counts.frames==0: flags=1','if counts.frames!=0: flags=1'),
     ('pointer','if op==2: state[0]=state[0]&1','if op==1: state[0]=state[0]&1'),
     ('pointer','if previous==0: return 5','if previous==0: return 6'),
     ('store','if base_compare(a:,b:)<0: s[3]','if base_compare(a:,b:)>0: s[3]'),
     ('store','if step==1 or step==5:','if step==1:'),

     ('gates','if linux: return 0','if not linux: return 0'),
     ('launch','if reply==0: return 5','if reply==0: return 4'),
     ('bundle','if missing: return 3','if not missing: return 3'),
     ('wharf','index>=7','index>=6'),
     ('publication','rounds: 1)\n\treturn gd_finish(v: h','rounds: 2)\n\treturn gd_finish(v: h'),
     ('publication','if (bits&0x7f800000)!=0x7f800000','if (bits&0x7f800000)==0x7f800000'),
     ('publication','key.len>=4','key.len>4'),
     ('publication','if entries>4096: return 4096','if entries>4096: return 4097'),
     ('publication','r>zero and b>zero','r>=zero and b>zero'),
     ('publication','(flags&24)==24','(flags&24)!=0'),
     ('publication','if not ok: return 10','if not ok: return 7'),
     ('reload','v.len>=5','v.len>5'),
     ('command','if gn_equal(word:, other: b"RebuildSkipped")','if false'),
 ('capture','if low<s[i]','if low>s[i]'),
 ('reload','s[colon]!=58','s[colon]==58'),
 ('events','kind==9 and not early','kind==9 and early'),
 ('restore','request==4 and empty','request==4 and not empty'),
 ('screen','if not apple:', 'if apple:'),
 ('examples','if not present:','if present:'),
 ('atlas','x%4==1+x/4','x%4==2+x/4'),
 ('store','s[1]==1 and seed==2','s[1]==0 and seed==2'),
 ('script','s[0]<state[0]','s[0]<=state[0]'),
 ('shelf','end-start>17','end-start>18'),
     ('display','tries>=3','tries>=2'),
     ('turn','streak>=4','streak>4'),
     ('pointer','scale*16.0','scale*15.0'),
     ('names','xdg[0]==47','xdg[0]!=47'),
     ('command','targets[count-1]>=v[0]','targets[count-1]>v[0]'),
     ('metrics','>=0.5','>0.5'),
     ('writer','attempt<1023','attempt<=1023'),
     ('pacing','elapsed_seconds>=1', 'elapsed_seconds>1'),
     ('pacing','1000000000000/', '100000000000/'),
     ('pacing','step.nanos=1', 'step.nanos=2'),
     ('png','bytes<=65535','bytes<65535'),
     ('png','if flipped:', 'if not flipped:'),
     ('envelope','save>room','save>=room'),
     ('metrics','r==255 and g==255','r==254 and g==255'),
     ('metrics','>=threshold','>threshold'),
     ('metrics','if x<half','if x<=half'),
    ]
    for name in files:
        assert any(m[0]==name for m in mutations)
    def mutate(i):
        name,old,new=mutations[i]
        print('mutating',name,old,flush=True)
        bad=work/f'mutant{i}.lsrk'
        src=program([name])
        assert old in src
        bad.write_text(src.replace(old,new,1))
        test_entry(bad,mutant=True)
    from concurrent.futures import ThreadPoolExecutor
    with ThreadPoolExecutor(max_workers=min(2,int(env.get('GN_TEST_JOBS','2')))) as jobs:
        list(jobs.map(mutate,range(len(mutations))))
    assert proof['binary']==hashlib.sha256(P(laser).read_bytes()).hexdigest(), 'compiler changed during check'
    proof['rung2']=dict(commands=commands.copy(),vectors=counts,tests=total,arms=3,
                        mutations_refused=len(mutations),mutations=mutations,reference='Original pinned function bodies in isolation')
    proof['rung3']=None
    evidence.write_text(json.dumps(proof,indent=2)+'\n')
if 'isolated' not in sys.argv:
    from adapter.overlay import overlay
    commands.clear()
    result=run('cargo','build','--offline','--locked','-p','exact-game-native','--message-format=json',cwd=rust.parents[1])
    artifacts=[json.loads(line) for line in result.splitlines() if line.startswith('{')]
    libs=[P(file) for a in artifacts if a.get('reason')=='compiler-artifact' for file in a['filenames'] if file.endswith(('.rlib','.dylib','.so'))]
    reference=next(f for f in libs if f.name.startswith('libexact_game_native'))
    options=['--extern','exact_game_native='+str(reference)]+['-Ldependency='+str(d) for d in sorted(set(f.parent for f in libs))]
    session=next(f for f in libs if f.name.startswith('libexact_game_session'))
    durable=next(f for f in libs if f.name.startswith('libexact_game_durable'))
    options+=['--extern','exact_game_session='+str(session),'--extern','exact_game_durable='+str(durable)]
    linked={name:vectors(name,func(rust,linked=True),options) for name,func in [('metrics',metrics),('codecs',codecs),('command',command),('script',script),('store',store)]}
    proof['linked']=dict(vectors=linked,commands=commands.copy())
    evidence.write_text(json.dumps(proof,indent=2)+'\n')
    commands.clear()
    game=overlay(rust.parents[2],work)
    proof['platform']={'host':sys.platform,'not_run':(['Linux Vulkan executor'] if sys.platform=='darwin' else ['Metal executor','live editor on macOS'])}
    proof['bypass']=bypass(work,run)
    proof['bypass']['discarded_results']=forwarding(work,run)
    proof['bypass']['commands']=commands.copy()
    commands.clear()
    from integration import packages, record, test, stock_failures
    observed={}
    for package in packages:
        directory=work/package
        log,code=test(package,game,directory,target)
        observed[package]=(log,code,directory)
    ok=record(proof,game.parent,work,target,observed)
    # The fixture programs can still refer to the private Cargo tree.
    # Replay their child cases while the tree is present. Do not read
    # old integration evidence after an earlier compiler or Cargo error.
    if not proof['rung3']['packages']['exact-game-native']['exit']:
        subprocess.run([sys.executable,'-B','oracle/children.py'],check=True)
    if not ok:
        # Distinguish host failures also seen in stock from regressions.
        # Preserve the original exit and require successful linked tests.
        proof=json.loads(evidence.read_text())
        proof['stock_comparison']=stock_failures(proof,rust.parents[1],target)
        evidence.write_text(json.dumps(proof,indent=2)+'\n')
        subprocess.run([sys.executable,'-B','oracle/audit.py'],check=True)
        sys.exit(1)
else:
    evidence.write_text(json.dumps(proof,indent=2)+'\n')
