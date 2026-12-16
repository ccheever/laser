from pathlib import Path
import signing, parts, overlay, audit, hybrid, bypass as negative
import csv, json, os, platform, re, subprocess, sys, tempfile

env = os.environ
laser = env['LASER']
work = Path(env['CARGO_TARGET_DIR']).resolve() / 'android-tool'
work.mkdir(parents=True, exist_ok=True)
env['TMPDIR'] = str(work)
mode = sys.argv[1] if len(sys.argv) > 1 else 'check'
sources = [Path('vendor/base')/(part+'.lsrk') for part in 'text fields number radix pull json digest toml/position toml/reader'.split()]
sources += sorted(Path('.').glob('*.lsrk'))+sorted(Path('native_views').glob('*.lsrk'))
sources += [Path('vendor')/(p+'.lsrk') for p in ['plan/code/layout','engine/core-plan/types','modules/schema/wire','modules/schema/android','engine/core-plan/display/common','engine/core-plan/display/promotions','engine/core-link/predicates']]
vectors = Path('oracle/world.vec')

def run(*cmd, **kw):
    result = subprocess.run(cmd, stdout=subprocess.PIPE, text=True, **kw)
    if result.returncode:
        print(result.stdout[-3000:], file=sys.stderr)
        result.check_returncode()
    return result.stdout

def joined():
    return '\n'.join('\n'.join(line.expandtabs(2) for line in f.read_text().splitlines() if not line.startswith('from ')) for f in sources)+"\n"+signing.source().expandtabs(2)

def literal(data):
    return 'b"' + ''.join('\\x%02x'%c for c in data) + '"'

def replay():
    yield Path("oracle/state.lsrk").read_text()
    yield Path("oracle/gradle.lsrk").read_text()
    yield Path("oracle/fixture.lsrk").read_text()
    yield Path("oracle/tool.lsrk").read_text()
    yield Path("oracle/tables.lsrk").read_text()
    yield Path("oracle/dex_table.lsrk").read_text()
    yield Path("oracle/game_table.lsrk").read_text()
    yield Path("oracle/hybrid_table.lsrk").read_text()
    yield Path("oracle/abi_edges.lsrk").read_text()
    yield Path("oracle/verify.lsrk").read_text()
    yield Path("oracle/activity.lsrk").read_text()
    yield Path("oracle/fixture_capacity.lsrk").read_text()
    for guard in sorted(Path('oracle/guards').glob('*.lsrk')):
        yield guard.read_text()
    yield from parts.replay(literal)
    yield from hybrid.replay(literal)
    yield from hybrid.replay_after(literal)
    for i,row in enumerate(vectors.read_text().splitlines()):
        data, expected = row.split(' ')
        yield 'pub fn test_world_%d() -> bool:\n\treturn at_world_stem(%s)==%s\n'%(i,literal(bytes.fromhex(data)),expected)
    yield 'pub fn test_utf8_refusal() -> bool:\n\treturn at_world_stem(b"\\xff")==0x300000000\n'

class Disagreement(Exception): pass

def test(source, path):
    path.write_text(source+'\n'+'\n'.join(replay()).expandtabs(2))
    # One file per call. Native runs on a loaded machine can pass the default
    # five minutes; an invalidated entry is neither a pass nor a K failure.
    r = subprocess.run([laser,'test',path,'--json','--native-timeout-ms','3600000'],text=True,stdout=subprocess.PIPE)
    if not r.stdout.strip():
        raise RuntimeError(f'laser test exited {r.returncode} before producing a test report')
    report = json.loads(r.stdout)
    entries = report.get('entries', [])
    complete = [e for e in entries if e.get('status')=='complete']
    if any(e.get('status')=='invalidated' for e in entries):
        raise RuntimeError(f'laser test entry invalidated (timeout); run again: {[e.get("error") for e in entries]}')
    if report.get('entry_errors'):
        raise RuntimeError(f'laser test entry error: {report["entry_errors"]}')
    if not report['ok'] or report.get('failed'):
        if path.stem!="fault": print(report)
        raise Disagreement('three-arm mismatch')
    if report.get('test_report_version',1)>=2 and len(complete)!=1:
        raise RuntimeError(f'expected one complete entry, got {[(e.get("path"),e.get("status")) for e in entries]}')
    r.check_returncode()
    return {k:v for k,v in report.items() if k not in ('elapsed_ms','entries','failures','entry_errors')}

