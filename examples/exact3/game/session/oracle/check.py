"""Build K independently and compare with the pinned, unmodified workspace."""
from concurrent.futures import ThreadPoolExecutor
from collections import Counter
import hashlib, json, os, platform, re, shutil, struct, subprocess, sys, tempfile
from pathlib import Path as P
from sources import joined

env=os.environ
env["CARGO_PROFILE_RELEASE_LTO"]="false"
laser=env["LASER"]
target=P(env["CARGO_TARGET_DIR"]).resolve()
target.mkdir(parents=True,exist_ok=True)
tmp=tempfile.TemporaryDirectory(dir=target,prefix="session_")
w=P(tmp.name)
env["TMPDIR"]=str(w)
if shutil.which("llvm-ar"):
    (w/"ar").symlink_to(shutil.which("llvm-ar"))
    env["PATH"]=str(w)+os.pathsep+env["PATH"]
results=P(env['SESSION_RESULTS'])
compiler=env.get('K_PIN') or env['LASER_PIN']
if env.get('LASER_PIN'):
    assert compiler==env['LASER_PIN'], 'inconsistent compiler pins'
proof=dict(exact3=env['EXACT3_PIN'],compiler=compiler,
           compiler_sha256=hashlib.sha256(P(laser).read_bytes()).hexdigest(),
           host=platform.platform(),commands=[])
def run(*args,cwd=None,mutant=False,extra=None):
    cmd=list(map(str,args))
    desc=' '.join(cmd).replace(str(P.cwd())+'/', '')
    for path,name in [(str(w),'$WORK'),(str(target),'$CARGO_TARGET_DIR'),
                      (env.get('RUST_TREE','<unset>'),'$RUST_TREE'),(laser,'$LASER')]:
        desc=desc.replace(path,name)
    if cwd:
        where=str(cwd).replace(str(w),'$WORK').replace(env['RUST_TREE'],'$RUST_TREE')
        desc='cd '+where+' && '+desc
    if extra and 'CARGO_PKG_NAME' in extra:desc=desc.replace('rustc ', 'CARGO_PKG_NAME=exact-game-session rustc ')
    proof['commands'].append(desc)
    p=subprocess.run(cmd,cwd=cwd,env={**env,**(extra or {})},text=True,
                     stdout=subprocess.PIPE,stderr=subprocess.PIPE if '--message-format=json' in cmd else subprocess.STDOUT)
    if mutant:
        if not p.returncode or 'FAIL test_gs_' not in p.stdout:
            raise RuntimeError(desc+' mutation survived or failed to compile\n'+p.stdout)
    elif p.returncode:
        raise RuntimeError(desc+'\n'+p.stdout+(p.stderr or ''))
    return p.stdout

