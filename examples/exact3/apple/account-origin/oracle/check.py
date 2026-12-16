import hashlib, json, os, platform, re, shutil, subprocess, sys, tempfile
from pathlib import Path

env = os.environ
root = Path.cwd()
mode = sys.argv[1:]
if mode and mode not in [[name] for name in ('build','replay','record','swift','integrate','bench','bench-release','probe','large','grammar')]:
    sys.exit('unknown check mode')
if 'RUST_TREE' not in env and 'EXACT3_BASE' in env: env['RUST_TREE']=env['EXACT3_BASE']
if mode not in (['build'],['replay']) and 'RUST_TREE' not in env:
    sys.exit('Set RUST_TREE to the pinned Exact3 checkout')
env.setdefault('CARGO_TARGET_DIR',str(Path(tempfile.gettempdir())/'account-origin-target'))
env.setdefault('CARGO_PROFILE_RELEASE_LTO','false')
work = Path(env['CARGO_TARGET_DIR']).resolve() / 'account_origin'
if mode==['bench-release']: work=work.with_name('account_origin_release')
work.mkdir(parents=True,exist_ok=True)
if mode==['replay']:
    import tempfile
    temp=tempfile.TemporaryDirectory(dir=work)
    work=Path(temp.name)
env.update(TMPDIR=str(work)+'/',RUST_TEST_THREADS='2',AO_ORACLE=str(root/'oracle'),
           AO_BINDINGS=str(work/'abi/origin.rs'))
laser=env['LASER']
report=dict(compiler=env['K_PIN'],rust=env['EXACT3_PIN'],host=platform.platform(),
            rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),commands=[])

def run(*args,cwd=work,reject=False):
    cmd=list(map(str,args))
    name=' '.join(cmd).replace(laser,'$LASER').replace(str(work),'$WORK').replace(str(work.parent),'$CARGO_TARGET_DIR')
    print(name,flush=True)
    p=subprocess.run(cmd,cwd=cwd,capture_output=True,text=True)
    report['commands'].append(dict(command=name,exit=p.returncode))
    if (p.returncode!=0)!=reject:
        (work/'failure.log').write_text(p.stdout+p.stderr)
        sys.exit((p.stdout+p.stderr)[-2600:] or 'mutation survived')
    return p.stdout

tree=work/'tree'
crate=tree/'apple/account-origin'
def overlay():
    src=Path(env['RUST_TREE']).resolve()
    assert report['rustc'].split()[1] in (src/'rust-toolchain.toml').read_text()
    for rel,skip in [('.','apple'),('apple','account-origin')]:
        dst=tree/rel
        dst.mkdir(exist_ok=True)
        for path in (src/rel).iterdir():
            if path.name in (skip,'.git','target'): continue
            link=dst/path.name
            if link.is_symlink(): link.unlink()
            link.symlink_to(path)
    if crate.exists(): shutil.rmtree(crate)
    shutil.copytree(src/'apple/account-origin',crate)
    (crate/'examples').mkdir(exist_ok=True)
    fixture=(crate/'src/launch.rs').read_text().split('    fn config() -> AuthConfig {',1)[1].split('    #[test]',1)[0]
    (crate/'examples/fixture.rs.inc').write_text('use exact_auth_oauth::AuthConfig; pub fn config() -> AuthConfig {'+fixture)
    for name in (['bench'] if mode in (['bench'],['bench-release']) else ['vectors','grammar','large','probe']):
        shutil.copy(root/f'oracle/{name}.rs',crate/f'examples/ao_{name}.rs')

def cargo(*args):
    return run('cargo',args[0],'--offline','--locked','-p','exact-apple-account-origin',*args[1:],cwd=tree)

def replay(source, vectors, reject=False):
    (work/'replay.lsrk').write_text(source+'\n'+''.join(p.read_text()+'\n' for p in sorted((root/'oracle').glob('*.lsrk')))+'\n'+vectors)
    out=run(laser,'test','replay.lsrk','--json',reject=reject)
    data=json.loads(out)
    if reject:
        assert not data['ok'] and data['failed']>0 and not data['fuel_exhausted']
        return data
    assert data['ok'] and data['passed'] and len(data['arms'])==3
    return {k:data[k] for k in ['arms','passed','failed','fuel_exhausted']}

from join import join
source=join(root,mode!=['replay'])
if mode!=['replay']:
    fresh=subprocess.run([sys.executable,'-B',str(root.parent.parent/'base/refresh.py'),'vendor/base'],cwd=root,capture_output=True,text=True)
    shown=(fresh.stdout+fresh.stderr).replace(str(root.resolve())+'/','').replace(str(root.resolve()),'.').replace(str(root)+'/','').replace(str(root),'.')
    found=re.search(r'files match (\d+)',shown)
    if fresh.returncode or not found: sys.exit('vendor/base is not the newest base snapshot\n'+shown)
    report['base']=found[1]
    print(shown.strip().splitlines()[-1].replace('./vendor/base','vendor/base'))
fixture=root/'oracle/vectors.txt'
if mode==['replay']:
    replay(source,fixture.read_text())
    sys.exit()
(work/'origin.lsrk').write_text(source)
build=json.loads(run(laser,'build','origin.lsrk','--release','--lean','--emit-abi','abi','--static-lib','abi/liborigin.a','--json'))
assert build['ok'] and build['verification_mode']=='lean4'
report['rung1']=dict(approved=build['lean_approved'],residual=build['lean_total']-build['lean_approved'],
                     source=hashlib.sha256(source.encode()).hexdigest())