def integration(root,extra={}):
    command=['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-android-tool','--','--test-threads=1']
    proc=subprocess.run(command,cwd=root,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,env=dict(env,**extra))
    log=proc.stdout
    (work/('reference.log' if root==tree else 'adapter.log')).write_text(log)
    totals=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;',log)
    errors=[line for line in log.splitlines() if line.startswith(('called `','error:', 'error[','test ')) and ('FAILED' in line or not line.startswith('test '))]
    if not totals or proc.returncode: print(log[-2400:],file=sys.stderr)
    failed,binaries=failures(log)
    return dict(command=' '.join(command),exit=proc.returncode,counts={k:sum(map(int,c)) for k,c in zip(('passed','failed','ignored'),zip(*totals))},failed=sorted(failed),binaries=binaries,errors=errors)
def failures(log):
    names=set(re.findall(r'(?m)^test (\S+) \.\.\. FAILED$',log))
    return names,len(re.findall(r'test result: ',log))
def wiring(root,trace):
    # The unmodified Rust tests must reach every K entry the staged adapter
    # names, and must fail when that entry returns without calling K.
    called=set(trace.read_text().split())
    named=set()
    for f in (root/'android/tool').rglob('*.rs'):
        if f.name!='android.rs':
            named|=set(re.findall(r'\bffi::((?:at|cl|ms)_\w+)',f.read_text()))
    with open('oracle/rung3-unreached.tsv') as rows:
        unreached={row['binding']:row['reached_by'] for row in csv.DictReader(rows,delimiter='\t')}
    assert named-called==set(unreached),dict(unreached_now=sorted(named-called),listed=sorted(unreached))
    log=(work/'adapter.log').read_text()
    base,results=failures(log)
    refused=[]
    poisoned=[]
    for name in sorted(named&called):
        for extra in ({},{'AT_POISON':'1'}):
            skipped=work/'skipped.txt'
            skipped.unlink(missing_ok=True)
            proc=subprocess.run(['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-android-tool','--','--test-threads=1'],
                cwd=root,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,env=dict(env,AT_SKIP=name,AT_SKIPPED=str(skipped),**extra))
            failed,count=failures(proc.stdout)
            marked=skipped.exists() and name in skipped.read_text().split()
            if marked and (failed-base or count<results):
                refused.append(name)
                if extra: poisoned.append(name)
                break
            print('adapter entry not load-bearing',name,extra,sorted(failed),count,flush=True)
    assert refused==sorted(named&called),sorted(set(named&called)-set(refused))
    return dict(named=len(named),called=sorted(named&called),refused_when_skipped=len(refused),refused_only_when_poisoned=poisoned,unreached=unreached)
if mode=="local":
    r=test(joined(),work/"suite.lsrk")
    print({k:v for k,v in r.items() if not isinstance(v,(list,dict))})
    sys.exit()
if mode=="mutant":
    with tempfile.TemporaryDirectory(dir=work) as d:
        test(joined(),Path(d)/'test.lsrk')
    sys.exit()

tree = Path(env.get('RUST_TREE','.') if mode=='build' else env['RUST_TREE']).resolve()
crate = tree/'android/tool'
src = crate/'src'
env['AT_WORLD'] = str(src/'world_table.rs')
env['AT_BIND'] = str(work/'abi/android.rs')
source = joined()
audit_counts=audit.scan(source)
print('source audit',audit_counts,flush=True)
def sweeps():
    """Recorded mutation sweeps hold while their inputs hash the same (WORKAROUNDS sweep item 3)."""
    import sweephash
    with open('oracle/mutations/sweep/MANIFEST.tsv') as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    stale=[r['file'] for r in rows if r['compiler']!=env['K_PIN'] or sweephash.digest(r['file'],r['group'])!=r['inputs_sha256']]
    return dict(recorded=len(rows),seeded=sum(int(r['seeded']) for r in rows),refused=sum(int(r['refused']) for r in rows),
        survived=sum(int(r['survived']) for r in rows),stale=stale)
