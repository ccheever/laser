"""Common audit driver for the four sibling packages."""
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path

root=Path.cwd()
name=root.name
pkg='exact-pkg-'+name
target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
work=target / ('audit_'+name)
work.mkdir(parents=True,exist_ok=True)
tree=target/'package_oracle'
rust=Path(os.environ['RUST_TREE']).resolve()
env=dict(os.environ,TMPDIR=str(work))
laser=env['LASER']
if not shutil.which("wasm-ld"):
    bindir=Path(subprocess.check_output(["rustc","--print","target-libdir"],text=True).strip()).parent/"bin/gcc-ld"
    version=re.search(r'version (\d+)',subprocess.check_output(['clang','--version'],text=True))[1]
    wrapper=work/('wasm-ld-'+version)
    wrapper.write_text('#!/usr/bin/env python3\nimport os,sys\nos.execv('+repr(str(bindir/'wasm-ld'))+', ["wasm-ld"]+sys.argv[1:])\n')
    wrapper.chmod(0o755)
    env["PATH"]+=os.pathsep+str(work)+os.pathsep+str(bindir)
evidence=dict(host=platform.platform(),rust_pin='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
    compiler_pin='378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe',
    compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest())
bench=sys.argv[1:]==['bench']
if not bench: Path('evidence.json').unlink(missing_ok=True)

def run(*args,cwd=work,refuse=False):
    cmd=shlex.join(map(str,args)).replace(laser,'$LASER').replace(str(work),'$WORK')
    stage['commands'].append(cmd)
    r=subprocess.run(args,cwd=cwd,text=True,capture_output=True,env=env)
    if refuse and r.returncode and '"failed"' in r.stdout:
        count=json.loads(r.stdout)['failed']
        if count: return count
    if r.returncode or refuse: raise RuntimeError(cmd+'\n'+r.stderr[-4000:]+r.stdout[-2500:])
    return r.stdout

def cargo(action,*args):
    return run('cargo',action,'--offline','--locked','-p',pkg,*args,cwd=tree)

stage=evidence['rung1']=dict(commands=[])
body='\n'.join(Path(f+'.lsrk').read_text() for f in Path('order').read_text().split())
body=re.sub('^from .*','',body,flags=re.M).expandtabs(2)
stage['source_sha256']=hashlib.sha256(body.encode()).hexdigest()
stage['rustc']=run('rustc','--version').strip()
(work/'corepkg.lsrk').write_text(body)
run(laser,'build','corepkg.lsrk','--lean','--release','--emit-abi',work,'--static-lib','libcorepkg.a')
proof=json.loads(run(laser,'verify','corepkg.lsrk','--lean','--json'))
assert proof['ok'] and proof['lean_certify_ok']
stage.update(approved=proof['lean_approved_sites'],residual=proof['lean_total_sites']-proof['lean_approved_sites'])
run(laser,'build','corepkg.lsrk','--lean','--release','--target=wasm32','-o','pkg.wasm')
stage=evidence['rung2']=dict(commands=[])
import fcntl
lock=(target/'package_oracle.lock').open('w')
fcntl.flock(lock,fcntl.LOCK_EX)
if tree.exists(): shutil.rmtree(tree)
shutil.copytree(rust,tree,symlinks=True,ignore=lambda p,n: ['.git','target'] if Path(p)==rust else [])
crate=tree/'modules/packages'/name
for f in ('lib.rs','native.rs'): (crate/'src'/f).touch()
examples=crate/'examples'
examples.mkdir(exist_ok=True)
if bench:
    (examples/'baseline.rs').write_text('#[path="'+str(work/'corepkg.rs')+'"] mod k;\n'+Path('oracle/bench.rs').read_text())
    cargo('rustc','--release','--example','baseline','--','-Lnative='+str(work),'-lstatic=corepkg')
    def sample(a):
        r=subprocess.run(['/usr/bin/time','-f','%M',target/'release/examples/baseline',a],
                          env=env,capture_output=True,text=True,check=True)
        ns,total=r.stdout.split()
        return [int(ns),int(r.stderr),int(total)]
    for a in ['rust','k']: sample(a)
    pairs=[{a:sample(a) for a in (['rust','k'] if i%2 else ['k','rust'])} for i in range(7)]
    assert len({v[2] for row in pairs for v in row.values()})==1
    data=dict(package=name,units=['ns','peak RSS KiB','checksum'],pairs=pairs)
    print(json.dumps(data))
    Path('oracle/baseline.json').write_text(json.dumps(data,indent=2)+'\n')
    sys.exit()
