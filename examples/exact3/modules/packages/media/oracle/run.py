"""Common audit driver for the four sibling packages."""
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys, tempfile
from pathlib import Path

root=Path.cwd()
combined=sys.argv[1:]==['combined']
k_only=sys.argv[1:]==['k']
one_unit=sys.argv[1:2]==['mutate'] and len(sys.argv)==3
if not one_unit and sys.argv[1:] not in ([],['bench'],['mutate'],['combined'],['generated'],['k']):
    sys.exit('usage: ./check.sh [k|bench|mutate [unit]|combined|generated]')
if combined: root=root.parent/'media'
name='combined' if combined else root.name
pkg='exact-pkg-'+name
target=Path(os.environ.setdefault('CARGO_TARGET_DIR', str(Path(tempfile.gettempdir())/('exact3-modules-'+str(os.getuid()))))).resolve()
os.environ['CARGO_TARGET_DIR']=str(target)
os.environ.setdefault('LASER_CACHE_DIR',str(target/'laser-cache'))
work=target / ('audit_'+name)
work.mkdir(parents=True,exist_ok=True)
tree=target/'package_overlay'
print('Audit output',work,flush=True)
env=dict(os.environ,TMPDIR=str(work))
laser=env['LASER']
if not shutil.which("wasm-ld"):
    bindir=Path(subprocess.check_output(["rustc","--print","target-libdir"],text=True).strip()).parent/"bin/gcc-ld"
    version=re.search(r'version (\d+)',subprocess.check_output(['clang','--version'],text=True))[1]
    wrapper=work/('wasm-ld-'+version)
    wrapper.write_text('#!'+sys.executable+'\nimport os,sys\nos.execv('+repr(str(bindir/'wasm-ld'))+', ["wasm-ld"]+sys.argv[1:])\n')
    wrapper.chmod(0o755)
    env["PATH"]+=os.pathsep+str(work)+os.pathsep+str(bindir)
import units
from sweep import discover, verify
from controls import inject, executable, check
if sys.argv[1:]==['mutate'] or one_unit:
    assert 'git='+env['K_PIN'] in subprocess.check_output([laser,'--version'],text=True)
    if one_unit:
        file, = [f for f in units.units(root) if f.stem==sys.argv[2]]
        out=work/file.stem
        out.mkdir(exist_ok=True)
        rows=units.discover(file,out,env)
        print(out, flush=True)
        for row in rows[1:]:
            if row.split('\t')[5]!='refused':
                print(row, flush=True)
        sys.exit(int(any(r.split('\t')[5]!='refused' for r in rows[1:])))
    rows=discover(root,work,env)
    known=set()
    for file in ('mutation-survivors.tsv','oracle/resolutions.tsv'):
        for line in Path(file).read_text().splitlines()[1:]:
            cols=line.split('\t')
            if file.startswith('oracle'):
                if cols[4].startswith('test_'): known.add(tuple(cols[:4]))
            else:
                assert hashlib.sha256(Path(cols[0]).read_bytes()).hexdigest()==cols[5]
                known.add((cols[0],cols[1],cols[3],cols[4]))
    for line in rows[1:]:
        f,n,_,old,new,outcome,*_=line.split('\t')
        assert outcome=='refused' or (outcome=='SURVIVED' and (f,n,old,new) in known),line
    sys.exit()

pin,provenance=os.environ['K_PIN'],'$K_PIN'
rust_pin=None
if not k_only:
    ref=os.environ.get('RUST_TREE') or os.environ.get('EXACT3_BASE')
    if not ref: sys.exit('set RUST_TREE or EXACT3_BASE')
    rust=Path(ref).resolve()
    rust_pin = os.environ.get("EXACT3_PIN")
if not k_only and (rust / ".git").exists():
    rust_pin = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=rust, text=True).strip()
assert (k_only or rust_pin) and re.fullmatch("[0-9a-f]{40}", pin)
evidence=dict(host=platform.platform(),rust_pin=rust_pin,
    compiler_pin=pin,compiler_pin_command=provenance,
    compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest())
bench=sys.argv[1:]==['bench']
report=work/('combined.json' if combined else 'evidence.json')


