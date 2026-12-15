"""Rebuild in scratch. Only the oracle and integration steps need Exact3."""
from pathlib import Path
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys

src = Path.cwd()
oracle = src/'oracle'
env = os.environ
laser = env['LASER']
work = Path(env['TMPDIR']).resolve()
mode = sys.argv[1:]
if mode not in ([], ['bench'], ['k'], ['collect']):
    sys.exit('usage: ./check.sh [bench|k|collect]')
tree = work/'tree'
abi = tree/'logic/abi'
env['CARGO_NET_OFFLINE'] = 'true'
env.setdefault('CARGO_PROFILE_RELEASE_LTO', 'false')
if mode != ['k']:
    rust = Path(env['RUST_TREE']).resolve()

def pin(which):
    variable=which.upper()+'_PIN'
    if which=='compiler' and ('K_PIN' in env or 'LASER_PIN' in env):
        value=env.get('K_PIN') or env['LASER_PIN']
        for alias in ['K_PIN','LASER_PIN','COMPILER_PIN']:
            if env.get(alias,value)!=value:
                raise ValueError(f'{alias} disagrees with compiler pin')
    elif variable in env:
        value=env[variable]
    elif 'KPORT' in env:
        value=subprocess.check_output(['cat',Path(env['KPORT'])/(which+'-pin')],text=True).strip()
    else:
        checkout=Path(shutil.which(laser)).resolve().parent if which=='compiler' else rust
        value=subprocess.check_output(['git','-C',checkout,'rev-parse','HEAD'],text=True).strip()
    if not re.fullmatch('[a-f0-9]{40}',value):
        raise ValueError(f'Provide {variable} as a full commit')
    return value

def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

report = dict(compiler_pin=pin('compiler'), compiler_sha256=sha(shutil.which(laser)),
              host=platform.platform(), rungs={str(i): [] for i in range(1,4)}, ok=False)
if mode != ['k']:
    report.update(exact3_pin=pin('exact3'),rustc=subprocess.check_output(['rustc','--version'],text=True).strip())

def observed(name,data):
    (work/name).write_text(data)
    if mode!=['collect'] and data!=(oracle/name).read_text():
        raise ValueError(f'{name} differs from committed oracle, inspect {work/name}')

