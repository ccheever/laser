"""Rebuild the library, regenerate vectors, and require all lanes of evidence."""
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import platform
import re
import shutil
import struct
import subprocess
import sys

import hashlib
from join import S
import join

O = Path('oracle')
ref = S/'ref'
laser = os.environ['LASER']
evidence = dict(host=platform.platform(), machine=platform.machine(),
                work='$CARGO_TARGET_DIR/origin-state-work', commands=[], lean={},
                native={}, wasm={}, integrated={})

def provenance():
    # The deployed compiler has no --version. The install's pin file is
    # authoritative over stale shell exports. Source builds use their git HEAD.
    rustc = subprocess.check_output(['rustc','--version'],text=True).strip()
    if not rustc.startswith('rustc 1.100.1 '):
        raise RuntimeError(f'Expected the reference toolchain, got {rustc}')
    compiler = Path(laser).resolve()
    pin = os.environ.get('COMPILER_PIN_FILE')
    if not pin and os.getenv('KPORT'):
        candidate=Path(os.environ['KPORT'])/'compiler-pin'
        if candidate.is_file(): pin=str(candidate)
    if os.getenv('K_PIN'):
        revision=subprocess.check_output(['printenv','K_PIN'],text=True).strip()
        source='K_PIN'
    elif pin:
        revision=subprocess.check_output(['cat',pin],text=True).strip()
        source='compiler-pin file'
    elif any((p/'.git').exists() for p in compiler.parents):
        revision=subprocess.check_output(['git','-C',str(compiler.parent),'rev-parse','HEAD'],text=True).strip()
        source='git rev-parse HEAD in compiler checkout'
    else:
        source='COMPILER_PIN' if os.getenv('COMPILER_PIN') else 'K_PIN'
        revision=subprocess.check_output(['printenv',source],text=True).strip()
    if not re.fullmatch('[0-9a-f]{40}',revision):
        raise RuntimeError('Supply the compiler commit in COMPILER_PIN_FILE')
    exact = (subprocess.check_output(['git','-C',str(R),'rev-parse','HEAD'],text=True).strip()
             if (R/'.git').exists() else os.environ['EXACT3_PIN'])
    evidence.update(rustc=rustc,compiler=revision,compiler_source=source,exact3=exact,
                    compiler_sha256=hashlib.sha256(compiler.read_bytes()).hexdigest())

def run(rung, cmd, cwd='.', mutant=False):
    display = cmd.replace(laser,'$LASER').replace(str(S),'$S')
    print(display,flush=True)
    args = [part.replace('$LASER',laser).replace('$S',str(S)) for part in display.split()]
    job = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE,
                         stderr=subprocess.STDOUT)
    log = job.stdout
    if '--ignored' in cmd:
        display='ORIGIN_MODEL_SEED=7 '+display
    row = dict(rung=rung, cmd=display, cwd=str(cwd).replace(str(S),'$S'), exit=job.returncode)
    if args[:2]==[laser,'test']:
        report=json.loads(log)
        assert report['test_report_version']==2 and not report['entry_errors'],log[:700]
        entry,=report['entries']
        assert entry['status']=='complete' and entry['path']==args[2],log[:700]
        tests=entry['tests']
        assert tests and all(t['status'] in ('passed','failed') for t in tests),log[:700]
        assert report['passed']+report['failed']==len(tests)
        assert report['arms']==['native-o3','native-asan-ubsan','pilot']
        if mutant:
            # Require a normal return with the same wrong answer on all arms.
            assert job.returncode==1 and not report['ok'],log[:700]
            for failure in report['failures']:
                name=failure['test']
                match=re.fullmatch(r'Ok\((\d+)\)',failure['pilot'])
                if not match or not name.startswith('test_os_'): continue
                expected=f'{name} 0 {match[1]}'
                if failure['native-o3']==failure['native-asan-ubsan']==expected:
                    row.update(refused_by=name,wrong_value=int(match[1]))
                    break
            else:
                raise RuntimeError(f'{display}\n{log[:700]}')
        else:
            assert job.returncode==0 and report['ok'] and not report['failed'],log[:700]
            assert all(t['status']=='passed' for t in tests)
            row['passed']=report['passed']
    elif job.returncode:
        (S/'failure.log').write_text(log)
        print(log[:900],log[-800:])
        raise RuntimeError(display)
    elif '--list' in cmd:
        row['listed']=len(re.findall(r'(?m)^.+: test$',log))
        assert row['listed']
    elif 'cargo test' in cmd:
        counts = re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',log)
        assert counts,log[-600:]
        row.update(passed=sum(int(x) for x,_ in counts),ignored=sum(int(x) for _,x in counts))
        print(row['passed'],'passed',flush=True)
    evidence['commands'].append(row)
    return log