if mode in ('check','harvest','sweeps'):
    swept=sweeps()
    print('sweeps',swept,flush=True)
    if mode=='sweeps': sys.exit(1 if swept['stale'] else 0)
    assert not swept['stale'], ('sweep inputs changed; sweep these files again', swept['stale'])
module = work/'android.lsrk'
module.write_text(source)
lib = work/'libandroid.a'
for path in Path('vendor/base').rglob('*.lsrk'):
    snapshot = sorted(Path('../../base/snapshot').glob('[0-9]*'))[-1]
    assert path.read_bytes()==(snapshot/path.relative_to("vendor/base")).read_bytes(),path
    print(path,snapshot.name,flush=True)
build = json.loads(run(laser,'build',module,'--release','--lean','--emit-abi',work/'abi','--static-lib',lib,'--json'))
if mode=='build':
    print(build)
    sys.exit()
bench = work/'world'
cmd = ['rustc','--edition=2021','-O','-L',str(work),'-l','static=android','-o',bench]
if mode=='bench':
    # Use the exact two Rust bodies in isolation so the compiler sees both sides at -O.
    ref = Path(env['AT_WORLD']).read_text()
    bodies = ref[ref.index('pub fn world_stem'):ref.index('/// Parse an app')]
    harness = work/'bench.rs'
    harness.write_text('mod exact_android_tool {type Result<T>=std::result::Result<T,String>;\n'+bodies+'}\ninclude!('+json.dumps(str(Path('oracle/world.rs').resolve()))+');')
    run(*cmd,harness)
    pairs=[]
    for i in range(6):
        pair={}
        for side in (['rust','k'] if i%2==0 else ['k','rust']):
            p=subprocess.Popen([bench,side],stdout=subprocess.PIPE,text=True)
            line=p.stdout.read()
            _,status,usage=os.wait4(p.pid,0)
            p.returncode=os.waitstatus_to_exitcode(status)
            assert p.returncode==0
            name,n,ns=line.split()
            pair[name]=dict(calls=int(n),ns=int(ns),maxrss=usage.ru_maxrss)
        print(pair,flush=True)
        pairs.append(pair)
    Path('oracle/bench.json').write_text(json.dumps(dict(workload='world_stem',host=platform.platform(),rss_unit='bytes' if sys.platform=='darwin' else 'KiB',pairs=pairs),indent=2)+'\n')
    sys.exit()

cargo=['cargo','build','--offline','--locked','-p','exact-android-tool','--lib','--message-format=json']
def libraries(artifacts):
    """The -L and --extern arguments for one consistent set of Cargo libraries."""
    args=[]
    candidates={}
    for obj in artifacts:
        if obj['reason']!='compiler-artifact': continue
        for f in obj['filenames']:
            if f.endswith(('.rlib','.dylib','.so')):
                args+=['-L','dependency='+str(Path(f).parent)]
                if obj['target']['name'] in ('exact_android_tool','sha2','serde_json','serde','toml','ring','tempfile','exact_delivery') and f.endswith('.rlib'):
                    candidates.setdefault(obj['target']['name'],[])
                    if f not in candidates[obj['target']['name']]: candidates[obj['target']['name']].append(f)
    # Cargo builds serde twice (host build scripts and the target library) and
    # reports both in completion order. Keep the one set of libraries in which a
    # derive from `serde` is accepted by `toml`, `serde_json` and `exact_delivery`.
    probe=work/'externs.rs'
    probe.write_text('#[derive(serde::Deserialize,serde::Serialize)] struct P{_a:u8}\n'
        'fn _f(x:&exact_delivery::BinaryEnvelope)->bool{let _:Result<P,_>=toml::from_str("_a=1");let _:Result<P,_>=serde_json::from_str("{}");serde_json::to_vec(x).is_ok()}\nfn main(){}\n')
    names=sorted(candidates)
    for choice in itertools.product(*(candidates[n] for n in names)):
        trial=[a for n,f in zip(names,choice) for a in ('--extern',n+'='+f)]
        if subprocess.run([*cmd[:5],*args,*trial,'--emit=metadata','-o',work/'externs.rmeta',probe],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL).returncode==0:
            return args+trial
    raise RuntimeError('no consistent set of Cargo libraries for the oracle')
