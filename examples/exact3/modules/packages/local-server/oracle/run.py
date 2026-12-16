from pathlib import Path
import hashlib, json, os, platform, re, shutil, subprocess, sys, tempfile

root=Path.cwd()
env=os.environ
target=Path(env['CARGO_TARGET_DIR']).resolve()
target.mkdir(exist_ok=True,parents=True)
tree=Path(env['RUST_TREE']).resolve() if 'RUST_TREE' in env else None
env['CARGO_TARGET_DIR']=str(target)
work=target/'local-server'
work.mkdir(exist_ok=True)
laser=shutil.which(env['LASER'])
assert laser
if sys.argv[1:2]!=['probe']:
    print('results',work,flush=True)
commands=[]
def run(*args,cwd=None,fail=False):
    if cwd is None: cwd=work
    cmd=list(map(str,args))
    label=' '.join(cmd).replace(laser,'laser').replace(str(root),'.').replace(str(work),'$WORK').replace(str(tree),'$RUST_TREE').replace(str(target),'$CARGO_TARGET_DIR')
    commands.append(label)
    print(label,flush=True)
    r=subprocess.run(cmd,cwd=cwd,stdin=subprocess.DEVNULL,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    if bool(r.returncode)!=fail:
        print(r.stdout[-4000:])
        sys.exit('unexpected command status')
    return r.stdout

def mirror():
    dst=work/'tree'
    if not dst.exists():
        with tempfile.TemporaryDirectory(dir=work) as tmp:
            stage=Path(tmp)/'tree'
            shutil.copytree(tree,stage,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
            stage.rename(dst)
    return dst
pkg='exact-pkg-local-server'
def limits(checked=True):
    dest=mirror()
    ex=dest/'modules/packages/local-server/examples'
    ex.mkdir(exist_ok=True)
    shutil.copyfile(root/'oracle/limits.rs',ex/'limits.rs')
    profile='profile.dev.package.'+pkg+'.'
    run('cargo','build','--locked','--offline','-p',pkg,'--example','limits',
        '--config',profile+'overflow-checks='+str(checked).lower(),
        '--config',profile+'debug-assertions='+str(not checked).lower(),cwd=dest)
    log=run(target/'debug/examples/limits')
    lines=[x for x in log.splitlines() if x.startswith('ls_check_reducer(')]
    assert lines,log
    if checked:
        assert any('tag: 4,' in x for x in lines) and any('tag: 5,' in x for x in lines),log
    else:
        assert all('tag: 4,' not in x and 'tag: 5,' not in x for x in lines),log
        assert any('assigned: 39999, next: 0)' in x for x in lines),log
    return ''.join(x+'\n' for x in lines)

def harvest():
    dest=mirror()
    base=dest/'modules/packages/local-server'
    # An interrupted adapter run must never supply the reference answers.
    (base/'build.rs').unlink(missing_ok=True)
    source_dir=tree/'modules/packages/local-server/src'
    for f in source_dir.glob('*.rs'):
        copy=base/'src'/f.name
        if copy.read_bytes()!=f.read_bytes():
            shutil.copyfile(f,copy)
    (base/'examples').mkdir(exist_ok=True)
    wake=(base/'src/wake.rs').read_text()
    cb=(base/'src/callback.rs').read_text()
    lib=(base/'src/lib.rs').read_text()
    guard=lib.split("for (k, v) in headers {",1)[1].split("if ",1)[1].split("\n            {",1)[0]
    (base/'examples/private.inc').write_text('\n'.join([
        'pub fn bad_header(k: &str, v: &str) -> bool { '+guard+' }',
        wake[wake.index('fn ready('):wake.index('#[cfg(all(test,')],
        cb[cb.index('struct CallbackRule'):cb.index('/// Real threaded')],
        cb[cb.index('type Refusal'):cb.index('/// True for')],
        cb[cb.index('fn constant_time_eq'):cb.index('fn percent_decode')],
        lib[lib.index('fn parse_http_head'):lib.index('/// Minimal FIPS')]]))
    shutil.copyfile(root/'oracle/common.inc.rs',base/'examples/common.inc')
    shutil.copyfile(root/'oracle/main.rs',base/'examples/harvest.rs')
    run('cargo','build','--locked','--offline','-p',pkg,'--example','harvest',cwd=dest)
    return run(target/'debug/examples/harvest')+limits()
def spelling():
    run('rustc','-O','--edition=2021','--cfg','verify',root/'oracle/spelling.rs',
        '-L',work,'-lstatic=local','-o','check-spelling')
    table,count=run(work/'check-spelling').splitlines()
    assert table==(root/'spelling.lsrk').read_text().splitlines()[0]
    assert int(count)==0x110000-0x800
    print('Unicode scalar spellings',count,flush=True)
    return int(count)

def generate():
    dest=mirror()
    ex=dest/'modules/packages/local-server/examples'
    shutil.copyfile(root/'oracle/generate.rs',ex/'generate.rs')
    shutil.copyfile(root/'oracle/stream.rs',ex/'stream.inc')
    shutil.copyfile(root/'oracle/ffi_inputs.rs',ex/'ffi_inputs.inc')
    env['K_BINDINGS']=str(work/'abi/local.rs')
    scalars=spelling()
    run('cargo','rustc','--offline','--locked','-p',pkg,'--example','generate','--','-C','opt-level=3','-L',work,'-lstatic=local',cwd=dest)
    count,reverse,ffi=map(int,run(target/'debug/examples/generate').split())
    assert count>=1_000_000 and ffi>=1_000_000
    return count,reverse,ffi,scalars
exec((root/'oracle/integration.py').read_text())
exec((root/'oracle/swift.py').read_text())
if sys.argv[1:]==['swift']:
    print(swift_check())
    sys.exit()
if sys.argv[1:]==['harvest']:
    (work/'answers').write_text(harvest())
    sys.exit()

def snapshots():
    latest=max((root.parents[2]/'base/snapshot').glob('[0-9][0-9][0-9]'))
    copies={}
    for f in sorted((root/'vendor/base').glob('*.lsrk')):
        assert f.read_bytes()==(latest/f.name).read_bytes(),f
        print('base',latest.name,f.name,flush=True)
        copies[f.name]=latest.name
    assert copies
    return copies

def source():
    files=[root/'vendor/base'/f'{s}.lsrk' for s in ('radix','ascii','text','codec')]
    admit=(root/'vendor/doubles/session.lsrk').read_text().split('@export_abi')[1].replace('  ','\t')
    files+=sorted(p for p in root.glob('*.lsrk'))
    return admit+'\n'+'\n'.join(re.sub(r'^from .* import .*$', '', f.read_text(), flags=re.M) for f in files)
def build():
    src=source()
    names=re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',src,re.M)
    assert len(names)==len(set(names)),'duplicate symbol'
    (work/'local.lsrk').write_text(src)
    log=run(laser,'build','local.lsrk','--release','--lean','--emit-abi','abi','--static-lib','liblocal.a')
    a,b=map(int,re.search(r'(\d+)/(\d+) CheckIr',log).groups())
    return dict(approved=a,residual=b-a,sha256=hashlib.sha256(src.encode()).hexdigest())
exec((root/'oracle/mutations.py').read_text())
def program(vectors,mutant=False):
    src=source()
    tests='\n'+(root/'oracle/compare.lsrk').read_text()
    for i,expr in enumerate(vectors.splitlines()):
        tests+=f'\npub fn test_ls_{i}() -> bool:\n\tfacets fuel\n\treturn {expr}\n'
    tests+='\n'+(root/'oracle/private.lsrk').read_text()
    tests+='\n'+(root/'oracle/projection.lsrk').read_text()
    if mutant=='digit':
        assert src.count('c<48 or c>57: return false')>=1
        original=(root/'authority.lsrk').read_text()
        assert original.count('c>57')==1 and src.count(original)==1
        src=src.replace(original,original.replace('c>57','c>58'))
    elif mutant:
        src=src.replace('return n==port','return n!=port')
    return src+tests
def replay(vectors,mutant=False):
    tests=program(vectors,mutant)
    f='digit.lsrk' if mutant=='digit' else 'mutant.lsrk' if mutant else 'replay.lsrk'
    (work/f).write_text(tests)
    log=run(laser,'test',f,'--json','--native-timeout-ms','3600000',fail=bool(mutant))
    (work/(f+'.log')).write_text(log)
    report=json.loads(log.strip().splitlines()[-1])
    assert report['ok']==(not mutant)
    assert report['test_report_version']==2 and report['entry_errors']==0,log[-700:]
    entry,=report['entries']
    assert entry['path']==f and entry['status']=='complete',entry.get('error')
    statuses={t['name']:t['status'] for t in entry['tests']}
    expected=re.findall(r'^pub fn (test_\w+)\(',tests,re.M)
    assert len(statuses)==len(expected) and set(statuses)==set(expected)
    assert set(statuses.values())<={'passed','failed'} and report['fuel_exhausted']==0
    failures={name for name,status in statuses.items() if status=='failed'}
    assert bool(failures)==bool(mutant) and len(failures)==report['failed']
    if mutant=='digit':
        rejected={int(x[8:]) for x in failures if re.fullmatch(r'test_ls_\d+',x)}
        cases=vectors.splitlines()
        for host in ['localhost::','127.0.0.1:8:','[::1]:1:']:
            assert any(f'b"{host}"' in cases[i] for i in rejected),host
    return len(failures) if mutant else len(statuses)

if sys.argv[1:2]==['probe']:
    with tempfile.TemporaryDirectory(dir=target) as tmp:
        work=Path(tmp)
        joined=program((root/'oracle/vectors.txt').read_text())
        print(wasm(slice_program(joined,sys.argv[2]) if len(sys.argv)>2 else joined))
    sys.exit()
if sys.argv[1:2]==['scan']:
    sample_all(sys.argv[2:] or sorted(p.name for p in root.glob('*.lsrk')))
    sys.exit()
if sys.argv[1:] in (['build'],['integrate']):
    snapshots()
    print(build())
    if sys.argv[1:]==['integrate']:
        print(integrate())
    sys.exit()
if sys.argv[1:]==['replay']:
    with tempfile.TemporaryDirectory(dir=target) as tmp:
        work=Path(tmp)
        replay((root/'oracle/vectors.txt').read_text())
    sys.exit()

evidence=dict(rust=env['EXACT3_PIN'],laser=env['K_PIN'],rustc=run('rustc','--version').strip(),
              host=platform.platform(),commands=commands)
evidence['base']=snapshots()
evidence['rung1']=build()
print('Lean',evidence['rung1'],flush=True)
if sys.argv[1:]==['bench']:
    exec((root/'oracle/bench.py').read_text())
    bench()
    sys.exit()
if sys.argv[1:] not in ([],['collect'],['reuse']):
    sys.exit('usage: ./check.sh [bench|build|integrate|replay|probe|scan|collect|reuse]')
assert evidence['rustc'].split()[1]==(tree/'rust-toolchain.toml').read_text().split('channel')[1].split('"')[1]
evidence['binary_sha256']=hashlib.sha256(Path(laser).read_bytes()).hexdigest()
print('Compiler',evidence['laser'],evidence['binary_sha256'],flush=True)
answers=harvest()
assert answers==(root/'oracle/vectors.txt').read_text(),'Rust answers changed'
total=replay(answers)
private=total-len(answers.splitlines())
assert private>0
portable=wasm(program(answers))
assert portable==total
count,reverse,ffi,scalars=generate()
evidence['rung2']=dict(vectors=total-private,private=private,
    arms=['O3','ASan/UBSan','Pilot'],wasm=portable,generated_iterations=count,reverse_query_pairs=reverse,
    readiness_comparisons=count,ffi_iterations=ffi,debug_scalars=scalars,streamed_queries=count)
evidence['rung3']=integrate()
assert evidence['rung3']['generated_abi']['rows']==ffi
evidence['dependent_hourly']=swift_check()
evidence['rung2']['mutated_port_failures']=replay(answers,True)
evidence['rung2']['mutated_digit_failures']=replay(answers,'digit')
files=sorted(p.name for p in root.glob('*.lsrk'))
if sys.argv[1:]!=['collect']:
    exec((root/'oracle/reuse.py').read_text())
    evidence['rung2'].update(reuse(files,evidence['rung1']['sha256']))
else:
    evidence['rung2']['mutations']=scan(files,collect=True)
    write_samples(files)
    evidence['rung2']['scan_mode']='separate scan commands'
    evidence['rung2']['scan_laser']=evidence['laser']
    evidence['rung2']['scan_binary_sha256']=evidence['binary_sha256']
(work/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
print('checks passed',total,'three-arm and wasm cases',flush=True)
