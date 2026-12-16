"""Replay recorded answers and build the native adapter in isolated scratch."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys
import tempfile

root = Path.cwd()
env = os.environ.copy()
mode = sys.argv[1:]
portable = mode in (['k'], ['replay'])
tree = root / 'no_rust' if portable else Path(env.get('RUST_TREE') or env['EXACT3_BASE']).resolve()
scratch = tempfile.TemporaryDirectory()
target = Path(env.get('CARGO_TARGET_DIR', scratch.name)).resolve()
target.mkdir(parents=True, exist_ok=True)
env.update(CARGO_TARGET_DIR=str(target), CARGO_PROFILE_RELEASE_LTO='false')
env.setdefault('LASER_CACHE_DIR',str(target/'laser-cache'))
os.environ.update(env)
laser = env['LASER']
package, subdir, deps = Path('oracle/package').read_text().splitlines()
src = tree / subdir
work = Path(scratch.name) if mode==['replay'] else target / ('k_' + package.replace('-', '_'))
work.mkdir(parents=True, exist_ok=True)
bench = sys.argv[1:] == ['bench']
env.update(TMPDIR=str(target), CARGO_MANIFEST_DIR=str(src), K_ABI=str(work/'app.rs'))
data = dict(rust=env['EXACT3_PIN'],compiler=env.get('K_PIN') or env['LASER_PIN'],
            rustc=None if portable else subprocess.check_output(['rustc','--version'],text=True).strip(),
            host=platform.platform(), package=package, commands=[],
            rung3=dict(dependents=0, status='open'))
def run(*args, cwd=work, quiet=False, expected_exit=0):
    cmd = list(map(str,args))
    label = ' '.join(cmd)
    for a,b in [(str(work),'$WORK'),(str(root),'$APP'),(str(tree),'$RUST_TREE'),
                (str(target),'$CARGO_TARGET_DIR'),(laser,'$LASER')]:
        label = label.replace(a,b)
    proc = subprocess.run(cmd,cwd=cwd,env=env,stdout=subprocess.PIPE,
                          stderr=subprocess.STDOUT,text=True)
    text = proc.stdout
    data['commands'].append([label,proc.returncode])
    if proc.returncode!=expected_exit:
        raise RuntimeError(label+'\n'+text[-4000:])
    elif not quiet:
        print(text.strip()[:600],flush=True)
    return text

def cargo():
    log = run('cargo','test','--offline','--locked','-p',package,
              *(['--config',f'profile.dev.package."{package}".opt-level=3'] if bench else []),
              *(['--no-run'] if bench else []),
              '--message-format=json',cwd=tree,quiet=True)
    links = work / 'deps'
    links.mkdir(exist_ok=True)
    for old in links.iterdir():
        if old.is_symlink(): old.unlink()
    libs = {}
    for line in log.splitlines():
        if not line.startswith('{'): continue
        msg = json.loads(line)
        if msg['reason']=='build-script-executed' and package in msg['package_id']:
            env['OUT_DIR']=msg['out_dir']
        if msg['reason']=='compiler-artifact':
            for path in msg['filenames']:
                if path.endswith(('.rlib','.dylib','.so')):
                    link = links / Path(path).name
                    if not link.is_symlink(): link.symlink_to(path)
                if path.endswith('.rlib'): libs[msg['target']['name']]=path
    data['rust_tests']=sum(map(int,re.findall(r'test result: ok. (\d+) passed',log)))
    assert data['rust_tests'] or bench
    return libs

def rust(name, source, extra=(), link=False):
    cmd=['rustc','--edition=2021','-O','-L',work/'deps',source,'-o',work/name]
    for dep in deps.split():
        cmd.extend(['--extern',dep+'='+libs[dep]])
    if link: cmd.extend(['-C','link-arg='+str(work/'app.o')])
    return run(*cmd,*extra,quiet=True)

def literal(b):
    return 'b"'+''.join(chr(x) if 32<=x<=126 and x not in (34,92)
                         else '\\x%02x'%x for x in b)+'"'

def native():
    log=run(laser,'build','app.lsrk','--release','--lean','--emit-abi','.')
    data['rung1']=dict(zip(['approved','sites'],map(int,re.search(
        r'(\d+)/(\d+) CheckIr sites approved',log).groups())))
    data['rung1']['residual']=data['rung1']['sites']-data['rung1']['approved']
    run('clang','-O3','-ffp-contract=off','-c','app.c','-o','app.o',quiet=True)

def wasm(n):
    run(laser,'build','replay.lsrk','--release','--lean','--target=wasm32','--wasm-ld-arg','-zstack-size=1048576','-o','app.wasm')
    count=int(run('node',root/'oracle/wasm.js',quiet=True))
    assert count==n,(count,n)
    assert count>0
    return count

def test_entry(path, expected, refusal=False):
    # A missing file or invalidated run is an error even when failed == 0.
    report=json.loads(run(laser,'test',path,'--json',quiet=True,expected_exit=int(refusal)))
    assert report['test_report_version']==2 and report['entry_errors']==0,report
    assert report['ok'] is (not refusal) and report['fuel_exhausted']==0,report
    assert report['arms']==['native-o3','native-asan-ubsan','pilot'],report['arms']
    entry,=report['entries']
    assert entry['path']==path and entry['status']=='complete' and entry['error'] is None,entry
    tests=entry['tests']
    assert expected and sorted(t['name'] for t in tests)==expected,entry
    passed=sum(t['status']=='passed' for t in tests)
    failed=sum(t['status']=='failed' for t in tests)
    assert passed+failed==len(tests) and bool(failed)==refusal,entry
    assert (report['passed'],report['failed'])==(passed,failed),report
    return report

def replay(tests):
    combined=source+'\n'+tests
    (work/'replay.lsrk').write_text(combined)
    if mode==['replay']:
        wasm(combined.count('pub fn test_'))
        return
    expected=sorted(re.findall(r'(?m)^(?:pub )?fn (test_\w+)\(',combined))
    report=test_entry('replay.lsrk',expected)
    n=report['passed']
    count=wasm(n)
    data['rung2']=dict(native_sanitized_pilot=n,wasm=count,refused=[],
                       test_report_version=report['test_report_version'],
                       entry=report['entries'][0]['path'],status=report['entries'][0]['status'])
    print(f'{n} tests passed on native, sanitizer, Pilot and Wasm',flush=True)
    for old,new in json.loads(Path('oracle/mutations.json').read_text()):
        assert old in source,old
        (work/'fault.lsrk').write_text(source.replace(old,new,1)+'\n'+tests)
        test_entry('fault.lsrk',expected,refusal=True)
        data['rung2']['refused'].append(old)
        print('refused',old,flush=True)

if mode!=['replay']:
    snapshots=next(p/'base/snapshot' for p in root.parents if (p/'base/snapshot').is_dir())
    latest=max(p for p in snapshots.iterdir() if p.is_dir() and p.name.isdigit())
    data['base']={}
    for f in sorted(Path('vendor').rglob('base/*.lsrk')):
        snapshot=latest/f.name
        assert snapshot.read_bytes()==f.read_bytes(), f'{f} differs from {snapshot}'
        print(f'{f} matches snapshot {latest.name}',flush=True)
        data['base'][str(f)]=latest.name
if not portable:
    assert data['rustc'].startswith('rustc 1.100.1 '), data['rustc']
    lock=(tree/'Cargo.lock').read_text()
    dependents=re.findall(r'(?m)^ "'+re.escape(package)+r'(?: [^"]+)?",$',lock)
    data['rung3']['dependents']=len(dependents)
    libs=cargo()
source='\n'.join(Path(p).read_text() for p in Path('oracle/order').read_text().split())
declarations=re.findall(r'(?m)^(?:pub )?(?:fn|const|record|sum|owner) (\w+)',source)
assert len(set(declarations))==len(declarations),'duplicate K declarations'
data['joined_sha256']=hashlib.sha256(source.encode()).hexdigest()
if mode==['replay']:
    vectors=Path('oracle/vectors.txt').read_text()
    replay(vectors+Path('oracle/test.lsrk').read_text())
    sys.exit()
(work/'app.lsrk').write_text(source)
native()
if portable:
    run(laser,'build','app.lsrk','--release','--lean','--target=wasm32','-o','library.wasm')
    sys.exit()
# The Rust const is the one permissible build-time projection of K.
env['ADAPTER_SOURCE']=str(work/'adapter.contract')
rust('extract',root/'oracle/extract.rs',link=True)
run('./extract',quiet=True)
if bench:
    rust('memory',root/'oracle/bench.rs',['--cfg','meter'],link=True)
    print(run('./memory',quiet=True),end='')
    rust('bench',root/'oracle/bench.rs',link=True)
    print(run('./bench',quiet=True),end='')
else:
    exec(Path('oracle/controls.py').read_text())
    controls()
    traced_rust('cal_measure cal_chunk','generated',root/'oracle/generated.rs',link=True)
    data['generated']={}
    data['float_cases']={}
    for line in run('./generated').splitlines():
        entry,*counts=line.split()
        if entry.startswith('float_'):
            n,=map(int,counts)
            assert n>0
            data['float_cases'][entry]=n
            continue
        data['generated'][entry]=list(map(int,counts))
        assert sum(data['generated'][entry])>=1_000_000
    assert data['generated']
    assert set(data['float_cases'])=={'float_measure'}
    reject_substitution('generated','cal_measure')
    reject('cal_chunk','generated')
    exec(Path('oracle/cases.py').read_text())
    entries=set(re.findall(r'k::((?:duo|cal|panel)_\w+)\(', ''.join(f.read_text() for f in Path('oracle/adapter').glob('*.rs'))))
    assert entries==set(data['bypass']), entries.symmetric_difference(data['bypass'])
if not bench:
    Path('evidence.json').write_text(json.dumps(data,indent=2)+'\n')
