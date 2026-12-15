import hashlib, json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

env = os.environ
root = Path.cwd()
mode = sys.argv[1:]
work = Path(env['CARGO_TARGET_DIR']).resolve() / 'account_origin'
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
    for name in ['vectors','bench','grammar']:
        shutil.copy(root/f'oracle/{name}.rs',crate/f'examples/ao_{name}.rs')

def cargo(*args):
    return run('cargo',args[0],'--offline','--locked','-p','exact-apple-account-origin',*args[1:],cwd=tree)

def replay(source, vectors, reject=False):
    (work/'replay.lsrk').write_text(source+'\n'+''.join(p.read_text()+'\n' for p in sorted((root/'oracle').glob('*.lsrk')))+'\n'+vectors)
    out=run(laser,'test','replay.lsrk','--json',reject=reject)
    if reject: return
    data=json.loads(out)
    assert data['ok'] and data['passed'] and len(data['arms'])==3
    return {k:data[k] for k in ['arms','passed','failed','fuel_exhausted']}

from join import join
source=join(root,mode!=['replay'])
report['base']='006'
if mode!=['replay']: print('Verified vendor including base snapshot 006')
fixture=root/'oracle/vectors.txt'
if mode==['replay']:
    replay(source,fixture.read_text())
    sys.exit()
(work/'origin.lsrk').write_text(source)
build=json.loads(run(laser,'build','origin.lsrk','--release','--lean','--emit-abi','abi','--static-lib','abi/liborigin.a','--json'))
assert build['ok'] and build['verification_mode']=='lean4'
report['rung1']=dict(approved=build['lean_approved'],residual=build['lean_total']-build['lean_approved'],
                     source=hashlib.sha256(source.encode()).hexdigest())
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
if mode==['bench']:
    cargo('rustc','--config','profile.dev.package.exact-apple-account-origin.opt-level=3','--example','ao_bench','--','-O','-L',work/'abi','-lstatic=origin')
    exe=work.parent/'debug/examples/ao_bench'
    subprocess.run(['time','-l' if sys.platform=='darwin' else '-v',exe],check=True)
    sys.exit()
if mode in ([],['grammar']):
    cargo('rustc','--config','profile.dev.package.exact-apple-account-origin.opt-level=3','--example','ao_grammar','--','-O','-L',work/'abi','-lstatic=origin')
    count,h,r=map(int,run(work.parent/'debug/examples/ao_grammar').split())
    assert count>=1000000
    report['grammar']=dict(seed=417,each=count,headers_valid=h,records_valid=r)
    if mode==['grammar']:
        print(report['grammar'])
        sys.exit()
vectors=cargo('run','--example','ao_vectors')
if mode==['record']: fixture.write_text(vectors)
assert vectors==fixture.read_text()
report['rung2']=replay(source,vectors)
wasm=json.loads(run(laser,'build','replay.lsrk','--target=wasm32','--release','--lean','--json'))
shutil.copy(root/'oracle/wasm.js',work)
report['wasm']=int(run('node','wasm.js'))
assert report['wasm']==report['rung2']['passed']
replay(source.replace('or not present','or present'),vectors,True)
report['rung2']['mutations_rejected']=1
from integration import tests
report['integration']=tests(crate,work,cargo)
report['rung3']='No Cargo dependent in the reference workspace.'
(root/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