def run(*args,cwd=work,refuse=False):
    cmd=shlex.join(map(str,args)).replace(laser,'$LASER').replace(str(work),'$WORK')
    if 'EXACT_TEST_SKIP_K' in env: cmd='EXACT_TEST_SKIP_K='+env['EXACT_TEST_SKIP_K']+' '+cmd
    stage['commands'].append(cmd)
    r=subprocess.run(args,cwd=cwd,text=True,capture_output=True,env=env)
    if refuse and r.returncode==1 and '"failed"' in r.stdout:
        count=json.loads(r.stdout)['failed']
        if count: return json.loads(r.stdout)
    if 'EXACT_TEST_SKIP_K' in env and r.returncode:
        raise RuntimeError(r.stdout+r.stderr)
    if r.returncode or refuse: raise RuntimeError(cmd+'\n'+r.stderr[-4000:]+r.stdout[-2500:])
    return r.stdout

def cargo(action,*args):
    return run('cargo',action,'--offline','--locked','-p',pkg,*args,cwd=tree)

stage=evidence['rung1']=dict(commands=[],vendor={},mutation_manifests={})
snapshots=root.parents[2]/'base'/'snapshot'
latest=max(p.name for p in snapshots.iterdir() if re.fullmatch('[0-9]{3}',p.name))
# Combine packages with just one copy of every shared definition.
packages=['device','media','photos','sign-in'] if combined else [name]
sources={}
for package in packages:
    directory=root.parent/package
    if not k_only: stage['mutation_manifests'][package]=verify(directory,pin)
    base=directory/'vendor/base'
    for local in sorted(base.rglob('*.lsrk')):
        rel=local.relative_to(base)
        matches=[p.name for p in sorted(snapshots.iterdir()) if (p/rel).is_file() and (p/rel).read_bytes()==local.read_bytes()]
        print(package,rel,','.join(matches) or 'edited',flush=True)
        assert latest in matches, (package,rel,latest)
        stage['vendor'][package+'/'+str(rel)]=matches
    for unit in (directory/'order').read_text().split():
        key=unit if unit.startswith('vendor/') else package+'/'+unit
        data=(directory/(unit+'.lsrk')).read_text()
        if key in sources: assert sources[key]==data,key
        sources[key]=data
    for file in dict.fromkeys(units.sources(directory)):
        key=file.relative_to(root.parent).as_posix()
        if not k_only:
            stage['mutation_manifests'][key]=units.verify(file,work,pin)
        sources[key]=file.read_text()
body='\n'.join(sources.values())
body=re.sub('^from .*','',body,flags=re.M).expandtabs(2)
names=re.findall(r'^(?:pub )?(?:fn|record|owner|sum|const) (\w+)',body,re.M)
assert len(names)==len(set(names))
stage['definitions']=len(names)
stage['source_sha256']=hashlib.sha256(body.encode()).hexdigest()
stage['compiler_version']=run(laser,'--version').strip()
assert 'git='+pin in stage['compiler_version']
if not k_only:
    stage['rustc']=run('rustc','--version').strip()
    assert stage['rustc'].startswith('rustc 1.100.1 '),stage['rustc']
(work/'corepkg.lsrk').write_text(body)
run(laser,'build','corepkg.lsrk','--lean','--release','--emit-abi',work,'--static-lib','libcorepkg.a')
proof=json.loads(run(laser,'verify','corepkg.lsrk','--lean','--json'))
assert proof['ok'] and proof['lean_certify_ok']
stage.update(approved=proof['lean_approved_sites'],residual=proof['lean_total_sites']-proof['lean_approved_sites'])
run(laser,'build','corepkg.lsrk','--lean','--release','--target=wasm32','-o','pkg.wasm')
if k_only:
    (work/'k-only.json').write_text(json.dumps(evidence,indent=2)+'\n')
    print(name, 'verified, native and wasm32 built', stage['source_sha256'])
    sys.exit()