import itertools
cmd+=libraries([json.loads(x) for x in run(*cargo,cwd=tree).splitlines()])
run(*cmd,'oracle/world.rs')
measured={}
def compare(exe):
    result=subprocess.run([exe],text=True,capture_output=True)
    print(result.stderr,file=sys.stderr,flush=True)
    result.check_returncode()
    for line in result.stderr.splitlines():
        if not line.startswith('COUNT'): continue
        entry=re.fullmatch(r'COUNT (\w+) (\d+)',line)
        assert entry, line
        key,n=entry.groups()
        assert key not in measured and int(n)>=1_000_000,(key,n)
        measured[key]=int(n)
    return result.stdout
actual=compare(bench)
if mode in ('harvest','vectors'):
    vectors.write_text(actual)
assert actual==vectors.read_text(), 'world oracle drift'
parts.prepare(src,work)
if mode=='controls':
    print(negative.controls(work,cmd,run))
    sys.exit()
run(*cmd[:7],'-o',work/'parts' ,*cmd[9:],work/'parts.rs')
cases=compare(work/'parts')
if mode in ('harvest','vectors'): Path('oracle/parts.vec').write_text(cases)
assert cases==Path('oracle/parts.vec').read_text(), 'private oracle drift'
if mode=='overflow':
    # Release Rust wraps on integer overflow and the Cargo test profile
    # panics. The oracle above is built at -O (wrapping) for the verbatim
    # bodies and links the crate built by Cargo's dev profile (checked).
    # Rebuild with overflow checks on everywhere in the verbatim bodies, and
    # with them off in the crate, and require the same answers, so no
    # answer compared with K depends on the setting.
    checked=work/'parts-checked'
    run(*cmd[:7],'-C','overflow-checks=on','-o',checked,*cmd[9:],work/'parts.rs')
    on=subprocess.run([checked],text=True,capture_output=True)
    assert on.returncode==0 and on.stdout==cases,(on.returncode,on.stderr[-2000:])
    counts=lambda text:sorted(l for l in text.splitlines() if l.startswith('COUNT'))
    unchecked_env=dict(os.environ,CARGO_PROFILE_DEV_OVERFLOW_CHECKS='false',CARGO_TARGET_DIR=str(work/'wrapping'))
    wrapping=[json.loads(x) for x in subprocess.run(cargo,cwd=tree,env=unchecked_env,check=True,capture_output=True,text=True).stdout.splitlines()]
    externs=libraries(wrapping)
    off_bin=work/'parts-wrapping'
    run(*cmd[:7],'-C','overflow-checks=off','-o',off_bin,*externs,work/'parts.rs')
    off=subprocess.run([off_bin],text=True,capture_output=True)
    assert off.returncode==0 and off.stdout==cases,(off.returncode,off.stderr[-2000:])
    result=dict(compiler=env['K_PIN'],rustc=run('rustc','--version').strip(),cases=len(cases.splitlines()),
        checked=dict(flags='-O -C overflow-checks=on, crate dev profile (checked)',same_answers=True,counts=counts(on.stderr)),
        wrapping=dict(flags='-O -C overflow-checks=off, crate dev profile with CARGO_PROFILE_DEV_OVERFLOW_CHECKS=false',same_answers=True,counts=counts(off.stderr)))
    assert result['checked']['counts']==result['wrapping']['counts'] and result['checked']['counts']
    assert all(measured[l.split()[1]]==int(l.split()[2]) for l in result['checked']['counts'])
    Path('oracle/overflow.json').write_text(json.dumps(result,indent=1)+'\n')
    print(result)
    sys.exit()
if mode=='vectors': sys.exit()
if mode=='wiring':
    trace=work/'trace.txt'
    trace.unlink(missing_ok=True)
    staged=overlay.stage(tree,work)
    integration(staged,dict(AT_TRACE=str(trace)))
    print(json.dumps(wiring(staged,trace),indent=1))
    sys.exit()
