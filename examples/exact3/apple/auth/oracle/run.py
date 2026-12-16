import csv, hashlib, json, os, platform, re, shlex, subprocess, sys
from pathlib import Path
from prepare import tree, work, original
from integrate import integrate
from framework import framework
import faults, samples

laser = os.environ['LASER']
report = dict(host=platform.platform(), rust_pin=os.environ.get('EXACT3_PIN') if tree else None,
              compiler_pin=os.environ['K_PIN'], rung1={}, rung2={}, rung3={})
commands = report['rung1']['commands'] = []
src = work/'aa.lsrk'
archive = work/'libaa.a'
binding = work/'abi/aa.rs'
cargo = ['--locked','--offline','-p','exact-apple-auth']
def providers():
    current=Path('../..')
    base=current/'base/snapshot'
    latest=sorted(p for p in base.iterdir() if p.is_dir())[-1]
    for p in sorted(Path('vendor').glob('*/*.lsrk')):
        crate=p.parent.name
        repo={'base':latest,'oauth':current/'auth/oauth'}.get(crate,current/crate)
        assert p.read_bytes()==(repo/p.name).read_bytes(), f'Changed vendor {p}'
    print('base text snapshot',latest.name)
    report['base_snapshot']=latest.name

def run(*args, cwd=None, negative=False, suite=False):
    cmd = shlex.join(map(str,args))
    if cwd: cmd = f'(cd {cwd} && {cmd})'
    for key,value in [('LASER',laser),('WORK',work),('CARGO_TARGET_DIR',work.parent),('RUST_TREE',tree),('CRATE',Path.cwd())]:
        if value is not None: cmd = cmd.replace(str(value),'$'+key)
    commands.append(cmd)
    print(cmd, flush=True)
    p = subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    if suite and p.returncode==101 and 'test result: FAILED.' in p.stdout:
        return p.stdout
    if bool(p.returncode) != negative:
        (work/'failed.log').write_text(p.stdout)
        raise RuntimeError(cmd+'\n'+p.stdout[-6000:])
    return p.stdout

from replay import joined as source, cases

def build():
    providers()
    if tree is not None:
        report['rustc']=run('rustc','--version').strip()
        if not report['rustc'].startswith("rustc 1.100.1 "):
            raise RuntimeError("Expected pinned rustc 1.100.1, got "+report['rustc'])
    src.write_text(source())
    report['rung1']['sha256']=hashlib.sha256(src.read_bytes()).hexdigest()
    local=[p for p in Path('sources').read_text().splitlines() if not p.startswith('vendor/')]
    code='\n'.join(Path(p+'.lsrk').read_text() for p in local)
    entries=re.findall(r'^pub fn (aa_\w+)\(',code,re.M)
    helpers=re.findall(r'^fn (aa_\w+)\(',code,re.M)
    assert len(entries)==len(set(entries)) and all(code.count(f+'(')>1 for f in helpers)
    report['rung1']['exports']=entries
    report['rung1']['internal']=helpers
    proof=json.loads(run(laser,'verify',src,'--lean','--json'))
    assert proof['ok'] and proof['lean_certify_ok']
    approved=proof['lean_approved_sites']
    report['rung1'].update(approved=approved,residual=proof['lean_total_sites']-approved)
    run(laser,'build',src,'--lean','--release','--emit-abi',binding.parent,'--static-lib',archive)
    os.environ['AA_BINDING']=str(binding)
    os.environ['AA_LIB']=str(work)

def test_file(path,negative=False):
    result=json.loads(run(laser,'test',path,'--json','--native-timeout-ms','3600000',negative=negative))
    assert result['test_report_version']==2 and result['entry_errors']==0, result
    entry,=result['entries']
    assert entry['path']==str(path) and entry['status']=='complete', entry
    expected='failed' if negative else 'passed'
    assert entry['tests'] and all(t['status']==expected for t in entry['tests']), entry
    assert len(entry['tests'])==result[expected], result
    return result