stage=evidence['rung2']=dict(commands=[])
import fcntl
lock=(target/'package_oracle.lock').open('w')
fcntl.flock(lock,fcntl.LOCK_EX)
# Only the four substituted packages need private files. Never follow a
# symlink for a file written by the driver. Cargo outputs stay under target.
def overlay(src,dest,depth=0):
    dest.mkdir(exist_ok=True)
    assert not dest.is_symlink()
    for f in src.iterdir():
        out=dest/f.name
        if f.name in ('.git','target'): continue
        if (depth,f.name) in ((0,'modules'),(1,'packages')):
            overlay(f,out,depth+1)
        elif depth==2 and f.name in ('device','media','photos','sign-in'):
            assert not out.is_symlink()
            out.mkdir(exist_ok=True)
            (out/'src').mkdir(exist_ok=True)
            assert not (out/'src').is_symlink()
            for part in ['Cargo.toml','src/lib.rs','src/native.rs','src/tests.rs']:
                assert not (out/part).is_symlink()
                if not (out/part).exists() or (f/part).read_bytes()!=(out/part).read_bytes():
                    shutil.copyfile(f/part,out/part)
            for extra in ('build.rs','src/kernel.rs','src/storage.rs','src/pieces.rs','examples/limits.rs','examples/baseline.rs','examples/generated.rs',
                          'examples/common.rs','examples/vectors.rs','examples/refusals.rs'):
                (out/extra).unlink(missing_ok=True)
            for other in f.iterdir():
                if other.name not in ('Cargo.toml','src','examples') and not (out/other.name).is_symlink():
                    (out/other.name).symlink_to(other, target_is_directory=other.is_dir())
        elif f.name in ('Cargo.toml','Cargo.lock','rust-toolchain.toml'):
            assert not out.is_symlink()
            if not out.exists() or out.read_bytes()!=f.read_bytes():
                shutil.copyfile(f,out)
        elif out.is_symlink():
            if Path(os.readlink(out))!=f:
                out.unlink()
                out.symlink_to(f,target_is_directory=f.is_dir())
        else:
            out.symlink_to(f,target_is_directory=f.is_dir())

overlay(rust,tree)
# These are calls observed in the original package suites. Keep the
# expectations independent of the adapter under test. In particular, a
# reducer or schema call cannot stand in for a native operation.
native_entries={
    'device': 'dev_batch dev_command dev_device_info_json dev_event dev_finish dev_network_state_json dev_shift dev_append dev_request dev_script dev_wakes',
    'media': 'med_admission med_bridge med_file med_filename med_host med_edge_error med_recording_json med_request med_scenario med_text',
    'photos': 'ph_publish ph_settle ph_call ph_cleanup ph_default ph_forward ph_message ph_mime ph_next ph_operation ph_queue ph_result ph_stage ph_wakes',
    'sign-in': 'si_assertion si_door si_host si_label si_next si_store si_error si_scenario si_unbound',
}

# Baseline inventory includes reducer, schema and native calls. Missing
# calls fail even if a modified adapter never reaches the selected binding.
package_entries={
    'device': 'dev_batch dev_battery dev_command dev_device_info_json dev_event dev_finish dev_initial dev_logical_cpus dev_tick dev_network_state_json dev_shift dev_append dev_request dev_schema dev_script dev_step dev_wakes',
    'media': 'med_admission med_bridge med_capture med_take med_file med_filename med_host med_initial med_edge_error med_metadata med_profile_step med_offer med_recording_json med_request med_scenario med_schema med_text',
    'photos': 'ph_publish ph_settle ph_call ph_cleanup ph_default ph_forward ph_initial ph_requests ph_message ph_mime ph_next ph_operation ph_queue ph_result ph_schema ph_stage ph_step ph_scan ph_wakes',
    'sign-in': 'si_assertion si_grant_part si_login si_door si_host si_initial si_label si_next si_store si_error si_scenario si_schema si_step si_unbound si_verify_assertion_nonce',
}

supplemental={'media':['med_index_error']}