def verify(name, source):
    definitions = re.findall(r'(?m)^(?:pub )?fn (os_\w+)\(',source)
    calls = set(re.findall(r'\b(os_\w+)\(',source))
    assert len(definitions)==len(set(definitions))
    assert not calls-set(definitions), calls-set(definitions)
    path = S/(name+'.lsrk')
    path.write_text(source)
    result = json.loads(run(1,f'{laser} verify --lean {path} --json'))
    assert result['ok'] and result['lean_certify_ok']
    approved = result['lean_approved_sites']
    evidence['lean'][name] = dict(approved=approved,residual=result['lean_total_sites']-approved)

def build(name, flags):
    out = S/name
    out.mkdir(exist_ok=True)
    run(1,f'{laser} build {out}.lsrk --release --lean {flags} --emit-abi {out} --static-lib {out}/lib{name}.a')

def k_count(code):
    tests=re.findall(r'(?m)^pub fn (test_os_\w+)\(\)',code)
    assert tests and len(set(tests))==len(tests)
    return len(tests)

def parity(name, code):
    count=k_count(code)
    path = S/(name+'.lsrk')
    path.write_text(code)
    log = run(2,f'{laser} test {path} --json')
    entry=json.loads(log)['entries'][0]
    assert sorted(t['name'] for t in entry['tests'])==sorted(re.findall(r'(?m)^pub fn (test_os_\w+)\(\)',code))
    assert evidence['commands'][-1]['passed']==count
    evidence['native'][name] = count
    print(name,count,'passed',flush=True)

def wasm(name, source=None):
    if source:
        (S/(name+'.lsrk')).write_text(source)
    flags = '--wasm-ld-arg -z --wasm-ld-arg stack-size=1048576' if name.endswith('_tests') else ''
    log = run(2,f'{laser} build {S}/{name}.lsrk --release --lean --target=wasm32 {flags} -o {S}/{name}.wasm')
    approved,total = map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
    evidence['wasm'][name] = dict(approved=approved,residual=total-approved,
                                  bytes=(S/(name+'.wasm')).stat().st_size)

def prepare():
    link = S/'rust'
    if link.is_symlink(): link.unlink()
    link.symlink_to(R,target_is_directory=True)
    for f in ['Cargo.lock','Cargo.toml','harvest.rs','time.rs','state.rs','bench.rs','grammar.rs','wall.txt']:
        shutil.copy(O/f,ref)
    locales.prepare_time()

def generate():
    run(2,'cargo test --lib --offline --locked -- --list',ref)
    listed=evidence['commands'][-1]['listed']
    stock = run(2,'cargo test --lib --offline --locked',ref)
    assert evidence['commands'][-1]['passed']==listed
    evidence['stock_tests']=listed
    rust = ''.join(p.read_text() for p in (R/'engine/origin-state/src').glob('*.rs'))
    messages = re.findall('=b"(.*)"',Path('messages.lsrk').read_text())
    assert len(messages)==48 and all(m in rust for m in messages)
    counts = dict(diagnostic_literals=len(messages))
    for binary,name in [('harvest','wall'),('time_vectors','time'),('state','state')]:
        text = run(2,f'cargo run --offline --locked --quiet --bin {binary}',ref)
        assert text==(O/(name+'.txt')).read_text(),(binary,text[:350])
        counts[name] = len(text.splitlines())-text.count('start ')
    folds.prepare()
    observed = run(2,'cargo test --lib --offline --locked -- --test-threads=1',ref)
    assert evidence['commands'][-1]['passed']==listed
    data = folds.batches()
    assert b''.join(struct.pack('<I',len(b))+b for b in data)==(O/'folds.bin').read_bytes()
    assert (S/'stamps').read_bytes()==(O/'stamps.txt').read_bytes()
    counts.update(fold_calls=len((S/'trace').read_text().splitlines()),fold_batches=len(data),
                  stamps=len((S/'stamps').read_text().splitlines()),state_scripts=text.count('start '))
    evidence['vectors'] = counts
    return data

def mutations(data):
    cases = list(mutate.cases(data))
    def reject(item):
        name,p=item
        run(2,f'{laser} test {p} --json',mutant=True)
    with ThreadPoolExecutor(max_workers=2) as pool:
        list(pool.map(reject,cases))
    evidence['mutations'] = len(cases)