from silent import examine
report['silent_scan']=examine(source)
if mode==['build']: sys.exit()
if mode==['swift']:
    from integration import swift
    env.update(AO_LIB=str(work/'abi'),AO_TRACE=str(work/'trace'))
    print(swift(work,cargo))
    sys.exit()
overlay()
if mode==['integrate']:
    from integration import tests
    print(tests(crate,work,cargo))
    sys.exit()
if mode in (['bench'],['bench-release']):
    release=mode==['bench-release']
    profile=['--release'] if release else ['--config','profile.dev.package.exact-apple-account-origin.opt-level=3']
    cargo('rustc',*profile,'--example','ao_bench','--','-O','-L',work/'abi','-lstatic=origin')
    exe=work.parent/('release' if release else 'debug')/'examples/ao_bench'
    subprocess.run(['time','-l' if sys.platform=='darwin' else '-v',exe],check=True)
    sys.exit()
if mode in ([],['probe']):
    from probe import probe
    report['adapter_result_pairs']=probe(source,laser,work,cargo,run)
    if mode==['probe']:
        print(report['adapter_result_pairs'])
        sys.exit()
if not mode:
    # Two independent mutation workers can run beside the two Cargo
    # jobs. Each mutant reads its own copy and writes a private unit.
    # Only files whose text changed since their recorded sweep are swept.
    import atexit
    from audit import stale
    files=stale(root)
    campaign=['./oracle/mutate.sh',*files]
    print(' '.join(campaign),flush=True)
    mutation=subprocess.Popen(campaign,cwd=root) if files else None
    if mutation: atexit.register(mutation.wait)
if mode in ([],['large']):
    cargo('rustc','--config','profile.dev.package.exact-apple-account-origin.opt-level=3','--example','ao_large','--','-O','-L',work/'abi','-lstatic=origin')
    exe=work.parent/'debug/examples/ao_large'
    report['large']={}
    for case in ['lossy','view','record']:
        name,n=run(exe,case).split()
        assert name==case
        report['large'][name]=int(n)
    if mode==['large']:
        print(report['large'])
        sys.exit()
if mode in ([],['grammar']):
    cargo('rustc','--config','profile.dev.package.exact-apple-account-origin.opt-level=3','--example','ao_grammar','--','-O','-L',work/'abi','-lstatic=origin')
    count,h,r=map(int,run(work.parent/'debug/examples/ao_grammar').split())
    assert count>=1000000
    report['grammar']=dict(seed=417,each=count,entries=["encode_headers","decode_headers","read_record","write_record","lossy","view_text"],headers_valid=h,records_valid=r)
    if mode==['grammar']:
        print(report['grammar'])
        sys.exit()
reference=cargo('test','--no-fail-fast','--lib','--tests')
report['rust_cases']=sorted(re.findall(r'^test (\S+) \.\.\. ok$',reference,re.M))
assert report['rust_cases']
vectors=cargo('run','--example','ao_vectors')
if mode==['record']:
    assert sys.platform=='darwin'
    replay(source,vectors)
    fixture.write_text(vectors)
    sys.exit()
if sys.platform!='darwin':
    apple,portable=fixture.read_text().split('pub fn test_ao_encode_0',1)
    assert vectors=='pub fn test_ao_encode_0'+portable
    report['apple']='Apple callbacks replayed from macOS vectors only'
else:
    assert vectors==fixture.read_text()
live_vectors=vectors
vectors=fixture.read_text()
report['rung2']=replay(source,vectors)
report['rung2']['rust_vectors']=vectors.count('pub fn test_ao_')
shutil.copy(root/'oracle/wasm.js',work)
for key,flags in [('wasm_debug',[]),('wasm',['--release'])]:
    wasm=json.loads(run(laser,'build','replay.lsrk','--target=wasm32',*flags,'--lean','--json'))
    assert wasm['ok'] and wasm['verification_mode']=='lean4'
    report[key]=int(run('node','wasm.js'))
    assert report[key]==report['rung2']['passed']
from seeds import negative
report['rung2']['seeded_failures']=negative(replay,source,vectors)
from integration import tests,swift,verify_entries,bypass
report['integration']=tests(crate,work,cargo)
from retained import retained
report['unmodified_rust_lines']=retained(crate)
assert sorted(report['integration']['calls'])==report['rust_cases']
assert live_vectors==cargo('run','--example','ao_vectors')
observed,missing_tests=verify_entries(work)
report['integration']['observed_including_vectors_and_workers']=observed
report['integration']['individual_trace_omissions_refused']=missing_tests
if sys.platform=='darwin':
    report['swift_doubles']=swift(work,cargo)
else:
    report['swift_doubles']='Skipped outside macOS'
report['bypass']=bypass(crate,tree,run)
from audit import inspect,collect
if mutation:
    status=mutation.wait()
    report['commands'].append(dict(command=' '.join(campaign),exit=status))
    assert status==0,'incomplete kmutate campaign'
    collect(root,work,files)
report['kmutate']=inspect(root)
report['rung3']='No Cargo dependent in the reference workspace. Partial overlay.'
(root/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
print('Passed',report['rung2']['passed'],'K tests and',report['integration']['passed'],'Rust tests')
