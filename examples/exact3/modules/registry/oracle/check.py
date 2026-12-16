"""Run from the crate root. All scratch edits are confined to the disposable copy."""
import csv, hashlib, json, os, platform, re, shlex, shutil, subprocess, sys, tempfile
from pathlib import Path
from collections import Counter
import harvest, host, join, overlay, replay

root=Path.cwd()
env=os.environ
laser=env['LASER']
target=Path(env['CARGO_TARGET_DIR']).resolve()
scratch=Path(env['TMPDIR']).resolve()
d=Path(tempfile.mkdtemp(dir=scratch))
work=scratch/'workspace'
crate=work/'modules/registry'
package='exact-module-registry'
report={'host':platform.platform(),'machine':platform.machine(),'compiler_pin':env['K_PIN']}
mode=sys.argv[1:]
assert mode in [[],['k'],['bench'],['replay']]
stage=report['rung1']={'commands':[]}

def command(args):
    line=shlex.join(map(str,args))
    for value,key in [(str(d),'BUILD'),(str(root),'ROOT'),(laser,'LASER'),(str(target),'CARGO_TARGET_DIR'),(str(scratch),'TMPDIR')]:
        line=line.replace(value,'$'+key)
    stage['commands'].append(line)

def run(*args,cwd=d):
    command(args)
    p=subprocess.run(args,cwd=cwd,capture_output=True,text=True)
    if p.returncode:
        raise RuntimeError(stage['commands'][-1]+'\n'+p.stderr[-3500:]+'\n'+p.stdout[:2000]+p.stdout[-1500:])
    return p.stdout

def cargo(action,*flags):
    return run('cargo',action,'--offline','--locked','-p',package,*flags,cwd=work)

def build():
    run(laser,'build','registry.lsrk','--target=native64','--release','--lean','--emit-abi','.',
        '--static-lib','libregistry.a')