def grammar():
    # Keep one result at a time. If either process fails (including a trap),
    # report the first diverging input, reproducible by its numeric index.
    from itertools import zip_longest
    procs=[]
    binaries=[]
    for name,cwd in [('grammar',ref),('adapter_grammar',integrate.I)]:
        run(3,'cargo rustc --offline --locked --bin '+name+' -- -C opt-level=2',cwd)
        binaries.append(Path(os.environ['CARGO_TARGET_DIR'])/'debug'/name)
    try:
        for binary in binaries:
            procs.append(subprocess.Popen([binary],stdout=subprocess.PIPE))
        count=0
        for i,(left,right) in enumerate(zip_longest(*(p.stdout for p in procs))):
            if left!=right or not left.startswith(str(i).encode()+b' '):
                subprocess.run([binaries[0],str(i)])
                raise AssertionError((i,left,right))
            count+=1
        for binary,proc in zip(binaries,procs):
            status=proc.wait()
            evidence['commands'].append(dict(cmd='$CARGO_TARGET_DIR/debug/'+binary.name,
                                             rung=3,exit=status,compared=count))
            if status or count<1_000_000:
                subprocess.run([binaries[0],str(count)])
                raise AssertionError((binary,status,count))
    finally:
        for proc in procs:
            if proc.poll() is None: proc.kill()
            proc.wait()
    evidence['grammar']={k:count for k in ('agent_seed','posix_locales','Place::launched',
        'Place::validate','Place::field','WallTime::validate','WallTime::field','reads_wall_clock')}
    print(count,'grammar trials matched on each entry',flush=True)

def review_edges():
    stock=run(3,'cargo run --offline --locked --quiet --bin state -- edges',ref)
    assert stock and stock.endswith('\n')
    for forced in (False,True):
        if forced: os.environ['OS_FORCE_COLLECTION']='1'
        try:
            actual=run(3,'cargo run --offline --locked --quiet --bin adapter_state -- edges',integrate.I)
        finally:
            if forced: del os.environ['OS_FORCE_COLLECTION']
        assert actual==stock,(stock,actual)
        row=evidence['commands'][-1]
        if forced: row['cmd']='OS_FORCE_COLLECTION=1 '+row['cmd']
        row['compared']=len(actual.splitlines())
    evidence['review_edge_cases']=len(stock.splitlines())

def growth():
    stock=run(3,'cargo run --offline --locked --quiet --bin state -- 400',ref)
    path=S/'growth.log'
    path.write_text('')
    os.environ['OS_GROWTH']=str(path)
    try:
        actual=run(3,'cargo run --offline --locked --quiet --bin adapter_state -- 400',integrate.I)
    finally:
        del os.environ['OS_GROWTH']
    assert stock==actual and [int(x.split()[0]) for x in actual.splitlines()]==[10,100,400]
    samples=[list(map(int,line.split())) for line in path.read_text().splitlines()]
    assert len(samples)>=100
    words,mirrors,records=map(max,zip(*samples))
    # Bound by three full windows, independent of the number of refreshes.
    assert words<=3*256*1100 and mirrors<=3*256 and records<=3*256,(words,mirrors,records)
    evidence['refresh']=dict(checkpoints=actual.splitlines(),collections=len(samples),
                             peak_live_words=words,peak_mirrors=mirrors,peak_records=records)

def integrated():
    integrate.create()
    run(3,'cargo test --tests --offline --locked -- --list',integrate.I)
    listed=evidence['commands'][-1]['listed']
    log = run(3,'cargo test --tests --offline --locked --no-fail-fast',integrate.I)
    results = re.findall(r'Running (?:unittests )?\.\./tree/engine/(\S+) \(.*?test result: ok\. (\d+) passed;',log,re.S)
    totals = {name:int(n) for name,n in results}
    manifest=(integrate.I/'Cargo.toml').read_text()
    expected=set(re.findall(r'path="\.\./tree/engine/([^"]+\.rs)"',manifest))
    assert set(totals)==expected and all(totals.values()),totals
    assert totals['origin-state/src/lib.rs']==evidence['stock_tests']
    assert totals['origin/development/tests/compiled.rs']>0
    ignored=evidence['commands'][-1]['ignored']
    assert sum(totals.values())+ignored==listed
    for name in ['time','state']:
        output = run(3,f'cargo run --offline --locked --quiet --bin adapter_{name}',integrate.I)
        assert output==(O/(name+'.txt')).read_text(),(name,output[:300])
    run(3,'cargo run --offline --locked --quiet --bin adapter_notebook',integrate.I)
    evidence['adapter_vectors'] = ['time','state']
    os.environ['ORIGIN_MODEL_SEED']='7'
    more = run(3,'cargo test --offline --locked --test origin_model -- --ignored',integrate.I)
    replayed=evidence['commands'][-1]['passed']
    assert replayed and replayed==ignored
    totals['origin_model_ignored_seed_7_and_200_sessions']=replayed
    evidence['integrated']=totals

