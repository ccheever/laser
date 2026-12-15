"""Rebuild in scratch. Only the oracle and integration steps need Exact3."""
from pathlib import Path
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys

src = Path.cwd()
oracle = src/'oracle'
env = os.environ
laser = env['LASER']
work = Path(env['TMPDIR']).resolve()
rust = Path(env['RUST_TREE']).resolve()
tree = work/'tree'
abi = tree/'logic/abi'
env['CARGO_NET_OFFLINE'] = 'true'
report = dict(exact3_pin='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
              compiler_pin='dc92ac9bdf9c69cb80b57c2959c232341494323a',
              host=platform.platform(), rungs={str(i): [] for i in range(1,4)}, ok=False)

def run(level, *args, cwd=work, mutation=False):
    cmd = list(map(str,args))
    name = shlex.join(cmd).replace(laser,'$LASER').replace(str(work),'$WORK').replace(str(src),'$SRC')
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

def literal(b):
    return 'b"'+''.join(f'\\x{x:02x}' for x in b)+'"'

def simple():
    log=run(2,'cargo','run','--quiet','--offline','--locked','-p','exact-logic-abi','--example','simple',cwd=tree)
    lines = [x for x in log.splitlines() if re.fullmatch('[012] [-a-f0-9]+ [0-9a-f]+',x)]
    assert len(lines)==15,log
    (oracle/'simple.txt').write_text('\n'.join(lines)+'\n')
    k = ['pub fn test_labi_header() -> bool:', '\tfacets no_gc, fuel', '\tvar buf: FixedArray[u8, 265]=fixed_new()']
    for line in lines:
        op,data,want=line.split()
        inp=literal(bytes.fromhex(data.replace('-','')))
        exp=literal(bytes.fromhex(want))
        k.append(f'\tif labi_simple(op: {op}, data: {inp}, edit dst: buf.as_mut_slice())!={len(want)//2}: return false')
        k.append(f'\tif true:\n\t\tif not buf.as_slice().eq_at(0, {exp}): return false')
    return '\n'.join(k+['\treturn true',''])

def main():
    from prepare import harness, install, capture, pair
    from embed import embed
    parts={name:(src/(name+'.lsrk')).read_text() for name in (src/'order').read_text().split()}
    code='\n'.join(parts.values())
    state=(src/'session.lsrk').read_text()
    (work/'state.lsrk').write_text(parts['types']+state+(src/'owner.lsrk').read_text())
    (work/'arena.lsrk').write_text(parts['types']+state)
    run(1,laser,'verify','arena.lsrk','--lean','--json')
    run(1,laser,'build','state.lsrk','--owner','LabiRecorders','--lean','--release','--emit-abi','owner','--static-lib','libstate.a')
    (work/'logic.lsrk').write_text(code)
    run(1,laser,'verify','logic.lsrk','--lean','--json')
    run(1,laser,'build','logic.lsrk','--lean','--release','--emit-abi','bindings','--static-lib','liblogic.a')
    copy_tree()
    if sys.argv[1:]==['bench']:
        env['LABI_BINDINGS']=str(work/'bindings/logic.rs')
        shutil.copy(oracle/'bench.rs',abi/'examples')
        run(0,'cargo','rustc','--release','--offline','--locked','-p','exact-logic-abi','--example','bench','--','-L',work,cwd=tree)
        samples=run(0,Path(env['CARGO_TARGET_DIR'])/'release/examples/bench')
        print(samples)
        (oracle/'bench.csv').write_text(samples)
        return
    stock=run(2,'cargo','test','--offline','--locked','-p','exact-logic-abi',cwd=tree)
    assert '31 passed; 0 failed' in stock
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
    report['paired_trace_rows']=len(trace.splitlines())
    report['completions']=len(extra)
    wire=[line for line in trace.splitlines() if line.split()[1]!='R']
    results=[line for line in trace.splitlines() if line.split()[1]=='R']
    (oracle/'results.txt').write_text('\n'.join(results)+'\n')
    trace='\n'.join(wire+extra)+'\n'
    (oracle/'vectors.txt').write_text(trace)
    (work/'vectors.txt').write_text(trace)
    replay,n,large=embed(trace)
    tests=code+'\n'+state+'\n'+header+'\n'+replay
    (work/'test.lsrk').write_text(tests)
    run(2,laser,'test','test.lsrk','--json')
    report['vectors']=dict(simple=15,codec=n,large_native=large)
    run(2,laser,'build','logic.lsrk','--target=wasm32','--release','--lean','--wasm-export','laser_labi_encode','--wasm-export','laser_labi_decode','-o','logic.wasm')
    matched=int(run(2,'node',oracle/'wasm.js'))
    assert matched==n
    report['wasm_vectors']=matched
    from concurrent.futures import ThreadPoolExecutor
    seeds=(oracle/'mutations.tsv').read_text().splitlines()
    def refuse(item):
        i,line=item
        file,old,new=line.split('\t')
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
    assert '31 passed; 0 failed' in checked
    dep=run(3,'cargo','test','--offline','--locked','--config',"build.rustflags=['--cfg','exact_canvas_draw']",'-p','exact-engine-carrier',cwd=tree)
    assert 'the_carrier_posts_typed_draw_results_from_the_abi ... ok' in dep
    assert not failures,failures
    report['rust_source_sha256']={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted((rust/'logic/abi/src').glob('*.rs'))}
    report['source_sha256']={str(p.relative_to(src)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(src.rglob('*')) if p.is_file() and p.suffix in ['.lsrk','.py','.sh','.rs','.tsv','.js','.txt']}
    report['projected_answers']=sum(row.split()[1]=='A' for row in wire)
    report['rungs']['2'].sort(key=lambda row:int(re.search('mutant([0-9]+)',row['command'])[1])+1 if 'mutant' in row['command'] else 0)
    report['ok']=True

try:
    main()
finally:
    if len(sys.argv)==1: (src/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