if mode=='hybrid':
    # Iteration: the generated hybrid comparison alone, AT_HYBRID_CASES inputs.
    staged=overlay.stage(tree,work)
    print(json.dumps(hybrid.check(tree,work,staged,int(env.get('AT_HYBRID_CASES','20000'))),ensure_ascii=False,indent=1))
    print(json.dumps(hybrid.expectations(work,staged,int(env.get('AT_HYBRID_CASES','20000'))),ensure_ascii=False,indent=1))
    print(json.dumps(hybrid.helpers(work,staged,int(env.get('AT_HYBRID_CASES','20000'))),ensure_ascii=False,indent=1))
    print(json.dumps(hybrid.bake(work,staged,int(env.get('AT_HYBRID_CASES','20000'))),ensure_ascii=False,indent=1))
    if env.get('AT_HYBRID_HARVEST'):
        hybrid.VEC.write_text(hybrid.harvest(work))
        hybrid.transcripts(work,staged)
        hybrid.AFTER.write_text(hybrid.harvest_after(work))
    sys.exit()
if mode=='compare':
    print(negative.controls(work,cmd,run,adapter_only=True))
    print(json.dumps(measured,sort_keys=True))
    sys.exit()
# A silent early return at the Rust boundary has to fail a real comparison.
fault=work/'bypass.rs'
harness=Path('oracle/world.rs').read_text()
adapter=Path('oracle/adapter/world.rs').read_text()
fault.write_text(harness.replace('include!("adapter/world.rs");',adapter.replace(
    'ffi::at_world_stem(package.as_bytes()).unwrap()', '0u64')))
run(*cmd[:7],'-o',work/'bypass',*cmd[9:],fault)
bypass=subprocess.run([work/'bypass'],capture_output=True,text=True)
assert bypass.returncode and 'assertion' in bypass.stderr,bypass.stderr
bypassed=negative.controls(work,cmd,run)
replayed=test(source,work/'suite.lsrk')
wasm=json.loads(run(laser,'build',module,'--release','--lean','--target=wasm32','-o',work/'android.wasm','--json'))
run(laser,'build',work/'suite.lsrk','--release','--lean','--target=wasm32','-o',work/'suite.wasm','--json')
wasm_count=int(run('node','oracle/wasm.js',work/'suite.wasm'))
assert wasm_count==replayed['passed']
seeds=[('world_table.lsrk','first+11','first+10'),
    ('world_table.lsrk','if multiple: status=3','if multiple: status=4'),
    ('verify.lsrk','if directory<32 or directory>data.len','if directory<32 and directory>data.len'),
    ('verify.lsrk','as_u64(size)>available-as_u64(start)','as_u64(start+size)>available'),
    ('manifest.lsrk','if counts[j]!=1','if counts[j]==1'),
    ('symbols.lsrk','mask==511','mask==510'),
    ('verify.lsrk','align<16384','align<=16384'),
    ('verify.lsrk','parts[6]=parts[0]-used','parts[6]=0'),
    ("dex.lsrk","if units!=size:","if units==size:"),
    ('game.lsrk','parts[id-1]=size','parts[4]=size'),
    ('dex.lsrk','if not found: return 28','if found: return 28'),
    ('game.lsrk','data.len>=13','data.len>13'),
    ('game.lsrk','data.len-pos>8','data.len-pos>=8'),
    ('hybrid_verify.lsrk','if slots[k]!=0','if slots[k]==0'),
    ('hybrid_verify.lsrk','n<2: return 0','n<3: return 0'),
    ('hybrid_verify.lsrk','state[8]==2','state[8]==1'),
    ('tool.lsrk','measured[i]>ceiling[i]','measured[i]>=ceiling[i]'),
    ('ledger.lsrk','if n!=832','if n==832'),
    ('ledger.lsrk','limits[j]%4096','limits[j]%4095'),
    ('delivery.lsrk','if hello: return 1','if hello: return 0'),
    ('delivery_fixture.lsrk','base_hex_digit(n: v>>4','base_hex_digit(n: v>>3'),
    ('sdk.lsrk','return major>=17','return major>17'),
    ('main.lsrk','b"hello"','b"hell"'),
    ('native_views/libraries.lsrk','or not at_eq','and not at_eq'),
    ('sdk.lsrk','if request==4: return 0','if request==3: return 0'),
    ('main.lsrk','b"bake-vectors"','b"bake-vector"'),
    ('build.lsrk','-Zunstable-options','-Zstable-options'),
    ('activity.lsrk','hello_android','hello_androiD'),
    ('native_views.lsrk','b"ExactModuleRelease_"','b"ExactModuleRelease-"'),
    ('native_views/resources.lsrk','b"resources.arsc"','b"resources.arsd"'),
    ('native_views/protocol.lsrk','if c==36:','if c==35:'),
    ('native_views/libraries.lsrk','if not known: return 1','if not known: return 0'),
    ('native_views/gradle.lsrk','if request==3 and ok','if request==3 and not ok')]