def replay():
    global commands
    info=report['rung2']
    commands=info['commands']=[]
    info['samples']=samples.verify()
    framework(run,info)
    cwd=original()
    run('cargo','build',*cargo,'--release','--example','vectors',cwd=cwd)
    vectors=run(work.parent/'release/examples/vectors')
    saved=Path('oracle/vectors.lsrk')
    (work/'vectors.lsrk').write_text(vectors)
    assert saved.read_text()==vectors, 'different Rust answers in $WORK/vectors.lsrk'
    info['vectors']=vectors.count('pub fn test_aa_')
    info['sha256']=hashlib.sha256(vectors.encode()).hexdigest()
    tests=work/'replay.lsrk'
    data=source()+'\n'+cases()
    tests.write_text(data)
    info["replay_sha256"]=hashlib.sha256(tests.read_bytes()).hexdigest()
    result=test_file(tests)
    assert result['ok'] and result['passed']==data.count('pub fn test_aa_')>0,result
    assert set(result['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    info.update(arms=result['arms'],tests=result['passed'])
    wasm=work/'replay.wasm'
    run(laser,'build',tests,'--target=wasm32','--lean','--release','-o',wasm)
    info['wasm32']=int(run('node','oracle/wasm.js',wasm))
    assert info['wasm32']==result['passed']
    print('Passed',info['tests'],'on all three arms and wasm32',flush=True)
    mutants,keys=faults.program()
    path=work/'mutants.lsrk'
    path.write_text(mutants)
    result=test_file(path,negative=True)
    assert not result['ok'] and result['passed']==0 and result['failed']==len(keys),result
    info['rejected']=keys
    print('Rejected',len(keys),'named faults',flush=True)
    info['generated']=json.loads(example('direct',cwd))
    assert set(info['generated'])=={'sheet','read','answer','namespace','name'}
    assert all(sum(v)==1000000 and min(v)>0 for v in info['generated'].values())
    print('Release comparisons',info['generated'],flush=True)
    info['loan_cases']=int(example('limits',cwd))
    assert info['loan_cases']>0
    print('Adapter boundary groups',info['loan_cases'],flush=True)

def example(name,cwd):
    # rustc sees a new metadata key after an external archive change.
    digest=hashlib.sha256(archive.read_bytes()).hexdigest()[:16]
    run('cargo','rustc',*cargo,'--release','--example',name,'--',
        '-Lnative='+str(work),'-lstatic=aa','-Cmetadata='+digest,cwd=cwd)
    return run(work.parent/'release/examples'/name)

def integration():
    global commands
    commands=report['rung3']['commands']=[]
    integrate(run,report)
    rows=list(csv.DictReader(Path('coverage.csv').open()))
    root=tree/'apple/auth'
    files={str(p.relative_to(tree)):p for group in ['src','tests'] for p in (root/group).rglob('*.rs')}
    assert len(rows)==len(files) and {r['rust_path'] for r in rows}==set(files)
    counts={}
    for row in rows:
        path=row['rust_path']
        count=files[path].read_bytes().count(b'\n')
        assert int(row['rust_lines'])==count, path
        assert row['kind']==path.split('/')[2].rstrip('s')
        status='replayed' if row['kind']=='test' else 'complete'
        if path=='apple/auth/src/lib.rs': status='partial'
        assert row['status']==status, path
        assert row['rung']=='3' and all(Path(p).is_file() for p in row['k_paths'].split())
        counts[path]=count
    report['rung3']['rust_lines']=counts
    report['rung3']['coverage']={r['rust_path']:r['status'] for r in rows}

if __name__=='__main__':
    build()
    if sys.argv[1:]==['k']:
        assert tree is None
        run(laser,'build',src,'--target=wasm32','--lean','--release','-o',work/'aa.wasm')
        (work/'k-only.json').write_text(json.dumps(report,indent=2)+'\n')
        print('K-only source and Lean counts',report['rung1'])
        sys.exit()
    if sys.argv[1:]==['bench']:
        print(example('bench',original()),end='')
        sys.exit()
    replay()
    integration()
    output=work/'evidence.json'
    temp=work/'evidence.tmp'
    temp.write_text(json.dumps(report,indent=2)+'\n')
    temp.replace(output)
    print('Wrote',output)