def prepare():
    origin=Path(env['RUST_TREE']).resolve()
    assert origin!=work and not work.is_symlink()
    report['exact3_pin']=env['EXACT3_PIN']
    report['rustc']=run('rustc','--version').strip()
    assert report['rustc'].split()[1]==env['RUSTUP_TOOLCHAIN']
    # Reuse only the immutable dependencies of this exact reference copy.
    marker=work/'.registry-reference'
    identity=str(origin)+'\n'+env['EXACT3_PIN']
    if not work.exists():
        shutil.copytree(origin,work,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
        marker.write_text(identity)
    assert marker.read_text()==identity, 'Use a clean CARGO_TARGET_DIR parent for a different reference'
    if crate.exists():shutil.rmtree(crate)
    # Cargo may reuse a binary from another copy with an old manifest directory.
    # Give the disposable crate fresh mtimes while retaining every source byte.
    shutil.copytree(origin/'modules/registry',crate,copy_function=shutil.copy)
    env['CLANG_MODULE_CACHE_PATH']=str(scratch/'swift-modules')
    env['SWIFT_MODULECACHE_PATH']=env['CLANG_MODULE_CACHE_PATH']
    env['CARGO_NET_OFFLINE']='true'

def measure():
    harvest.measure(crate,d)
    cargo('rustc','--release','--example','measure','--','-Lnative='+str(d),'-lstatic=registry')
    return target/'release/examples/measure'

def verify(arch):
    r=json.loads(run(laser,'verify','registry.lsrk','--lean','--target='+arch,'--json'))
    assert r['ok'] and r['lean_certify_ok']
    n=r['lean_approved_sites']
    return dict(approved=n,residual=r['lean_total_sites']-n)

def snapshots():
    base=Path('../../base/snapshot')
    latest=max(p for p in base.iterdir() if p.name.isdecimal())
    for p in sorted(Path('vendor').rglob('*')):
        if not p.is_file():continue
        rel=p.relative_to('vendor')
        ref=Path('..')/rel
        if rel.parts[0]=='base':
            ref=latest/p.name
            print(p,'matches',latest.name,flush=True)
            assert p.parent.name==latest.name
        assert p.read_bytes()==ref.read_bytes(),p
    return latest.name

def replay_all():
    replay.generate(d/'cases.lsrk',body)
    r=json.loads(run(laser,'test','cases.lsrk','--json','--pilot-fuel','1000000000'))
    assert r['ok'] and r['passed'] and not r['failed'] and not r['entry_errors']
    assert set(r['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    assert [(x['path'],x['status']) for x in r['entries']]==[('cases.lsrk','complete')]
    assert all(t['status']=='passed' for t in r['entries'][0]['tests'])
    print('K replay',r['passed'],flush=True)
    stage.update(arms=r['arms'],passed=r['passed'],failed=r['failed'])
    stage['rust_vectors']=dict(Counter(json.loads(line)[0] for line in Path('oracle/vectors.jsonl').read_text().splitlines()))
    stage['replay_groups']=dict(Counter(t['name'].split('_')[1] for t in r['entries'][0]['tests']))
    stage['usage_vectors']=len(Path('oracle/cli.txt').read_text().splitlines())
    run(laser,'build','cases.lsrk','--release','--lean','--target=wasm32','--wasm-ld-arg','-zstack-size=4194304','-o','cases.wasm')
    n=int(run('node',root/'oracle/wasm.js','cases.wasm').split()[-1])
    assert n==r['passed']
    print('Wasm replay',n,flush=True)
    stage['wasm_passed']=n

def mutations():
    results=[]
    for path in sorted(root.glob('*.lsrk')):
        print('Mutating',path.name,flush=True)
        out=d/(path.stem+'.tsv')
        run('kmutate',path.name,'--root','.','--max','1','--seed','1','--out',out,
            '--run','python3 -B oracle/fault.py '+path.stem,cwd=root)
        rows=list(csv.DictReader(out.read_text().splitlines(),delimiter='\t'))
        assert rows and all(row['result']=='refused' for row in rows),rows
        results.extend(rows)
    stage['kmutate']=results

def suite():
    output=cargo('test','--no-fail-fast')
    result=host.counts(output)
    assert result['passed']>0
    print('Cargo tests',result,flush=True)
    return result,sorted(re.findall(r'(?m)^test (\S+) \.\.\. (?:ok|ignored)',output))

def cli(exe):
    result=run('./cli',exe)
    assert result==Path('oracle/cli.txt').read_text()
    command([exe,'(seven private declaration trees)'])
    return host.exports(crate,exe)

print('Build',d,flush=True)
report['compiler']=run(laser,'--version').strip()
assert 'git='+env['K_PIN'] in report['compiler']
report['snapshot']=snapshots()
body,paths=join.join()
report['source_sha256']=hashlib.sha256(body.encode()).hexdigest()
(d/'registry.lsrk').write_text(body)
if mode!=['bench']:
    for arch in ['native64','wasm32']:
        stage[arch]=verify(arch)
    run(laser,'build','registry.lsrk','--release','--lean','--target=wasm32','--wasm-ld-arg','-zstack-size=1048576','-o','registry.wasm')
build()
if mode==['k']:
    print(json.dumps(report,indent=2))
    sys.exit()

stage=report['rung2']={'commands':[]}
if mode!=['bench']:
    replay_all()
    if mode==['replay']:sys.exit()
    mutations()

if mode!=['replay']:
    prepare()
    if mode==['bench']:
        harvest.install(crate)
        data=json.loads(run('python3',root/'oracle/bench.py',measure()))
        data.update(compiler=report['compiler'],rustc=report['rustc'],exact3_pin=report['exact3_pin'])
        print(json.dumps(data,indent=2))
        Path('oracle/baseline.json').write_text(json.dumps(data,indent=2)+'\n')
        sys.exit()
    tree=cargo('tree','--invert',package).splitlines()
    stage['cargo_dependents']=len(tree)-1
    assert len(tree)==1 and tree[0].startswith(package)
    run('rustc',root/'oracle/cli.rs','-o','cli')
    control=d/'rust-only'
    control.mkdir()
    env['MR_HITS']=str(control)
    stage['reference'],names=suite()
    exe=target/'debug/export-declarations'
    original=cli(exe)
    del env['MR_HITS']
    assert not list(control.iterdir())
    required={'roster','schemas','manifest','support','sanitize','plan','step','main'}
    try:
        host.hits(control,required)
    except ValueError:
        stage['rust_only_refused']=True
    else:
        raise AssertionError('unmodified Rust passed the K integration gate')

    harvest.install(crate)
    observed=cargo('run','--release','--example','capture')
    assert observed==Path('oracle/vectors.jsonl').read_text(),'Rust vectors changed'
    driver=measure()
    stage['generated']=json.loads(run(driver,'grammar'))
    stage['generated']['codec']=json.loads(run(driver,'codec'))
    shutil.rmtree(crate/'examples')
stage=report['integration']={'commands':[],'dependent':'none in pinned workspace','rung3':False}
overlay.install(crate,d)
hits=d/'hits'
hits.mkdir()
env['MR_HITS']=str(hits)
stage['adapter'],adapted=suite()
assert stage['adapter']==report['rung2']['reference'] and adapted==names
stage['test_calls']=host.hits(hits,required)
hits=d/'cli-hits'
hits.mkdir()
env['MR_HITS']=str(hits)
assert cli(exe)==original
stage['cli_calls']=host.hits(hits,{'schemas','plan','step','main','messages'})
stage['filesystem_cases']=list(original)
stage['missing_witness_controls']=len(required)+len(stage['cli_calls'])
Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
print('Registry checks passed')
