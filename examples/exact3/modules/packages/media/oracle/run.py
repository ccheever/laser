"""Common audit driver for the four sibling packages."""
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path

root=Path.cwd()
combined=sys.argv[1:]==['combined']
if sys.argv[1:] not in ([],['bench'],['mutate'],['combined']):
    sys.exit('usage: ./check.sh [bench|mutate|combined]')
if combined: root=root.parent/'media'
name='combined' if combined else root.name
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
if sys.argv[1:]==['mutate']:
    env['MUT_DRIVER']=str(Path(__file__).resolve().with_name('replay.py'))
    env['TMPDIR']=str(work)
    # Preserve every raw result. Only a documented, identical program may survive.
    accepted=Path("mutation-survivors.tsv")
    equivalent={}
    if accepted.exists():
        for entry in accepted.read_text().splitlines()[1:]:
            file,line,column,old,new,digest,why=entry.split("\t")
            assert hashlib.sha256(Path(file).read_bytes()).hexdigest()==digest
            assert Path(file).read_text().splitlines()[int(line)-1][int(column)-1:].startswith(old)
            equivalent[file,line,old,new]=why
    rows=[]
    for file in sorted(root.glob('*.lsrk')):
        log=work/(file.stem+'.tsv')
        command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 "$MUT_DRIVER"'
        log.unlink(missing_ok=True)
        result=subprocess.run(['kmutate',file.name,'--root','.', '--max','4','--seed','1',
                               '--timeout','90','--run',command,'--out',log],env=env)
        assert log.exists() and result.returncode in (0,1),file.name
        lines=log.read_text().splitlines()
        rows.extend(lines if not rows else lines[1:])
    Path("oracle/kmutate.tsv").write_text("\n".join(rows)+"\n")
    for line in rows[1:]:
        filename,n,_,old,new,outcome,*rest=line.split("\t")
        if outcome=="refused": continue
        assert outcome=="SURVIVED",line
        explanation=equivalent.pop((filename,n,old,new),None)
        assert explanation,line
        print("Equivalent",filename,n,explanation)
    assert not equivalent,equivalent
    sys.exit()

def pinned_commit():
    stamp = Path(os.environ.get("KPORT", ".")) / "compiler-pin"
    if stamp.is_file():
        return subprocess.check_output(["cat", stamp], text=True).strip(), "cat $KPORT/compiler-pin"
    for parent in Path(laser).resolve().parents:
        if (parent / ".git").exists():
            return subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=parent, text=True).strip(), "git rev-parse HEAD (compiler checkout)"
    return os.environ["K_PIN"], "K_PIN (installed compiler)"

pin, provenance = pinned_commit()
rust_pin = os.environ.get("EXACT3_PIN")
if (rust / ".git").exists():
    rust_pin = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=rust, text=True).strip()
assert rust_pin and re.fullmatch("[0-9a-f]{40}", pin)
evidence=dict(host=platform.platform(),rust_pin=rust_pin,
    compiler_pin=pin,compiler_pin_command=provenance,
    compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest())
bench=sys.argv[1:]==['bench']
report=root/'oracle/combined.json' if combined else root/'evidence.json'
if not bench: report.unlink(missing_ok=True)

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
# Combine packages with just one copy of every shared definition.
packages=['device','media','photos','sign-in'] if combined else [name]
sources={}
for package in packages:
    directory=root.parent/package
    for unit in (directory/'order').read_text().split():
        key=unit if unit.startswith('vendor/') else package+'/'+unit
        data=(directory/(unit+'.lsrk')).read_text()
        if key in sources: assert sources[key]==data,key
        sources[key]=data
body='\n'.join(sources.values())
body=re.sub('^from .*','',body,flags=re.M).expandtabs(2)
stage['source_sha256']=hashlib.sha256(body.encode()).hexdigest()
stage['rustc']=run('rustc','--version').strip()
assert stage['rustc'].startswith('rustc 1.100.1 '),stage['rustc']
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
def substitute(directory, crate):
    for f in ('lib.rs','native.rs'):
        shutil.copyfile(directory/'oracle/adapter'/f,crate/'src'/f)
    shutil.copyfile(work/'corepkg.rs',crate/'src/kernel.rs')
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
substitute(root,crate)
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
