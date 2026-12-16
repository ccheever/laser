import hashlib, json, os, platform, re, shlex, subprocess, sys
from pathlib import Path

env = os.environ
work = Path(env['TMPDIR'])
laser = env['LASER']
mode = sys.argv[1] if len(sys.argv) > 1 else 'check'
result = dict(compiler_pin=env['K_PIN'], rust_pin=env['EXACT3_PIN'], host=platform.platform())
stage = result['rung1'] = dict(commands=[])


def clean(s):
    s=s.replace(sys.executable,'python3')
    for key in ('LASER', 'TMPDIR', 'CARGO_TARGET_DIR', 'RUST_TREE', 'HOME'):
        if key in env:
            s = s.replace(env[key], '$'+key)
    return s


def run(*args, fail=False, **kwargs):
    label = clean(shlex.join(list(map(str, args))))
    print(label, flush=True)
    stage['commands'].append(label)
    # Older LLVM linkers cannot parse the arm64e.x1 stanza of SDK 27.
    if args[:2] == (laser, 'test') and sys.platform == 'darwin' and not env.get('SDKROOT'):
        receipt=subprocess.run(['pkgutil','--files','com.apple.pkg.CLTools_SDK_macOS_LMOS'],
                               capture_output=True,text=True)
        for item in receipt.stdout.splitlines():
            if item.endswith('.sdk') and Path(item).name.startswith('MacOSX26'):
                sdk=Path(Path.cwd().anchor,item)
                if sdk.is_dir():
                    kwargs['env']=dict(env,SDKROOT=str(sdk))
                    result['test_sdk']=sdk.name
                break
    testing=args[:2]==(laser,'test')
    if testing:
        args=(*args,'--native-timeout-ms','3600000')
        stage['commands'][-1]=clean(shlex.join(list(map(str,args))))
    p = subprocess.run(args, capture_output=True, text=True, **kwargs)
    if testing and p.returncode in (0,1):
        report=json.loads(p.stdout)
        assert not report['entry_errors'] and not report['fuel_exhausted'],clean(p.stdout[:1500])
        assert [(Path(e['path']),e['status']) for e in report['entries']]==[(Path(args[2]),'complete')],clean(p.stdout[:1500])
        assert report['ok']==(p.returncode==0)
    if bool(p.returncode) != fail:
        raise RuntimeError(clean(p.stdout[-3000:]+p.stderr[-3000:]))
    return p.stdout


def stock():
    tree = Path(env['RUST_TREE'])
    result['rustc'] = run('rustc', '--version').strip()
    assert result['rustc'].split()[1] in (tree/'rust-toolchain.toml').read_text()
    source = (tree/'web/src/static_pages.rs').read_text()
    fn = source[source.index('pub(crate) fn valid_root'):source.index('/// Format the')]
    part = work/'valid.rs'
    part.write_text(fn)
    env['VALID_ROOT'] = str(part)
    run('rustc', '--edition=2021', '-O', 'oracle/root.rs', '-o', work/'root')
    vectors = run(work/'root', tree/'web/tests/root.rs')
    path = Path('oracle/root.tsv')
    if mode == 'harvest':
        path.write_text(vectors)
    assert path.read_text() == vectors


def literal(data):
    return 'b"'+''.join('\\x%02x'%b for b in data)+'"'


def cases():
    lines = Path('oracle/root.tsv').read_text().splitlines()
    tests = []
    for start in range(0,len(lines),20):
        tests.append(f'pub fn test_web_pages_id_{start}() -> bool:')
        for row in lines[start:start+20]:
            buf, ok = row.split(' ')
            tests.append(f'\tif web_pages_valid_root({literal(bytes.fromhex(buf))})!={ok}: return false')
        tests.append('\treturn true')
    stage['roots'] = len(lines)
    return '\n'.join(tests)


def build(src):
    for target in ['native64','wasm32']:
        info = json.loads(run(laser,'verify',src,'--lean','--target='+target,'--json'))
        assert info['ok'] and info['lean_certify_ok'] and info['verification_mode']=='lean4'
        opts = ['--emit-abi',work,'--static-lib',work/'libpages.a']
        if target=='wasm32':
            opts = ['--target=wasm32','-o',work/'pages.wasm']
        log = run(laser,'build',src,'--release','--lean',*opts)
        a,n = info['lean_approved_sites'], info['lean_total_sites']
        stage[target] = dict(approved=a, residual=n-a)