def substitute(directory, crate):
    for f in ('lib.rs','native.rs'):
        shutil.copyfile(directory/'oracle/adapter'/f,crate/'src'/f)
    shutil.copyfile(Path(__file__).with_name('pieces.rs'),crate/'src/pieces.rs')
    storage=directory/'oracle/adapter/storage.rs'
    if storage.exists():
        shutil.copyfile(storage,crate/'src/storage.rs')
    manifest=crate/'Cargo.toml'
    manifest.write_text(manifest.read_text().replace('serde_json = "1"', 'serde_json = { version = "1", features = ["unbounded_depth"] }'))
    # Negative control is inactive in all ordinary and dependent runs.
    bindings=(work/'corepkg.rs').read_text()
    native=set(native_entries[directory.name].split())
    def instrument(m):
        return m[0] + """
    let skip = std::env::var_os("EXACT_TEST_SKIP_K");
    if skip.as_deref() == Some(std::ffi::OsStr::new("1"))
        || (IS_NATIVE && skip.as_deref() == Some(std::ffi::OsStr::new("native"))) {
        eprintln!("skipped K entry NAME");
        return Err(LaserError::ContractViolation);
    }
    if let Some(path) = std::env::var_os("EXACT_TRACE_K") {
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap();
        f.write_all(b"NAME\\n").unwrap();
    }""".replace("NAME",m[1]).replace("IS_NATIVE",str(m[1] in native).lower())
    bindings,n=re.subn(r'^pub fn (\w+)\(.*? -> Result<[^,]+, LaserError> \{$',
        instrument,bindings,flags=re.M)
    assert n>0
    entries=set(package_entries[directory.name].split())
    entries.update(supplemental.get(directory.name, ()))
    bindings=inject(bindings,entries)
    (crate/'src/kernel.rs').write_text(bindings)
    (crate/'build.rs').write_text('fn main(){ println!("cargo:rustc-link-search=native='+str(work)+'"); println!("cargo:rustc-link-lib=static=corepkg"); }')

if combined:
    stage=evidence['integration']=evidence.pop('rung2')
    selected=[]
    for package in packages:
        local=Path('modules/packages')/package
        substitute(root.parent/package,tree/local)
        assert (tree/local/'src/tests.rs').read_bytes()==(rust/local/'src/tests.rs').read_bytes()
        selected.extend(['-p','exact-pkg-'+package])
    log=run('cargo','test','--offline','--locked',*selected,'-p','exact-module-registry',cwd=tree)
    stage['passed']=sorted(re.findall(r'^test (.+?) \.\.\. ok$',log,re.M))
    stage['ignored']=sorted(re.findall(r'^test (.+?) \.\.\. ignored',log,re.M))
    assert stage['passed']
    print(len(stage['passed']),'passed,',len(stage['ignored']),'ignored in one workspace')
    report.write_text(json.dumps(evidence,indent=2)+'\n')
    sys.exit()

crate=tree/'modules/packages'/name
examples=crate/'examples'
examples.mkdir(exist_ok=True)
if bench:
    (examples/'baseline.rs').write_text('#[path="'+str(work/'corepkg.rs')+'"] mod k;\n'+Path('oracle/bench.rs').read_text())
    cargo('rustc','--release','--example','baseline','--','-Lnative='+str(work),'-lstatic=corepkg')
    def sample(a):
        mac=sys.platform=='darwin'
        r=subprocess.run([os.environ.get('TIME_BIN','time'),*(['-l'] if mac else ['-f','%M']),target/'release/examples/baseline',a],
                          env=env,capture_output=True,text=True,check=True)
        ns,total=r.stdout.split()
        rss=int(re.search(r'(\d+)\s+maximum resident set size',r.stderr)[1])//1024 if mac else int(r.stderr)
        return [int(ns),rss,int(total)]
    for a in ['rust','k']: sample(a)
    pairs=[{a:sample(a) for a in (['rust','k'] if i%2 else ['k','rust'])} for i in range(7)]
    assert len({v[2] for row in pairs for v in row.values()})==1
    data=dict(package=name,compiler_pin=pin,rustc=evidence['rung1']['rustc'],units=['ns','peak RSS KiB','checksum'],pairs=pairs)
    print(json.dumps(data))
    (work/'baseline.json').write_text(json.dumps(data,indent=2)+'\n')
    sys.exit()