def main():
    global R, folds, integrate, locales, mutate, traces
    snapshots=Path('../../base/snapshot')
    latest=max(p for p in snapshots.iterdir() if p.is_dir() and p.name.isdigit())
    evidence['base']={}
    for path in sorted(Path('vendor/base').glob('*/*.lsrk')):
        if path.read_bytes()!=(latest/path.name).read_bytes():
            raise RuntimeError(f'{path} must match {latest}')
        print(path,'matches',latest,flush=True)
        evidence['base'][path.name]=latest.name
    verify('time',join.time_src())
    build('time','--symbol-prefix ostime')
    if sys.argv[1:]==['k']:
        verify('state',join.state())
        build('state','--owner OsState')
        verify('portable',join.wasm_state())
        wasm('time')
        wasm('portable')
        print(json.dumps(evidence['lean']))
        return
    import folds, integrate, locales, mutate, traces
    R = Path(os.environ['R']).resolve(strict=True)
    provenance()
    prepare()
    if sys.argv[1:]==['bench']:
        run(0,f'cargo rustc --release --offline --locked --bin bench -- -L {S}/time -lstatic=time',ref)
        job = subprocess.Popen([os.environ['CARGO_TARGET_DIR']+'/release/bench'])
        _, status, usage = os.wait4(job.pid,0)
        job.returncode = os.waitstatus_to_exitcode(status)
        if job.returncode: raise SystemExit(job.returncode)
        rss=usage.ru_maxrss
        if sys.platform=='darwin': rss//=1024
        print(f'# peak RSS {rss} KiB')
        return
    assert sys.argv[1:]==[]
    run(2,'rustc --edition=2021 -O oracle/escape.rs -o $S/escape')
    assert run(2,'$S/escape')==Path('debug_data.lsrk').read_text()
    data = generate()
    state = join.state()
    verify('state',state)
    build('state','--owner OsState')
    verify('portable',join.wasm_state())
    time_tests = join.time_src()+locales.time_tests()
    parity('time_tests',time_tests)
    parity('state_tests',state.split('owner OsState:')[0]+traces.traces())
    parity('limits_tests',traces.boundaries(False))
    # Cargo runs outside the parallel section, with the supplied job count.
    with ThreadPoolExecutor(max_workers=1) as pool:
        job = pool.submit(mutations,data)
        parity('fold_tests',state.split('fn os_op(')[0]+folds.tests(data))
        for name in ['time','portable','time_tests']:
            wasm(name)
        wasm('portable_tests',traces.portable_tests(data))
        wasm('boundary_tests',traces.boundaries(True))
        log = run(2,f'node oracle/wasm.js {S}/time_tests.wasm {S}/portable_tests.wasm {S}/boundary_tests.wasm')
        for name in ['time_tests','portable_tests','boundary_tests']:
            count=k_count((S/(name+'.lsrk')).read_text())
            assert f'{name}.wasm {count} passed' in log,log
            evidence['wasm'][name]['passed']=count
        job.result()
    integrated()
    negative=run(3,'cargo run --offline --locked --quiet --bin bypass',integrate.bypass())
    assert negative.splitlines()==['K skipped in Place::validate','K skipped in WallTime::field',
                                     'K answer ignored in Place::validate','K answer ignored in WallTime::field'],negative
    evidence['bypass_refusals']=negative.splitlines()
    review_edges()
    growth()
    grammar()
    coverage=run(3,'python3 oracle/km.py prepare')
    evidence['injected_push_failures']={k:int(n) for k,n in re.findall(r'allocation failures (\w+) (\d+)',coverage)}
    assert set(evidence['injected_push_failures'])=={'bridge','reclaim','forward','depth'}
    evidence['adapter_entries_checked']=int(re.search(r'entries (\d+) missing \[\]',coverage)[1])
    evidence['native_k_functions_executed']=int(re.search(r'runtime (\d+) missing \[\]',coverage)[1])
    evidence['commands'].sort(key=lambda row:(row['rung'],row['cmd']))
    temp = S/'evidence.json.tmp'
    temp.write_text(json.dumps(evidence,indent=2)+'\n')
    temp.replace(S/'evidence.json')
    print('Evidence saved to',S/'evidence.json')
    print('All checks passed.')

if __name__=='__main__':
    main()