def join(files):
    code=joined(files)
    names=Counter(re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',code,re.M))
    assert all(n==1 for n in names.values()),names.most_common(5)
    return code
src=join(P('join').read_text().split())
k=w/'session.lsrk'
k.write_text(src)
run(laser,'verify',k,'--lean','--json')
b=json.loads(run(laser,'build',k,'--release','--lean','--emit-abi',w/'abi',
                 '--symbol-prefix','session_', '--static-lib',w/'libsession.a','--json'))
assert b['verification_mode']=='lean4'
proof['rung1']=dict(functions=len(b['portable_k']['functions']),approved=b['lean_approved'],
                    residual=b['lean_total']-b['lean_approved'],ir=b['ir_hash'])
wasm=w/'session.wasm'
run(laser,'build',k,'--release','--lean','--target=wasm32','-o',wasm)
proof['rung1']['source_sha256']=hashlib.sha256(src.encode()).hexdigest()
provider=P('vendor/game/input')
input_build=w/'provider'
input_build.mkdir()
input_k=input_build/'input.lsrk'
input_k.write_text(join([provider/file for file in (provider/'modules').read_text().split()]))
hub=json.loads(run(laser,'build',input_k,'--release','--lean','--emit-abi',input_build/'abi',
                   '--static-lib',w/'libinput.a','--json'))
assert hub['verification_mode']=='lean4'
proof['provider']=dict(path='game/input',ir=hub['ir_hash'],approved=hub['lean_approved'],
                       residual=hub['lean_total']-hub['lean_approved'])
print(proof['rung1'],flush=True)
if 'build' in sys.argv:
    sys.exit(0)
r=P(env['RUST_TREE']).resolve()/'game'
import runtime
bindings=w/'abi/session.rs'
if 'bench' not in sys.argv:
    runtime.instrument(bindings,w/'traced.rs')
    bindings=w/'traced.rs'
rlib=w/'libsession_k.rlib'
run('rustc','--edition=2021','--crate-name','session_k','--crate-type','rlib',
    bindings,'-L',w,'-lstatic=session','-o',rlib,cwd=r)
# The view index owner is its own native build (an --owner build selects one
# owner per archive). Replay it against the pinned views.rs index, then link
# its binding into the overlay as slots_k.
import slots
slots_work=w/'slots'
owner=json.loads(run(*slots.build(laser,slots_work)))
assert owner['verification_mode']=='lean4'
proof['slots']=dict(approved=owner['lean_ir']['approved'],
                    residual=owner['lean_ir']['total']-owner['lean_ir']['approved'],
                    replay=slots.replay(r,slots_work))
print(proof['slots'],flush=True)
slots_rlib=w/'libslots_k.rlib'
run('rustc','--edition=2021','--crate-name','slots_k','--crate-type','rlib',
    slots_work/'abi/slots.rs','-L',slots_work,'-lstatic=slots','-o',slots_rlib,cwd=r)
def compile_rust(source,output,release=False):
    # Resolve dependencies from this exact build, including Linux proc macros.
    packages=['exact-game-session']
    if source.name in ['inputs.rs','moves.rs','scene.rs','fuzz.rs']:
        packages.append('exact-game-core')
    if source.name in ['inputs.rs','fuzz.rs']:
        packages.extend(['exact-gpu-device','exact-game-input'])
    args=[flag for package in packages for flag in ('-p',package)]
    messages=run('cargo','build','--offline','--locked','--message-format=json',
                 *args,*(['--release'] if release else []),cwd=r)
    libs={}
    directories=set()
    for line in messages.splitlines():
        item=json.loads(line)
        if item['reason']!='compiler-artifact':continue
        name=item['target']['name']
        for file in map(P,item['filenames']):
            if file.suffix in ('.rlib','.rmeta','.so','.dylib','.dll','.a'):
                directories.add(file.parent)
            if file.suffix=='.rlib' and name in {p.replace('-','_') for p in packages}:
                libs[name]=file
    options=['-O','-Coverflow-checks=yes','--extern',f'session_k={rlib}'] if release else ['--test']
    if source.name=='scene.rs':options.remove('--test')
    for package in packages:
        lib=package.replace('-','_')
        options+=['--extern',f'{lib}={libs[lib]}']
    run('rustc','--edition=2021',*options,source,
        *['-Ldependency='+str(x) for x in sorted(directories)],'-o',output,cwd=r,
        extra={'CARGO_PKG_NAME':'exact-game-session'} if source.name=='scene.rs' else None)

if 'bench' in sys.argv:
    compile_rust(P('oracle/bench.rs').resolve(),w/'bench',True)
    print(run(w/'bench'),end='')
    src_dir=r/'session/src'
    (w/'moves.rs').write_bytes(P('oracle/moves.rs').read_bytes())
    (w/'projected.rs').write_bytes(P('oracle/adapter/held.rs').read_bytes())
    (w/'held.rs').write_bytes((src_dir/'held.rs').read_bytes())
    (w/'contact.rs').write_text('fn contact('+(src_dir/'tape.rs').read_text().split('pub(crate) fn contact(')[1])
    compile_rust(w/'moves.rs',w/'moves',True)
    print(run(w/'moves'),end='')
    travel=(src_dir/'devices/travel.rs').read_text()
    units=(src_dir/'devices.rs').read_text()
    code=units[units.index('fn units('):units.index('crate::refusal::refusals!')]
    code+=travel[travel.index('#[derive(Default, Clone)]'):travel.index('#[derive(Default)]')]
    (w/'stock.rs').write_text(code)
    (w/'projected_travel.rs').write_bytes(P('oracle/adapter/travel.rs').read_bytes())
    (w/'stages.rs').write_bytes(P('oracle/stages.rs').read_bytes())
    compile_rust(w/'stages.rs',w/'stages',True)
    print(run(w/'stages'),end='')
    sys.exit(0)

def run_fuzz():
    # fuzz.rs includes with_content.rs, the lib.rs body policies.harvest wrote.
    import policies
    policies.with_content(r/'session/src',w)
    shutil.copyfile('oracle/fuzz.rs',w/'fuzz.rs')
    compile_rust(w/'fuzz.rs',w/'fuzz',True)
    out=run(w/'fuzz',cwd=r)
    line=next(l for l in reversed(out.splitlines()) if l.startswith('{'))
    summary=json.loads(line)
    print('Generated differential:',summary,flush=True)
    return summary

if 'fuzz' in sys.argv:
    run_fuzz()
    sys.exit(0)

(w/'cases.rs').write_text((r/'session/tests/clock.rs').read_text().replace('//!','//').replace('use exact_game_session::Clock;',''))
(w/'clock.rs').write_bytes(P('oracle/clock.rs').read_bytes())
compile_rust(w/'clock.rs',w/'clock')
trace=w/'clock.csv'
summary=run(w/'clock','--test-threads=1',cwd=r,extra={'TRACE':str(trace)})
if 'capture-clock' in sys.argv:
    print(trace.read_text(),end='')
    sys.exit(0)
assert trace.read_bytes()==P('oracle/clock.csv').read_bytes(),'clock vector drift'
cases=[]
for line in trace.read_text().splitlines():
    op,arg,n,p,seed,hz,rest,period,until=map(int,line.split(','))
    if op==0: cases.append(bytearray())
    cases[-1]+=struct.pack('<IQQIIBBxxII',op,arg,n,p,hz,seed,rest,period,until)
def literal(data):
    return 'b"'+''.join('\\x%02x'%b for b in data)+'"'
tests=P('oracle/clock.lsrk').read_text()+'\n'
for i,case in enumerate(cases):
    tests+=f'pub fn test_gs_trace_{i}() -> bool:\n\treturn gs_replay_clock({literal(case)})\n'
proof['rung2']=dict(clock_harness=int(re.search(r'(\d+) passed',summary)[1]),
                    clock_rows=len(trace.read_text().splitlines()),
                    clock_wasm=int(run('node','oracle/wasm.js',wasm,trace)),mutations=[])
import inputs, floats
actual=floats.observations(inputs.harvest(r,w,compile_rust,run))
if 'capture' in sys.argv:
    print(actual,end='')
    sys.exit(0)
assert actual==floats.observations(P('oracle/inputs.txt').read_text())
proof['rung2']['inputs']=len(actual.splitlines())
proof['rung2']['operations']=Counter(line.split()[1 if line.startswith('check ') else 0] for line in actual.splitlines())
proof['rustc']=run('rustc','--version',cwd=r).strip()
proof['rung2']['policy_rows']=sum(line.startswith('check ') for line in actual.splitlines())
clock_tests=tests
input_tests=inputs.replay(actual)+P('oracle/seed.lsrk').read_text()
tests+=input_tests
test=w/'replay.lsrk'
test.write_text(src+'\n'+tests)
result=run(laser,'test',test)
print(result,flush=True)
proof['rung2']['three_arm']=int(re.search(r'(\d+)/\d+ passed',result)[1])
proof['rung2']['generated']=run_fuzz()
if 'test' in sys.argv: sys.exit(0)
def integrate():
    overlay=w/'overlay'
    # The pinned input adapter supplies its original declarations and copies
    # the scratch workspace. Session edits touch only this copy.
    run('python3',provider/'oracle/adapter/prepare.py',
        extra=dict(R=str(r),W=str(input_build),OVERLAY=str(overlay)))
    run('python3','oracle/adapter/prepare.py',r.parent,overlay)
    flags=f'-Lnative={w} -Lnative={slots_work} -Ldependency={w} --extern=session_k={rlib} --extern=slots_k={slots_rlib}'
    proof['integration_environment']=dict(RUSTFLAGS=flags.replace(str(w),'$WORK'),
        RUSTDOCFLAGS=flags.replace(str(w),'$WORK'),CARGO_TARGET_DIR='$WORK/integrated',W='$WORK/provider',
        R='$RUST_TREE/game',OVERLAY='$WORK/overlay')
    proof['stock_probe_environment']=dict(CARGO_TARGET_DIR='$WORK/stock-build')
    extra=dict(RUSTFLAGS=flags,RUSTDOCFLAGS=flags,CARGO_TARGET_DIR=str(w/'integrated'))
    proof['rung3']={}
    calls=set()
    def observed(*args,**kwargs):
        return runtime.record(run(*args,**kwargs),calls)
    tests=r/'session/tests'
    for path in tests.rglob('*.rs'):
        assert path.read_bytes()==(overlay/'game/session/tests'/path.relative_to(tests)).read_bytes()
    proof['rung3']['stock']={}
    for package in ['exact-game-session','exact-game-hosted']:
        stock_out=run('cargo','test','--offline','--locked','-p',package,cwd=r)
        stock_counts=re.findall(r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored;',stock_out)
        assert stock_counts and sum(int(a) for a,_ in stock_counts)>0
        proof['rung3']['stock'][package]=dict(passed=sum(int(a) for a,_ in stock_counts),
                                              ignored=sum(int(b) for _,b in stock_counts))
        output=observed('cargo','test','--offline','--locked','-p',package,cwd=overlay/'game',extra=extra)
        counts=re.findall(r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored;',output)
        assert counts and sum(int(a) for a,_ in counts)>0
        proof['rung3'][package]=dict(passed=sum(int(a) for a,_ in counts),ignored=sum(int(b) for _,b in counts))
        assert proof['rung3'][package]==proof['rung3']['stock'][package]
        assert proof['rung3'][package]['ignored']==0
        print(package,proof['rung3'][package],flush=True)
    # Replay both full-size report cases on the native ABI. Use the
    # original test's bounds and refusal, as the two indexes count
    # different operations. Small exact tables run on all three arms.
    law=['cargo','test','--offline','--locked','-p','exact-game-session',
         '--lib','report::tests','--','--nocapture','--test-threads=1']
    def report_law(output):
        assert 'test result: ok. 2 passed' in output
        rows=[list(map(int,m)) for m in re.findall(
            r'report[.]colours N=(\d+): comparisons=(\d+) moves=(\d+) work=(\d+)',output)]
        assert [r[0] for r in rows]==[1024,8192]
        for n,comparisons,moves,total in rows:
            limit=n*(n.bit_length()-1)
            assert comparisons<=4*limit and moves<=2*limit and total==comparisons+moves
        seed=re.search(r'N = 1024: (\d+) moves exceed 20480',output)
        assert seed and int(seed[1])>20480
        return dict(rows=rows,seed_moves=int(seed[1]))
    stock=report_law(run(*law,cwd=r))
    replay=report_law(observed(*law,cwd=overlay/'game',extra=extra))
    assert stock==json.loads(P('oracle/report-law.json').read_text())
    proof['rung3']['report_law']=dict(rust=stock,native=replay)
    example=['cargo','run','--offline','--locked','-p','exact-game-session','--example','elapsed_level']
    before=run(*example,cwd=r).splitlines()[-1]
    after=observed(*example,cwd=overlay/'game',extra=extra).splitlines()[-1]
    assert before==after
    proof['rung3']['elapsed_level']=after
    def scene(tree):
        return (tree/'session/examples/appkit/session.rs').read_text()+'\n'+P('oracle/appkit.rs').read_text()
    (w/'scene.rs').write_text(scene(r))
    compile_rust(w/'scene.rs',w/'scene')
    stock=run(w/'scene',cwd=r).splitlines()[-1]
    (overlay/'game/session/examples/scene.rs').write_text(scene(overlay/'game'))
    replay=observed(*example[:-1],'scene',cwd=overlay/'game',extra=extra).splitlines()[-1]
    assert stock==replay
    proof['rung3']['appkit_trace']=replay
    import probe
    proof['rung3']['suite_calls']=sorted(calls)
    # R9: the unchanged suites call exactly the recorded K exports. A reverted
    # adapter entry drops its own call (oracle/entries.py) and fails here.
    expected=set(P('oracle/abi-observed.txt').read_text().split())
    assert calls==expected,('suite K calls changed',sorted(calls-expected),sorted(expected-calls))
    proof['rung3']['private_probe']=probe.exercise(r,w,overlay,extra,run,observed)
    proof['rung3']['abi']=runtime.inventory(calls)
    assert calls, 'no K ABI calls observed during integration tests'
    proof['rung3']['reachability']=runtime.validate(proof['rung3']['abi'], clock_tests + input_tests + P('oracle/guards.lsrk').read_text())

def mutations():
    # Only colour tests call the report codec and its private dependencies.
    common=join(x for x in P('join').read_text().split()
                if x!='colours.lsrk' and '/snapshot/006/' not in x and x!='vendor/game/data/index.lsrk')
    def witness(line):
        name,old,new=line.split('\t')
        old,new=(v.replace(r'\n','\n').replace(r'\t','\t') for v in (old,new))
        assert name not in proof['rung2']['mutations']
        assert src.count(old)==1,(old,src.count(old))
        directory=w/('fault-'+name)
        directory.mkdir()
        bad=directory/'mutant.lsrk'
        module,=[f for f in P('join').read_text().split() if old in P(f).read_text()]
        focus={'devices.lsrk':'units|hostpad','data.lsrk':'axis|resume|control|binding|raw|same|query','travel.lsrk':'units|travel|wheel|blend|source|drive','held.lsrk':'hold|take','lib.lsrk':'pixels|policy_withcontent','deliver.lsrk':'queue|delivery',
               'work.lsrk':'work','advance.lsrk':'advance|split','settings.lsrk':'settings|volume|restore|no_capacity|binding_failure'}
        for file,tests_for_file in {
            'live':'draw_request','views':'safe', 'origin':'splitblob|content', 'arrive':'open|bound|encodings',
            'hosted':'rebuild|supported|reopen','keys':'keys|key_request','publications':'history|changed|publication',
            'tape':'queue|retry|commit|attach|detach','reload':'kept|reconcile','refusal':'refusal',
            'seed':'seeded','report':'paint|edge','colours':'colours','examples':'walk|key|level|pending'
        }.items():
            focus[file+'.lsrk']='policy_('+tests_for_file+')'
        if module=='clock.lsrk':
            focused=clock_tests+''.join(t for t in re.split('(?=pub fn test_gs_)',input_tests) if t.startswith('pub fn test_gs_policy_clock_can_live'))
        else:
            parts=re.split('(?=pub fn test_gs_)',input_tests)
            focused=parts[0]+''.join(t for t in parts[1:] if re.match('pub fn test_gs_('+focus[module]+')',t))
        program=src if module=='colours.lsrk' else common
        assert program.count(old)==1
        bad.write_text(program.replace(old,new)+'\n'+focused)
        print('Checking',name,flush=True)
        output=run(laser,'test',bad,mutant=True,extra={'TMPDIR':str(directory)})
        return name,output
    lines=P('oracle/mutations.tsv').read_text().splitlines()
    assert len(set(l.split()[0] for l in lines))==len(lines)
    with ThreadPoolExecutor(max_workers=2) as mutants:
        results=list(mutants.map(witness,lines))
    for name,output in results:
        proof['rung2'].setdefault('witnesses',{})[name]=re.search('FAIL (test_gs_[a-zA-Z0-9_]+)',output)[1]
        proof['rung2']['mutations'].append(name)
    print('Rejected',proof['rung2']['mutations'],flush=True)
if 'differential' in sys.argv:
    mutations()
    print(json.dumps(proof,indent=2))
    sys.exit(0)
with ThreadPoolExecutor(max_workers=1) as pool:
    integration=pool.submit(integrate)
    mutations()
    integration.result()
(results/'evidence.json').write_text(json.dumps(proof,indent=2)+'\n')