prefix,reducer,entries={
    'sign-in':('si','SignInReducer',['nonce','authorize','verify','assertion']),
    'photos':('ph','PhotosReducer',['uri','mime','load']),
    'device':('dev','DeviceReducer',['battery','device_info_json']),
    'media':('med','MediaReducer',['checkpoint','pcm'])
}[name]
common=Path(__file__).with_name('generate.in').read_text()
source=common.replace('PACKAGE',name.replace('-','_')).replace('REDUCER',reducer).replace('PREFIX',prefix)
source=source.replace('ENTRIES','{'+','.join(json.dumps(x)+':cases' for x in entries)+'}')
if name in ('device','sign-in'):
    source+= '\n'+Path('oracle/adapter/storage.rs').read_text()
    source=source.replace('"entries":','"native":native_regression(),"entries":')
probes = {}
for file in units.units(root):
    code=units.extras(file)/'compare.rs'
    if code.is_file():
        source+='\n'+code.read_text()
        probes[file.stem]='check_'+file.stem+'()'
if probes:
    calls=','.join(json.dumps(k)+':'+v for k,v in probes.items())
    source=source.replace('"entries":','"additional":{'+calls+'},"entries":',1)
example=examples/'generated.rs'
example.write_text('#[path="'+str(work/'corepkg.rs')+'"] mod k;\n'+source+'\n'+Path('oracle/generate.rs').read_text())
cargo('rustc','--release','--example','generated','--','-Lnative='+str(work),'-lstatic=corepkg')
generated=run(target/'release/examples/generated')
stage['generated']=json.loads(generated)
for key in probes:
    assert stage['generated']['additional'][key]>=1_000_000
if name in ('device','sign-in'):
    assert stage['generated']['native']['ops']>=200000
assert stage['generated']['steps']>=1000000 and stage['generated']['wire_refusals']>0
stage['commands'][-1]='$CARGO_TARGET_DIR/release/examples/generated'
print(generated,flush=True)
example.unlink()
if sys.argv[1:]==['generated']: sys.exit()
def passed_cases(log):
    return sorted(re.findall(r'^test (tests::\S+) \.\.\. ok$',log,re.M))

original=passed_cases(cargo('test','--lib'))
assert original
stage['original']=original
stage['tests_sha256']=hashlib.sha256((crate/'src/tests.rs').read_bytes()).hexdigest()
shutil.copyfile('oracle/vectors.rs',examples/'vectors.rs')
shutil.copyfile('oracle/common.rs',examples/'common.rs')
def limits():
    file=examples/'limits.rs'
    source=Path(__file__).with_name('limits.in').read_text()
    source=source.replace('PACKAGE',name.replace('-','_')).replace('REDUCER',reducer)
    file.write_text(source+Path('oracle/limits.rs').read_text())
    try:
        return json.loads(cargo('run','-q','--example','limits'))
    finally:
        file.unlink()
stage['limits']=limit_reference=limits()

def panic_cases(config=()):
    file=examples/'refusals.rs'
    shutil.copyfile('oracle/refusals.rs',file)
    try:
        return json.loads(cargo('run','-q',*config,'--example','refusals'))
    finally:
        file.unlink()
if name=='media':
    profiles=[('--config',f'profile.dev.package.exact-pkg-media.overflow-checks={checked}',
               '--config',f'profile.dev.package.exact-pkg-media.debug-assertions={debug}')
              for checked,debug in [('true','false'),('false','true')]]
    crossed=[panic_cases(c) for c in profiles]
    assert crossed[0]!=crossed[1]
    reference=panic_cases()
    assert any('panic' in row[-1] for row in reference)
raw=cargo('run','-q','--example','vectors')
# No overlay files are needed during the K-only replays.
fcntl.flock(lock,fcntl.LOCK_UN)
private=Path('oracle/private.lsrk')
if private.exists(): raw+='\n'+private.read_text()
(work/'vectors.txt').write_text(raw)
assert raw.encode()==Path('oracle/vectors.txt').read_bytes(), 'Rust replay differs from committed vectors'
# Post-discovery tests guard specific survivors. Keep the discovery
# corpus byte-identical to the input recorded by sweep.py.
stage['vectors_sha256']=hashlib.sha256(raw.encode()).hexdigest()
regressions=Path('oracle/regressions.lsrk')
extra=regressions.read_text() if regressions.is_file() else ''
more=units.tests(root)
if more:
    stage['unit_tests_sha256']=hashlib.sha256(more.encode()).hexdigest()
    stage['unit_tests']=more.count('pub fn test_')
    raw+='\n'+more