def main():
    global stage
    from stage import stage_k
    text = stage_k(work)
    src = work/'pages.lsrk'
    src.write_text(text)
    stage['sha256'] = hashlib.sha256(text.encode()).hexdigest()
    names=re.findall(r'(?m)^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',text)
    assert len(names)==len(set(names)), 'duplicate declaration'
    stage['declarations']=len(names)
    if mode not in ('replay','mutant'):
        build(src)
    if mode=='build':
        Path(work/'build.json').write_text(json.dumps(result))
        return
    stage = result['rung2'] = dict(commands=[])
    if mode not in ['k','replay','mutant']:
        stock()
        env['BINDINGS'] = str(work/'pages.rs')
        run('rustc','--edition=2021','-O','oracle/bench.rs','-L',work,'-lstatic=pages','-o',work/'bench')
        rows = run(work/'bench').splitlines()
        stage['generated'] = int(rows[0].split()[1])
        assert stage['generated'] >= 1000000
        if mode == 'bench':
            print('fragment roots: Rust ns, K ns, checksum')
            print(*rows,sep='\n')
            # Heap traffic of the measured predicates is zero. Peak RSS
            # is taken in a fresh process so compiler high water is excluded.
            rss = run(sys.executable,'-B','oracle/rss.py',work/'bench').strip()
            print('benchmark process peak RSS bytes',rss)
            Path('oracle/baseline.txt').write_text('\n'.join(rows)+'\npeak_rss_bytes '+rss+'\n')
            return
    import fragments, observed, known, limits
    if mode not in ['k','replay','mutant']:
        fragments.harvest(work,run,mode)
        known.harvest(work,run,mode)
        import grammar
        grammar.build(work,run)
        stage['grammar']=json.loads(run(work/'generated'))
        g=stage['grammar']
        assert g['valid']>=1000000 and g['invalid']>0
        assert g['maps_ok'] and g['maps_refused'] and g['maps_ok']+g['maps_refused']==g['valid']
        required='affected any arms closure field file frontier handler is_static known markup navigate patch_end pending populate probe query_free record removed scalar settle split statuses timer visible written'
        assert set(g['decisions'])=={'web_pages_'+name for name in required.split()}
        assert all(n>0 for n in g['decisions'].values())
        run('rustc','--edition=2021','-O','oracle/scale.rs','-L',work,'-lstatic=pages','-o',work/'scale')
        stage['scale']=[]
        for line in run(work/'scale').splitlines():
            op,size,rust,k,answer=line.split()
            stage['scale'].append(dict(operation=op,size=int(size),rust_ns=int(rust),k_ns=int(k),answer=int(answer)))
        assert {row['operation'] for row in stage['scale']}=={'continuity','admit'}
        assert g['lists'] and g['absent'] and g['lists']+g['absent']==g['valid']+g['invalid']
    tests = '\n'.join([cases(),fragments.vectors(literal),observed.vectors(literal),known.vectors(literal),limits.width_test(text),Path('oracle/private.lsrk').read_text(),Path('oracle/audit.lsrk').read_text()])
    stage['admissions']=len(Path('oracle/known.tsv').read_text().splitlines())
    stage['fragments']=len(Path('oracle/fragment.tsv').read_text().splitlines())
    stage['observed']=len(Path('oracle/observed.tsv').read_text().splitlines())
    replay = work/'replay.lsrk'
    replay.write_text(text+'\n'+tests)
    if mode=='mutant':
        wasm=work/'mutant.wasm'
        run(laser,'build',replay,'--target=wasm32','-o',wasm)
        assert int(run('node','oracle/wasm.mjs',wasm))==tests.count('pub fn test_')
        return
    info = json.loads(run(laser,'test',replay,'--json'))
    assert info['ok'] and info['passed']==tests.count('pub fn test_')
    assert info['arms']==['native-o3','native-asan-ubsan','pilot']
    stage.update(passed=info['passed'],arms=info['arms'])
    if mode=='replay':
        return
    wasm = work/'replay.wasm'
    run(laser,'build',replay,'--release','--lean','--target=wasm32','-o',wasm)
    stage['wasm_passed'] = int(run('node','oracle/wasm.mjs',wasm))
    assert stage['wasm_passed'] == info['passed']
    stage['refused'] = []
    for before,after in [('if i==0: return false','if i==1: return false')]:
        assert before in text
        replay.write_text(text.replace(before,after,1)+'\n'+tests)
        bad = json.loads(run(laser,'test',replay,'--json',fail=True))
        assert bad['failed'] and not bad['ok']
        stage['refused'].append(before+' -> '+after)
    import faults
    stage['audit_faults']=faults.audit(text,tests,work,laser,run)
    stage['export_faults']=faults.check(text,tests,work,laser,run)
    print(info['passed'],'tests per arm,',stage['export_faults']['refused'],'export faults refused',flush=True)
    if mode in ('k','harvest'): return
    if mode not in ('check','compare','differential'): raise ValueError(mode)
    from dependencies import route, records, inputs
    from results import reference, compare
    from concurrent.futures import ThreadPoolExecutor
    # Keep the Cargo job count from the environment. One mutation at a time.
    with ThreadPoolExecutor(max_workers=1) as pool:
        sweep=pool.submit(subprocess.run,['bash','oracle/mutate.sh'],capture_output=True,text=True)
        try:
            if mode=='differential':
                return
            stage = result['rung3'] = dict(commands=[],complete=False)
            route(work,run)
            records(work,run)
            inputs(work,run)
            if mode=='check': reference()
            complete=compare(stage,run)
        finally:
            m=sweep.result()
            print(m.stdout,m.stderr,flush=True)
            m.check_returncode()
            from mutations import outcomes
            seeds=[]
            for path in sorted(Path('.').glob('*.lsrk')):
                seeds.extend(outcomes(path,int(env.get('KMUTATE_MAX','40'))))
            result['rung2']['kmutate']=dict(command='bash oracle/mutate.sh',seeds=seeds)
    if not complete: raise SystemExit(1)


if __name__=='__main__':
    try:
        main()
    except Exception as e:
        result['error']=clean(repr(e))
        raise
    finally:
        if mode=='differential':
            (work/'differential.json').write_text(json.dumps(result,indent=2)+'\n')
        if mode in ['check','compare']:
            Path('evidence.json').write_text(json.dumps(result,indent=2)+'\n')