def run(level, *args, cwd=work, mutation=False):
    cmd = list(map(str,args))
    target = str(Path(env['CARGO_TARGET_DIR']).resolve())
    name = shlex.join(cmd).replace(laser,'$LASER').replace(str(work),'$WORK').replace(target,'$TARGET').replace(str(src),'$SRC')
    print(name, flush=True)
    p = subprocess.run(cmd, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    log = p.stdout
    row = dict(command=name, cwd='tree' if cwd==tree else '.', exit=p.returncode)
    if level:
        report['rungs'][str(level)].append(row)
    if mutation:
        row['refused'] = bool(p.returncode and re.search(r'"failed":\s*[1-9]',log))
        if row['refused']:
            return log
    if p.returncode or mutation:
        print(log[-3000:])
        row['error']=log[-3000:]
        raise RuntimeError(name)
    if '--json' in cmd:
        j = json.loads(log)
        assert j['ok']
        if 'arms' in j:
            assert set(j['arms'])=={'pilot','native-o3','native-asan-ubsan'} and j['passed'] and not j['failed']
            row.update(passed=j['passed'], arms=j['arms'])
        else:
            assert j['verification_mode']=='lean4' and j['lean_certify_ok']
            row.update(approved=j['lean_approved_sites'], sites=j['lean_total_sites'], residual=len(j['lean_residuals']))
    if 'test result: ok.' in log:
        counts = re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',log)
        row.update(passed=sum(int(a) for a,b in counts),ignored=sum(int(b) for a,b in counts))
        print(row)
    return log

def copy_tree():
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    (abi/'examples').mkdir(exist_ok=True)
    shutil.copy(oracle/'simple.rs',abi/'examples')

def simple():
    log=run(2,'cargo','run','--quiet','--offline','--locked','-p','exact-logic-abi','--example','simple',cwd=tree)
    lines = [x for x in log.splitlines() if re.fullmatch('[012] [-a-f0-9]+ [0-9a-f]+',x)]
    assert lines,log
    report['header_vectors']=len(lines)
    observed('simple.txt','\n'.join(lines)+'\n')
    from vectors import header_tests, diagnostic_tests
    return header_tests(lines)+diagnostic_tests()

def check_base():
    snaps_root = src.parent.parent/'base'/'snapshot'
    if not snaps_root.is_dir() and 'EXACT3_BASE' in env:
        snaps_root = Path(env['EXACT3_BASE'])/'snapshot'
    if not snaps_root.is_dir():
        raise RuntimeError('examples/exact3/base/snapshot not found; cannot verify vendored base files (R13)')
    snaps = sorted(p for p in snaps_root.iterdir() if p.is_dir() and p.name.isdigit())
    assert snaps, f'no base snapshots in {snaps_root}'
    newest = snaps[-1].name
    recorded = (src/'vendor/base/snapshot').read_text().strip()
    if recorded != newest:
        raise ValueError(f'vendor/base/snapshot is {recorded!r}, newest is {newest!r}')
    checked = {}
    for vendored in sorted((src/'vendor/base').rglob('*.lsrk')):
        rel = vendored.relative_to(src/'vendor/base').as_posix()
        data = vendored.read_bytes()
        matches = [s.name for s in snaps if (s/rel).is_file() and (s/rel).read_bytes() == data]
        print(f'base {rel}: matches {",".join(matches) or "none"} (newest {newest})', flush=True)
        if not matches:
            raise ValueError(f'vendor/base/{rel} matches no published base snapshot (private fork)')
        if newest not in matches:
            raise ValueError(f'vendor/base/{rel} matches {matches}, not newest snapshot {newest}')
        checked[rel] = dict(matches=matches, newest=newest)
    assert checked, 'no vendored base files found'
    report['base_snapshots'] = checked
    # Vendored crate files are copies of sibling ports. Record whether each
    # still equals the sibling in this checkout; the sibling may move later.
    crates = {}
    for prefix, upstream in (('plan', src.parent.parent/'plan'), ('seam', src.parent.parent/'data'/'seam')):
        for vendored in sorted((src/'vendor'/prefix).rglob('*.lsrk')):
            rel = vendored.relative_to(src/'vendor'/prefix)
            other = upstream/rel
            state = 'absent' if not other.is_file() else ('equal' if other.read_bytes() == vendored.read_bytes() else 'differs')
            print(f'vendor {prefix}/{rel.as_posix()}: {state} to sibling port', flush=True)
            crates[f'{prefix}/{rel.as_posix()}'] = state
    report['vendor_crates'] = crates

def main():
    check_base()
    from prepare import harness, install, capture, pair
    from embed import embed
    parts={name:(src/(name+'.lsrk')).read_text() for name in (src/'order').read_text().split()}
    code='\n'.join(parts.values())
    state=(src/'session.lsrk').read_text()
    edges=(oracle/'edges.lsrk').read_text()
    (work/'state.lsrk').write_text(parts['types']+state+(src/'owner.lsrk').read_text())
    (work/'arena.lsrk').write_text(parts['types']+state)
    run(1,laser,'verify','arena.lsrk','--lean','--json')
    run(1,laser,'build','state.lsrk','--owner','LabiRecorders','--lean','--release','--emit-abi','owner','--static-lib','libstate.a')
    (work/'logic.lsrk').write_text(code)
    run(1,laser,'verify','logic.lsrk','--lean','--json')
    run(1,laser,'build','logic.lsrk','--lean','--release','--emit-abi','bindings','--static-lib','liblogic.a')
    if mode==['k']:
        from vectors import header_tests, diagnostic_tests
        lines=(oracle/'simple.txt').read_text().splitlines()
        assert lines
        header=header_tests(lines)+diagnostic_tests()
        replay,n,large=embed((oracle/'vectors.txt').read_text())
        (work/'test.lsrk').write_text('\n'.join([code,state,header,replay,edges]))
        run(2,laser,'test','test.lsrk','--json')
        print(f'K standalone passed {n} codec and {len(lines)} header vectors')
        return
    copy_tree()
    if sys.argv[1:]==['bench']:
        env['LABI_BINDINGS']=str(work/'bindings/logic.rs')
        shutil.copy(oracle/'bench.rs',abi/'examples')
        run(0,'cargo','rustc','--release','--offline','--locked','-p','exact-logic-abi','--example','bench','--','-L',work,cwd=tree)
        samples=run(0,Path(env['CARGO_TARGET_DIR'])/'release/examples/bench')
        print(samples)
        (work/'bench.csv').write_text(samples)
        return
    stock=run(2,'cargo','test','--offline','--locked','-p','exact-logic-abi',cwd=tree)
    def cases_in(log):
        names=set(re.findall(r'^test ((?:socket_tests|tests)::\S+) \.\.\. ok$',log,re.M))
        assert names and len(names)==sum(map(int,re.findall(r'test result: ok\. (\d+) passed',log))),log[-1000:]
        return names
    original=cases_in(stock)
    if not mode:
        from routes import audit
        audit(oracle,abi,tree,work,run,report)
    header=simple()
    harness(oracle,abi)
    env['LABI_LOG']=str(work/'vectors.txt')
    (work/'vectors.txt').write_text('')
    run(2,'cargo','test','--offline','--locked','-p','exact-logic-abi','--lib','--','--test-threads=1',cwd=tree)
    trace=(work/'vectors.txt').read_text()
    install(oracle,abi,work)
    harness(oracle,abi)
    capture(abi)
    env['LABI_LOG']=str(work/'projection.txt')
    (work/'projection.txt').write_text('')
    run(2,'cargo','test','--offline','--locked','-p','exact-logic-abi','--lib','--','--test-threads=1',cwd=tree)
    extra=pair(trace,(work/'projection.txt').read_text())
    # Every unchanged Rust case must also appear in the recorded corpus.
    cases=set(row.split()[0] for row in trace.splitlines())
    report['test_cases']={module:sum(name.startswith('harvest::'+module+'::') for name in cases)
                          for module in ['tests','socket_tests']}
    traced={name.removeprefix('harvest::') for name in cases
            if name.startswith(('harvest::tests::','harvest::socket_tests::'))}
    assert traced==original,original^traced
    report['paired_trace_rows']=len(trace.splitlines())
    report['completions']=len(extra)
    wire=[line for line in trace.splitlines() if line.split()[1]!='R']
    results=[line for line in trace.splitlines() if line.split()[1]=='R']
    observed('results.txt','\n'.join(results)+'\n')
    trace='\n'.join(wire+extra)+'\n'
    observed('vectors.txt',trace)
    if mode==['collect']: return
    replay,n,large=embed(trace)
    tests='\n'.join([code,state,header,replay,edges])
    (work/'test.lsrk').write_text(tests)
    run(2,laser,'test','test.lsrk','--json')
    report['vectors']=dict(simple=report['header_vectors'],codec=n,large_native=large)
    env.update(LABI_SIMPLE=str(oracle/'simple.txt'),LABI_HEADER=env['LABI_BINDINGS'])
    for probe,lib in [('boundary','logic'),('owner','state')]:
        run(2,'rustc','--edition=2021',oracle/(probe+'.rs'),'-L','.', '-l','static='+lib,'-o',probe+'-probe')
        run(2,work/(probe+'-probe'))
    run(2,laser,'build','logic.lsrk','--target=wasm32','--release','--lean','--wasm-export','laser_labi_encode','--wasm-export','laser_labi_decode','-o','logic.wasm')
    matched=int(run(2,'node',oracle/'wasm.js'))
    assert matched==n
    report['wasm_vectors']=matched
    from concurrent.futures import ThreadPoolExecutor
    seeds=(oracle/'mutations.tsv').read_text().splitlines()
    def refuse(item):
        i,line=item
        file,old,new=line.split('\t')
        new=new.replace('\\n','\n').replace('\\t','\t')
        body=(src/file).read_text()
        assert old in body,(file,old)
        mutant=tests.replace(body,body.replace(old,new,1),1)
        assert mutant!=tests
        name=f'mutant{i}.lsrk'
        (work/name).write_text(mutant)
        try:
            run(2,laser,'test',name,'--json',mutation=True)
        except RuntimeError:
            return line
    with ThreadPoolExecutor(max_workers=2) as pool:
        failures=list(filter(None,pool.map(refuse,enumerate(seeds))))
    report['mutations']=len(seeds)-len(failures)
    report['survived']=failures
    install(oracle,abi,work)
    for file in ['tests.rs','socket_tests.rs']:
        assert (abi/'src'/file).read_bytes()==(rust/'logic/abi/src'/file).read_bytes()
    checked=run(3,'cargo','test','--offline','--locked','-p','exact-logic-abi',cwd=tree)
    integrated=cases_in(checked)
    assert integrated==original,original^integrated
    dep=run(3,'cargo','test','--offline','--locked','--config',"build.rustflags=['--cfg','exact_canvas_draw']",'-p','exact-engine-carrier',cwd=tree)
    assert 'the_carrier_posts_typed_draw_results_from_the_abi ... ok' in dep
    assert not failures,failures
    import csv
    rows=list(csv.DictReader((src/'coverage.csv').read_text().splitlines()))
    assert {row['rust_path'] for row in rows}=={str(p.relative_to(rust)) for p in (rust/'logic/abi/src').glob('*.rs')}
    for row in rows:
        assert int(row['rust_lines'])==(rust/row['rust_path']).read_bytes().count(b'\n')
        assert row['status']==('replayed' if row['kind']=='test' else 'complete')
    report['coverage_lines']=sum(int(row['rust_lines']) for row in rows)
    report['rust_source_sha256']={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted((rust/'logic/abi/src').glob('*.rs'))}
    report['source_sha256']={str(p.relative_to(src)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(src.rglob('*')) if p.is_file() and (p.name in ['order','snapshot','coverage.csv'] or p.suffix in ['.lsrk','.py','.sh','.rs','.tsv','.js','.txt'])}
    report['projected_answers']=sum(row.split()[1]=='A' for row in wire)
    report['rungs']['2'].sort(key=lambda row:int(re.search('mutant([0-9]+)',row['command'])[1])+1 if 'mutant' in row['command'] else 0)
    assert pin('compiler')==report['compiler_pin'] and sha(shutil.which(laser))==report['compiler_sha256']
    assert pin('exact3')==report['exact3_pin']
    report['ok']=True

try:
    main()
finally:
    if len(sys.argv)==1: (work/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