if extra:
    stage['regressions_sha256']=hashlib.sha256(extra.encode()).hexdigest()
    stage['regressions']=extra.count('pub fn test_')
    raw+='\n'+extra
tests={m[1]:m[0] for m in re.finditer(r'pub fn test_(\w+).*?(?=pub fn test_|\Z)',raw,re.S)}
assert len(tests)==raw.count('pub fn test_')>0
stage['private_tests']=(private.read_text().count('pub fn test_') if private.exists() else 0)+extra.count('pub fn test_')+more.count('pub fn test_')
(work/'replay.lsrk').write_text(body+'\n'+raw.expandtabs(2))
def laser_tests(file,mutants=False):
    result=run(laser,'test',file,'--native-timeout-ms','3600000','--json',refuse=mutants)
    if not mutants: result=json.loads(result)
    assert result['test_report_version']==2 and not result['entry_errors']
    entry,=result['entries']
    assert entry['path']==file and entry['status']=='complete',entry
    assert all(t['status']==('failed' if mutants else 'passed') for t in entry['tests'])
    return result

v=laser_tests('replay.lsrk')
assert v['ok'] and v['passed']==len(tests)
assert set(v['arms'])=={'native-o3','native-asan-ubsan','pilot'}
stage.update(arms=v['arms'],passed=v['passed'],refused={})
(work/'wasmtest.lsrk').write_text(body+'\n'+raw.expandtabs(2).replace('pub fn test_','@export_abi\npub fn test_'))
run(laser,'build','wasmtest.lsrk','--target=wasm32','--lean','--release','--wasm-ld-arg','-zstack-size=1048576','-o','test.wasm')
shutil.copyfile(Path(__file__).with_name('wasm.js'),work/'wasm.js')
stage['wasm_passed']=int(run('node','wasm.js'))
assert stage['wasm_passed']==len(tests)
from subset import faults
mutant, cases=faults(body,raw,prefix,Path('oracle/mutations').read_text().splitlines())
(work/'mutant.lsrk').write_text(mutant)
failures=laser_tests('mutant.lsrk',mutants=True)
observed={f['test'] for f in failures['failures']}
assert failures['fuel_exhausted']==0
assert failures['failed']==len(cases) and observed==cases.keys(), {k:v for k,v in cases.items() if k not in observed}
from collections import Counter
stage['refused']=dict(Counter(cases[f['test']] for f in failures['failures']))
stage['mutation_sha256']=hashlib.sha256(mutant.encode()).hexdigest()
assert len(stage['refused'])==len(cases)
print(name,len(tests),'tests,',len(stage['refused']),'mutations refused',flush=True)
stage=evidence['rung3']=dict(commands=[])
fcntl.flock(lock,fcntl.LOCK_EX)
overlay(rust,tree)
assert hashlib.sha256((crate/'src/tests.rs').read_bytes()).hexdigest()==evidence['rung2']['tests_sha256']
substitute(root,crate)
stage['limits']=limits()
assert stage['limits']==limit_reference
if name=='media':
    stage['overflow_profiles']=[]
    for config,expect in zip(profiles,crossed):
        rows=panic_cases(config)
        assert rows==expect
        stage['overflow_profiles'].append(dict(config=config,cases=len(rows),panics=sum('panic' in r[-1] for r in rows)))
    projected=panic_cases()
    assert len(projected)==len(reference)
    for orig,actual in zip(reference,projected):
        assert orig==actual,(orig,actual)
    stage['profile_cases']=len(projected)
    stage['panics']=sum('panic' in row[-1] for row in reference)
    print(len(projected),'checked profile cases including',stage['panics'],'panics',flush=True)
stage['additional_controls']=[]
extra_controls=list(supplemental.get(name, ()))
if name=='sign-in':
    assert limit_reference['checks']['fence']=='revoked'
    extra_controls.append('si_store_miss')
for entry in extra_controls:
    env['EXACT_TEST_WRONG_K']=entry
    try:
        if entry=='med_index_error':
            assert panic_cases()!=reference,entry
        elif entry=='si_store_miss':
            altered=limits()
            assert altered['checks']['fence']=='authorized'
            altered['checks']['fence']='revoked'
            assert altered==limit_reference
        else:
            raise AssertionError(entry)
    finally:
        del env['EXACT_TEST_WRONG_K']
    stage['commands'][-1]=f'EXACT_TEST_WRONG_K={entry} '+stage['commands'][-1]
    stage['additional_controls'].append(entry)