def passed_cases(log):
    return sorted(re.findall(r'^test (tests::\S+) \.\.\. ok$',log,re.M))

original=passed_cases(cargo('test','--lib'))
assert original
stage['original']=original
stage['tests_sha256']=hashlib.sha256((crate/'src/tests.rs').read_bytes()).hexdigest()
shutil.copyfile('oracle/vectors.rs',examples/'vectors.rs')
shutil.copyfile('oracle/common.rs',examples/'common.rs')
raw=cargo('run','-q','--example','vectors')
private=Path('oracle/private.lsrk')
if private.exists(): raw+='\n'+private.read_text()
Path('oracle/vectors.txt').write_text(raw)
tests={m[1]:m[0] for m in re.finditer(r'pub fn test_(\w+).*?(?=pub fn test_|\Z)',raw,re.S)}
assert len(tests)==raw.count('pub fn test_')>0
stage['private_tests']=private.read_text().count('pub fn test_') if private.exists() else 0
(work/'replay.lsrk').write_text(body+'\n'+raw.expandtabs(2))
v=json.loads(run(laser,'test','replay.lsrk','--json'))
assert v['ok'] and v['passed']==len(tests)
assert set(v['arms'])=={'native-o3','native-asan-ubsan','pilot'}
stage['vectors_sha256']=hashlib.sha256(raw.encode()).hexdigest()
stage.update(arms=v['arms'],passed=v['passed'],refused={})
(work/'wasmtest.lsrk').write_text(body+'\n'+raw.expandtabs(2).replace('pub fn test_','@export_abi\npub fn test_'))
run(laser,'build','wasmtest.lsrk','--target=wasm32','--lean','--release','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576','-o','test.wasm')
shutil.copyfile(Path(__file__).with_name('wasm.js'),work/'wasm.js')
stage['wasm_passed']=int(run('node','wasm.js'))
assert stage['wasm_passed']==len(tests)
for line in Path('oracle/mutations').read_text().splitlines():
    key,old,new=line.split('\t')
    assert old in body,old
    print('mutate',key,old,flush=True)
    (work/'mutant.lsrk').write_text(body.replace(old,new,1)+'\n'+tests[key].expandtabs(2))
    stage['refused'][old]=run(laser,'test','mutant.lsrk','--json',refuse=True)
print(name,len(tests),'tests,',len(stage['refused']),'mutations refused',flush=True)
stage=evidence['rung3']=dict(commands=[])
for f in ('common.rs','vectors.rs'): (examples/f).unlink()
for f in ('lib.rs','native.rs'):
    shutil.copyfile('oracle/adapter/'+f,crate/'src'/f)
shutil.copyfile(work/'corepkg.rs',crate/'src/kernel.rs')
(crate/'build.rs').write_text('fn main(){ println!("cargo:rustc-link-search=native='+str(work)+'"); println!("cargo:rustc-link-lib=static=corepkg"); }')
for key,package in [('package',pkg),('dependent','exact-module-registry')]:
    log=run('cargo','test','--offline','--locked','-p',package,cwd=tree)
    if key=='package':
        assert original==passed_cases(log)
        assert (crate/'src/tests.rs').read_bytes()==(rust/'modules/packages'/name/'src/tests.rs').read_bytes()
        stage['matched_package_tests']=len(original)
    counts=re.findall(r'test result: ok[.] (\d+) passed; 0 failed; (\d+) ignored',log)
    stage[key]=dict(name=package,passed=sum(int(x) for x,y in counts),ignored=sum(int(y) for x,y in counts))
    assert stage[key]['passed']>0
    print(stage[key],flush=True)
Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