def reject(row):
    f,old,new=row
    print('seed',f,old,flush=True)
    unit=Path(f).read_text().expandtabs(2)
    assert unit.count(old)==1 and source.count(unit.rstrip())==1,(f,old)
    changed=source.replace(unit.rstrip(),unit.rstrip().replace(old,new))
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        try: test(changed,Path(tmp)/'fault.lsrk')
        except Disagreement: return [f,old,new]
        else: raise RuntimeError('survived '+old)
from concurrent.futures import ThreadPoolExecutor
with ThreadPoolExecutor(max_workers=2) as pool:
    mutations=list(pool.map(reject,seeds))
def proof(result):
    return {k:result[k] for k in ('ok','lean_approved','lean_total','checks_emitted','checks_elided')} | {'residual':result['lean_total']-result['lean_approved']}
report=dict(exact3=env['EXACT3_PIN'],compiler=env['K_PIN'],rustc=run('rustc','--version').strip(),host=platform.platform(),
    rung1=dict(audit=audit_counts,command='laser build android.lsrk --release --lean --emit-abi abi --static-lib libandroid.a --json',native=proof(build),wasm32=proof(wasm),wasm_command='laser build android.lsrk --release --lean --target=wasm32 -o android.wasm --json'),
    rung2=dict(sweeps=swept,command='laser test suite.lsrk --json',oracle=' '.join(cargo),private_vectors=len(cases.splitlines()),generated_iterations=measured,adapter_bypass=dict(**bypassed,entry='world_stem',exit=bypass.returncode),wasm_command='node oracle/wasm.js suite.wasm',world_vectors=len(actual.splitlines()),world_generated=measured["world_stem"],wasm_tests=wasm_count,tests=replayed,refused=mutations),
    rung3=dict(dependent=None,passed=False))
Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
print(report)
if mode in ('check','harvest'):
    r=report['rung3']
    r['reference']=integration(tree)
    staged=overlay.stage(tree,work)
    trace=work/'trace.txt'
    trace.unlink(missing_ok=True)
    r['mixed_adapter']=integration(staged,dict(AT_TRACE=str(trace)))
    r['adapter_wiring']=wiring(staged,trace)
    # R11 for verify_hybrid_with: a million generated APKs, unmodified Rust against the K walk.
    r['hybrid_generated']=hybrid.check(tree,work,staged,1_000_000)
    r['hybrid_walk_vectors']=len(hybrid.VEC.read_text().splitlines())
    if mode=='harvest': hybrid.VEC.write_text(hybrid.harvest(work))
    assert hybrid.harvest(work)==hybrid.VEC.read_text(), 'hybrid walk vector drift'
    hybrid.transcripts(work,staged)
    if mode=='harvest': hybrid.AFTER.write_text(hybrid.harvest_after(work))
    assert hybrid.harvest_after(work)==hybrid.AFTER.read_text(), 'hybrid after vector drift'
    r['hybrid_after_vectors']=len(hybrid.AFTER.read_text().splitlines())
    # R11 for resolve_expectations: a million generated app directories and flags.
    r['hybrid_expectations']=hybrid.expectations(work,staged,1_000_000)
    # R11 for the helpers the Rust tests call directly.
    r['hybrid_helpers']=hybrid.helpers(work,staged,1_000_000)
    r['hybrid_bake']=hybrid.bake(work,staged,1_000_000)
    # The stock suite fails one probe at the pin (probe_schedule), so a
    # nonzero cargo exit cannot be the gate. The mixed suite must fail the
    # same tests by name, run the same test binaries, and pass as many.
    ref,mix=r['reference'],r['mixed_adapter']
    same=(ref['failed']==mix['failed'] and ref['binaries']==mix['binaries'] and ref['counts']==mix['counts'])
    r['mixed_matches_reference']=same
    report['verdict']='pass' if same else 'fail'
    Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    print(r)
    print('verdict:',report['verdict'],'(K stages passed; mixed Cargo failures',mix['failed'],'== reference' if same else '!= reference',ref['failed'],')')
    sys.exit(0 if same else 1)