required=set(native_entries[name].split())
stage['required_native_entries']=sorted(required)
for mode,flag in [('native','skip_native_refused'), ('1','skip_k_refused')]:
    env['EXACT_TEST_SKIP_K']=mode
    try:
        cargo('test','--lib','--','--test-threads=1')
    except RuntimeError as err:
        skipped=set(re.findall(r'skipped K entry (\w+)',str(err)))
        assert skipped and 'test result: FAILED' in str(err),err
        if mode=='native':
            assert skipped<=required, skipped
            stage['native_control_calls']=sorted(skipped)
        stage[flag]=True
        print('K bypass rejected by original tests',mode,flush=True)
    else:
        raise AssertionError(f'{name}: original tests accepted K bypass ({mode})')
    finally:
        del env['EXACT_TEST_SKIP_K']
for key,package in [('package',pkg),('dependent','exact-module-registry')]:
    trace=work/(key+'.calls')
    trace.unlink(missing_ok=True)
    env['EXACT_TRACE_K']=str(trace)
    log=run('cargo','test','--offline','--locked','-p',package,cwd=tree)
    del env['EXACT_TRACE_K']
    stage['commands'][-1]='EXACT_TRACE_K=$WORK/'+trace.name+' '+stage['commands'][-1]
    calls=Counter(trace.read_text().splitlines()) if trace.exists() else Counter()
    if key=='package':
        missing=required-calls.keys()
        assert not missing, f'{name}: missing native K calls {sorted(missing)}'
        assert calls and original==passed_cases(log)
        assert (crate/'src/tests.rs').read_bytes()==(rust/'modules/packages'/name/'src/tests.rs').read_bytes()
        stage['matched_package_tests']=len(original)
        entries=set(package_entries[name].split())
        reached=set(calls)
        assert required<=entries and reached==entries,(reached-entries,entries-reached)
        binary=executable(cargo)
        refused=check(binary,crate,entries,env)
        for entry in sorted(entries):
            stage['commands'].append(f'EXACT_TEST_WRONG_K={entry} $CARGO_LIB_TEST --test-threads=1')
        stage['wrong_answer_controls']={'entries':len(entries),'refused':len(refused),'failed_tests':refused}
        assert entries==refused.keys(), f'{name}: accepted wrong K output {sorted(entries-refused.keys())}'
        print(name,len(refused),'individual wrong K answers refused',flush=True)
    counts=re.findall(r'test result: ok[.] (\d+) passed; 0 failed; (\d+) ignored',log)
    stage[key]=dict(name=package,passed=sum(int(x) for x,y in counts),ignored=sum(int(y) for x,y in counts))
    assert stage[key]['passed']>0
    print(stage[key],flush=True)
    stage[key]['k_entries']=dict(sorted(calls.items()))
from subset import items, reachable
local=dict(items(body[body.index('fn '+prefix+'_end('):]))
program=dict(items(body+'\n'+raw.expandtabs(2)))
via_tests=reachable(program)(['test_'+t for t in tests])
stage['unreplayed']=sorted(local.keys()-via_tests)
assert not stage['unreplayed'],stage['unreplayed']
exports=set(re.findall(r'^@export_abi\npub fn ('+prefix+r'_\w+)',body,re.M))
observed=set(stage['package']['k_entries']) | set(stage['dependent']['k_entries'])
stage['base_entries']=sorted(x for x in observed if x.startswith('base_'))
observed-=set(stage['base_entries'])
assert observed and observed<=exports,observed-exports
stage['direct_calls']=sorted(observed)
# This is a static upper bound on coverage, not a branch trace. Some exported
# routines are also called internally by another K entry point.
via_entries=reachable(program)(observed)
stage['replay_only_exports']=sorted(exports-via_entries)
stage['outside_integration_graph']=sorted(local.keys()-via_entries)
print('Outside package and registry call graph',stage['outside_integration_graph'],flush=True)
report.write_text(json.dumps(evidence,indent=2)+'\n')
