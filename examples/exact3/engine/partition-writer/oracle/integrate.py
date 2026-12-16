"""Drive the stock example and replace only non-test Rust bodies in scratch."""
from stock import reset,overlay,crate,base,tree,P
from adapter.install import install
from calls import verify as challenge, observed, stock_controls
from guards import guard
import subprocess,re,tempfile,csv,os,sys

def execute(cmd,name,commands,fail=False):
    commands.append(' '.join(cmd).replace(str(base),'$BUILD'))
    log=base/f'{name}.log'
    with log.open('w') as stream:
        env=os.environ.copy()
        if name.startswith('exact-'):
            hits=base/'hits'/name
            hits.mkdir()
            env['PW_HITS']=str(hits)
        status=subprocess.call(cmd,cwd=overlay,env=env,stdout=stream,stderr=subprocess.STDOUT)
    output=log.read_text()
    if (status!=0)!=fail:
        print(output[-4000:])
        raise RuntimeError(log)
    return output

def counts(output):
    # Child tests for unwind and cwd intentionally run only one filtered test.
    matches=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored; 0 measured; 0 filtered out',output)
    assert matches,output[-500:]
    return dict(passed=sum(int(p) for p,_ in matches),ignored=sum(int(i) for _,i in matches),
                suites=[int(p) for p,_ in matches])

def device(label,commands):
    cmd='cargo run --offline --locked -p exact-partition-writer --example device_worker --'.split()
    with tempfile.TemporaryDirectory(dir=base) as directory:
        execute(cmd+[directory+'/notes'],label,commands)
        commands[-1]=' '.join(cmd)+' $FRESH/notes'
    # K requests the same missing-argument panic as the original example.
    output=execute(cmd,label+'-missing',commands,fail=True)
    assert 'absolute partition path' in output
    return label

def verify():
    rows=list(csv.DictReader(P('coverage.csv').open()))
    files={p.relative_to(tree).as_posix() for p in (tree/'engine/partition-writer').rglob('*.rs')}
    assert len(rows)==len(files) and {r['rust_path'] for r in rows}==files
    count=0
    for row in rows:
        rel=row['rust_path']
        original=(tree/rel).read_bytes()
        assert original.count(b'\n')==int(row['rust_lines']),rel
        actual=(overlay/rel).read_bytes()
        if row['kind']=='test':
            assert original==actual,rel
            count+=1
        else:
            assert original!=actual and actual==(P('oracle/adapter')/P(rel).relative_to('engine/partition-writer')).read_bytes()
    return count

def binaries(output,package,commands):
    linked={}
    for label,binary in re.findall(r'Running (.+?) \((.+)\)\s*$',output,re.M):
        if package=='exact-origin-start' and label.startswith('unittests'):continue
        commands.append(f'nm -p <{package} {label}>')
        symbols=subprocess.check_output(['nm','-p',binary],text=True,cwd=overlay)
        entries=set(re.findall(r'\bT _?laser_pw_(\w+)',symbols))
        # Apple ld can dead-strip individual unused functions.
        assert entries,label
        linked[label]=len(entries)
    assert any(label.startswith('tests/') for label in linked)
    return linked

def integrate(commands,sweep):
    reset()
    devices=[device('original-device',commands)]
    oracle=guard('stock',commands)
    cases=stock_controls(base,commands)
    install(crate)
    os.environ['PW_BUILD']=str(base)
    results={'unchanged_test_files':verify()}
    for package in ['exact-partition-writer','exact-origin-start']:
        flags='--include-ignored --test-threads=1' if package=='exact-origin-start' else '--test-threads=2'
        cmd=f'cargo test --locked --offline -p {package} -- {flags}'
        output=execute(cmd.split(),package,commands)
        results[package]=counts(output)
        results[package]['linked_functions']=binaries(output,package,commands)
        seen=observed(base/'hits'/package)
        assert {'pw_launch','pw_post','pw_step'}<=set(seen),sorted(seen)
        results[package]['runtime_entries']=len(seen)
        assert results[package]['passed']>0
        print(package,results[package],flush=True)
    assert results['exact-origin-start']['ignored']==0
    accounts=(tree/'engine/origin-start/tests/start/accounts.rs').read_text()
    linux=accounts.split('#[cfg(target_os = "linux")]\nmod work {',1)[1]
    suite=re.findall(r'#\[test\]\s*(?:#\[ignore[^\n]*\]\s*)?fn (\w+)\(',linux)
    assert suite
    if sys.platform.startswith('linux'):
        assert all('::'+name+' ... ok' in output for name in suite)
    results['platform_exclusions']=[] if sys.platform.startswith('linux') else ['accounts::work::'+n for n in suite]
    devices.append(device('k-device',commands))
    assert guard('k',commands)==oracle
    results['guard']=oracle
    results['device_runs']=len(devices)
    results['missing_argument_panics']=len(devices)
    import extended
    commands.append(extended.cmd)
    n,filtered=sweep.result()
    assert n==results['exact-partition-writer']['ignored']
    assert filtered==results['exact-partition-writer']['suites'][0]
    results['extended']=n
    print('extended',n,flush=True)
    results['calls']=challenge(base,commands)
    results['calls']['stock_cases']=cases
    return results
