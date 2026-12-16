import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path
from entries import complete

env = os.environ
work = Path(env['TMPDIR'])
laser = env['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
ev = dict(host=platform.platform(), compiler_pin=env['K_PIN'], rust_pin=env['EXACT3_PIN'], failures=[])
stage = ev['rung1'] = dict(commands=[])

def clean(s):
    for key in ('TMPDIR','RUST_TREE','LASER','CARGO_TARGET_DIR','HOME'):
        if env.get(key):
            s = s.replace(env[key],'$'+key)
    return s

def run(*cmd, **opts):
    desc = clean(shlex.join(list(map(str,cmd))))
    print(desc, flush=True)
    if '--wasm-export' in desc:
        desc=desc[:desc.index('--wasm-export')]+'--wasm-export laser_<each replay test> -o $TMPDIR/tests.wasm'
    stage['commands'].append(desc)
    p = subprocess.run(cmd, capture_output=True, text=True, **opts)
    if p.returncode:
        details=p.stdout[-1800:]
        if p.stdout.startswith('{'):
            details=p.stdout[:1800]
        raise RuntimeError(clean(details+p.stderr[-1800:]))
    return p.stdout

def literal(s):
    return 'b"'+''.join(chr(c) if 32<=c<=126 and c not in (34,92) else '\\x%02x'%c for c in s.encode())+'"'

def stage_k():
    parent = Path(env.get('WEB_PARENT','..')).resolve()
    shutil.copyfile(parent/'types.lsrk',work/'types.lsrk')
    import siblings
    siblings.stage(parent,work)
    newest=max(p.name for p in (parent.parent/'base/snapshot').iterdir() if p.is_dir() and p.name.isdigit())
    vendored=sorted(Path('vendor/base').glob('*/*.lsrk'))
    assert vendored
    for p in vendored:
        current=parent.parent/'base/snapshot'/newest/p.name
        assert p.read_bytes()==current.read_bytes(), (p,'differs from',current)
        print('base snapshot',newest,p.name,flush=True)
        shutil.copyfile(p,work/p.name)
    code = '\n'.join(p.read_text() for p in sorted(Path('.').glob('*.lsrk')))
    lines=code.splitlines()
    code='\n'.join(sorted(set(x for x in lines if x.startswith('from '))))+'\n'+'\n'.join(x for x in lines if not x.startswith('from '))
    names=re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',code,re.M)
    assert len(names)==len(set(names)), 'duplicate split declaration'
    stage['source_audit']=dict(base=newest,files=len(vendored),declarations=len(names),
        byte_comparisons=code.count('.eq_at('),float32=code.count('f32'),signed_slices=code.count('Slice[i64]'),
        fixed_arrays=code.count('FixedArray['))
    src = work/'websplit.lsrk'
    src.write_text(code)
    # Hash what we actually hand to the compiler, independently of cache logs.
    stage['source_sha256']=hashlib.sha256(src.read_bytes()).hexdigest()
    stage['implementation_sha256']={p.name:hashlib.sha256(p.read_bytes()).hexdigest()
                                    for p in sorted(Path('.').glob('*.lsrk'))}
    print('staged K sha256',stage['source_sha256'],flush=True)
    return src

def harvest():
    ev['rustc']=run('rustc','--version').strip()
    root=Path(env['RUST_TREE'])
    assert ev['rustc'].split()[1] in (root/'rust-toolchain.toml').read_text()
    source=(root/'web/src/regions/data_split.rs').read_text()
    body=source[source.index('fn runtime('):source.index('\n}',source.index('fn runtime('))+2]
    (work/'reference.rs').write_text(body+'\n')
    if mode in ('bench','selector-cost'): return
    parent=Path(env.get('WEB_PARENT','..')).resolve()
    oracle=work/'map.rs'
    oracle.write_text('mod host {\n'+(parent/'shared/adapter/file_map.rs').read_text()+'\n}\n'+Path('oracle/map.rs').read_text())
    run('rustc','--edition=2021','-O',oracle,'-o',work/'map')
    files=run(work/'map')
    paths=Path('oracle/files.tsv')
    if mode=='harvest': paths.write_text(files)
    assert files==paths.read_text()
    oracle=work/'oracle.rs'
    oracle.write_text(body+'\n'+Path('oracle/runtime.rs').read_text())
    run('rustc','--edition=2021','-O',oracle,'-o',work/'harvest')
    rows=run(work/'harvest')
    path=Path('oracle/runtime.tsv')
    if mode=='harvest': path.write_text(rows)
    assert rows==path.read_text()

def replay(src):
    import replay as fixtures
    tests='\n'.join(p.read_text() for p in sorted(Path('oracle').glob('*.lsrk')))
    tests+=''.join(fixtures.cases())
    for i,row in enumerate(Path('oracle/runtime.tsv').read_text().splitlines()):
        present,library,expected=row.split('\t')
        n=len(expected.encode())
        tests+=f"""
pub fn test_web_split_runtime_{i}() -> bool:
	facets no_gc, fuel
	var buf: FixedArray[u8,{n}]=fixed_new()
	let lib={literal(library)}
	if web_split_runtime(library: lib, present: {present}, edit dst: buf.as_mut_slice().take_mut({n-1}))!=-1: return false
	if web_split_runtime(library: lib, present: {present}, edit dst: buf.as_mut_slice())!={n}: return false
	return buf.as_slice().eq_at(0,{literal(expected)})
"""
    path=work/'replay.lsrk'
    path.write_text(src.read_text()+'\n'+tests)
    stage['replay_sha256']=hashlib.sha256(path.read_bytes()).hexdigest()
    result=json.loads(run(laser,'test',path,'--json'))
    stage['complete_tests']=complete(result,path)
    print(result['passed'], result['arms'])
    assert result['ok'] and result['passed']==tests.count('pub fn test_')
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    stage.update(passed=result['passed'],arms=result['arms'])

def main():
    global stage
    src=stage_k()
    if mode=='replay': return replay(src)
    if mode!='k': harvest()
    if mode=='harvest':
        import report
        report.harvest(True)
        return
    for target in ['native64','wasm32']:
        flags=['--emit-abi',work,'--static-lib',work/'libwebsplit.a'] if target=='native64' else ['--target=wasm32','-o',work/'websplit.wasm']
        log=run(laser,'build',src,'--release','--lean',*flags)
        a,t=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
        stage[target]=dict(approved=a,residual=t-a)
    stage=ev['rung2']=dict(commands=[])
    if mode=='selector-cost':
        import selector_cost
        return selector_cost.measure(ev)
    if mode=='bench':
        run('rustc','--edition=2021','-O','oracle/bench.rs','-L',work,'-lstatic=websplit','-o',work/'bench',
            env=dict(env,BINDINGS=str(work/'websplit.rs'),REFERENCE=str(work/'reference.rs')))
        import os as system
        with (work/'samples').open('w') as log:
            proc=subprocess.Popen([work/'bench'],stdout=log)
            _,status,rss=system.wait4(proc.pid,0)
            proc.returncode=system.waitstatus_to_exitcode(status)
            assert not proc.returncode
        data=(work/'samples').read_text().splitlines()
        assert len(data)==14
        sample=dict(workload='runtime',compiler_pin=env['K_PIN'],rust_pin=env['EXACT3_PIN'],rustc=ev['rustc'],columns=['library','bytes','rust_ns','k_ns'],batch=10000,rows=data,
                    peak_rss_bytes=rss.ru_maxrss*(1 if sys.platform=='darwin' else 1024),host=ev['host'])
        print(sample)
        Path('baseline.json').write_text(json.dumps(sample,indent=2)+'\n')
        import scale
        files=scale.map_measure(run,work,ev)
        Path('file-cost.json').write_text(json.dumps(files,indent=2)+'\n')
        census=scale.measure(work,ev)
        Path('scale.json').write_text(json.dumps(census,indent=2)+'\n')
        return
    replay(src)
    stage['wasm_abi_calls']=int(run('node','oracle/wasm.mjs',work/'websplit.wasm'))
    if mode=='k': return
    import proofs, report
    stage['generated']=report.comparison.module_cases(run,Path(env['RUST_TREE']))
    stage['generated_readers']=report.comparison.text_cases(run,Path(env['RUST_TREE']))
    stage['wasm_tests']=proofs.wasm(run,work)
    assert stage['wasm_tests']==stage['passed']
    stage['bypass_command']='$LASER test $TMPDIR/bypass.lsrk --json'
    stage['bypass_witnesses']=proofs.bypass(work)
    (work/'verified.json').write_text(json.dumps(ev,indent=2)+'\n')
    if mode=='verify':
        return
    run('python3','-B','oracle/ranges.py')
    stage['range_mutations']=json.loads((work/'range-results.json').read_text())
    observed=report.harvest()
    (work/'new.json').write_text(json.dumps(observed))
    report.vectors(ev,observed)
    import joined
    report.joined(ev,joined.verify(work))
    # The single mutation worker uses an independent copy and cache of
    # staged sources. Cargo retains its lane allocation of two jobs.
    from concurrent.futures import ThreadPoolExecutor
    with ThreadPoolExecutor(max_workers=1) as pool:
        audit=pool.submit(report.audit,run)
        results=report.integrate.integrated()
        report.attach(ev,results,report.comparison.baseline())
        stage.update(audit.result())
    if ev['failures']: raise SystemExit(1)

try:
    main()
except Exception as e:
    ev['failures'].append(clean(repr(e)))
    raise
finally:
    if mode=='check': Path('evidence.json').write_text(json.dumps(ev,indent=2)+'\n')
